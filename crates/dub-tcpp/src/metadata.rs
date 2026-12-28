use super::{DeviceInfo as RawDeviceInfo, DiarizeInfo, StrictCapabilities, StrictLoadParams, TurnInfo};
use crate::{release_probe, Build, Library, RawModel, ReleaseProbe};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::mem::{size_of, MaybeUninit};
use std::path::Path;
use std::ptr::null_mut;

pub struct EngineRef<'a> {
    pub engine_dir: &'a Path,
    pub build: Build,
    pub expected_sha: &'a str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceKey {
    pub kind: String,
    pub uuid: Option<String>,
    pub id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub key: DeviceKey,
    pub name: String,
    pub description: String,
    pub memory_total: u64,
    pub memory_free: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timing { None, Segment, Word, Token }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelProbe {
    pub arch: String,
    pub variant: String,
    pub roles: u32,
    pub sample_rate: Option<u32>,
    pub languages: Vec<String>,
    pub auto_language: bool,
    pub streaming: bool,
    pub max_audio_ms: Option<u64>,
    pub max_timestamp: Option<Timing>,
    pub vocabulary: bool,
    pub buffered_stream: bool,
    pub nemotron3_diar: bool,
}

pub const ASR: u32 = 1;
pub const DIARIZE: u32 = 2;
pub const LANGID: u32 = 4;
pub const VAD: u32 = 8;
pub const TURN: u32 = 16;

type Device = *mut c_void;
type Model = *const RawModel;

macro_rules! symbols {
    ($($name:ident: $ty:ty,)+) => {
        #[derive(Clone, Copy)]
        pub(crate) struct Api {
            $($name: $ty,)+
            #[cfg(test)]
            session_init: unsafe extern "C" fn(*mut RawModel, *const c_void, *mut *mut crate::RawSession) -> c_int,
            #[cfg(test)]
            run: unsafe extern "C" fn(*mut crate::RawSession, *const f32, c_int, *const super::StrictRunParams) -> c_int,
        }

        impl Api {
            pub(crate) unsafe fn resolve(lib: &Library, probe: &ReleaseProbe) -> Result<Self, String> {
                Self::require_profile(probe)?;
                let api = Self {
                    $($name: *unsafe { lib.get(concat!("transcribe_", stringify!($name), "\0").as_bytes()) }
                        .map_err(|e| format!("transcribe.cpp transcribe_{}: {e}", stringify!($name)))?,)+
                    #[cfg(test)]
                    session_init: *unsafe { lib.get(b"transcribe_session_init\0") }.map_err(|e| e.to_string())?,
                    #[cfg(test)]
                    run: *unsafe { lib.get(b"transcribe_run\0") }.map_err(|e| e.to_string())?,
                };
                api.check("init_backends_default", unsafe { (api.init_backends_default)() })?;
                Ok(api)
            }

            #[cfg(test)]
            fn fixture() -> Self {
                Self { $($name: tests::$name,)+ session_init: tests::session_init, run: tests::run }
            }
        }
    };
}

