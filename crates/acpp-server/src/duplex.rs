//! Bidirectional speech: a chunked PCM request and an SSE response on the same connection.

use crate::sse::{next_event, Event};
use crate::{AcppError, Server};
use base64::Engine as _;
use serde_json::Value;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc as async_mpsc, watch, Notify};
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::StreamExt;

pub(crate) mod control;
use control::{DuplexEvent, Port};

const QUEUE: usize = 8;
const MAX_SAMPLES: usize = 32 * 1024;
const MAX_PACKET: usize = 1024 * 1024;

#[derive(Clone, Debug)]
pub struct LiveSpeechRequest {
    pub model: String,
    /// Rate of the incoming mono PCM in Hz.
    pub sample_rate: u32,
    pub return_text: bool,
    pub input: Option<String>,
    pub language: Option<String>,
    pub voice: Option<String>,
}

#[derive(Debug, PartialEq)]
pub enum LiveSpeechEvent {
    Duplex(DuplexEvent),
    TextDelta(String),
    /// Mono signed PCM16 samples in playback order.
    AudioDelta(Vec<i16>),
    TextDone(String),
    AudioDone { timing: Option<Value> },
    /// The SSE terminator, not an HTTP disconnect.
    Done,
}

type Reply = Result<LiveSpeechEvent, AcppError>;

/// Feed and receive from separate threads if needed. One reader drains the events in order.
pub struct LiveSpeech {
    control: Option<Port>,
    input: Mutex<Option<async_mpsc::Sender<Vec<u8>>>>,
    events: Mutex<mpsc::Receiver<Reply>>,
    space: Arc<Notify>,
    cancelled: watch::Sender<bool>,
}

impl Server {
    /// Starts a live request. Connection and server errors arrive through `next_event`.
    pub fn live_speech(&self, request: &LiveSpeechRequest) -> Result<LiveSpeech, AcppError> {
        LiveSpeech::open(&self.base, request)
    }

    /// Explicit studio.duplex.v1 opt-in. Wait for SessionStarted and ReplyStarted before control.
    pub fn live_speech_duplex(&self, request: &LiveSpeechRequest, model: &crate::DuplexModel) -> Result<LiveSpeech, AcppError> {
        model.validate(&self.config, request)?;
        LiveSpeech::start(&self.base, request, Some(model.profile()))
    }
}

impl LiveSpeech {
    fn open(base: &str, request: &LiveSpeechRequest) -> Result<Self, AcppError> {
        Self::start(base, request, None)
    }

    fn start(base: &str, request: &LiveSpeechRequest, profile: Option<crate::DuplexProfile>) -> Result<Self, AcppError> {
        if request.sample_rate == 0 || request.model.trim().is_empty() {
            return Err(AcppError::Protocol("live speech needs a model and a positive sample rate".into()));
        }
        let mut url = reqwest::Url::parse(&format!("{base}/v1/audio/speech/live"))
            .map_err(|e| AcppError::Io(format!("live speech URL: {e}")))?;
        {
            let mut query = url.query_pairs_mut();
            query.append_pair("model", &request.model)
                .append_pair("sample_rate", &request.sample_rate.to_string())
                .append_pair("channels", "1")
                .append_pair("sample_format", "s16le")
                .append_pair("response_format", "pcm")
                .append_pair("stream_format", "sse")
                .append_pair("return_text", if request.return_text { "1" } else { "0" });
            for (key, value) in [("input", &request.input), ("language", &request.language), ("voice", &request.voice)] {
                if let Some(value) = value {
                    query.append_pair(key, value);
                }
            }
        }
        let (control, worker) = match profile {
            Some(profile) => {
                let (port, worker) = Port::new(profile);
                (Some(port), Some(worker))
            }
            None => (None, None),
        };
        let (input, pcm) = async_mpsc::channel(QUEUE);
        let (sender, events) = mpsc::sync_channel(QUEUE);
        let space = Arc::new(Notify::new());
        let output = Output { sender, space: space.clone() };
        let (cancelled, mut stop) = watch::channel(false);
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()
            .map_err(|e| AcppError::Io(format!("live speech runtime: {e}")))?;
        std::thread::Builder::new().name("live-speech".into()).spawn(move || {
            // Dropping this runtime also stops the HTTP connection task, even during a silent upload.
            runtime.block_on(async {
                tokio::select! {
                    biased;
                    _ = stop.changed() => {}
                    _ = async {
                        if let Err(error) = stream(url, pcm, &output, worker).await {
                            output.send(Err(error)).await;
                        }
                    } => {}
                }
            });
        }).map_err(|e| AcppError::Io(format!("live speech worker: {e}")))?;
        Ok(Self { control, input: Mutex::new(Some(input)), events: Mutex::new(events), space, cancelled })
    }

