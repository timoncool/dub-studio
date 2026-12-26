use super::*;
use crate::{Backend, DuplexFilePin, DuplexModel, DuplexPackage, LiveSpeechRequest, ServerConfig};
use base64::Engine;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;

const WAIT: Duration = Duration::from_secs(5);
const HARU: DuplexProfile = DuplexProfile::Haru4bQ8_0;
const AMPHION: DuplexProfile = DuplexProfile::AmphionLive9bFp8;
const CAPS: &str = "played_frames,interrupt_output,resume_output";
const TOOLS: &str = "played_frames,interrupt_output,resume_output,tool_result,yield,tool_call";
const KEY: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn request(profile: DuplexProfile) -> LiveSpeechRequest {
    LiveSpeechRequest {
        model: "local".into(), sample_rate: profile.input_rate(), return_text: true,
        voice: None, input: None, language: None,
    }
}

struct Files {
    root: PathBuf,
    pins: Vec<DuplexFilePin>,
}

impl Files {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("acpp-duplex-{}-{:?}", std::process::id(), thread::current().id()));
        fs::create_dir(&root).unwrap();
        Self { root, pins: Vec::new() }
    }

    fn add(&mut self, path: &str, bytes: &[u8]) {
        let file = self.root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
        self.pins.push(DuplexFilePin {
            path: path.into(), bytes: bytes.len() as u64,
            sha256: Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect(),
        });
    }

    fn voice(&mut self) {
        let mut data = io::Cursor::new(Vec::new());
        let spec = hound::WavSpec { channels: 1, sample_rate: 24000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut wav = hound::WavWriter::new(&mut data, spec).unwrap();
        wav.write_sample(42i16).unwrap();
        wav.finalize().unwrap();
        self.add("voice.wav", &data.into_inner());
    }

    fn package(&self) -> DuplexPackage<'_> {
        DuplexPackage {
            root: &self.root, files: &self.pins,
            sha256: &|file: &mut File| {
                let mut bytes = Vec::new();
                file.read_to_end(&mut bytes)?;
                Ok(Sha256::digest(bytes).into())
            },
        }
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn config(model: &DuplexModel) -> ServerConfig {
    ServerConfig {
        exe: "test".into(), backend: Backend::Cuda, device: 0, threads: 1,
        models: vec![model.entry().clone()], data_dir: "data".into(), log: false,
    }
}

#[test]
fn haru_preset() {
    let mut files = Files::new();
    files.add("Haru-4B-Q8_0.gguf", b"GGUFtest");
    let plain = DuplexModel::haru_4b_q8_0("local", &files.package(), None).unwrap();
    let mut expected = json!({
        "id":"local","family":"haru","mode":"streaming","task":"s2s",
        "path":files.root.canonicalize().unwrap().join("Haru-4B-Q8_0.gguf"),
        "session_options":{"haru.weight_type":"native"}
    });
    assert_eq!(config(&plain).json(1)["models"][0], expected);
    assert_eq!(plain.entry().output_rate, Some(24000));
    assert_eq!(plain.profile().input_hop(), Some(3200));
    files.voice();
    let model = DuplexModel::haru_4b_q8_0("local", &files.package(), Some(("speaker", "voice.wav"))).unwrap();
    expected["voice_presets"] = json!({"speaker":{"voice_ref":{
        "type":"path","path":files.root.canonicalize().unwrap().join("voice.wav")
    }}});
    let cfg = config(&model);
    assert_eq!(cfg.json(1)["models"][0], expected);
    assert_ne!(cfg, config(&plain));
    assert!(DuplexModel::haru_4b_q8_0("local", &files.package(), Some(("speaker", "../voice.wav"))).is_err());
    assert!(DuplexModel::haru_4b_q8_0("local", &files.package(), Some(("speaker", "Haru-4B-Q8_0.gguf"))).is_err());
    let mut req = request(HARU);
    req.voice = Some("foreign".into());
    assert!(model.validate(&cfg, &req).is_err());
    req.voice = Some("speaker".into());
    assert!(plain.validate(&config(&plain), &req).is_err());
    model.validate(&cfg, &req).unwrap();
    let (listener, live) = connect(HARU, &req);
    let (_, head) = accept(&listener);
    assert_eq!(head.lines().next(), Some(concat!(
        "POST /v1/audio/speech/live?model=local&sample_rate=24000&channels=1&sample_format=s16le",
        "&response_format=pcm&stream_format=sse&return_text=1&voice=speaker HTTP/1.1"
    )));
    let head = head.to_ascii_lowercase();
    assert!(!head.contains("wav") && !head.contains("cached_voice_id"));
    live.cancel();
    let mut wrong = cfg.clone();
    wrong.models[0].session_options.clear();
    assert!(model.validate(&wrong, &req).is_err());
}

#[test]
fn assets_v1() {
    let mut files = Files::new();
    files.voice();
    for path in ["Thinker/a", "Perception/b", "Talker/c"] {
        files.add(path, path.as_bytes());
    }
    files.add("frontend", b"5.1");
    let members: Vec<_> = files.pins.iter().map(|pin| json!({
        "path":pin.path,"bytes":pin.bytes,"sha256":pin.sha256
    })).collect();
    let mut descriptor = json!({
        "schema_version":1,"family":"amphionlive_9b_fp8",
        "thinker_root":"Thinker","perception_root":"Perception","talker_root":"Talker",
        "frontend_contract":"frontend","voice_ref":"voice.wav",
        "revisions":{"thinker":"a","perception":"b","talker":"c"},"files":members
    });
    let name = "amphionlive.bundle.json";
    files.add(name, descriptor.to_string().as_bytes());
    let build = |files: &Files| DuplexModel::amphionlive_9b_fp8("local", &files.package(), "voice.wav");
    let model = build(&files).unwrap();
    assert_eq!(model.entry().output_rate, Some(48000));
    let mut cfg = config(&model);
    assert_eq!(cfg.json(1)["models"][0], json!({
        "family":"amphionlive_9b_fp8","task":"s2s","mode":"streaming","id":"local",
        "path":files.root.canonicalize().unwrap().join(name)
    }));
    model.validate(&cfg, &request(AMPHION)).unwrap();
    assert!(model.validate(&cfg, &request(HARU)).is_err());
    cfg.backend = Backend::Cpu;
    assert!(model.validate(&cfg, &request(AMPHION)).is_err());
    cfg.backend = Backend::Cuda;
    cfg.models[0].load_options.insert("key".into(), json!(1));
    assert!(model.validate(&cfg, &request(AMPHION)).is_err());
    assert!(DuplexModel::amphionlive_9b_fp8("local", &files.package(), "other.wav").is_err());
    fs::write(files.root.join("frontend"), b"5.0").unwrap();
    assert!(build(&files).is_err());
    fs::write(files.root.join("frontend"), b"5.1").unwrap();
    for (field, value) in [
        ("talker_root", json!("../Talker")), ("thinker_root", json!("Perception")),
        ("perception_root", json!("missing")), ("schema_version", json!("1")),
    ] {
        let old = std::mem::replace(&mut descriptor[field], value);
        files.pins.pop();
        files.add(name, descriptor.to_string().as_bytes());
        assert!(build(&files).is_err());
        descriptor[field] = old;
    }
    descriptor["files"][1]["sha256"] = json!(KEY);
    files.pins.pop();
    files.add(name, descriptor.to_string().as_bytes());
    assert!(build(&files).is_err());
}

type Socket = BufReader<TcpStream>;

fn connect(profile: DuplexProfile, req: &LiveSpeechRequest) -> (TcpListener, LiveSpeech) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let live = LiveSpeech::start(&base, req, Some(profile)).unwrap();
    (listener, live)
}