symbols! {
    init_backends_default: unsafe extern "C" fn() -> c_int,
    status_string: unsafe extern "C" fn(c_int) -> *const c_char,
    model_load_params_init: unsafe extern "C" fn(*mut StrictLoadParams),
    model_load_file: unsafe extern "C" fn(*const c_char, *const StrictLoadParams, *mut *mut RawModel) -> c_int,
    model_free: unsafe extern "C" fn(*mut RawModel),
    model_roles: unsafe extern "C" fn(Model) -> u32,
    model_arch_string: unsafe extern "C" fn(Model) -> *const c_char,
    model_variant_string: unsafe extern "C" fn(Model) -> *const c_char,
    capabilities_init: unsafe extern "C" fn(*mut StrictCapabilities),
    model_get_capabilities: unsafe extern "C" fn(Model, *mut StrictCapabilities) -> c_int,
    model_supports: unsafe extern "C" fn(Model, c_int) -> bool,
    model_accepts_ext_kind: unsafe extern "C" fn(Model, c_int, u32) -> bool,
    turn_info_init: unsafe extern "C" fn(*mut TurnInfo),
    turn_get_info: unsafe extern "C" fn(Model, *mut TurnInfo) -> c_int,
    diarize_info_init: unsafe extern "C" fn(*mut DiarizeInfo),
    diarize_get_info: unsafe extern "C" fn(Model, *mut DiarizeInfo) -> c_int,
    device_count: unsafe extern "C" fn() -> c_int,
    device_get: unsafe extern "C" fn(c_int) -> Device,
    device_info_init: unsafe extern "C" fn(*mut RawDeviceInfo),
    device_get_info: unsafe extern "C" fn(Device, *mut RawDeviceInfo) -> c_int,
    model_device: unsafe extern "C" fn(Model) -> Device,
    model_backend: unsafe extern "C" fn(Model) -> *const c_char,
}

macro_rules! initialized {
    ($init:expr, $ty:ty) => {{
        let mut out = MaybeUninit::<$ty>::zeroed();
        unsafe { ($init)(out.as_mut_ptr()) };
        let value = unsafe { out.assume_init() };
        if value.struct_size != size_of::<$ty>() as u64 {
            return Err(format!("transcribe.cpp: invalid {} size {}", stringify!($ty), value.struct_size));
        }
        value
    }};
}

unsafe fn string(ptr: *const c_char, field: &str) -> Result<String, String> {
    if ptr.is_null() {
        return Err(format!("transcribe.cpp: null {field}"));
    }
    unsafe { CStr::from_ptr(ptr) }.to_str().map(str::to_owned)
        .map_err(|e| format!("transcribe.cpp: invalid {field}: {e}"))
}

struct OwnedModel {
    api: Api,
    raw: *mut RawModel,
}

impl Drop for OwnedModel {
    fn drop(&mut self) {
        unsafe { (self.api.model_free)(self.raw) };
    }
}

impl Api {
    fn require_profile(probe: &ReleaseProbe) -> Result<(), String> {
        if !probe.metadata_only || !probe.device || !probe.turn || !probe.diar {
            return Err("transcribe.cpp: incomplete metadata/device/turn/diar ABI".into());
        }
        Ok(())
    }

    fn check(&self, operation: &str, status: c_int) -> Result<(), String> {
        if status == 0 {
            return Ok(());
        }
        let cause = unsafe { string((self.status_string)(status), "status") }?;
        Err(format!("transcribe.cpp {operation}: {status} {cause}"))
    }

    fn load(&self, path: &Path, metadata_only: bool, device: Device) -> Result<OwnedModel, String> {
        let path = CString::new(path.to_str().ok_or("transcribe.cpp: non-UTF8 model path")?)
            .map_err(|e| e.to_string())?;
        let mut params = initialized!(self.model_load_params_init, StrictLoadParams);
        params.metadata_only = metadata_only;
        params.backend = 0;
        params.device = device;
        let mut raw = null_mut();
        let status = unsafe { (self.model_load_file)(path.as_ptr(), &params, &mut raw) };
        let model = (!raw.is_null()).then(|| OwnedModel { api: *self, raw });
        self.check("model_load_file", status)?;
        model.ok_or_else(|| "transcribe.cpp: null model".into())
    }

