use super::{async_mpsc, mpsc, watch, AcppError, Duration, LiveSpeech, LiveSpeechEvent, Mutex, Output};
use crate::DuplexProfile;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::Deserialize;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashSet;

const PROTOCOL: &str = "x-studio-duplex-protocol";
const VERSION: &str = "studio.duplex.v1";
const TOKEN: &str = "x-studio-duplex-token";
const INPUT: &str = "x-studio-duplex-input-rate";
const OUTPUT: &str = "x-studio-duplex-output-rate";
const MAX: u64 = (1 << 53) - 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplexSession {
    pub session_id: String,
    pub epoch: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplexReply {
    pub session: DuplexSession,
    pub reply_id: String,
}

#[derive(Debug, PartialEq)]
pub enum DuplexEvent {
    SessionStarted(DuplexSession),
    Reply {
        reply: DuplexReply,
        seq: u64,
        input_frame: u64,
        opening: bool,
        sample_rate: u32,
        event: ReplyEvent,
    },
}

#[derive(Debug, PartialEq)]
pub enum ReplyEvent {
    ReplyStarted,
    TextDelta(String),
    AudioDelta { frame_index: u64, samples: Vec<i16> },
    AudioEnd { frames: u64 },
    ReplyDone(ReplyReason),
    Yield { reason: Option<String> },
    ToolCall { call_id: String, name: String, arguments: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplyReason {
    Interrupted,
    Final,
    Eof,
}

/// Both counts are actually played mono frames since this reply started, at the output rate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DuplexCommand {
    PlayedFrames(u64),
    InterruptOutput(u64),
    ResumeOutput,
    ToolResult { call_id: String, result: String },
}

#[derive(Debug, PartialEq, Eq)]
pub struct ControlAck {
    pub reply: DuplexReply,
    pub seq: u64,
    pub op: String,
    pub played_frames: u64,
    pub call_id: Option<String>,
}

fn incompatible() -> AcppError {
    AcppError::Protocol("incompatible studio.duplex.v1 response or profile".into())
}

fn rejected(status: u16) -> AcppError {
    let message = match status {
        400 => "invalid control",
        403 => "invalid session credentials",
        409 => "stale or impossible control",
        429 => "control busy",
        503 => "control timed out",
        _ => return incompatible(),
    };
    AcppError::Server { status, kind: "control.rejected".into(), message: message.into() }
}

struct Pending {
    target: DuplexReply,
    command: DuplexCommand,
    answer: mpsc::Sender<Result<ControlAck, AcppError>>,
}

pub(super) struct Port {
    send: async_mpsc::Sender<Pending>,
    eof: watch::Sender<bool>,
    sending: Mutex<()>,
    discarded: Mutex<Option<DuplexReply>>,
}

pub(super) struct Worker {
    profile: DuplexProfile,
    receive: async_mpsc::Receiver<Pending>,
    eof: watch::Receiver<bool>,
}

impl Port {
    pub(super) fn new(profile: DuplexProfile) -> (Self, Worker) {
        let (send, receive) = async_mpsc::channel(1);
        let (end, eof) = watch::channel(false);
        let port = Self { send, eof: end, sending: Mutex::new(()), discarded: Mutex::new(None) };
        (port, Worker { profile, receive, eof })
    }

    pub(super) fn finish(&self) {
        self.eof.send_replace(true);
    }

    pub(super) fn discard(&self, event: &LiveSpeechEvent) -> bool {
        matches!(event, LiveSpeechEvent::Duplex(DuplexEvent::Reply {
            reply, event: ReplyEvent::AudioDelta { .. } | ReplyEvent::TextDelta(_) | ReplyEvent::ToolCall { .. } | ReplyEvent::Yield { .. }, ..
        }) if self.discarded.lock().unwrap_or_else(|p| p.into_inner()).as_ref() == Some(reply))
    }
}

impl LiveSpeech {
    /// One outstanding command per stream. A successful interrupt also invalidates audio
    /// already handed to the player: stop it and drop its buffered tail before resuming.
    pub fn control(&self, target: &DuplexReply, command: DuplexCommand) -> Result<ControlAck, AcppError> {
        self.check_cancelled()?;
        let port = self.control.as_ref().ok_or_else(incompatible)?;
        let _sending = port.sending.try_lock().map_err(|_| rejected(429))?;
        if *port.eof.borrow() {
            return Err(rejected(409));
        }
        let interrupt = matches!(command, DuplexCommand::InterruptOutput(_));
        let (answer, result) = mpsc::channel();
        port.send.try_send(Pending { target: target.clone(), command, answer }).map_err(|_| rejected(409))?;
        let response = result.recv();
        self.check_cancelled()?;
        let ack = response.map_err(|_| rejected(409))??;
        if interrupt {
            *port.discarded.lock().unwrap_or_else(|p| p.into_inner()) = Some(target.clone());
        }
        Ok(ack)
    }
}

fn one<'a>(headers: &'a HeaderMap, name: &str) -> Result<&'a str, AcppError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next().ok_or_else(incompatible)?.to_str().map_err(|_| incompatible())?;
    if first.is_empty() || values.next().is_some() {
        return Err(incompatible());
    }
    Ok(first)
}