fn accept(listener: &TcpListener) -> (Socket, String) {
    listener.set_nonblocking(true).unwrap();
    let start = std::time::Instant::now();
    let socket = loop {
        match listener.accept() {
            Ok((socket, _)) => break socket,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock && start.elapsed() < WAIT => thread::sleep(Duration::from_millis(2)),
            Err(e) => panic!("accept: {e}"),
        }
    };
    socket.set_nonblocking(false).unwrap();
    socket.set_nodelay(true).unwrap();
    socket.set_read_timeout(Some(WAIT)).unwrap();
    socket.set_write_timeout(Some(WAIT)).unwrap();
    let mut socket = BufReader::new(socket);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        assert_ne!(socket.read_line(&mut head).unwrap(), 0);
    }
    (socket, head)
}

fn headers(input: u32, output: u32, caps: &str, token: &str) -> String {
    format!("HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nCache-Control: no-store\r\n{PROTOCOL}: {VERSION}\r\n{INPUT}: {input}\r\n{OUTPUT}: {output}\r\nx-studio-duplex-capabilities: {caps}\r\n{TOKEN}: {token}\r\n\r\n")
}

fn send(socket: &mut Socket, data: &str) {
    let packet = format!("data: {data}\n\n");
    write!(socket.get_mut(), "{:x}\r\n{packet}\r\n", packet.len()).unwrap();
}