    fn probe(&self, path: &Path) -> Result<ModelProbe, String> {
        let model = self.load(path, true, null_mut())?;
        let raw = model.raw;
        let roles = unsafe { (self.model_roles)(raw) };
        let mut result = ModelProbe {
            arch: unsafe { string((self.model_arch_string)(raw), "architecture") }?,
            variant: unsafe { string((self.model_variant_string)(raw), "variant") }?,
            roles, sample_rate: None, languages: Vec::new(), auto_language: false,
            streaming: false, max_audio_ms: None, max_timestamp: None,
            vocabulary: false, buffered_stream: false, nemotron3_diar: false,
        };
        if result.arch.trim().is_empty() {
            return Err("transcribe.cpp: empty architecture".into());
        }
        if roles & ASR != 0 {
            let mut caps = initialized!(self.capabilities_init, StrictCapabilities);
            self.check("model_get_capabilities", unsafe { (self.model_get_capabilities)(raw, &mut caps) })?;
            if !(0..=65536).contains(&caps.n_languages) || (caps.n_languages > 0 && caps.languages.is_null()) {
                return Err(format!("transcribe.cpp: invalid language list ({})", caps.n_languages));
            }
            for i in 0..caps.n_languages as usize {
                let language = unsafe { string(*caps.languages.add(i), "language") }?;
                if language.trim().is_empty() {
                    return Err("transcribe.cpp: empty language".into());
                }
                result.languages.push(language);
            }
            result.audio(caps.native_sample_rate, caps.max_audio_ms, caps.supports_streaming)?;
            result.auto_language = caps.supports_language_detect;
            result.max_timestamp = match caps.max_timestamp_kind {
                0 => Some(Timing::None),
                2 => Some(Timing::Segment),
                3 => Some(Timing::Word),
                4 => Some(Timing::Token),
                _ => None,
            };
            result.vocabulary = unsafe { (self.model_supports)(raw, 7) };
            result.buffered_stream = unsafe { (self.model_accepts_ext_kind)(raw, 1, 0x53424B50) };
        }
        if roles & DIARIZE != 0 {
            let mut info = initialized!(self.diarize_info_init, DiarizeInfo);
            self.check("diarize_get_info", unsafe { (self.diarize_get_info)(raw, &mut info) })?;
            result.audio(info.sample_rate, 0, info.supports_streaming)?;
            result.nemotron3_diar = unsafe { (self.model_accepts_ext_kind)(raw, 2, 0x4444334E) };
        }
        if roles & TURN != 0 {
            let mut info = initialized!(self.turn_info_init, TurnInfo);
            self.check("turn_get_info", unsafe { (self.turn_get_info)(raw, &mut info) })?;
            if info.frame_samples < 0 {
                return Err("transcribe.cpp: negative turn frame length".into());
            }
            result.audio(info.sample_rate, info.max_audio_ms.into(), info.frame_samples > 0)?;
        }
        Ok(result)
    }
}

impl ModelProbe {
    fn audio(&mut self, rate: i32, limit: i64, streaming: bool) -> Result<(), String> {
        if rate < 0 || limit < 0 || (rate > 0 && self.sample_rate.is_some_and(|r| r != rate as u32)) {
            return Err(format!("transcribe.cpp: inconsistent audio metadata {rate} Hz, {limit} ms"));
        }
        if rate > 0 {
            self.sample_rate = Some(rate as u32);
        }
        if limit > 0 {
            self.max_audio_ms = Some(limit as u64);
        }
        self.streaming |= streaming;
        Ok(())
    }
}

pub fn probe_model(engine: &EngineRef<'_>, model: &Path) -> Result<ModelProbe, String> {
    release_probe::current(engine)?.probe(model)
}

impl Api {
    fn info(&self, handle: Device) -> Result<(DeviceInfo, c_int), String> {
        if handle.is_null() {
            return Err("transcribe.cpp: missing device handle".into());
        }
        let mut info = initialized!(self.device_info_init, RawDeviceInfo);
        self.check("device_get_info", unsafe { (self.device_get_info)(handle, &mut info) })?;
        let key = DeviceKey {
            kind: unsafe { string(info.kind, "device kind") }?,
            uuid: (!info.device_uuid.is_null()).then(|| unsafe { string(info.device_uuid, "uuid") }).transpose()?,
            id: (!info.device_id.is_null()).then(|| unsafe { string(info.device_id, "id") }).transpose()?,
        };
        key.validate()?;
        Ok((DeviceInfo {
            key,
            name: unsafe { string(info.name, "device name") }?,
            description: unsafe { string(info.description, "device description") }?,
            memory_total: info.memory_total,
            memory_free: info.memory_free,
        }, info.device_type))
    }

