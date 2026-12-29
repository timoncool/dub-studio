use super::{load_selected, CheckedModel, DeviceInfo, DeviceKey, EngineRef, DIARIZE};
use crate::release_abi::{
    DiarizeInfo, DiarizeParams, DiarizeResult, Nemotron3DiarizeExt, RoleSessionParams,
    SpeakerSegment as RawSegment,
};
use crate::{release_probe, Library, RawModel, ReleaseProbe};
use std::ffi::{c_int, c_void};
use std::mem::{size_of, MaybeUninit};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

const N3DD: u32 = 0x4444334E;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DiarPreset {
    #[default]
    Default = 0,
    VeryHigh = 1,
    Low = 2,
    VeryLow = 3,
    UltraLow = 4,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiarInfo {
    pub sample_rate: u32,
    pub max_speakers: u32,
    pub streaming: bool,
}

/// Replaces the entire previous snapshot, including any still-open turns.
#[derive(Clone, Debug, PartialEq)]
pub struct DiarSnapshot {
    pub processed_ms: u64,
    pub segments: Vec<SpeakerSegment>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpeakerSegment {
    pub speaker_id: u32,
    pub t0_ms: u64,
    pub t1_ms: u64,
    pub p: Option<f32>,
    pub open: bool,
}

enum Session {}
type Abort = unsafe extern "C" fn(*mut c_void) -> bool;

macro_rules! diar_symbols {
    ($($name:ident: $ty:ty,)+) => {
        struct Functions {
            $($name: $ty,)+
            extension: Option<unsafe extern "C" fn(*mut Nemotron3DiarizeExt)>,
        }

        impl Functions {
            fn resolve(lib: &Library, probe: &ReleaseProbe, nemotron3: bool) -> Result<Self, String> {
                super::Api::require_profile(probe)?;
                let extension = if nemotron3 {
                    Some(*unsafe { lib.get(b"transcribe_nemotron3_diar_diarize_ext_init\0") }
                        .map_err(|e| format!("transcribe.cpp N3DD: {e}"))?)
                } else {
                    None
                };
                Ok(Self {
                    $($name: *unsafe { lib.get(concat!("transcribe_", stringify!($name), "\0").as_bytes()) }
                        .map_err(|e| format!("transcribe.cpp {}: {e}", stringify!($name)))?,)+
                    extension,
                })
            }

            #[cfg(test)]
            fn fixture() -> Self {
                Self { $($name: tests::$name,)+ extension: Some(tests::extension) }
            }
        }
    };
}

diar_symbols! {
    diarize_session_init: unsafe extern "C" fn(*mut RawModel, *const RoleSessionParams, *mut *mut Session) -> c_int,
    diarize_session_free: unsafe extern "C" fn(*mut Session),
    diarize_set_abort_callback: unsafe extern "C" fn(*mut Session, Option<Abort>, *mut c_void),
    diarize_params_init: unsafe extern "C" fn(*mut DiarizeParams),
    diarize_run: unsafe extern "C" fn(*mut Session, *const f32, c_int, *const DiarizeParams) -> c_int,
    diarize_stream_begin: unsafe extern "C" fn(*mut Session, *const DiarizeParams) -> c_int,
    diarize_stream_feed: unsafe extern "C" fn(*mut Session, *const f32, c_int) -> c_int,
    diarize_stream_flush: unsafe extern "C" fn(*mut Session) -> c_int,
    diarize_stream_reset: unsafe extern "C" fn(*mut Session),
    diarize_result_init: unsafe extern "C" fn(*mut DiarizeResult),
    diarize_get_result: unsafe extern "C" fn(*const Session, *mut DiarizeResult) -> c_int,
    diarize_n_segments: unsafe extern "C" fn(*const Session) -> c_int,
    speaker_segment_init: unsafe extern "C" fn(*mut RawSegment),
    diarize_get_segment: unsafe extern "C" fn(*const Session, c_int, *mut RawSegment) -> c_int,
}

pub struct DiarSession {
    model: CheckedModel,
    api: Functions,
    raw: *mut Session,
    info: DiarInfo,
    cancel: Arc<AtomicBool>,
    stream_samples: Option<u64>,
}

unsafe extern "C" fn cancelled(data: *mut c_void) -> bool {
    !data.is_null() && unsafe { &*data.cast::<AtomicBool>() }.load(Ordering::Relaxed)
}

impl Drop for DiarSession {
    fn drop(&mut self) {
        unsafe {
            (self.api.diarize_set_abort_callback)(self.raw, None, null_mut());
            (self.api.diarize_session_free)(self.raw);
        }
    }
}

fn samples(pcm: &[f32]) -> Result<c_int, String> {
    let len = c_int::try_from(pcm.len()).map_err(|_| "diarize: PCM too long")?;
    if pcm.iter().any(|x| !x.is_finite()) {
        return Err("diarize: non-finite PCM".into());
    }
    Ok(len)
}

impl DiarSession {
    pub fn open(engine: &EngineRef<'_>, model: &Path, device: Option<&DeviceKey>) -> Result<Self, String> {
        let dir = engine.engine_dir.canonicalize().map_err(|e| format!("{}: {e}", engine.engine_dir.display()))?;
        let engine = EngineRef { engine_dir: &dir, ..*engine };
        let model = load_selected(&engine, model, device)?;
        let api = release_probe::with_current(&engine, Functions::resolve)?;
        Self::create(model, api)
    }

    fn create(model: CheckedModel, api: Functions) -> Result<Self, String> {
        let meta = model.api();
        if unsafe { (meta.model_roles)(model.raw()) } & DIARIZE == 0 {
            return Err("transcribe.cpp: missing DIARIZE role".into());
        }
        let mut info = initialized!(meta.diarize_info_init, DiarizeInfo);
        meta.check("diarize_get_info", unsafe { (meta.diarize_get_info)(model.raw(), &mut info) })?;
        if info.struct_size != size_of::<DiarizeInfo>() as u64 || info.sample_rate != 16000 || info.max_speakers <= 0 {
            return Err(format!("diarize: invalid info {} Hz, {} speakers", info.sample_rate, info.max_speakers));
        }
        let info = DiarInfo {
            sample_rate: info.sample_rate as u32,
            max_speakers: info.max_speakers as u32,
            streaming: info.supports_streaming,
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let mut raw = null_mut();
        let status = unsafe { (api.diarize_session_init)(model.raw(), null(), &mut raw) };
        if status != 0 && !raw.is_null() {
            unsafe { (api.diarize_session_free)(raw) };
        }
        meta.check("diarize_session_init", status)?;
        if raw.is_null() {
            return Err("diarize: null session".into());
        }
        unsafe { (api.diarize_set_abort_callback)(raw, Some(cancelled), Arc::as_ptr(&cancel).cast_mut().cast()) };
        Ok(Self { model, api, raw, info, cancel, stream_samples: None })
    }

    pub fn info(&self) -> &DiarInfo { &self.info }
    pub fn actual_device(&self) -> Option<&DeviceInfo> { Some(&self.model.device) }
    pub fn actual_backend(&self) -> &str { &self.model.backend }

    /// Set to true from another thread to abort processing. Clear before reuse.
    pub fn cancel_flag(&self) -> Arc<AtomicBool> { self.cancel.clone() }

    fn with_params(&self, preset: DiarPreset, call: impl FnOnce(&DiarizeParams) -> c_int) -> Result<c_int, String> {
        let mut params = initialized!(self.api.diarize_params_init, DiarizeParams);
        params.family = null();
        if preset == DiarPreset::Default {
            return Ok(call(&params));
        }
        let init = self.api.extension.ok_or("diarize: unverified N3DD extension")?;
        if !unsafe { (self.model.api().model_accepts_ext_kind)(self.model.raw(), 2, N3DD) } {
            return Err(format!("diarize: unsupported preset {preset:?}"));
        }
        let mut ext = MaybeUninit::<Nemotron3DiarizeExt>::zeroed();
        let mut ext = unsafe {
            init(ext.as_mut_ptr());
            ext.assume_init()
        };
        if ext.ext.size != size_of::<Nemotron3DiarizeExt>() as u64 || ext.ext.kind != N3DD {
            return Err("diarize: invalid N3DD header".into());
        }
        ext.preset = preset as c_int;
        params.family = &ext.ext;
        Ok(call(&params))
    }

    pub fn run(&mut self, pcm: &[f32], preset: DiarPreset) -> Result<DiarSnapshot, String> {
        let len = samples(pcm)?;
        if len < 160 {
            return Err("diarize: run requires at least 160 samples".into());
        }
        let status = self.with_params(preset, |params| unsafe {
            (self.api.diarize_run)(self.raw, pcm.as_ptr(), len, params)
        })?;
        self.complete("diarize_run", status, len as u64, false)
    }

    pub fn begin(&mut self, preset: DiarPreset) -> Result<(), String> {
        if !self.info.streaming {
            return Err("diarize: streaming unsupported".into());
        }
        let status = self.with_params(preset, |params| unsafe {
            (self.api.diarize_stream_begin)(self.raw, params)
        })?;
        self.complete("diarize_stream_begin", status, 0, true).map(|_| ())
    }

    pub fn feed(&mut self, pcm: &[f32]) -> Result<DiarSnapshot, String> {
        let previous = self.stream_samples.ok_or("diarize: feed without begin")?;
        let len = samples(pcm)?;
        let total = previous.checked_add(len as u64).ok_or("diarize: stream too long")?;
        let status = unsafe { (self.api.diarize_stream_feed)(self.raw, pcm.as_ptr(), len) };
        self.complete("diarize_stream_feed", status, total, true)
    }

    pub fn flush(&mut self) -> Result<DiarSnapshot, String> {
        let total = self.stream_samples.ok_or("diarize: flush without begin")?;
        let status = unsafe { (self.api.diarize_stream_flush)(self.raw) };
        self.complete("diarize_stream_flush", status, total, false)
    }

    pub fn reset(&mut self) {
        unsafe { (self.api.diarize_stream_reset)(self.raw) };
        self.stream_samples = None;
    }

    fn complete(&mut self, op: &str, status: c_int, total: u64, live: bool) -> Result<DiarSnapshot, String> {
        if let Err(error) = self.model.api().check(op, status) {
            // INVALID_ARG is rejected before the engine touches its stream.
            if status != 1 {
                self.reset();
            }
            return Err(error);
        }
        self.stream_samples = live.then_some(total);
        let result = self.snapshot(total, live);
        if result.is_err() {
            self.reset();
        }
        result
    }

    fn snapshot(&self, total: u64, live: bool) -> Result<DiarSnapshot, String> {
        let meta = self.model.api();
        let mut result = initialized!(self.api.diarize_result_init, DiarizeResult);
        meta.check("diarize_get_result", unsafe { (self.api.diarize_get_result)(self.raw, &mut result) })?;
        let count = unsafe { (self.api.diarize_n_segments)(self.raw) };
        let processed_ms = u64::try_from(result.processed_ms).map_err(|_| "diarize: negative processed_ms")?;
        if result.struct_size != size_of::<DiarizeResult>() as u64 || processed_ms > total.div_ceil(16)
            || count < 0 || count != result.n_segments || (total < 160 && count != 0)
            || count as u64 > processed_ms.saturating_mul(self.info.max_speakers.into())
        {
            return Err(format!("diarize: inconsistent result {processed_ms} ms, {count}/{} segments", result.n_segments));
        }
        let mut segments: Vec<SpeakerSegment> = Vec::new();
        for index in 0..count {
            let mut row = initialized!(self.api.speaker_segment_init, RawSegment);
            meta.check("diarize_get_segment", unsafe { (self.api.diarize_get_segment)(self.raw, index, &mut row) })?;
            let speaker_id = row.speaker_id as u32;
            let t0_ms = row.t0_ms as u64;
            let t1_ms = row.t1_ms as u64;
            if row.struct_size != size_of::<RawSegment>() as u64 || !(1..=self.info.max_speakers).contains(&speaker_id)
                || t0_ms >= t1_ms || t1_ms > processed_ms || (!row.p.is_nan() && !(0.0..=1.0).contains(&row.p))
                || segments.last().is_some_and(|prev| prev.speaker_id > speaker_id
                    || (prev.speaker_id == speaker_id && prev.t1_ms > t0_ms))
            {
                return Err(format!("diarize: invalid segment {index}: speaker {}, {}..{}, p={}", row.speaker_id, row.t0_ms, row.t1_ms, row.p));
            }
            segments.push(SpeakerSegment {
                speaker_id, t0_ms, t1_ms, p: (!row.p.is_nan()).then_some(row.p),
                open: live && t1_ms == processed_ms,
            });
        }
        Ok(DiarSnapshot { processed_ms, segments })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::Api;
    use std::cell::Cell;

    thread_local! {
        static FAULT: Cell<&'static str> = const { Cell::new("") };
        static DROPS: Cell<u32> = const { Cell::new(0) };
        static CALLS: Cell<u32> = const { Cell::new(0) };
        static PRESET: Cell<i32> = const { Cell::new(-1) };
        static READS: Cell<u32> = const { Cell::new(0) };
    }

    struct Fake {
        samples: i64,
        abort: Option<Abort>,
        data: *mut c_void,
    }

    unsafe extern "C" fn roles(_: *const RawModel) -> u32 {
        if FAULT.get() == "role" { 1 } else { DIARIZE }
    }

    unsafe extern "C" fn info(_: *const RawModel, out: *mut DiarizeInfo) -> c_int {
        let info = unsafe { &mut *out };
        if info.struct_size != 24 { return 1; }
        info.sample_rate = if FAULT.get() == "rate" { 8000 } else { 16000 };
        info.max_speakers = if FAULT.get() == "limit" { 0 } else { 8 };
        info.supports_streaming = FAULT.get() != "offline";
        0
    }

    unsafe extern "C" fn accepts(_: *const RawModel, slot: c_int, kind: u32) -> bool {
        slot == 2 && kind == 0x4444334E && FAULT.get() != "preset"
    }

    unsafe extern "C" fn free_model(_: *mut RawModel) {
        DROPS.set(DROPS.get().wrapping_mul(10).wrapping_add(3));
    }

    fn session(fault: &'static str) -> Result<DiarSession, String> {
        FAULT.set(fault);
        DROPS.set(0);
        CALLS.set(0);
        READS.set(0);
        let mut meta = Api::fixture();
        meta.model_roles = roles;
        meta.diarize_get_info = info;
        meta.model_accepts_ext_kind = accepts;
        meta.model_free = free_model;
        let model = meta.selected(Path::new("fixture"), None)?;
        DiarSession::create(model, Functions::fixture())
    }

    pub(super) unsafe extern "C" fn diarize_session_init(
        _: *mut RawModel, _: *const RoleSessionParams, out: *mut *mut Session,
    ) -> c_int {
        if FAULT.get() == "null" { return 0; }
        let fake = Box::new(Fake { samples: 0, abort: None, data: null_mut() });
        unsafe { *out = Box::into_raw(fake).cast() };
        if FAULT.get() == "init" { 8 } else { 0 }
    }

    pub(super) unsafe extern "C" fn diarize_set_abort_callback(raw: *mut Session, cb: Option<Abort>, data: *mut c_void) {
        let fake = unsafe { &mut *raw.cast::<Fake>() };
        fake.abort = cb;
        fake.data = data;
        if cb.is_none() && data.is_null() { DROPS.set(1); }
    }

    pub(super) unsafe extern "C" fn diarize_session_free(raw: *mut Session) {
        drop(unsafe { Box::from_raw(raw.cast::<Fake>()) });
        DROPS.set(DROPS.get().wrapping_mul(10).wrapping_add(2));
    }

    pub(super) unsafe extern "C" fn extension(out: *mut Nemotron3DiarizeExt) {
        let out = unsafe { &mut *out };
        out.ext.kind = N3DD;
        out.ext.size = 24;
        out.preset = 0;
    }

    pub(super) unsafe extern "C" fn diarize_params_init(out: *mut DiarizeParams) {
        unsafe { (*out).struct_size = 16 };
    }

    unsafe fn start(raw: *mut Session, params: *const DiarizeParams, len: c_int) -> c_int {
        let params = unsafe { &*params };
        if params.struct_size != 16 { return 1; }
        let preset = if params.family.is_null() {
            0
        } else {
            unsafe { (*params.family.cast::<Nemotron3DiarizeExt>()).preset }
        };
        PRESET.set(preset);
        CALLS.set(CALLS.get() + 1);
        unsafe { (*raw.cast::<Fake>()).samples = len.into() };
        0
    }

    pub(super) unsafe extern "C" fn diarize_run(
        raw: *mut Session, _: *const f32, len: c_int, params: *const DiarizeParams,
    ) -> c_int {
        unsafe { start(raw, params, len) }
    }

    pub(super) unsafe extern "C" fn diarize_stream_begin(raw: *mut Session, params: *const DiarizeParams) -> c_int {
        unsafe { start(raw, params, 0) }
    }

    pub(super) unsafe extern "C" fn diarize_stream_feed(raw: *mut Session, _: *const f32, len: c_int) -> c_int {
        let fake = unsafe { &mut *raw.cast::<Fake>() };
        CALLS.set(CALLS.get() + 1);
        if fake.abort.is_some_and(|cb| unsafe { cb(fake.data) }) { return 13; }
        if FAULT.get() == "invalid" { return 1; }
        if FAULT.get() == "feed" { return 8; }
        fake.samples += i64::from(len);
        0
    }

    pub(super) unsafe extern "C" fn diarize_stream_flush(_: *mut Session) -> c_int {
        if FAULT.get() == "flush" { 8 } else { 0 }
    }

    pub(super) unsafe extern "C" fn diarize_stream_reset(raw: *mut Session) {
        unsafe { (*raw.cast::<Fake>()).samples = 0 };
    }

    pub(super) unsafe extern "C" fn diarize_result_init(out: *mut DiarizeResult) {
        unsafe { (*out).struct_size = 24 };
    }

    pub(super) unsafe extern "C" fn diarize_n_segments(raw: *const Session) -> c_int {
        if FAULT.get() == "negative" { return -1; }
        if unsafe { (*raw.cast::<Fake>()).samples } < 160 { 0 } else { 2 }
    }

    pub(super) unsafe extern "C" fn diarize_get_result(raw: *const Session, out: *mut DiarizeResult) -> c_int {
        READS.set(READS.get() + 1);
        let out = unsafe { &mut *out };
        if out.struct_size != 24 || FAULT.get() == "result" { return 8; }
        out.processed_ms = unsafe { (*raw.cast::<Fake>()).samples } / 16;
        out.n_segments = unsafe { diarize_n_segments(raw) } + i32::from(FAULT.get() == "count");
        0
    }

    pub(super) unsafe extern "C" fn speaker_segment_init(out: *mut RawSegment) {
        unsafe { (*out).struct_size = 32 };
    }

    pub(super) unsafe extern "C" fn diarize_get_segment(raw: *const Session, i: c_int, out: *mut RawSegment) -> c_int {
        let out = unsafe { &mut *out };
        if out.struct_size != 32 || FAULT.get() == "segment" { return 8; }
        out.speaker_id = if i == 0 { 2 } else { 8 };
        out.t0_ms = if i == 0 { 0 } else { 4 };
        out.t1_ms = if i == 0 { 7 } else { (unsafe { (*raw.cast::<Fake>()).samples }) / 16 };
        out.p = if i == 0 { 0.6 } else { f32::NAN };
        match FAULT.get() {
            "zero" => out.speaker_id = 0,
            "high" => out.speaker_id = 9,
            "time" => out.t1_ms = 10000,
            "order" => out.speaker_id = 8 - i,
            "confidence" => out.p = f32::INFINITY,
            _ => {}
        }
        0
    }

    #[test]
    fn overlapping_snapshots_replace_open_turn_and_match_run() {
        let mut diar = session("").unwrap();
        assert_eq!(diar.info(), &DiarInfo { sample_rate: 16000, max_speakers: 8, streaming: true });
        assert_eq!(diar.actual_backend(), "cpu");
        assert_eq!(diar.actual_device().unwrap().key.kind, "cpu");
        let pcm = [0.25; 640];
        let expected = diar.run(&pcm, DiarPreset::Low).unwrap();
        assert_eq!(PRESET.get(), 2);
        diar.begin(DiarPreset::Low).unwrap();
        assert_eq!(PRESET.get(), 2);
        assert!(diar.feed(&[]).unwrap().segments.is_empty());
        assert!(diar.feed(&pcm[..11]).unwrap().segments.is_empty());
        let mut offset = 11;
        for end in [160, 320, 511, 640] {
            let snapshot = diar.feed(&pcm[offset..end]).unwrap();
            assert_eq!(snapshot.processed_ms, end as u64 / 16);
            assert_eq!(snapshot.segments, [
                SpeakerSegment { speaker_id: 2, t0_ms: 0, t1_ms: 7, p: Some(0.6), open: false },
                SpeakerSegment { speaker_id: 8, t0_ms: 4, t1_ms: snapshot.processed_ms, p: None, open: true },
            ]);
            offset = end;
        }
        let final_result = diar.flush().unwrap();
        assert_eq!(final_result, expected);
        assert!(final_result.segments.iter().all(|s| !s.open));
        assert_eq!(READS.get(), 9);
        assert!(diar.flush().is_err());
    }

    #[test]
    fn reset_and_short_recordings() {
        let mut diar = session("").unwrap();
        assert!(diar.feed(&[]).is_err());
        assert!(diar.flush().is_err());
        diar.begin(DiarPreset::Default).unwrap();
        diar.feed(&[0.; 320]).unwrap();
        diar.reset();
        assert!(diar.feed(&[]).is_err());
        diar.begin(DiarPreset::VeryLow).unwrap();
        diar.feed(&[0.; 159]).unwrap();
        assert!(diar.run(&[0.; 159], DiarPreset::Default).is_err());
        assert!(diar.flush().unwrap().segments.is_empty());
    }

    #[test]
    fn validation_preserves_stream_and_never_downgrades() {
        let mut diar = session("").unwrap();
        for (i, preset) in [DiarPreset::Default, DiarPreset::VeryHigh, DiarPreset::Low,
                            DiarPreset::VeryLow, DiarPreset::UltraLow].into_iter().enumerate() {
            diar.begin(preset).unwrap();
            assert_eq!(PRESET.get(), i as i32);
        }
        diar.feed(&[0.; 160]).unwrap();
        FAULT.set("preset");
        assert!(diar.begin(DiarPreset::Low).is_err());
        assert!(diar.run(&[0.; 160], DiarPreset::Low).is_err());
        assert!(diar.feed(&[f32::NAN]).is_err());
        assert!(diar.run(&[f32::INFINITY; 160], DiarPreset::Default).is_err());
        assert_eq!(CALLS.get(), 6);
        FAULT.set("invalid");
        assert!(diar.feed(&[0.]).is_err());
        assert_eq!(diar.flush().unwrap().processed_ms, 10);
    }

    #[test]
    fn bad_results_and_processing_errors_end_stream() {
        for fault in ["negative", "count", "zero", "high", "order", "time", "confidence", "segment", "result", "feed", "flush"] {
            let mut diar = session("").unwrap();
            diar.begin(DiarPreset::Default).unwrap();
            FAULT.set(fault);
            let result = if fault == "flush" { diar.flush() } else { diar.feed(&[0.; 160]) };
            assert!(result.is_err(), "{fault}");
            FAULT.set("");
            assert!(diar.feed(&[]).is_err(), "{fault}");
        }
    }

    #[test]
    fn abort_detaches_callback_before_session_and_model_free() {
        let mut diar = session("").unwrap();
        diar.begin(DiarPreset::UltraLow).unwrap();
        let cancel = diar.cancel_flag();
        cancel.store(true, Ordering::Relaxed);
        assert!(diar.feed(&[0.; 160]).unwrap_err().contains("13"));
        cancel.store(false, Ordering::Relaxed);
        assert!(diar.flush().is_err());
        drop(diar);
        assert_eq!(DROPS.get(), 123);
    }

    #[test]
    fn role_info_and_session_failures_release_only_owned_handles() {
        for fault in ["role", "limit", "rate", "null", "init"] {
            assert!(session(fault).is_err(), "{fault}");
            assert_eq!(DROPS.get(), if fault == "init" { 23 } else { 3 });
        }
        let mut diar = session("offline").unwrap();
        assert!(diar.begin(DiarPreset::Default).is_err());
        assert!(diar.run(&[0.; 160], DiarPreset::Default).is_ok());
    }
}