struct Peer {
    listener: TcpListener,
    socket: Socket,
    reply: DuplexReply,
    rate: u32,
    seq: u64,
    input: u64,
}

fn next(live: &LiveSpeech) -> LiveSpeechEvent {
    live.next_event(WAIT).unwrap().expect("missing event")
}

impl Peer {
    fn open(profile: DuplexProfile, key: &str, epoch: u64) -> (Self, LiveSpeech) {
        let (listener, live) = connect(profile, &request(profile));
        let (mut socket, head) = accept(&listener);
        let head = head.to_ascii_lowercase();
        assert!(head.starts_with(&format!("post /v1/audio/speech/live?model=local&sample_rate={}&channels=1&sample_format=s16le&response_format=pcm&stream_format=sse&return_text=1 http/1.1", profile.input_rate())));
        assert!(head.contains(&format!("{PROTOCOL}: {VERSION}")));
        assert!(head.contains(&format!("{INPUT}: {}", profile.input_rate())));
        assert!(head.contains(&format!("{OUTPUT}: {}", profile.output_rate())));
        assert!(head.contains("transfer-encoding: chunked") && !head.contains(TOKEN) && !head.contains("voice="));
        let caps = if profile == HARU { CAPS } else { TOOLS };
        socket.get_mut().write_all(headers(profile.input_rate(), profile.output_rate(), caps, key).as_bytes()).unwrap();
        send(&mut socket, &json!({"type":"session.started","session_id":ID,"epoch":epoch}).to_string());
        let session = DuplexSession { session_id: ID.into(), epoch };
        assert_eq!(next(&live), LiveSpeechEvent::Duplex(DuplexEvent::SessionStarted(session.clone())));
        let reply = DuplexReply { session, reply_id: "r1".into() };
        let mut peer = Self { listener, socket, reply, rate: profile.output_rate(), seq: 0, input: 0 };
        peer.event("reply.started", json!({}));
        assert_eq!(peer.read(&live), ReplyEvent::ReplyStarted);
        (peer, live)
    }

    fn event(&mut self, kind: &str, mut data: Value) {
        self.seq += 1;
        data["type"] = json!(kind);
        data["reply_id"] = json!(self.reply.reply_id);
        data["seq"] = json!(self.seq);
        data["sample_rate"] = json!(self.rate);
        data["input_frame"] = json!(self.input);
        data["opening"] = json!(self.input == 0);
        send(&mut self.socket, &data.to_string());
    }

    fn read(&self, live: &LiveSpeech) -> ReplyEvent {
        let LiveSpeechEvent::Duplex(DuplexEvent::Reply { reply, seq, input_frame, opening, sample_rate, event }) = next(live) else {
            panic!("missing reply event")
        };
        assert_eq!(reply, self.reply);
        assert_eq!((seq, input_frame, opening, sample_rate), (self.seq, self.input, self.input == 0, self.rate));
        event
    }

    fn pcm(&mut self, live: &LiveSpeech, sample: i16) -> Vec<i16> {
        assert!(live.feed(&[sample; 3200]).unwrap());
        let mut line = String::new();
        self.socket.read_line(&mut line).unwrap();
        assert_eq!(usize::from_str_radix(line.trim(), 16).unwrap(), 6400);
        let mut bytes = [0; 6402];
        self.socket.read_exact(&mut bytes).unwrap();
        assert_eq!(&bytes[6400..], b"\r\n");
        self.input += 3200;
        bytes[..6400].chunks_exact(2).map(|s| i16::from_le_bytes([s[0], s[1]])).collect()
    }

