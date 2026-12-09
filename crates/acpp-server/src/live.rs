//! Live recognition (app/server/api.md, `POST /v1/audio/transcriptions/live/details`): 16 kHz mono PCM goes to a
//! streaming ASR model as the microphone records it, in one chunked request, and the text comes back as it is heard.
//! The request ends with the terminating chunk; then the model gives `transcript.text.done` with the whole text.

use crate::sse::{next_event, Event};
use crate::{AcppError, Server};
use serde_json::{json, Value};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};
use tokio_stream::wrappers::UnboundedReceiverStream;
use tokio_stream::StreamExt;

/// What the stream has heard so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LiveHeard {
    /// The text so far: closed segments and the deltas after them.
    pub text: String,
    /// Speech the model's VAD closed, as (start, end) seconds from the start of the request.
    pub segments: Vec<(f64, f64)>,
}

#[derive(Default)]
struct Shared {
    heard: LiveHeard,
    done: Option<String>,
    error: Option<String>,
}

/// The response body read as a byte stream while the request body still goes out: each read drives the runtime
/// that also sends the microphone's pieces.
struct Chunks<'a> {
    rt: &'a tokio::runtime::Runtime,
    resp: reqwest::Response,
    piece: Vec<u8>,
    at: usize,
}

impl Read for Chunks<'_> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        while self.at >= self.piece.len() {
            match self.rt.block_on(self.resp.chunk()) {
                Ok(Some(c)) => {
                    self.piece = c.to_vec();
                    self.at = 0;
                }
                Ok(None) => return Ok(0),
                Err(e) => return Err(std::io::Error::other(e)),
            }
        }
        let n = buf.len().min(self.piece.len() - self.at);
        buf[..n].copy_from_slice(&self.piece[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

/// One live request. `feed` sends samples and returns what is heard so far; `finish` ends the speech and waits
/// for the whole text.
pub struct LiveAsr {
    to: Option<UnboundedSender<Vec<u8>>>,
    shared: Arc<Mutex<Shared>>,
    worker: Option<JoinHandle<()>>,
}

impl Server {
    /// Opens a live request to `model` (a `Mode::Streaming` ASR entry). `language` empty lets the model choose;
    /// `silence_ms` closes a segment after that much silence when the model has a streaming VAD.
    pub fn live_asr(&self, model: &str, language: &str, silence_ms: Option<u32>) -> Result<LiveAsr, AcppError> {
        let mut url = reqwest::Url::parse(&format!("{}/v1/audio/transcriptions/live/details", self.base))
            .map_err(|e| AcppError::Io(e.to_string()))?;
        {
            let mut q = url.query_pairs_mut();
            q.append_pair("model", model).append_pair("sample_rate", "16000");
            if !language.is_empty() {
                q.append_pair("language", language);
            }
            if let Some(ms) = silence_ms {
                q.append_pair("chunking_strategy", &json!({ "type": "server_vad", "silence_duration_ms": ms }).to_string());
            }
        }
        let (to, from) = unbounded_channel::<Vec<u8>>();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let s = shared.clone();
        let worker = std::thread::spawn(move || {
            let fail = |e: String| s.lock().unwrap_or_else(|p| p.into_inner()).error = Some(e);
            let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(rt) => rt,
                Err(e) => return fail(format!("audiocpp_server live recognition: {e}")),
            };
            let http = match reqwest::Client::builder().no_proxy().build() {
                Ok(c) => c,
                Err(e) => return fail(format!("audiocpp_server live recognition: HTTP client: {e}")),
            };
            let pieces = UnboundedReceiverStream::new(from).map(Ok::<_, std::io::Error>);
            let body = reqwest::Body::wrap_stream(pieces);
            let resp = match rt.block_on(http.post(url).header("Content-Type", "application/octet-stream").body(body).send()) {
                Ok(r) => r,
                Err(e) => return fail(format!("audiocpp_server live recognition: {e}")),
            };
            let status = resp.status();
            if !status.is_success() {
                let text = rt.block_on(resp.text()).unwrap_or_default();
                return fail(crate::speech::server_error(status.as_u16(), &text).to_string());
            }
            let mut reader = std::io::BufReader::new(Chunks { rt: &rt, resp, piece: Vec::new(), at: 0 });
            let mut said = String::new();
            loop {
                let ev = match next_event(&mut reader) {
                    Ok(Some(Event::Data(d))) => d,
                    Ok(Some(Event::Done)) | Ok(None) => break,
                    Err(e) => return fail(format!("audiocpp_server live recognition: {e}")),
                };
                let v: Value = match serde_json::from_str(&ev) {
                    Ok(v) => v,
                    Err(e) => return fail(format!("audiocpp_server live recognition: not JSON ({e}): {ev}")),
                };
                let mut g = s.lock().unwrap_or_else(|p| p.into_inner());
                match v.get("type").and_then(Value::as_str).unwrap_or("") {
                    "transcript.text.delta" => {
                        said.push_str(v.get("delta").and_then(Value::as_str).unwrap_or(""));
                        g.heard.text = said.trim().to_string();
                    }
                    "transcript.text.segment" => {
                        let sec = |k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(0.0);
                        g.heard.segments.push((sec("start"), sec("end")));
                    }
                    "transcript.text.done" => {
                        g.done = Some(v.get("text").and_then(Value::as_str).unwrap_or("").trim().to_string());
                    }
                    "error" => {
                        let e = v.get("error").unwrap_or(&v);
                        let msg = e.get("message").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| e.to_string());
                        g.error = Some(format!("audiocpp_server live recognition: {msg}"));
                        return;
                    }
                    _ => {}
                }
            }
        });
        Ok(LiveAsr { to: Some(to), shared, worker: Some(worker) })
    }
}

impl LiveAsr {
    /// Sends 16 kHz mono samples; answers the text heard so far.
    pub fn feed(&mut self, samples: &[f32]) -> Result<LiveHeard, AcppError> {
        self.check()?;
        if !samples.is_empty() {
            let pcm: Vec<u8> = samples.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes()).collect();
            let sent = self.to.as_ref().map(|t| t.send(pcm).is_ok()).unwrap_or(false);
            if !sent {
                self.check()?;
                return Err(AcppError::Protocol("the live request ended before its speech did".into()));
            }
        }
        Ok(self.shared.lock().unwrap_or_else(|p| p.into_inner()).heard.clone())
    }

    /// Ends the speech and waits for the model's whole text.
    pub fn finish(mut self) -> Result<String, AcppError> {
        self.to = None;
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
        let g = self.shared.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(e) = &g.error {
            return Err(AcppError::Protocol(e.clone()));
        }
        g.done.clone().ok_or_else(|| AcppError::Protocol("the live request ended without transcript.text.done".into()))
    }

    fn check(&self) -> Result<(), AcppError> {
        match &self.shared.lock().unwrap_or_else(|p| p.into_inner()).error {
            Some(e) => Err(AcppError::Protocol(e.clone())),
            None => Ok(()),
        }
    }
}
