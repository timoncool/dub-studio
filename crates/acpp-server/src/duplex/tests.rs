use super::*;
use serde_json::json;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

const WAIT: Duration = Duration::from_secs(5);
const OK: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n";
const FIRST: &str = "data: {\"type\":\"speech.text.delta\",\"delta\":\"Привет\"}\r\n\r\n";
const AUDIO: &str = "data: {\"type\":\"speech.audio.delta\",\"audio\":\"AID/fw==\"}\n\n";
const FINISH: &str = "data: {\"type\":\"speech.audio.done\",\"timing\":{\"ttft_ms\":12.5}}\n\ndata: [DONE]\n\n";

fn request() -> LiveSpeechRequest {
    LiveSpeechRequest {
        model: "s&2+s".into(),
        sample_rate: 16_000,
        return_text: true,
        input: None,
        language: None,
        voice: None,
    }
}

fn listen() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    (listener, base)
}

fn accept(listener: &TcpListener) -> (BufReader<TcpStream>, String) {
    let (socket, _) = listener.accept().unwrap();
    socket.set_nodelay(true).unwrap();
    socket.set_read_timeout(Some(WAIT)).unwrap();
    socket.set_write_timeout(Some(WAIT)).unwrap();
    let mut reader = BufReader::new(socket);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        assert_ne!(reader.read_line(&mut head).unwrap(), 0);
    }
    assert!(head.to_ascii_lowercase().contains("transfer-encoding: chunked"), "{head}");
    (reader, head)
}

fn chunk(reader: &mut BufReader<TcpStream>) -> Vec<u8> {
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let size = usize::from_str_radix(line.trim(), 16).unwrap();
    let mut data = vec![0; size];
    reader.read_exact(&mut data).unwrap();
    let mut end = [0; 2];
    reader.read_exact(&mut end).unwrap();
    assert_eq!(&end, b"\r\n");
    data
}

fn send(socket: &mut TcpStream, bytes: &[u8]) {
    write!(socket, "{:x}\r\n", bytes.len()).unwrap();
    socket.write_all(bytes).unwrap();
    socket.write_all(b"\r\n").unwrap();
}

#[test]
fn response_unlocks_second_pcm_before_eof() {
    let (listener, base) = listen();
    let server = thread::spawn(move || {
        let (mut reader, head) = accept(&listener);
        assert_eq!(chunk(&mut reader), [0x34, 0x12, 0xfe, 0xff]);
        reader.get_mut().write_all(OK.as_bytes()).unwrap();
        for byte in FIRST.as_bytes().chunks(1) {
            send(reader.get_mut(), byte);
        }
        assert_eq!(chunk(&mut reader), [0, 0x80]);
        send(reader.get_mut(), AUDIO.as_bytes());
        assert!(chunk(&mut reader).is_empty());
        let tail = format!("data: {{\"type\":\"speech.text.done\",\"text\":\"Привет!\"}}\n\n{FINISH}");
        send(reader.get_mut(), tail.as_bytes());
        head
    });

    let live = LiveSpeech::open(&base, &request()).unwrap();
    assert!(live.feed(&[0x1234, -2]).unwrap());
    assert_eq!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::TextDelta("Привет".into())));
    assert_eq!(live.next_event(Duration::from_millis(30)).unwrap(), None);
    assert!(live.feed(&[i16::MIN]).unwrap());
    assert_eq!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::AudioDelta(vec![i16::MIN, i16::MAX])));
    live.finish_input().unwrap();
    assert!(live.feed(&[1]).is_err());
    assert_eq!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::TextDone("Привет!".into())));
    assert_eq!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::AudioDone { timing: Some(json!({"ttft_ms": 12.5})) }));
    assert_eq!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::Done));
    let head = server.join().unwrap();
    assert!(head.starts_with("POST /v1/audio/speech/live?model=s%262%2Bs&sample_rate=16000&channels=1&sample_format=s16le&response_format=pcm&stream_format=sse&return_text=1 HTTP/1.1\r\n"), "{head}");
    assert!(head.to_ascii_lowercase().contains("content-type: application/octet-stream\r\n"));
    assert!(head.to_ascii_lowercase().contains("accept: text/event-stream\r\n"));
}

#[test]
fn audio_only_and_escaped_options() {
    let (listener, base) = listen();
    let server = thread::spawn(move || {
        let (mut reader, head) = accept(&listener);
        assert_eq!(chunk(&mut reader), [1, 0]);
        assert!(chunk(&mut reader).is_empty());
        reader.get_mut().write_all(OK.as_bytes()).unwrap();
        send(reader.get_mut(), format!("{AUDIO}{FINISH}").as_bytes());
        head
    });
    let req = LiveSpeechRequest {
        sample_rate: 24_000,
        return_text: false,
        input: Some("a?& б".into()),
        language: Some("pt-BR".into()),
        voice: Some("x/#".into()),
        ..request()
    };
    let live = LiveSpeech::open(&base, &req).unwrap();
    assert!(live.feed(&[1]).unwrap());
    live.finish_input().unwrap();
    assert!(matches!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::AudioDelta(_))));
    assert!(matches!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::AudioDone { .. })));
    assert_eq!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::Done));
    let head = server.join().unwrap();
    assert!(head.contains("&sample_rate=24000&"));
    assert!(head.contains("&return_text=0&input=a%3F%26+%D0%B1&language=pt-BR&voice=x%2F%23 "), "{head}");
}