    fn check_cancelled(&self) -> Result<(), AcppError> {
        if *self.cancelled.borrow() { Err(AcppError::Cancelled) } else { Ok(()) }
    }

    /// Queues up to 32768 mono samples without waiting. On `Ok(false)` the queue is full:
    /// drain events and retry the same slice. A slice is never partially queued.
    pub fn feed(&self, samples: &[i16]) -> Result<bool, AcppError> {
        self.check_cancelled()?;
        if samples.len() > MAX_SAMPLES {
            return Err(AcppError::Protocol(format!("live speech input exceeds {MAX_SAMPLES} samples")));
        }
        let input = self.input.lock().unwrap_or_else(|p| p.into_inner());
        let sender = input.as_ref().ok_or_else(|| AcppError::Protocol("live speech input is finished".into()))?;
        let permit = match sender.try_reserve() {
            Ok(permit) => permit,
            Err(async_mpsc::error::TrySendError::Full(_)) => return Ok(false),
            Err(async_mpsc::error::TrySendError::Closed(_)) => {
                self.check_cancelled()?;
                return Err(AcppError::Protocol("live speech request closed; read the remaining events".into()));
            }
        };
        if !samples.is_empty() {
            permit.send(samples.iter().flat_map(|s| s.to_le_bytes()).collect());
        }
        Ok(true)
    }

    /// Closes just the upload after queued samples. Keep reading until `LiveSpeechEvent::Done`.
    pub fn finish_input(&self) -> Result<(), AcppError> {
        self.check_cancelled()?;
        if let Some(port) = &self.control {
            port.finish();
        }
        self.input.lock().unwrap_or_else(|p| p.into_inner()).take();
        Ok(())
    }

    /// `Ok(None)` means only that the wait expired; silence does not end the session.
    pub fn next_event(&self, timeout: Duration) -> Result<Option<LiveSpeechEvent>, AcppError> {
        self.check_cancelled()?;
        let events = self.events.try_lock().map_err(|e| AcppError::Io(format!("live speech reader: {e}")))?;
        let start = std::time::Instant::now();
        loop {
            let reply = events.recv_timeout(timeout.saturating_sub(start.elapsed()));
            self.check_cancelled()?;
            match reply {
                Ok(event) => {
                    self.space.notify_one();
                    let event = event?;
                    if !self.control.as_ref().is_some_and(|port| port.discard(&event)) {
                        return Ok(Some(event));
                    }
                }
                Err(mpsc::RecvTimeoutError::Timeout) => return Ok(None),
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(AcppError::Protocol("live speech stream already closed".into())),
            }
        }
    }

    /// Interrupts both directions without waiting for the peer or a free queue slot.
    pub fn cancel(&self) {
        self.cancelled.send_replace(true);
    }
}

impl Drop for LiveSpeech {
    fn drop(&mut self) {
        self.cancel();
    }
}

struct Output {
    sender: mpsc::SyncSender<Reply>,
    space: Arc<Notify>,
}

impl Output {
    // A blocking send here would also stop the upload and prevent the runtime from polling cancel.
    async fn send(&self, mut reply: Reply) {
        loop {
            match self.sender.try_send(reply) {
                Ok(()) | Err(mpsc::TrySendError::Disconnected(_)) => return,
                Err(mpsc::TrySendError::Full(pending)) => {
                    reply = pending;
                    self.space.notified().await;
                }
            }
        }
    }
}

fn http_error(error: reqwest::Error) -> AcppError {
    AcppError::Io(format!("audiocpp_server live speech: {}", error.without_url()))
}