fn hex_id(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

impl Worker {
    pub(super) fn request(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request.header(PROTOCOL, VERSION)
            .header(INPUT, self.profile.input_rate())
            .header(OUTPUT, self.profile.output_rate())
    }

    fn negotiate(&self, response: &mut reqwest::Response) -> Result<HeaderValue, AcppError> {
        let headers = response.headers();
        let mut expected = vec!["played_frames", "interrupt_output", "resume_output"];
        if self.profile == DuplexProfile::AmphionLive9bFp8 {
            expected.extend(["tool_result", "yield", "tool_call"]);
        }
        let mut capabilities: Vec<_> = one(headers, "x-studio-duplex-capabilities")?.split(',').map(str::trim).collect();
        capabilities.sort_unstable();
        expected.sort_unstable();
        if response.status() != 200 || one(headers, PROTOCOL)? != VERSION ||
            one(headers, INPUT)? != self.profile.input_rate().to_string() ||
            one(headers, OUTPUT)? != self.profile.output_rate().to_string() ||
            capabilities != expected || !hex_id(one(headers, TOKEN)?) ||
            !one(headers, "cache-control")?.eq_ignore_ascii_case("no-store") ||
            !one(headers, "content-type")?.split(';').next().is_some_and(|mime| mime.trim().eq_ignore_ascii_case("text/event-stream")) {
            return Err(incompatible());
        }
        let mut token = response.headers_mut().remove(TOKEN).ok_or_else(incompatible)?;
        token.set_sensitive(true);
        Ok(token)
    }

    pub(super) async fn run(
        mut self, http: reqwest::Client, mut url: reqwest::Url, mut response: reqwest::Response, output: &Output,
    ) -> Result<(), AcppError> {
        let token = self.negotiate(&mut response)?;
        url.set_query(None);
        url.set_path("/v1/audio/speech/live/control");
        let session = Session { profile: self.profile, token, state: RefCell::new(State::default()) };
        // The original runtime polls both sockets. Closing the stream drops even an
        // in-flight control; closing only the microphone still drains the SSE tail.
        let controls = async {
            tokio::select! {
                biased;
                _ = self.eof.changed() => Ok(()),
                result = session.commands(http, url, self.receive) => result,
            }
        };
        let events = super::read_sse(response, output, Some(&session));
        tokio::pin!(events);
        tokio::select! {
            biased;
            result = &mut events => result,
            result = controls => {
                result?;
                events.await
            }
        }
    }
}

pub(super) struct Session {
    profile: DuplexProfile,
    token: HeaderValue,
    state: RefCell<State>,
}

#[derive(Default)]
struct State {
    session: Option<DuplexSession>,
    reply: Option<DuplexReply>,
    replies: HashSet<String>,
    calls: HashSet<String>,
    call: Option<String>,
    event_seq: u64,
    input_frame: u64,
    published: u64,
    ended: Option<u64>,
    done: Option<ReplyReason>,
    text_done: bool,
    audio_done: bool,
    acknowledged: u64,
    played: u64,
    cut: Option<u64>,
    resuming: bool,
    expected_reply: Option<String>,
}

fn number(value: &Value, key: &str) -> Result<u64, AcppError> {
    value[key].as_u64().filter(|n| *n <= MAX).ok_or_else(incompatible)
}

fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str, AcppError> {
    value[key].as_str().ok_or_else(incompatible)
}

impl Session {
    pub(super) fn decode(&self, data: &str) -> Result<Option<LiveSpeechEvent>, AcppError> {
        let value: Value = serde_json::from_str(data).map_err(|_| incompatible())?;
        if value.to_string().contains(self.token.to_str().map_err(|_| incompatible())?) {
            return Err(incompatible());
        }
        let kind = string(&value, "type")?;
        let mut state = self.state.borrow_mut();
        if kind == "session.started" {
            let id = string(&value, "session_id")?;
            let epoch = number(&value, "epoch")?;
            if state.session.is_some() || value.as_object().map(|v| v.len()) != Some(3) || !hex_id(id) || epoch == 0 {
                return Err(incompatible());
            }
            let session = DuplexSession { session_id: id.into(), epoch };
            state.session = Some(session.clone());
            return Ok(Some(LiveSpeechEvent::Duplex(DuplexEvent::SessionStarted(session))));
        }
        if matches!(kind, "speech.text.done" | "speech.audio.done") {
            if state.done.is_none() || state.audio_done || state.expected_reply.is_some() {
                return Err(incompatible());
            }
            if kind == "speech.text.done" {
                if state.text_done { return Err(incompatible()); }
                state.text_done = true;
            } else {
                state.audio_done = true;
            }
            return super::decode(data);
        }
        let session = state.session.clone().ok_or_else(incompatible)?;
        let id = string(&value, "reply_id")?;
        let seq = number(&value, "seq")?;
        let input_frame = number(&value, "input_frame")?;
        let opening = value["opening"].as_bool().ok_or_else(incompatible)?;
        let sample_rate = self.profile.output_rate();
        if id.is_empty() || id.len() > 32 || seq != state.event_seq + 1 || input_frame < state.input_frame ||
            opening != (input_frame == 0) || number(&value, "sample_rate")? != u64::from(sample_rate) ||
            state.audio_done || state.text_done ||
            value.get("session_id").is_some_and(|v| v != &session.session_id) ||
            value.get("epoch").is_some_and(|v| v != session.epoch) {
            return Err(incompatible());
        }
        state.event_seq = seq;
        state.input_frame = input_frame;
        let reply = DuplexReply { session, reply_id: id.to_owned() };
        let tools = self.profile == DuplexProfile::AmphionLive9bFp8;
        let event = if kind == "reply.started" {
            if state.reply.is_some() && (state.done != Some(ReplyReason::Interrupted) ||
                (!state.resuming && state.expected_reply.as_deref() != Some(id))) {
                return Err(incompatible());
            }
            if !state.replies.insert(id.to_owned()) {
                return Err(incompatible());
            }
            state.reply = Some(reply.clone());
            state.expected_reply = None;
            state.ended = None;
            state.done = None;
            state.published = 0;
            state.played = 0;
            state.cut = None;
            ReplyEvent::ReplyStarted
        } else {
            if state.reply.as_ref() != Some(&reply) || state.done.is_some() ||
                (state.ended.is_some() && kind != "reply.done") {
                return Err(incompatible());
            }
            match kind {
                "speech.text.delta" => ReplyEvent::TextDelta(string(&value, "delta")?.into()),
                "speech.audio.delta" => {
                    let frame_index = number(&value, "frame_index")?;
                    let Some(LiveSpeechEvent::AudioDelta(samples)) = super::decode(data)? else {
                        return Err(incompatible());
                    };
                    if frame_index != state.published || samples.is_empty() || samples.len() as u64 > MAX - frame_index {
                        return Err(incompatible());
                    }
                    state.published += samples.len() as u64;
                    ReplyEvent::AudioDelta { frame_index, samples }
                }
                "audio.end" => {
                    let frames = number(&value, "frames")?;
                    if frames != state.cut.unwrap_or(state.published) {
                        return Err(incompatible());
                    }
                    state.ended = Some(frames);
                    state.call = None;
                    ReplyEvent::AudioEnd { frames }
                }
                "reply.done" if state.ended.is_some() => {
                    let reason = match string(&value, "reason")? {
                        "interrupted" if state.cut.is_some() => ReplyReason::Interrupted,
                        "final" if state.cut.is_none() => ReplyReason::Final,
                        "eof" if state.cut.is_none() => ReplyReason::Eof,
                        _ => return Err(incompatible()),
                    };
                    state.done = Some(reason);
                    ReplyEvent::ReplyDone(reason)
                }
                "yield" if tools => ReplyEvent::Yield {
                    reason: value.get("reason").map(|_| string(&value, "reason").map(str::to_owned)).transpose()?,
                },
                "tool_call" if tools => {
                    let call_id = string(&value, "call_id")?;
                    let arguments = string(&value, "arguments")?;
                    if state.call.is_some() || call_id.is_empty() || call_id.len() > 128 || arguments.len() > 4096 ||
                        state.calls.len() >= 128 || !state.calls.insert(call_id.to_owned()) {
                        return Err(incompatible());
                    }
                    state.call = Some(call_id.to_owned());
                    ReplyEvent::ToolCall { call_id: call_id.into(), name: string(&value, "name")?.into(), arguments: arguments.into() }
                }
                _ => return Err(incompatible()),
            }
        };
        Ok(Some(LiveSpeechEvent::Duplex(DuplexEvent::Reply { reply, seq, input_frame, opening, sample_rate, event })))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ack {
    #[serde(rename = "type")]
    kind: String,
    seq: u64,
    op: String,
    reply_id: String,
    played_frames: u64,
    call_id: Option<String>,
}

impl Session {
    fn body(&self, target: &DuplexReply, command: &DuplexCommand) -> Result<Value, AcppError> {
        let mut state = self.state.borrow_mut();
        if state.session.as_ref() != Some(&target.session) {
            return Err(rejected(403));
        }
        if state.reply.as_ref() != Some(target) || state.expected_reply.is_some() || state.acknowledged == MAX ||
            state.audio_done || (state.ended.is_some() && state.cut.is_none()) {
            return Err(rejected(409));
        }
        let mut body = json!({
            "session_id": target.session.session_id, "epoch": target.session.epoch,
            "reply_id": target.reply_id, "seq": state.acknowledged + 1,
        });
        match command {
            DuplexCommand::ResumeOutput if state.cut.is_some() => {
                body["op"] = json!("resume_output");
                state.resuming = true;
            }
            DuplexCommand::PlayedFrames(count) | DuplexCommand::InterruptOutput(count) if state.cut.is_none() => {
                let interrupt = matches!(command, DuplexCommand::InterruptOutput(_));
                if *count > state.published || *count < state.played || (!interrupt && *count == state.played) {
                    return Err(rejected(409));
                }
                if interrupt {
                    state.cut = Some(*count);
                }
                body["op"] = json!(if interrupt { "interrupt_output" } else { "played_frames" });
                body["played_frames"] = json!(count);
            }
            DuplexCommand::ToolResult { call_id, result } if state.cut.is_none() => {
                if self.profile != DuplexProfile::AmphionLive9bFp8 || state.call.as_ref() != Some(call_id) {
                    return Err(rejected(409));
                }
                if result.len() > 4096 {
                    return Err(rejected(400));
                }
                body["op"] = json!("tool_result");
                body["call_id"] = json!(call_id);
                body["result"] = json!(result);
            }
            _ => return Err(rejected(409)),
        }
        Ok(body)
    }

    fn acknowledge(&self, body: &Value, target: &DuplexReply, ack: Ack) -> Result<ControlAck, AcppError> {
        let mut state = self.state.borrow_mut();
        let played = if state.resuming { 0 } else { body["played_frames"].as_u64().unwrap_or(state.played) };
        if ack.kind != "control.ack" || ack.seq != state.acknowledged + 1 || body["op"] != ack.op ||
            body["call_id"].as_str() != ack.call_id.as_deref() || ack.played_frames != played ||
            ack.reply_id.is_empty() || ack.reply_id.len() > 32 {
            return Err(incompatible());
        }
        if state.resuming {
            // Boundaries travel on the PCM connection and can race the HTTP acknowledgement.
            if state.reply.as_ref() == Some(target) {
                if state.replies.contains(&ack.reply_id) {
                    return Err(incompatible());
                }
                state.expected_reply = Some(ack.reply_id.clone());
            } else if state.reply.as_ref().map(|r| &r.reply_id) != Some(&ack.reply_id) {
                return Err(incompatible());
            }
            state.resuming = false;
        } else if ack.reply_id != target.reply_id {
            return Err(incompatible());
        }
        if ack.call_id.is_some() || ack.op == "interrupt_output" {
            state.call = None;
        }
        state.acknowledged = ack.seq;
        state.played = played;
        Ok(ControlAck {
            reply: DuplexReply { session: target.session.clone(), reply_id: ack.reply_id },
            seq: ack.seq, op: ack.op, played_frames: played, call_id: ack.call_id,
        })
    }

    async fn submit(&self, http: &reqwest::Client, url: &reqwest::Url, pending: &Pending) -> Result<ControlAck, AcppError> {
        let body = self.body(&pending.target, &pending.command)?;
        let encoded = body.to_string();
        if encoded.len() > 8192 {
            return Err(rejected(400));
        }
        let mut response = http.post(url.clone())
            .timeout(Duration::from_secs(7))
            .header(TOKEN, self.token.clone())
            .header("content-type", "application/json")
            .body(encoded).send().await.map_err(super::http_error)?;
        let status = response.status().as_u16();
        if !matches!(status, 200 | 400 | 403 | 409 | 429 | 503) ||
            !one(response.headers(), "content-type")?.split(';').next().is_some_and(|mime| mime.trim() == "application/json") {
            return Err(incompatible());
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(super::http_error)? {
            if bytes.len() + chunk.len() > 8192 {
                return Err(incompatible());
            }
            bytes.extend_from_slice(&chunk);
        }
        if status != 200 {
            let error: Value = serde_json::from_slice(&bytes).map_err(|_| incompatible())?;
            if error["error"]["type"] != "control.rejected" {
                return Err(incompatible());
            }
            let mut state = self.state.borrow_mut();
            if matches!(pending.command, DuplexCommand::InterruptOutput(_)) {
                state.cut = None;
            }
            state.resuming = false;
            return Err(rejected(status));
        }
        self.acknowledge(&body, &pending.target, serde_json::from_slice(&bytes).map_err(|_| incompatible())?)
    }

    async fn commands(&self, http: reqwest::Client, url: reqwest::Url, mut receive: async_mpsc::Receiver<Pending>) -> Result<(), AcppError> {
        while let Some(pending) = receive.recv().await {
            let result = self.submit(&http, &url, &pending).await;
            let failure = match &result {
                Ok(_) | Err(AcppError::Server { .. }) => None,
                Err(error) => Some(error.clone()),
            };
            pending.answer.send(result).map_err(|_| AcppError::Cancelled)?;
            if let Some(error) = failure {
                return Err(error);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