fn first_reply(status: u16, body: &str) -> Reply {
    let (listener, base) = listen();
    let live = LiveSpeech::open(&base, &request()).unwrap();
    assert!(live.feed(&[0]).unwrap());
    live.finish_input().unwrap();
    let (mut reader, _) = accept(&listener);
    assert_eq!(chunk(&mut reader), [0, 0]);
    assert!(chunk(&mut reader).is_empty());
    write!(reader.get_mut(), "HTTP/1.1 {status} X\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    live.next_event(WAIT).map(|event| event.expect("response timeout"))
}

#[test]
fn http_and_stream_errors() {
    let body = r#"{"type":"error","error":{"type":"bad_input","message":"missing voice"}}"#;
    for (status, answer) in [(422, body.to_string()), (200, format!("data: {body}\n\n"))] {
        let error = first_reply(status, &answer).unwrap_err();
        assert!(matches!(error, AcppError::Server { status: code, ref kind, ref message }
            if code == status && kind == "bad_input" && message == "missing voice"), "{error}");
    }
}

#[test]
fn invalid_audio_and_incomplete_streams() {
    for (body, reason) in [
        ("data: {\"type\":\"speech.audio.delta\",\"audio\":\"!\"}\n\n", "base64"),
        ("data: {\"type\":\"speech.audio.delta\",\"audio\":\"AQ==\"}\n\n", "PCM16"),
        ("data: [DONE]\n\n", "speech.audio.done"),
        (": heartbeat\r\n\r\n", "[DONE]"),
        ("data: {\n\n", "JSON"),
    ] {
        let error = first_reply(200, body).unwrap_err();
        assert!(matches!(&error, AcppError::Protocol(message) if message.contains(reason)), "{error}");
    }
}

#[test]
fn packet_limit_before_decoding() {
    let error = first_reply(200, &"x".repeat(MAX_PACKET + 1)).unwrap_err();
    assert!(matches!(&error, AcppError::Protocol(message) if message.contains("exceeds")), "{error}");
}

fn expect_closed(reader: &mut BufReader<TcpStream>) {
    let mut bytes = Vec::new();
    match reader.read_to_end(&mut bytes) {
        Ok(_) => {}
        Err(e) if matches!(e.kind(), std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted) => {}
        Err(e) => panic!("connection still open: {e}"),
    }
}

#[test]
fn cancel_wait_and_reconnect() {
    let (listener, base) = listen();
    let live = LiveSpeech::open(&base, &request()).unwrap();
    assert!(live.feed(&[1]).unwrap());
    let (mut reader, _) = accept(&listener);
    assert_eq!(chunk(&mut reader), [1, 0]);
    thread::scope(|scope| {
        let waiting = scope.spawn(|| live.next_event(WAIT));
        thread::sleep(Duration::from_millis(30));
        live.cancel();
        assert!(matches!(waiting.join().unwrap(), Err(AcppError::Cancelled)));
    });
    assert!(matches!(live.feed(&[1]), Err(AcppError::Cancelled)));
    expect_closed(&mut reader);
    let again = LiveSpeech::open(&base, &request()).unwrap();
    assert!(again.feed(&[2]).unwrap());
    let (mut reader, _) = accept(&listener);
    assert_eq!(chunk(&mut reader), [2, 0]);
    reader.get_mut().write_all(OK.as_bytes()).unwrap();
    send(reader.get_mut(), FIRST.as_bytes());
    assert_eq!(again.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::TextDelta("Привет".into())));
    drop(again);
    expect_closed(&mut reader);
}

#[test]
fn cancel_and_drop_when_full() {
    for cancel in [true, false] {
        let (listener, base) = listen();
        let live = LiveSpeech::open(&base, &request()).unwrap();
        assert!(live.feed(&[0]).unwrap());
        let (mut reader, _) = accept(&listener);
        assert_eq!(chunk(&mut reader), [0, 0]);
        reader.get_mut().write_all(OK.as_bytes()).unwrap();
        send(reader.get_mut(), FIRST.repeat(QUEUE + 2).as_bytes());
        assert!(matches!(live.next_event(WAIT).unwrap(), Some(LiveSpeechEvent::TextDelta(_))));
        assert!(live.feed(&vec![0; MAX_SAMPLES + 1]).is_err());
        let samples = vec![0; MAX_SAMPLES];
        assert!((0..1024).any(|_| !live.feed(&samples).unwrap()), "input queue never filled");
        if cancel {
            live.cancel();
            assert!(matches!(live.next_event(WAIT), Err(AcppError::Cancelled)));
            expect_closed(&mut reader);
        } else {
            drop(live);
            expect_closed(&mut reader);
        }
    }
}