async fn stream(url: reqwest::Url, pcm: async_mpsc::Receiver<Vec<u8>>, output: &Output, worker: Option<control::Worker>) -> Result<(), AcppError> {
    let http = reqwest::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).build().map_err(http_error)?;
    let pieces = ReceiverStream::new(pcm).map(Ok::<_, std::io::Error>);
    let mut request = http.post(url.clone())
        .header("Content-Type", "application/octet-stream")
        .header("Accept", "text/event-stream")
        .body(reqwest::Body::wrap_stream(pieces));
    if let Some(worker) = &worker {
        request = worker.request(request);
    }
    let mut response = request.send().await.map_err(http_error)?;
    if let Some(worker) = worker {
        return worker.run(http, url, response, output).await;
    }
    let status = response.status();
    let mut packet = Vec::new();
    if !status.is_success() {
        while let Some(chunk) = response.chunk().await.map_err(http_error)? {
            if packet.len() + chunk.len() > MAX_PACKET {
                return Err(AcppError::Protocol(format!("live speech HTTP {status} error body exceeds {MAX_PACKET} bytes")));
            }
            packet.extend_from_slice(&chunk);
        }
        return Err(crate::speech::server_error(status.as_u16(), &String::from_utf8_lossy(&packet)));
    }

    read_sse(response, output, None).await
}

async fn read_sse(mut response: reqwest::Response, output: &Output, session: Option<&control::Session>) -> Result<(), AcppError> {
    let mut packet = Vec::new();
    let mut line_start = 0;
    let mut audio_done = false;
    while let Some(chunk) = response.chunk().await.map_err(http_error)? {
        for part in chunk.split_inclusive(|&b| b == b'\n') {
            if packet.len() + part.len() > MAX_PACKET {
                return Err(AcppError::Protocol(format!("live speech event exceeds {MAX_PACKET} bytes")));
            }
            packet.extend_from_slice(part);
            if !part.ends_with(b"\n") {
                continue;
            }
            if !matches!(&packet[line_start..], b"\n" | b"\r\n") {
                line_start = packet.len();
                continue;
            }
            let event = next_event(&mut packet.as_slice())
                .map_err(|e| AcppError::Protocol(format!("live speech SSE: {e}")))?;
            packet.clear();
            line_start = 0;
            match event {
                None => continue,
                Some(Event::Done) if !audio_done => return Err(AcppError::Protocol("the stream ended before speech.audio.done".into())),
                Some(Event::Done) => {
                    output.send(Ok(LiveSpeechEvent::Done)).await;
                    return Ok(());
                }
                Some(Event::Data(data)) => {
                    let event = match session {
                        Some(session) => session.decode(&data)?,
                        None => decode(&data)?,
                    };
                    if let Some(event) = event {
                        if matches!(event, LiveSpeechEvent::AudioDone { .. }) {
                            audio_done = true;
                        }
                        output.send(Ok(event)).await;
                    }
                }
            }
        }
    }
    Err(AcppError::Protocol("live speech ended before [DONE]".into()))
}

fn decode(data: &str) -> Result<Option<LiveSpeechEvent>, AcppError> {
    let value: Value = serde_json::from_str(data).map_err(|e| AcppError::Protocol(format!("live speech event is not JSON: {e}")))?;
    let field = |key: &str| value.get(key).and_then(Value::as_str)
        .ok_or_else(|| AcppError::Protocol(format!("live speech event has no string {key}")));
    let event = match field("type")? {
        "speech.text.delta" => LiveSpeechEvent::TextDelta(field("delta")?.into()),
        "speech.text.done" => LiveSpeechEvent::TextDone(field("text")?.into()),
        "speech.audio.delta" => {
            let bytes = base64::engine::general_purpose::STANDARD.decode(field("audio")?)
                .map_err(|e| AcppError::Protocol(format!("live speech audio is not base64: {e}")))?;
            if bytes.len() % 2 != 0 {
                return Err(AcppError::Protocol(format!("live speech audio of {} bytes is not PCM16", bytes.len())));
            }
            LiveSpeechEvent::AudioDelta(bytes.chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]])).collect())
        }
        "speech.audio.done" => LiveSpeechEvent::AudioDone { timing: value.get("timing").cloned() },
        "error" => return Err(crate::speech::server_error(200, data)),
        _ => return Ok(None),
    };
    Ok(Some(event))
}

#[cfg(test)]
mod tests;
