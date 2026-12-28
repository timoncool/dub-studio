use super::{load_selected, Api, CheckedModel, DeviceInfo, DeviceKey, EngineRef, TURN};
use crate::release_abi::{RoleSessionParams, TurnInfo as RawInfo, TurnParams, TurnResult};
use crate::{release_probe, Library};
use std::ffi::c_int;
use std::mem::{size_of, MaybeUninit};
use std::path::Path;
use std::ptr::null_mut;

#[derive(Debug, Clone, PartialEq)]
pub struct TurnInfo {
    pub sample_rate: u32,
    pub max_audio_ms: Option<u32>,
    pub frame_samples: u32,
    pub has_speech: bool,
    pub threshold: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TurnOutput {
    pub score: Option<f32>,
    pub ended: Option<bool>,
    pub first_frame: u64,
    pub turn: Vec<f32>,
    /// SAVA judges speech three frames late; this index already accounts for that delay.
    pub speech_first_frame: u64,
    pub speech: Vec<f32>,
}

enum Session {}

macro_rules! turn_symbols {
    ($($name:ident: $ty:ty,)+) => {
        struct Functions {
            $($name: $ty,)+
        }

        impl Functions {
            unsafe fn resolve(lib: &Library) -> Result<Self, String> {
                Ok(Self {
                    $($name: *unsafe { lib.get(concat!("transcribe_turn_", stringify!($name), "\0").as_bytes()) }
                        .map_err(|e| format!("transcribe_turn_{}: {e}", stringify!($name)))?,)+
                })
            }

            #[cfg(test)]
            fn fixture() -> Self {
                Self { $($name: tests::$name,)+ }
            }
        }
    };
}

turn_symbols! {
    session_params_init: unsafe extern "C" fn(*mut RoleSessionParams),
    session_init: unsafe extern "C" fn(*mut crate::RawModel, *const RoleSessionParams, *mut *mut Session) -> c_int,
    session_free: unsafe extern "C" fn(*mut Session),
    params_init: unsafe extern "C" fn(*mut TurnParams),
    result_init: unsafe extern "C" fn(*mut TurnResult),
    run: unsafe extern "C" fn(*mut Session, *const f32, c_int, *const TurnParams) -> c_int,
    stream_feed: unsafe extern "C" fn(*mut Session, *const f32, c_int) -> c_int,
    stream_flush: unsafe extern "C" fn(*mut Session) -> c_int,
    stream_reset: unsafe extern "C" fn(*mut Session),
    get_result: unsafe extern "C" fn(*const Session, *mut TurnResult) -> c_int,
    probs: unsafe extern "C" fn(*const Session) -> *const f32,
    speech_probs: unsafe extern "C" fn(*const Session) -> *const f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Operation { Run, Feed, Flush }

#[derive(Default)]
struct Stream {
    samples: i64,
    speech: i64,
}

pub struct TurnSession {
    model: CheckedModel,
    functions: Functions,
    session: *mut Session,
    info: TurnInfo,
    stream: Stream,
}

impl Drop for TurnSession {
    fn drop(&mut self) {
        unsafe { (self.functions.session_free)(self.session) };
    }
}

fn validate_pcm(pcm: &[f32]) -> Result<c_int, String> {
    let count = c_int::try_from(pcm.len()).map_err(|_| "TURN: too many samples")?;
    if !pcm.iter().all(|sample| sample.is_finite()) {
        return Err("TURN: non-finite PCM".into());
    }
    Ok(count)
}

impl TurnSession {
    pub fn open(engine: &EngineRef<'_>, model: &Path, device: Option<&DeviceKey>) -> Result<Self, String> {
        let model = load_selected(engine, model, device)?;
        let functions = release_probe::with_current(engine, |lib, probe| {
            Api::require_profile(probe)?;
            // A relative path or junction may have changed between the two cache lookups.
            let free = unsafe { lib.get::<unsafe extern "C" fn(*mut crate::RawModel)>(b"transcribe_model_free\0") }
                .map_err(|e| format!("transcribe_model_free: {e}"))?;
            if !std::ptr::fn_addr_eq(*free, model.api().model_free) {
                return Err("TURN: loaded engine changed".into());
            }
            unsafe { Functions::resolve(lib) }
        })?;
        Self::create(model, functions)
    }

    fn create(model: CheckedModel, functions: Functions) -> Result<Self, String> {
        let api = model.api();
        if unsafe { (api.model_roles)(model.raw()) } & TURN == 0 {
            return Err("transcribe.cpp: model lacks TURN role".into());
        }
        let mut raw = initialized!(api.turn_info_init, RawInfo);
        api.check("turn_get_info", unsafe { (api.turn_get_info)(model.raw(), &mut raw) })?;
        if raw.struct_size != size_of::<RawInfo>() as u64 || raw.sample_rate != 16_000
            || raw.max_audio_ms < 0 || raw.frame_samples < 0 || !(0.0..=1.0).contains(&raw.threshold)
        {
            return Err(format!("TURN: invalid info size {}, {} Hz, {} ms, frame {}, threshold {}",
                raw.struct_size, raw.sample_rate, raw.max_audio_ms, raw.frame_samples, raw.threshold));
        }
        let info = TurnInfo {
            sample_rate: raw.sample_rate as u32,
            max_audio_ms: (raw.max_audio_ms > 0).then_some(raw.max_audio_ms as u32),
            frame_samples: raw.frame_samples as u32,
            has_speech: raw.has_speech,
            threshold: raw.threshold,
        };
        let params = initialized!(functions.session_params_init, RoleSessionParams);
        let mut session = null_mut();
        let status = unsafe { (functions.session_init)(model.raw(), &params, &mut session) };
        if session.is_null() {
            api.check("turn_session_init", status)?;
            return Err("TURN: null session".into());
        }
        let owner = Self { model, functions, session, info, stream: Stream::default() };
        api.check("turn_session_init", status)?;
        Ok(owner)
    }

    pub fn info(&self) -> &TurnInfo { &self.info }
    pub fn actual_device(&self) -> Option<&DeviceInfo> { Some(&self.model.device) }
    pub fn actual_backend(&self) -> &str { &self.model.backend }

    /// Score a mono 16 kHz clip. The engine pads short clips and replaces any live stream.
    pub fn run(&mut self, pcm: &[f32], threshold: Option<f64>) -> Result<TurnOutput, String> {
        validate_pcm(pcm)?;
        if pcm.is_empty() {
            return Err("TURN: empty clip".into());
        }
        let mut params = initialized!(self.functions.params_init, TurnParams);
        if let Some(value) = threshold {
            if !(0.0..=1.0).contains(&value) {
                return Err(format!("TURN: invalid threshold {value}"));
            }
            params.threshold = value;
        }
        let pcm = match self.info.max_audio_ms {
            Some(ms) => &pcm[pcm.len().saturating_sub(ms as usize * 16)..],
            None => pcm,
        };
        let status = unsafe { (self.functions.run)(self.session, pcm.as_ptr(), pcm.len() as c_int, &params) };
        self.stream = Stream::default();
        self.finish(Operation::Run, status, pcm.len() as i64)
    }

    pub fn feed(&mut self, pcm: &[f32]) -> Result<TurnOutput, String> {
        self.require_stream()?;
        let n = validate_pcm(pcm)?;
        let samples = self.stream.samples.checked_add(i64::from(n)).ok_or("TURN: sample index overflow")?;
        let status = unsafe { (self.functions.stream_feed)(self.session, pcm.as_ptr(), n) };
        self.finish(Operation::Feed, status, samples)
    }

    pub fn flush(&mut self) -> Result<TurnOutput, String> {
        self.require_stream()?;
        let status = unsafe { (self.functions.stream_flush)(self.session) };
        self.finish(Operation::Flush, status, self.stream.samples)
    }

    pub fn reset(&mut self) {
        unsafe { (self.functions.stream_reset)(self.session) };
        self.stream = Stream::default();
    }

    fn require_stream(&self) -> Result<(), String> {
        if self.info.frame_samples == 0 {
            return Err("TURN: this model cannot stream".into());
        }
        Ok(())
    }

    fn finish(&mut self, operation: Operation, status: c_int, samples: i64) -> Result<TurnOutput, String> {
        let name = match operation {
            Operation::Run => "turn_run",
            Operation::Feed => "turn_stream_feed",
            Operation::Flush => "turn_stream_flush",
        };
        let final_chunk = operation != Operation::Feed;
        let result = self.model.api().check(name, status)
            .and_then(|_| self.output(samples, final_chunk, operation == Operation::Run));
        match &result {
            Err(_) => self.reset(),
            Ok(_) if final_chunk => self.stream = Stream::default(),
            Ok(out) => {
                self.stream.samples = samples;
                self.stream.speech += out.speech.len() as i64;
            }
        }
        result
    }

    fn output(&self, samples: i64, final_chunk: bool, run: bool) -> Result<TurnOutput, String> {
        let mut result = initialized!(self.functions.result_init, TurnResult);
        self.model.api().check("turn_get_result", unsafe { (self.functions.get_result)(self.session, &mut result) })?;
        if result.struct_size != size_of::<TurnResult>() as u64 || !(0.0..=1.0).contains(&result.p) {
            return Err("TURN: invalid result size or score".into());
        }
        let frame = i64::from(self.info.frame_samples);
        let (first, end) = if frame == 0 {
            (0, 0)
        } else {
            let partial = final_chunk && samples % frame != 0;
            (self.stream.samples / frame, samples / frame + i64::from(partial))
        };
        let speech_end = self.stream.speech.checked_add(i64::from(result.n_speech_probs))
            .ok_or("TURN: speech index overflow")?;
        let speech_limit = if self.info.has_speech { end } else { 0 };
        if result.first_frame != first || i64::from(result.n_probs) != end - first
            || result.speech_first_frame < 0 || result.speech_first_frame > speech_limit
            || result.n_speech_probs < 0 || speech_end > speech_limit
            || (result.n_speech_probs > 0 && result.speech_first_frame != self.stream.speech)
            || (final_chunk && speech_end != speech_limit)
        {
            return Err(format!("TURN: invalid frame ranges {}+{}, speech {}+{}, expected {first}..{end}",
                result.first_frame, result.n_probs, result.speech_first_frame, result.n_speech_probs));
        }
        let copy = |get: unsafe extern "C" fn(*const Session) -> *const f32, count: i32| {
            if count == 0 {
                return Ok(Vec::new());
            }
            let ptr = unsafe { get(self.session) };
            if ptr.is_null() || !ptr.is_aligned() || count as usize > isize::MAX as usize / size_of::<f32>() {
                return Err("TURN: invalid probability buffer");
            }
            // Both arrays belong to the session until its next processing call.
            let values = unsafe { std::slice::from_raw_parts(ptr, count as usize) };
            if !values.iter().all(|p| (0.0..=1.0).contains(p)) {
                return Err("TURN: invalid probability");
            }
            Ok(values.to_vec())
        };
        Ok(TurnOutput {
            score: run.then_some(result.p),
            ended: run.then_some(result.ended),
            first_frame: result.first_frame as u64,
            turn: copy(self.functions.probs, result.n_probs)?,
            speech_first_frame: result.speech_first_frame as u64,
            speech: copy(self.functions.speech_probs, result.n_speech_probs)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RawModel;
    use std::cell::{Cell, RefCell};
    use std::ptr::null;

    #[derive(Default)]
    struct Audio {
        pcm: Vec<f32>,
        first: usize,
        speech_first: usize,
        turn: Vec<f32>,
        speech: Vec<f32>,
        score: f32,
        ended: bool,
    }

    thread_local! {
        static AUDIO: RefCell<Audio> = RefCell::default();
        static FRAME: Cell<i32> = const { Cell::new(640) };
        static FAULT: Cell<&'static str> = const { Cell::new("") };
        static FREED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
        static RESETS: Cell<usize> = const { Cell::new(0) };
        static LENGTH: Cell<i32> = const { Cell::new(0) };
    }

    unsafe extern "C" fn roles(_: *const RawModel) -> u32 {
        if FAULT.get() == "role" { 1 } else { TURN }
    }

    unsafe extern "C" fn info(_: *const RawModel, out: *mut RawInfo) -> c_int {
        let out = unsafe { &mut *out };
        out.sample_rate = if FAULT.get() == "rate" { 8000 } else { 16000 };
        out.frame_samples = FRAME.get();
        out.has_speech = FRAME.get() > 0;
        out.max_audio_ms = if FRAME.get() == 0 { 8000 } else { 0 };
        out.threshold = 0.75;
        0
    }

    unsafe extern "C" fn model_free(_: *mut RawModel) {
        FREED.with_borrow_mut(|events| events.push("model"));
    }

    pub(super) unsafe extern "C" fn session_params_init(p: *mut RoleSessionParams) {
        unsafe { (*p).struct_size = size_of::<RoleSessionParams>() as u64 };
    }

    pub(super) unsafe extern "C" fn session_init(
        _: *mut RawModel, _: *const RoleSessionParams, out: *mut *mut Session,
    ) -> c_int {
        if FAULT.get() == "init" { return 9; }
        if FAULT.get() != "null session" {
            unsafe { *out = std::ptr::dangling_mut() };
        }
        0
    }

    pub(super) unsafe extern "C" fn session_free(_: *mut Session) {
        FREED.with_borrow_mut(|events| events.push("session"));
    }

    pub(super) unsafe extern "C" fn params_init(p: *mut TurnParams) {
        unsafe {
            (*p).struct_size = size_of::<TurnParams>() as u64;
            (*p).threshold = -1.0;
        }
    }

    pub(super) unsafe extern "C" fn result_init(p: *mut TurnResult) {
        unsafe { (*p).struct_size = size_of::<TurnResult>() as u64 };
    }

    fn process(pcm: &[f32], threshold: Option<f64>, finish: bool) {
        AUDIO.with_borrow_mut(|a| {
            if threshold.is_some() { a.pcm.clear(); }
            a.first = a.pcm.len() / 640;
            a.speech_first = a.first.saturating_sub(3);
            a.pcm.extend_from_slice(pcm);
            let end = if finish { a.pcm.len().div_ceil(640) } else { a.pcm.len() / 640 };
            let speech_end = if finish { end } else { end.saturating_sub(3) };
            a.turn.clear();
            a.speech.clear();
            if FRAME.get() > 0 {
                a.turn.extend((a.first..end).map(|i| a.pcm[i * 640]));
                a.speech.extend((a.speech_first..speech_end).map(|i| 1.0 - a.pcm[i * 640]));
            }
            a.score = if threshold.is_some() { a.pcm[0] } else { 0.0 };
            a.ended = threshold.is_some_and(|t| f64::from(a.score) >= if t < 0.0 { 0.75 } else { t });
            if finish { a.pcm.clear(); }
        });
    }

    pub(super) unsafe extern "C" fn run(_: *mut Session, pcm: *const f32, n: c_int, p: *const TurnParams) -> c_int {
        if n <= 0 { return 1; }
        LENGTH.set(n);
        process(unsafe { std::slice::from_raw_parts(pcm, n as usize) }, Some(unsafe { (*p).threshold }), true);
        0
    }

    pub(super) unsafe extern "C" fn stream_feed(_: *mut Session, pcm: *const f32, n: c_int) -> c_int {
        if FAULT.get() == "abort" { return 13; }
        process(unsafe { std::slice::from_raw_parts(pcm, n as usize) }, None, false);
        0
    }

    pub(super) unsafe extern "C" fn stream_flush(_: *mut Session) -> c_int {
        process(&[], None, true);
        0
    }

    pub(super) unsafe extern "C" fn stream_reset(_: *mut Session) {
        RESETS.set(RESETS.get() + 1);
        AUDIO.with_borrow_mut(|a| a.pcm.clear());
    }

    pub(super) unsafe extern "C" fn get_result(_: *const Session, out: *mut TurnResult) -> c_int {
        let out = unsafe { &mut *out };
        AUDIO.with_borrow(|a| {
            out.p = a.score;
            out.ended = a.ended;
            out.first_frame = a.first as i64;
            out.n_probs = a.turn.len() as i32;
            out.speech_first_frame = a.speech_first as i64;
            out.n_speech_probs = a.speech.len() as i32;
        });
        match FAULT.get() {
            "negative" => out.n_probs = -1,
            "index" => out.speech_first_frame = i64::MAX,
            "count" => out.n_speech_probs = i32::MAX,
            "result" => return 9,
            _ => {}
        }
        0
    }

    pub(super) unsafe extern "C" fn probs(_: *const Session) -> *const f32 {
        AUDIO.with_borrow_mut(|a| {
            if a.turn.is_empty() || FAULT.get() == "null" { return null(); }
            if FAULT.get() == "nan" { a.turn[0] = f32::NAN; }
            a.turn.as_ptr()
        })
    }

    pub(super) unsafe extern "C" fn speech_probs(_: *const Session) -> *const f32 {
        AUDIO.with_borrow(|a| {
            if a.speech.is_empty() || FAULT.get() == "null speech" { null() } else { a.speech.as_ptr() }
        })
    }

    fn open(frame: i32, fault: &'static str) -> Result<TurnSession, String> {
        FRAME.set(frame);
        FAULT.set(fault);
        AUDIO.replace(Audio::default());
        FREED.with_borrow_mut(Vec::clear);
        RESETS.set(0);
        let mut api = Api::fixture();
        api.model_roles = roles;
        api.turn_get_info = info;
        api.model_free = model_free;
        let model = api.selected(Path::new("fixture"), None)?;
        TurnSession::create(model, Functions::fixture())
    }

    #[test]
    fn smart_turn_window_default_and_inclusive_threshold() {
        let mut session = open(0, "").unwrap();
        assert_eq!(session.actual_backend(), "cpu");
        assert_eq!(session.actual_device().unwrap().key.kind, "cpu");
        assert_eq!(session.info().threshold, 0.75);
        assert!(session.feed(&[]).is_err());
        assert!(session.flush().is_err());
        let mut pcm = vec![0.5; 128001];
        pcm[0] = 0.0;
        let out = session.run(&pcm, Some(0.5)).unwrap();
        assert_eq!(LENGTH.get(), 128000);
        assert_eq!((out.score, out.ended), (Some(0.5), Some(true)));
        assert!(out.turn.is_empty() && out.speech.is_empty());
        assert_eq!(session.run(&[0.5], None).unwrap().ended, Some(false));
        assert_eq!(session.run(&[0.75], None).unwrap().ended, Some(true));
        pcm[0] = f32::NAN;
        assert!(session.run(&pcm, None).is_err());
        drop(session);
        FREED.with_borrow(|events| assert_eq!(events, &["session", "model"]));
    }

    #[test]
    fn incompatible_models_and_failed_init_release_only_model() {
        for (frame, fault, cause) in [(640, "role", "role"), (640, "rate", "8000 Hz"),
            (-1, "", "frame -1"), (640, "init", "fixture failure"), (640, "null session", "null session")]
        {
            let error = open(frame, fault).err().unwrap();
            assert!(error.contains(cause), "{error}");
            FREED.with_borrow(|events| assert_eq!(events, &["model"]));
        }
    }

    #[test]
    fn sava_delayed_indices_owned_arrays_and_flush_match_run() {
        let mut session = open(640, "").unwrap();
        let pcm: Vec<_> = (1..=5).flat_map(|i| [i as f32 / 8.0; 640]).collect();
        let clip = &pcm[..2561];
        let whole = session.run(clip, None).unwrap();
        assert!(session.feed(&clip[..639]).unwrap().turn.is_empty());
        assert!(session.feed(&[]).unwrap().turn.is_empty());
        let first = session.feed(&clip[639..640]).unwrap();
        let next = session.feed(&clip[640..1920]).unwrap();
        assert!(first.speech.is_empty() && next.speech.is_empty());
        let fourth = session.feed(&clip[1920..]).unwrap();
        assert_eq!((fourth.first_frame, fourth.speech_first_frame), (3, 0));
        assert_eq!(fourth.speech, [0.875]);
        let tail = session.flush().unwrap();
        assert_eq!((tail.first_frame, tail.speech_first_frame), (4, 1));
        assert_eq!((tail.turn.len(), tail.speech.len()), (1, 4));
        assert_eq!(first.turn, [0.125]);
        let chunks = [first, next, fourth, tail];
        assert!(chunks.iter().all(|out| out.score.is_none() && out.ended.is_none()));
        assert_eq!(chunks.iter().flat_map(|out| out.turn.iter().copied()).collect::<Vec<_>>(), whole.turn);
        assert_eq!(chunks.iter().flat_map(|out| out.speech.iter().copied()).collect::<Vec<_>>(), whole.speech);
        assert_eq!(session.feed(&pcm).unwrap().first_frame, 0);
        let delayed = session.flush().unwrap();
        assert!(delayed.turn.is_empty());
        assert_eq!((delayed.speech_first_frame, delayed.speech.len()), (2, 3));
    }

    #[test]
    fn validation_preserves_partial_frame_run_and_reset_discard_it() {
        let mut session = open(640, "").unwrap();
        session.feed(&[0.25; 639]).unwrap();
        assert!(session.feed(&[f32::INFINITY]).is_err());
        assert!(session.run(&[], None).is_err());
        assert!(session.run(&[f32::NAN], None).is_err());
        for t in [f64::NAN, -0.1, 1.1, f64::INFINITY] {
            assert!(session.run(&[0.0], Some(t)).is_err());
        }
        assert_eq!(session.feed(&[0.0]).unwrap().turn, [0.25]);
        session.feed(&[0.0; 639]).unwrap();
        session.reset();
        assert!(session.feed(&[0.5]).unwrap().turn.is_empty());
        assert_eq!(session.feed(&[0.0; 639]).unwrap().first_frame, 0);
        session.feed(&[0.0; 639]).unwrap();
        assert_eq!(session.run(&[1.0], Some(1.0)).unwrap().ended, Some(true));
        let fresh = session.feed(&[0.0]).unwrap();
        assert!(fresh.turn.is_empty());
        assert_eq!(fresh.first_frame, 0);
    }

    #[test]
    fn abort_and_invalid_buffers_reset_before_reuse() {
        for fault in ["abort", "null", "null speech", "nan", "negative", "index", "count", "result"] {
            let mut session = open(640, "").unwrap();
            session.feed(&[0.0; 1920]).unwrap();
            FAULT.set(fault);
            let error = session.feed(&[0.0; 640]).unwrap_err();
            if fault == "abort" { assert!(error.contains("13")); }
            assert_eq!(RESETS.get(), 1, "{fault}");
            FAULT.set("");
            assert_eq!(session.feed(&[0.5; 640]).unwrap().first_frame, 0);
            drop(session);
            FREED.with_borrow(|events| assert_eq!(events, &["session", "model"]));
        }
    }
}