    fn registry(&self) -> Result<Vec<(Device, DeviceInfo)>, String> {
        let count = unsafe { (self.device_count)() };
        if !(0..=65536).contains(&count) {
            return Err(format!("transcribe.cpp: invalid device count {count}"));
        }
        let mut devices = Vec::new();
        for index in 0..count {
            let handle = unsafe { (self.device_get)(index) };
            let (info, ty) = self.info(handle)?;
            if matches!(ty, 0..=2) && info.key.kind != "accel" {
                devices.push((handle, info));
            }
        }
        Ok(devices)
    }

    fn selected(&self, path: &Path, key: Option<&DeviceKey>) -> Result<CheckedModel, String> {
        let selected = if let Some(key) = key {
            key.validate()?;
            let mut matches = self.registry()?.into_iter().filter(|(_, info)| {
                key.kind == info.key.kind
                    && key.uuid.as_ref().is_none_or(|uuid| Some(uuid) == info.key.uuid.as_ref())
                    && key.id.as_ref().is_none_or(|id| Some(id) == info.key.id.as_ref())
            });
            let found = matches.next().ok_or_else(|| format!("transcribe.cpp: device not found: {key:?}"))?;
            if matches.next().is_some() {
                return Err(format!("transcribe.cpp: ambiguous device: {key:?}"));
            }
            Some(found)
        } else {
            None
        };
        let model = self.load(path, false, selected.as_ref().map_or(null_mut(), |(handle, _)| *handle))?;
        let actual = unsafe { (self.model_device)(model.raw) };
        let backend = unsafe { string((self.model_backend)(model.raw), "backend") }?;
        let (device, ty) = self.info(actual)?;
        if !matches!(ty, 0..=2) || device.key.kind == "accel" || !backend.eq_ignore_ascii_case(&device.key.kind)
            || selected.is_some_and(|(handle, info)| handle != actual || info.key != device.key)
        {
            return Err(format!("transcribe.cpp: requested {key:?}, got {backend} on {:?}", device.key));
        }
        Ok(CheckedModel { model, backend, device })
    }
}

impl DeviceKey {
    fn validate(&self) -> Result<(), String> {
        if self.kind.trim().is_empty() || self.uuid.iter().chain(&self.id).any(|s| s.trim().is_empty()) {
            return Err(format!("transcribe.cpp: empty device identifier: {self:?}"));
        }
        Ok(())
    }
}

pub fn devices(engine: &EngineRef<'_>) -> Result<Vec<DeviceInfo>, String> {
    Ok(release_probe::current(engine)?.registry()?.into_iter().map(|(_, info)| info).collect())
}

#[allow(dead_code)]
pub(crate) struct CheckedModel {
    model: OwnedModel,
    pub(crate) backend: String,
    pub(crate) device: DeviceInfo,
}

#[allow(dead_code)]
impl CheckedModel {
    pub(crate) fn api(&self) -> Api { self.model.api }
    pub(crate) fn raw(&self) -> *mut RawModel { self.model.raw }
}