    fn publish(&mut self, live: &LiveSpeech, samples: &[i16]) {
        let bytes: Vec<_> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        self.event("speech.audio.delta", json!({"frame_index":0,"audio":base64::engine::general_purpose::STANDARD.encode(bytes)}));
        assert_eq!(self.read(live), ReplyEvent::AudioDelta { frame_index: 0, samples: samples.to_owned() });
    }

    fn control(&self, key: &str) -> (Socket, Value) {
        let (mut socket, head) = accept(&self.listener);
        let head = head.to_ascii_lowercase();
        assert!(head.starts_with("post /v1/audio/speech/live/control http/1.1\r\n"));
        assert!(head.contains("content-type: application/json"));
        assert_eq!(head.matches(TOKEN).count(), 1);
        assert!(head.contains(&format!("{TOKEN}: {key}\r\n")));
        let len = head.lines().find_map(|line| line.strip_prefix("content-length: ")).unwrap().parse().unwrap();
        assert!(len <= 8192);
        let mut bytes = vec![0; len];
        socket.read_exact(&mut bytes).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains(key));
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["session_id"], ID);
        assert_eq!(body["epoch"], self.reply.session.epoch);
        assert_eq!(body["reply_id"], self.reply.reply_id);
        (socket, body)
    }
}