#[allow(dead_code)]
pub(crate) fn load_selected(engine: &EngineRef<'_>, model: &Path, device: Option<&DeviceKey>) -> Result<CheckedModel, String> {
    release_probe::current(engine)?.selected(model, device)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use crate::release_abi::{self, tests::Fixture};

    thread_local! {
        static COUNTS: Cell<[usize; 6]> = const { Cell::new([0; 6]) };
        static ROLE: Cell<u32> = const { Cell::new(ASR) };
        static CAPS: Cell<i32> = const { Cell::new(3) };
        static MODE: Cell<&'static str> = const { Cell::new("") };
        static REQUEST: Cell<Device> = const { Cell::new(null_mut()) };
        static LANGS: RefCell<[*const c_char; 2]> = const { RefCell::new([c"ru-RU".as_ptr(), c"en".as_ptr()]) };
    }

    fn count(index: usize) {
        let mut counts = COUNTS.get();
        counts[index] += 1;
        COUNTS.set(counts);
    }

    macro_rules! init {
        ($name:ident, $ty:ty) => {
            pub(super) unsafe extern "C" fn $name(out: *mut $ty) {
                unsafe { (*out).struct_size = size_of::<$ty>() as u64 };
            }
        };
    }

    init!(model_load_params_init, StrictLoadParams);
    init!(capabilities_init, StrictCapabilities);
    init!(turn_info_init, TurnInfo);
    init!(diarize_info_init, DiarizeInfo);
    init!(device_info_init, RawDeviceInfo);

    pub(super) unsafe extern "C" fn init_backends_default() -> c_int { 0 }
    pub(super) unsafe extern "C" fn status_string(_: c_int) -> *const c_char { c"fixture failure".as_ptr() }
    pub(super) unsafe extern "C" fn model_load_file(_: *const c_char, params: *const StrictLoadParams, out: *mut *mut RawModel) -> c_int {
        let params = unsafe { &*params };
        count(if params.metadata_only { 0 } else { 1 });
        if params.backend != 0 || params.struct_size != 32 || (params.metadata_only && !params.device.is_null()) {
            return 1;
        }
        REQUEST.set(params.device);
        unsafe { *out = std::ptr::dangling_mut() };
        0
    }
    pub(super) unsafe extern "C" fn model_free(_: *mut RawModel) { count(2); }
    pub(super) unsafe extern "C" fn session_init(_: *mut RawModel, _: *const c_void, _: *mut *mut crate::RawSession) -> c_int {
        count(3);
        1
    }
    pub(super) unsafe extern "C" fn run(_: *mut crate::RawSession, _: *const f32, _: c_int, _: *const release_abi::StrictRunParams) -> c_int {
        count(4);
        1
    }
    pub(super) unsafe extern "C" fn model_roles(_: Model) -> u32 { ROLE.get() }
    pub(super) unsafe extern "C" fn model_arch_string(_: Model) -> *const c_char { c"fixture".as_ptr() }
    pub(super) unsafe extern "C" fn model_variant_string(_: Model) -> *const c_char { c"".as_ptr() }
    pub(super) unsafe extern "C" fn model_supports(_: Model, feature: c_int) -> bool { feature == 7 }
    pub(super) unsafe extern "C" fn model_accepts_ext_kind(_: Model, slot: c_int, kind: u32) -> bool {
        matches!((slot, kind), (1, 0x53424B50) | (2, 0x4444334E))
    }
    pub(super) unsafe extern "C" fn model_get_capabilities(_: Model, out: *mut StrictCapabilities) -> c_int {
        count(5);
        let caps = unsafe { &mut *out };
        match CAPS.get() {
            -1 => return 9,
            -2 => return 0,
            -3 => caps.n_languages = -1,
            -4 => caps.n_languages = 1,
            -5 => caps.n_languages = i32::MAX,
            timing => {
                caps.max_timestamp_kind = timing;
                caps.native_sample_rate = 16000;
                caps.max_audio_ms = 30000;
                caps.supports_language_detect = true;
                caps.supports_streaming = true;
                caps.n_languages = 2;
                caps.languages = LANGS.with_borrow(|langs| langs.as_ptr());
            }
        }
        0
    }
    pub(super) unsafe extern "C" fn turn_get_info(_: Model, out: *mut TurnInfo) -> c_int {
        let info = unsafe { &mut *out };
        info.sample_rate = 16000;
        info.frame_samples = 512;
        info.max_audio_ms = 2000;
        0
    }
    pub(super) unsafe extern "C" fn diarize_get_info(_: Model, out: *mut DiarizeInfo) -> c_int {
        let info = unsafe { &mut *out };
        info.sample_rate = 8000;
        info.supports_streaming = true;
        0
    }

    pub(super) unsafe extern "C" fn device_count() -> c_int { 4 }
    pub(super) unsafe extern "C" fn device_get(index: c_int) -> Device {
        if MODE.get() == "gone" && index == 0 { return null_mut(); }
        (index + 1) as Device
    }
    pub(super) unsafe extern "C" fn device_get_info(handle: Device, out: *mut RawDeviceInfo) -> c_int {
        let info = unsafe { &mut *out };
        info.name = c"card".as_ptr();
        info.description = c"fixture".as_ptr();
        info.memory_total = 500;
        info.memory_free = 300;
        match handle as usize {
            1 | 2 => {
                info.device_type = 1;
                info.kind = c"cuda".as_ptr();
                info.device_uuid = c"same".as_ptr();
                info.device_id = if handle as usize == 1 { c"a" } else { c"b" }.as_ptr();
            }
            3 => info.kind = c"cpu".as_ptr(),
            4 => {
                info.kind = c"accel".as_ptr();
                info.device_type = 3;
            }
            _ => return 8,
        }
        0
    }
    pub(super) unsafe extern "C" fn model_device(_: Model) -> Device {
        match MODE.get() {
            "stale" => 9 as Device,
            "cpu" => 3 as Device,
            "other" => 2 as Device,
            _ if REQUEST.get().is_null() => 3 as Device,
            _ => REQUEST.get(),
        }
    }
    pub(super) unsafe extern "C" fn model_backend(_: Model) -> *const c_char {
        if matches!(MODE.get(), "cpu" | "backend") || REQUEST.get().is_null() { c"cpu".as_ptr() } else { c"cuda".as_ptr() }
    }

    fn checked(f: &Fixture) -> Result<Api, String> {
        unsafe {
            release_abi::strict(&f.contract, &f.package, &f.observed, |profile| {
                Api::require_profile(&ReleaseProbe {
                    build: f.package.build, version: f.contract.version.clone(), source_sha: f.package.source.clone(),
                    commit: f.package.source[..12].into(), metadata_only: true,
                    device: profile.device, turn: profile.turn, diar: profile.diarize,
                })?;
                Ok(())
            })?;
        }
        Ok(Api::fixture())
    }

    #[test]
    fn missing_profile_and_false_padding_block_load() {
        assert!(checked(&Fixture::base()).is_err());
        let mut fixture = Fixture::full();
        fixture.contract.layouts.get_mut(&0).unwrap().fields = &[
            ("struct_size", 0), ("backend", 8), ("device", 16), ("no_mmap", 24), ("metadata_only", 26),
        ];
        assert!(checked(&fixture).is_err());
        assert_eq!(COUNTS.get(), [0; 6]);
    }

    #[test]
    fn asr_owned_caps_and_native_timing_without_inference() {
        let api = checked(&Fixture::full()).unwrap();
        for (kind, timing) in [(0, Some(Timing::None)), (1, None), (2, Some(Timing::Segment)), (3, Some(Timing::Word)), (4, Some(Timing::Token))] {
            CAPS.set(kind);
            let result = api.probe(Path::new("turn")).unwrap();
            assert_eq!(result.languages, ["ru-RU", "en"]);
            assert_eq!(result.max_timestamp, timing);
            assert_eq!(result.max_audio_ms, Some(30000));
            assert!(result.auto_language && result.streaming && result.vocabulary && result.buffered_stream);
        }
        assert_eq!(COUNTS.get(), [5, 0, 5, 0, 0, 5]);
        unsafe {
            (api.session_init)(null_mut(), null_mut(), null_mut());
            (api.run)(null_mut(), null_mut(), 0, null_mut());
        }
        assert_eq!(COUNTS.get(), [5, 0, 5, 1, 1, 5]);
    }

    #[test]
    fn turn_vad_diar_and_unknown_never_query_asr() {
        let api = checked(&Fixture::full()).unwrap();
        for role in [TURN | VAD, DIARIZE, 128, LANGID] {
            ROLE.set(role);
            let result = api.probe(Path::new("asr")).unwrap();
            assert_eq!(result.roles, role);
            assert_eq!(result.streaming, role & (TURN | DIARIZE) != 0);
            assert_eq!(result.nemotron3_diar, role == DIARIZE);
            assert_eq!(result.sample_rate, match role { DIARIZE => Some(8000), 24 => Some(16000), _ => None });
            assert_eq!(result.max_audio_ms, (role & TURN != 0).then_some(2000));
            assert!(result.max_timestamp.is_none() && !result.buffered_stream && !result.vocabulary);
        }
        assert_eq!(COUNTS.get(), [4, 0, 4, 0, 0, 0]);
    }

    #[test]
    fn empty_caps_bad_lists_and_error_after_load_free_once() {
        let api = checked(&Fixture::full()).unwrap();
        let path = Path::new("model");
        CAPS.set(-2);
        let result = api.probe(path).unwrap();
        assert!(result.languages.is_empty() && result.sample_rate.is_none() && result.max_audio_ms.is_none());
        for mode in [-1, -3, -4, -5] {
            CAPS.set(mode);
            assert!(api.probe(path).is_err());
        }
        CAPS.set(3);
        for ptr in [std::ptr::null(), c"\xff".as_ptr(), c"".as_ptr()] {
            LANGS.with_borrow_mut(|langs| langs[1] = ptr);
            assert!(api.probe(path).is_err());
        }
        assert_eq!(COUNTS.get(), [8, 0, 8, 0, 0, 8]);
    }

    #[test]
    fn duplicate_uuid_needs_id_and_index_zero_is_not_auto() {
        let api = checked(&Fixture::full()).unwrap();
        let list = api.registry().unwrap();
        assert_eq!(list.len(), 3);
        let path = Path::new("model");
        let mut key = list[0].1.key.clone();
        let model = api.selected(path, Some(&key)).unwrap();
        assert_eq!(REQUEST.get(), 1 as Device);
        assert_eq!(model.device.memory_free, 300);
        drop(model);
        key.uuid = None;
        drop(api.selected(path, Some(&key)).unwrap());
        for (kind, uuid, id) in [
            ("cuda", Some("same"), None), ("cpu", Some("same"), Some("a")),
            ("cuda", Some("gone"), Some("a")), ("cuda", None, Some("missing")),
            ("cpu", None, Some("a")), ("accel", None, None), ("", None, None),
        ] {
            let key = DeviceKey { kind: kind.into(), uuid: uuid.map(String::from), id: id.map(String::from) };
            assert!(api.selected(path, Some(&key)).is_err());
        }
        MODE.set("gone");
        assert!(api.selected(path, Some(&key)).is_err());
        assert_eq!(COUNTS.get(), [0, 2, 2, 0, 0, 0]);
    }

    #[test]
    fn auto_and_explicit_stale_cpu_or_other_gpu() {
        let api = checked(&Fixture::full()).unwrap();
        let path = Path::new("model");
        let auto = api.selected(path, None).unwrap();
        assert!(REQUEST.get().is_null());
        assert_eq!(auto.backend, "cpu");
        drop(auto);
        let key = api.registry().unwrap()[0].1.key.clone();
        for mode in ["stale", "cpu", "other", "backend"] {
            MODE.set(mode);
            assert!(api.selected(path, Some(&key)).is_err());
        }
        assert_eq!(COUNTS.get(), [0, 5, 5, 0, 0, 0]);
    }
}