fn answer(mut socket: Socket, status: u16, payload: Value) {
    let body = payload.to_string();
    write!(socket.get_mut(), "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
}

fn ack(body: &Value, reply: &str, played: u64) -> Value {
    let mut value = json!({"type":"control.ack","op":body["op"],"seq":body["seq"],"reply_id":reply,"played_frames":played});
    if let Some(id) = body.get("call_id") {
        value["call_id"] = id.clone();
    }
    value
}

#[test]
fn two_cuts() {
    let (mut peer, live) = Peer::open(HARU, KEY, 1);
    let first = peer.reply.clone();
    let mut retained = Vec::new();
    let mut cuts = Vec::new();
    let mut seq = 1;
    let mut input = peer.pcm(&live, 11);
    for (index, played) in [2100, 470].into_iter().enumerate() {
        let base = retained.len();
        let audio: Vec<i16> = input.iter().enumerate().map(|(i, s)| s * 100 + i as i16).collect();
        peer.publish(&live, &audio);
        retained.extend(audio);
        if index == 1 {
            assert!(live.control(&first, DuplexCommand::InterruptOutput(1)).is_err());
        }
        let mut foreign = peer.reply.clone();
        foreign.session.epoch += 1;
        assert!(matches!(live.control(&foreign, DuplexCommand::PlayedFrames(1)), Err(AcppError::Server { status:403, .. })));
        assert!(live.control(&peer.reply, DuplexCommand::ToolResult { call_id:"x".into(), result:"ok".into() }).is_err());
        for (op, command) in [
            ("played_frames", DuplexCommand::PlayedFrames(played)),
            ("interrupt_output", DuplexCommand::InterruptOutput(played)),
        ] {
            thread::scope(|scope| {
                let pending = scope.spawn(|| live.control(&peer.reply, command));
                let (socket, body) = peer.control(KEY);
                assert_eq!(body, json!({"session_id":ID,"epoch":1,"reply_id":format!("r{}", index + 1),
                    "seq":seq,"op":op,"played_frames":played}));
                let count = body["played_frames"].as_u64().unwrap();
                if op == "interrupt_output" {
                    let cut = base.checked_add(count as usize).unwrap();
                    assert!(cut <= retained.len());
                    retained.truncate(cut);
                    cuts.push(cut);
                }
                answer(socket, 200, ack(&body, &peer.reply.reply_id, count));
                let applied = pending.join().unwrap().unwrap();
                assert_eq!((applied.seq, applied.played_frames), (seq, played));
                seq += 1;
            });
            for bad in [played, played - 1, 3201, u64::MAX] {
                assert!(live.control(&peer.reply, DuplexCommand::PlayedFrames(bad)).is_err());
            }
        }
        assert_eq!(peer.pcm(&live, 0), vec![0; 3200]);
        peer.event("audio.end", json!({"frames":played}));
        assert_eq!(peer.read(&live), ReplyEvent::AudioEnd { frames: played });
        peer.event("reply.done", json!({"reason":"interrupted"}));
        assert_eq!(peer.read(&live), ReplyEvent::ReplyDone(ReplyReason::Interrupted));
        assert_eq!(live.next_event(Duration::from_millis(20)).unwrap(), None);
        if index == 0 {
            let resumed = thread::scope(|scope| {
                let pending = scope.spawn(|| live.control(&peer.reply, DuplexCommand::ResumeOutput));
                let (socket, body) = peer.control(KEY);
                assert_eq!(body, json!({"session_id":ID,"epoch":1,"reply_id":"r1","op":"resume_output","seq":seq}));
                answer(socket, 200, ack(&body, "r2", 0));
                seq += 1;
                pending.join().unwrap().unwrap()
            });
            assert_eq!(resumed.played_frames, 0);
            peer.reply = resumed.reply;
            let silence = peer.pcm(&live, 0);
            peer.event("reply.started", json!({}));
            assert_eq!(peer.read(&live), ReplyEvent::ReplyStarted);
            assert!(silence.iter().all(|s| *s == 0));
            assert_eq!(live.next_event(Duration::from_millis(20)).unwrap(), None);
            input = peer.pcm(&live, 53);
        }
    }
    assert_eq!(cuts, [2100, 2570]);
    assert_eq!(retained, (1100..3200).chain(5300..5770).collect::<Vec<i16>>());
    live.finish_input().unwrap();
    let mut eof = [0; 5];
    peer.socket.read_exact(&mut eof).unwrap();
    assert_eq!(&eof, b"0\r\n\r\n");
    send(&mut peer.socket, r#"{"type":"speech.audio.done","timing":null}"#);
    send(&mut peer.socket, "[DONE]");
    assert_eq!(next(&live), LiveSpeechEvent::AudioDone { timing: Some(Value::Null) });
    assert_eq!(next(&live), LiveSpeechEvent::Done);
    assert!(live.control(&peer.reply, DuplexCommand::ResumeOutput).is_err());
}

#[test]
fn tools_and_rejections() {
    let (mut peer, live) = Peer::open(AMPHION, KEY, 7);
    peer.event("yield", json!({}));
    assert_eq!(peer.read(&live), ReplyEvent::Yield { reason: None });
    peer.event("tool_call", json!({"name":"test","arguments":"{}","call_id":"c"}));
    assert_eq!(peer.read(&live), ReplyEvent::ToolCall { call_id:"c".into(), name:"test".into(), arguments:"{}".into() });
    let result = |id: &str| DuplexCommand::ToolResult { call_id:id.into(), result:"ok".into() };
    assert!(live.control(&peer.reply, result("other")).is_err());
    assert!(live.control(&peer.reply, DuplexCommand::ToolResult { call_id:"c".into(), result:"\n".repeat(4096) }).is_err());
    for status in [400,403,409,429,503,200] {
        thread::scope(|scope| {
            let pending = scope.spawn(|| live.control(&peer.reply, result("c")));
            let (socket, body) = peer.control(KEY);
            assert_eq!(body, json!({"op":"tool_result","seq":1,"session_id":ID,"epoch":7,"reply_id":"r1","call_id":"c","result":"ok"}));
            if status == 200 {
                answer(socket, 200, ack(&body, "r1", 0));
                let accepted = pending.join().unwrap().unwrap();
                assert_eq!(accepted.call_id.as_deref(), Some("c"));
                assert!(!format!("{accepted:?}").contains(KEY));
            } else {
                answer(socket, status, json!({"error":{"type":"control.rejected","message":KEY}}));
                let error = pending.join().unwrap().unwrap_err();
                assert!(matches!(error, AcppError::Server { status:code, .. } if code == status));
                assert!(!format!("{error:?} {error}").contains(KEY));
            }
        });
    }
    assert!(live.control(&peer.reply, result("c")).is_err());
}

#[test]
fn negotiation() {
    let good = headers(24000, 24000, CAPS, KEY);
    for (profile, response) in [
        (HARU, "HTTP/1.1 404 X\r\nContent-Length: 0\r\n\r\n".into()),
        (HARU, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n".into()),
        (HARU, good.replace(&format!("{TOKEN}: {KEY}\r\n"), "")),
        (HARU, good.replace(KEY, "")),
        (HARU, good.replace(KEY, &format!("{KEY}\r\n{TOKEN}: {OTHER}"))),
        (HARU, good.replace(VERSION, "old")),
        (HARU, good.replace("no-store", "public")),
        (HARU, headers(24000, 24000, TOOLS, KEY)),
        (HARU, headers(24000, 48000, CAPS, KEY)),
        (HARU, headers(16000, 24000, CAPS, KEY)),
        (AMPHION, headers(24000, 24000, TOOLS, KEY)),
        (AMPHION, headers(16000, 48000, CAPS, KEY)),
    ] {
        let (listener, live) = connect(profile, &request(profile));
        let (mut socket, _) = accept(&listener);
        socket.get_mut().write_all(response.as_bytes()).unwrap();
        let error = live.next_event(WAIT).unwrap_err();
        assert!(matches!(error, AcppError::Protocol(_)));
        assert!(!format!("{error:?} {error}").contains(KEY));
    }
}

#[test]
fn reconnect_and_redirect() {
    let (mut old, previous) = Peer::open(HARU, KEY, 1);
    old.publish(&previous, &[1]);
    previous.cancel();
    let (mut peer, live) = Peer::open(HARU, OTHER, 2);
    peer.publish(&live, &[2]);
    assert!(live.control(&old.reply, DuplexCommand::PlayedFrames(1)).is_err());
    thread::scope(|scope| {
        let pending = scope.spawn(|| live.control(&peer.reply, DuplexCommand::PlayedFrames(1)));
        let (mut socket, _) = peer.control(OTHER);
        let sink = TcpListener::bind("127.0.0.1:0").unwrap();
        write!(socket.get_mut(), "HTTP/1.1 307 Redirect\r\nLocation: http://{}/{}\r\nContent-Length: 0\r\n\r\n", sink.local_addr().unwrap(), OTHER).unwrap();
        let error = pending.join().unwrap().unwrap_err();
        assert!(matches!(error, AcppError::Protocol(_)));
        assert!(!format!("{error:?} {error}").contains(OTHER));
        sink.set_nonblocking(true).unwrap();
        assert_eq!(sink.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
    });
    assert!(live.next_event(WAIT).is_err());
    assert!(live.control(&peer.reply, DuplexCommand::PlayedFrames(1)).is_err());
}

#[test]
fn close_in_flight() {
    for mode in ["cancel","disconnect","eof","bad_ack","404"] {
        let (mut peer, live) = Peer::open(AMPHION, KEY, 1);
        peer.event("tool_call", json!({"call_id":"c","name":"test","arguments":""}));
        assert!(matches!(peer.read(&live), ReplyEvent::ToolCall { .. }));
        let reply = peer.reply.clone();
        thread::scope(|scope| {
            let pending = scope.spawn(|| live.control(&reply, DuplexCommand::ToolResult { call_id:"c".into(), result:"x".into() }));
            let (socket, body) = peer.control(KEY);
            assert!(matches!(live.control(&reply, DuplexCommand::ResumeOutput), Err(AcppError::Server { status:429, .. })));
            match mode {
                "cancel" => live.cancel(),
                "disconnect" => peer.socket.get_mut().shutdown(std::net::Shutdown::Both).unwrap(),
                "eof" => live.finish_input().unwrap(),
                "bad_ack" => {
                    let mut wrong = ack(&body, "r1", 0);
                    wrong["seq"] = json!(2);
                    answer(socket, 200, wrong);
                }
                _ => answer(socket, 404, json!({"error":{"message":KEY}})),
            }
            let error = pending.join().unwrap().unwrap_err();
            assert!(!format!("{error:?} {error}").contains(KEY));
            if mode == "cancel" { assert!(matches!(error, AcppError::Cancelled)); }
            assert!(live.control(&reply, DuplexCommand::ResumeOutput).is_err());
        });
    }
}

#[test]
fn invalid_events() {
    for kind in ["yield", "tool_call", "speech.text.delta", "reply.started", "error"] {
        let (mut peer, live) = Peer::open(HARU, KEY, 1);
        let fields = match kind {
            "speech.text.delta" => json!({"delta":KEY}),
            "error" => json!({"error":{"message":KEY}}),
            _ => json!({}),
        };
        peer.event(kind, fields);
        let error = live.next_event(WAIT).unwrap_err();
        assert!(matches!(error, AcppError::Protocol(_)));
        assert!(!format!("{error:?} {error}").contains(KEY));
    }
}
