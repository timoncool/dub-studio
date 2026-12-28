use super::{
    Api, Build, Capabilities, CapsBuffer, LangIdCandidate, LangIdParams, LangIdResult, Limits,
    LoadParams, RawWord, RunParams, StreamParams, StreamText, StreamUpdate, VadResult,
};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{c_char, c_int, c_void, CStr};
use std::mem::{align_of, offset_of, size_of};
use std::path::Path;

const ABI_MODEL_LOAD_PARAMS: c_int = 0;
const ABI_RUN_PARAMS: c_int = 2;
const ABI_STREAM_PARAMS: c_int = 3;
const ABI_CAPABILITIES: c_int = 4;
const ABI_WORD: c_int = 7;
const ABI_STREAM_UPDATE: c_int = 9;
const ABI_STREAM_TEXT: c_int = 10;
const ABI_SESSION_LIMITS: c_int = 11;
const ABI_LANGID_PARAMS: c_int = 21;
const ABI_LANGID_RESULT: c_int = 22;
const ABI_LANGID_CANDIDATE: c_int = 23;
const ABI_VAD_RESULT: c_int = 27;

pub(crate) type Measure = unsafe extern "C" fn(c_int) -> usize;
pub(crate) type ReadString = unsafe extern "C" fn() -> *const c_char;

/// `size` must be the loaded library's transcribe_abi_struct_size and remain callable throughout.
pub(super) unsafe fn legacy(
    path: &Path,
    size: Measure,
    init: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    for (which, ours, name) in [
        (ABI_RUN_PARAMS, size_of::<RunParams>(), "run params"),
        (ABI_WORD, size_of::<RawWord>(), "word"),
        (ABI_SESSION_LIMITS, size_of::<Limits>(), "session limits"),
        (ABI_STREAM_PARAMS, size_of::<StreamParams>(), "stream params"),
        (ABI_STREAM_UPDATE, size_of::<StreamUpdate>(), "stream update"),
        (ABI_STREAM_TEXT, size_of::<StreamText>(), "stream text"),
        (ABI_VAD_RESULT, size_of::<VadResult>(), "vad result"),
        (ABI_LANGID_PARAMS, size_of::<LangIdParams>(), "langid params"),
        (ABI_LANGID_RESULT, size_of::<LangIdResult>(), "langid result"),
        (ABI_LANGID_CANDIDATE, size_of::<LangIdCandidate>(), "langid candidate"),
    ] {
        let theirs = unsafe { size(which) };
        if theirs != ours {
            return Err(format!("transcribe.cpp {}: its {name} struct is {theirs} bytes, ours {ours}", path.display()));
        }
    }
    // the load params grow at their end (`no_mmap` came after engine-0.1.0): the library stamps its own size, and only the
    // backend and the device before it are set here
    let load = unsafe { size(ABI_MODEL_LOAD_PARAMS) };
    if load < offset_of!(LoadParams, no_mmap) || load > size_of::<LoadParams>() {
        return Err(format!("transcribe.cpp {}: its model load params struct is {load} bytes, ours {}", path.display(), size_of::<LoadParams>()));
    }
    let caps = unsafe { size(ABI_CAPABILITIES) };
    if caps < size_of::<Capabilities>() || caps > size_of::<CapsBuffer>() {
        return Err(format!("transcribe.cpp {}: its capabilities struct is {caps} bytes, we read {}..{}", path.display(), size_of::<Capabilities>(), size_of::<CapsBuffer>()));
    }
    init()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Layout {
    pub(crate) size: usize,
    pub(crate) align: usize,
    pub(crate) fields: &'static [(&'static str, usize)],
}

macro_rules! layout {
    ($ty:ty, $($field:ident),+ $(,)?) => {
        Layout {
            size: size_of::<$ty>(),
            align: align_of::<$ty>(),
            fields: &[$((stringify!($field), offset_of!($ty, $field))),+],
        }
    };
}

// Validation-only forms: in particular metadata_only occupies padding in the legacy LoadParams.
macro_rules! form {
    ($name:ident { $($field:ident: $ty:ty),+ $(,)? }) => {
        #[repr(C)]
        struct $name {
            $($field: $ty,)+
        }

        impl $name {
            const LAYOUT: Layout = layout!($name, $($field),+);
        }
    };
}

form!(StrictLoadParams {
    struct_size: u64,
    backend: c_int,
    device: *mut c_void,
    no_mmap: bool,
    metadata_only: bool,
});

form!(StrictRunParams {
    struct_size: u64,
    task: c_int,
    timestamps: c_int,
    pnc: c_int,
    itn: c_int,
    diarize: c_int,
    language: *const c_char,
    target_language: *const c_char,
    keep_special_tags: bool,
    family: *const Ext,
    spec_k_drafts: i32,
    vocabulary: *const *const c_char,
    n_vocabulary: i32,
    prompt: *const c_char,
    prefix: *const c_char,
    transcript_style: c_int,
});

form!(StrictCapabilities {
    struct_size: u64,
    native_sample_rate: i32,
    n_languages: c_int,
    languages: *const *const c_char,
    max_timestamp_kind: c_int,
    supports_language_detect: bool,
    supports_translate: bool,
    supports_streaming: bool,
    supports_spec_decode: bool,
    max_audio_ms: i64,
    n_translate_target_languages: c_int,
    translate_target_languages: *const *const c_char,
});

form!(DeviceInfo {
    struct_size: u64,
    name: *const c_char,
    description: *const c_char,
    kind: *const c_char,
    device_id: *const c_char,
    memory_total: u64,
    memory_free: u64,
    device_type: c_int,
    device_uuid: *const c_char,
});

form!(TurnInfo {
    struct_size: u64,
    sample_rate: i32,
    max_audio_ms: i32,
    frame_samples: i32,
    has_speech: bool,
    threshold: f64,
});

form!(RoleSessionParams { struct_size: u64, n_threads: i32 });
form!(TurnParams { struct_size: u64, threshold: f64 });

form!(TurnResult {
    struct_size: u64,
    p: f32,
    ended: bool,
    n_probs: i32,
    first_frame: i64,
    n_speech_probs: i32,
    speech_first_frame: i64,
});

form!(SpeakerSegment {
    struct_size: u64,
    t0_ms: i64,
    t1_ms: i64,
    speaker_id: i32,
    p: f32,
});

form!(DiarizeInfo {
    struct_size: u64,
    sample_rate: i32,
    max_speakers: i32,
    supports_streaming: bool,
});

form!(DiarizeParams { struct_size: u64, family: *const Ext });
form!(DiarizeResult { struct_size: u64, processed_ms: i64, n_segments: i32 });
form!(Ext { size: u64, kind: u32 });
form!(Nemotron3DiarizeExt { ext: Ext, preset: c_int });

const BASE: &[(c_int, Layout)] = &[
    (ABI_MODEL_LOAD_PARAMS, StrictLoadParams::LAYOUT),
    (ABI_RUN_PARAMS, StrictRunParams::LAYOUT),
    (ABI_STREAM_PARAMS, layout!(StreamParams, struct_size, family, commit_policy, stable_prefix_agreement_n)),
    (ABI_CAPABILITIES, StrictCapabilities::LAYOUT),
    (ABI_WORD, layout!(RawWord, struct_size, t0_ms, t1_ms, seg_index, first_token, n_tokens, text)),
    (ABI_STREAM_UPDATE, layout!(StreamUpdate, struct_size, result_changed, is_final, revision,
        input_received_ms, audio_committed_ms, buffered_ms, committed_changed, tentative_changed)),
    (ABI_STREAM_TEXT, layout!(StreamText, struct_size, full_text, full_text_bytes, committed_text,
        committed_text_bytes, tentative_text, tentative_text_bytes, raw_tentative_start_bytes)),
    (ABI_SESSION_LIMITS, layout!(Limits, struct_size, effective_n_ctx, effective_max_audio_ms, max_kv_bytes)),
    (ABI_LANGID_PARAMS, layout!(LangIdParams, struct_size, allowed, n_allowed)),
    (ABI_LANGID_RESULT, layout!(LangIdResult, struct_size, n_candidates, allowed_mass)),
    (ABI_LANGID_CANDIDATE, layout!(LangIdCandidate, struct_size, index, code, name, p, logit)),
    (ABI_VAD_RESULT, layout!(VadResult, struct_size, n_probs, first_frame, n_segments)),
];

const DEVICE: &[(c_int, Layout)] = &[(13, DeviceInfo::LAYOUT)];
const TURN: &[(c_int, Layout)] = &[
    (29, TurnInfo::LAYOUT),
    (30, RoleSessionParams::LAYOUT),
    (31, TurnParams::LAYOUT),
    (32, TurnResult::LAYOUT),
];
const DIARIZE: &[(c_int, Layout)] = &[
    (14, SpeakerSegment::LAYOUT),
    (16, DiarizeInfo::LAYOUT),
    (17, RoleSessionParams::LAYOUT),
    (18, DiarizeParams::LAYOUT),
    (33, DiarizeResult::LAYOUT),
];
const NEMOTRON3: &[(c_int, Layout)] = &[(12, Ext::LAYOUT)];

const METADATA_SYMBOLS: &[&str] = &[
    "transcribe_version", "transcribe_version_commit", "transcribe_abi_struct_align",
];
const DEVICE_SYMBOLS: &[&str] = &[
    "transcribe_device_count", "transcribe_device_get",
    "transcribe_device_info_init", "transcribe_device_get_info",
];
const TURN_SYMBOLS: &[&str] = &[
    "transcribe_model_roles",
    "transcribe_turn_info_init", "transcribe_turn_session_params_init",
    "transcribe_turn_params_init", "transcribe_turn_result_init", "transcribe_turn_get_info",
    "transcribe_turn_session_init", "transcribe_turn_session_free", "transcribe_turn_set_abort_callback",
    "transcribe_turn_run", "transcribe_turn_stream_feed", "transcribe_turn_stream_feed_batch",
    "transcribe_turn_stream_flush", "transcribe_turn_stream_reset", "transcribe_turn_get_result",
    "transcribe_turn_probs", "transcribe_turn_speech_probs", "transcribe_turn_get_timings",
];
const DIARIZE_SYMBOLS: &[&str] = &[
    "transcribe_model_roles", "transcribe_speaker_segment_init",
    "transcribe_diarize_info_init", "transcribe_diarize_session_params_init",
    "transcribe_diarize_params_init", "transcribe_diarize_result_init", "transcribe_diarize_get_info",
    "transcribe_diarize_session_init", "transcribe_diarize_session_free", "transcribe_diarize_set_abort_callback",
    "transcribe_diarize_run", "transcribe_diarize_stream_begin", "transcribe_diarize_stream_feed",
    "transcribe_diarize_stream_flush", "transcribe_diarize_stream_reset", "transcribe_diarize_get_result",
    "transcribe_diarize_n_segments", "transcribe_diarize_get_segment", "transcribe_diarize_get_timings",
];
const NEMOTRON3_SYMBOLS: &[&str] = &[
    "transcribe_model_accepts_ext_kind", "transcribe_ext_check", "transcribe_nemotron3_diar_diarize_ext_init",
];

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Profile {
    pub(crate) device: bool,
    pub(crate) turn: bool,
    pub(crate) diarize: bool,
    pub(crate) nemotron3: bool,
}

pub(crate) struct Contract {
    pub(crate) source: String,
    pub(crate) version: String,
    pub(crate) build: Build,
    pub(crate) required: Profile,
    pub(crate) layouts: BTreeMap<c_int, Layout>,
    // ID 12 describes only transcribe_ext. The typed extension has no runtime ABI ID.
    pub(crate) nemotron3_ext: Option<Layout>,
}

pub(crate) struct Package {
    pub(crate) source: String,
    pub(crate) build: Build,
}

pub(crate) struct Observations {
    pub(crate) version: ReadString,
    pub(crate) commit: ReadString,
    pub(crate) size: Measure,
    pub(crate) align: Measure,
    pub(crate) exports: BTreeSet<String>,
}

pub(super) fn exports(mut present: impl FnMut(&str) -> bool) -> BTreeSet<String> {
    [Api::SYMBOLS, METADATA_SYMBOLS, DEVICE_SYMBOLS, TURN_SYMBOLS, DIARIZE_SYMBOLS, NEMOTRON3_SYMBOLS]
        .into_iter().flatten().copied().filter(|name| present(name)).map(str::to_owned).collect()
}

pub(crate) fn full_sha(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub(crate) unsafe fn borrowed_string(name: &str, read: ReadString) -> Result<String, String> {
    let ptr = unsafe { read() };
    if ptr.is_null() {
        return Err(format!("transcribe.cpp: null {name}"));
    }
    let value = unsafe { CStr::from_ptr(ptr) }.to_str()
        .map_err(|e| format!("transcribe.cpp: invalid {name}: {e}"))?;
    if value.is_empty() || value == "unknown" {
        return Err(format!("transcribe.cpp: missing {name}"));
    }
    Ok(value.to_owned())
}

/// The four metadata functions must be callable for this library; non-null strings must be
/// borrowed NUL-terminated storage. The profile proves ABI coverage only, not model support.
pub(crate) unsafe fn strict(
    contract: &Contract,
    package: &Package,
    observed: &Observations,
    on_valid: impl FnOnce(Profile) -> Result<(), String>,
) -> Result<(), String> {
    if !full_sha(&contract.source) || !full_sha(&package.source) || package.source != contract.source {
        return Err("transcribe.cpp: invalid or mismatched full source SHA".into());
    }
    if package.build != contract.build {
        return Err(format!("transcribe.cpp: build {:?}, expected {:?}", package.build, contract.build));
    }
    let required = contract.required;
    if required.nemotron3 && !required.diarize {
        return Err("transcribe.cpp: Nemotron3 extension requires DIARIZE".into());
    }
    if contract.nemotron3_ext != required.nemotron3.then_some(Nemotron3DiarizeExt::LAYOUT) {
        return Err("transcribe.cpp: inconsistent Nemotron3 extension layout".into());
    }

    let groups = [
        (true, Api::SYMBOLS, BASE),
        (required.device, DEVICE_SYMBOLS, DEVICE),
        (required.turn, TURN_SYMBOLS, TURN),
        (required.diarize, DIARIZE_SYMBOLS, DIARIZE),
        (required.nemotron3, NEMOTRON3_SYMBOLS, NEMOTRON3),
    ];
    let mut layouts = BTreeMap::new();
    let mut symbols = METADATA_SYMBOLS.to_vec();
    for (needed, names, rows) in groups {
        if needed {
            symbols.extend_from_slice(names);
            layouts.extend(rows.iter().copied());
        }
    }
    for name in symbols {
        if !observed.exports.contains(name) {
            return Err(format!("transcribe.cpp: missing export {name}"));
        }
    }
    for id in contract.layouts.keys() {
        if !layouts.contains_key(id) {
            return Err(format!("transcribe.cpp: unexpected ABI ID {id}"));
        }
    }
    for (id, local) in &layouts {
        let expected = contract.layouts.get(id)
            .ok_or_else(|| format!("transcribe.cpp: missing C layout for ABI ID {id}"))?;
        if expected != local {
            return Err(format!("transcribe.cpp: ABI ID {id} C layout {expected:?} differs from Rust {local:?}"));
        }
    }

    let version = unsafe { borrowed_string("version", observed.version) }?;
    if version != contract.version {
        return Err(format!("transcribe.cpp: version {version}, expected {}", contract.version));
    }
    let commit = unsafe { borrowed_string("commit", observed.commit) }?;
    if commit != &package.source[..12] {
        return Err(format!("transcribe.cpp: commit {commit}, expected {}", &package.source[..12]));
    }
    for (id, expected) in &contract.layouts {
        let size = unsafe { (observed.size)(*id) };
        if size != expected.size {
            return Err(format!("transcribe.cpp: ABI ID {id} size {size}, expected {}", expected.size));
        }
        let align = unsafe { (observed.align)(*id) };
        if align != expected.align {
            return Err(format!("transcribe.cpp: ABI ID {id} alignment {align}, expected {}", expected.align));
        }
    }
    on_valid(required)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) unsafe extern "C" fn old_size<const OVERRIDE: c_int, const VALUE: usize>(id: c_int) -> usize {
        match id {
            _ if id == OVERRIDE => VALUE,
            0 => offset_of!(LoadParams, no_mmap),
            2 => size_of::<RunParams>(),
            3 => size_of::<StreamParams>(),
            4 => size_of::<Capabilities>(),
            7 => size_of::<RawWord>(),
            9 => size_of::<StreamUpdate>(),
            10 => size_of::<StreamText>(),
            11 => size_of::<Limits>(),
            21 => size_of::<LangIdParams>(),
            22 => size_of::<LangIdResult>(),
            23 => size_of::<LangIdCandidate>(),
            27 => size_of::<VadResult>(),
            _ => 0,
        }
    }

    fn check_legacy(size: Measure, failure: Option<&str>) {
        let mut initialized = false;
        let result = unsafe {
            legacy(Path::new("legacy-engine"), size, || {
                initialized = true;
                Ok(())
            })
        };
        assert_eq!(initialized, failure.is_none());
        if let Some(name) = failure {
            let error = result.unwrap_err();
            assert!(error.contains(&format!("legacy-engine: its {name} struct")), "{error}");
        } else {
            result.unwrap();
        }
    }

    #[test]
    fn legacy_accepts_old_prefixes_without_new_exports_and_inclusive_upper_bounds() {
        check_legacy(old_size::<-1, 0>, None);
        check_legacy(old_size::<0, { size_of::<LoadParams>() }>, None);
        check_legacy(old_size::<4, { size_of::<CapsBuffer>() }>, None);
    }

    #[test]
    fn legacy_rejects_zero_and_both_sides_of_each_range_before_init() {
        for size in [
            old_size::<0, 0> as Measure,
            old_size::<0, { offset_of!(LoadParams, no_mmap) - 1 }>,
            old_size::<0, { size_of::<LoadParams>() + 1 }>,
        ] {
            check_legacy(size, Some("model load params"));
        }
        for size in [
            old_size::<4, 0> as Measure,
            old_size::<4, { size_of::<Capabilities>() - 1 }>,
            old_size::<4, { size_of::<CapsBuffer>() + 1 }>,
        ] {
            check_legacy(size, Some("capabilities"));
        }
    }

    #[test]
    fn legacy_requires_each_exact_size_before_init() {
        macro_rules! exact {
            ($id:literal, $ty:ty, $name:literal) => {
                check_legacy(old_size::<$id, { size_of::<$ty>() - 1 }>, Some($name));
                check_legacy(old_size::<$id, { size_of::<$ty>() + 1 }>, Some($name));
            };
        }
        exact!(2, RunParams, "run params");
        exact!(7, RawWord, "word");
        exact!(11, Limits, "session limits");
        exact!(3, StreamParams, "stream params");
        exact!(9, StreamUpdate, "stream update");
        exact!(10, StreamText, "stream text");
        exact!(27, VadResult, "vad result");
        exact!(21, LangIdParams, "langid params");
        exact!(22, LangIdResult, "langid result");
        exact!(23, LangIdCandidate, "langid candidate");
    }

    // Synthetic 64-bit C fixture, not measurements from a provider or an approved package.
    macro_rules! c_layout {
        ($size:literal, $($field:ident: $offset:literal),+ $(,)?) => {
            Layout {
                size: $size,
                align: 8,
                fields: &[$((stringify!($field), $offset)),+],
            }
        };
    }

    const C_BASE: &[(c_int, Layout)] = &[
        (0, c_layout!(32, struct_size: 0, backend: 8, device: 16, no_mmap: 24, metadata_only: 25)),
        (2, c_layout!(112, struct_size: 0, task: 8, timestamps: 12, pnc: 16, itn: 20, diarize: 24,
            language: 32, target_language: 40, keep_special_tags: 48, family: 56, spec_k_drafts: 64,
            vocabulary: 72, n_vocabulary: 80, prompt: 88, prefix: 96, transcript_style: 104)),
        (3, c_layout!(24, struct_size: 0, family: 8, commit_policy: 16, stable_prefix_agreement_n: 20)),
        (4, c_layout!(56, struct_size: 0, native_sample_rate: 8, n_languages: 12, languages: 16,
            max_timestamp_kind: 24, supports_language_detect: 28, supports_translate: 29,
            supports_streaming: 30, supports_spec_decode: 31, max_audio_ms: 32,
            n_translate_target_languages: 40, translate_target_languages: 48)),
        (7, c_layout!(48, struct_size: 0, t0_ms: 8, t1_ms: 16, seg_index: 24,
            first_token: 28, n_tokens: 32, text: 40)),
        (9, c_layout!(48, struct_size: 0, result_changed: 8, is_final: 9, revision: 12,
            input_received_ms: 16, audio_committed_ms: 24, buffered_ms: 32,
            committed_changed: 40, tentative_changed: 41)),
        (10, c_layout!(64, struct_size: 0, full_text: 8, full_text_bytes: 16, committed_text: 24,
            committed_text_bytes: 32, tentative_text: 40, tentative_text_bytes: 48, raw_tentative_start_bytes: 56)),
        (11, c_layout!(32, struct_size: 0, effective_n_ctx: 8, effective_max_audio_ms: 16, max_kv_bytes: 24)),
        (21, c_layout!(24, struct_size: 0, allowed: 8, n_allowed: 16)),
        (22, c_layout!(16, struct_size: 0, n_candidates: 8, allowed_mass: 12)),
        (23, c_layout!(40, struct_size: 0, index: 8, code: 16, name: 24, p: 32, logit: 36)),
        (27, c_layout!(32, struct_size: 0, n_probs: 8, first_frame: 16, n_segments: 24)),
    ];
    const C_GROUPS: &[(c_int, Layout)] = &[
        (12, c_layout!(16, size: 0, kind: 8)),
        (13, c_layout!(72, struct_size: 0, name: 8, description: 16, kind: 24, device_id: 32,
            memory_total: 40, memory_free: 48, device_type: 56, device_uuid: 64)),
        (14, c_layout!(32, struct_size: 0, t0_ms: 8, t1_ms: 16, speaker_id: 24, p: 28)),
        (16, c_layout!(24, struct_size: 0, sample_rate: 8, max_speakers: 12, supports_streaming: 16)),
        (17, c_layout!(16, struct_size: 0, n_threads: 8)),
        (18, c_layout!(16, struct_size: 0, family: 8)),
        (29, c_layout!(32, struct_size: 0, sample_rate: 8, max_audio_ms: 12,
            frame_samples: 16, has_speech: 20, threshold: 24)),
        (30, c_layout!(16, struct_size: 0, n_threads: 8)),
        (31, c_layout!(16, struct_size: 0, threshold: 8)),
        (32, c_layout!(48, struct_size: 0, p: 8, ended: 12, n_probs: 16, first_frame: 24,
            n_speech_probs: 32, speech_first_frame: 40)),
        (33, c_layout!(24, struct_size: 0, processed_ms: 8, n_segments: 16)),
    ];

    unsafe extern "C" fn runtime_size(id: c_int) -> usize {
        match id {
            0 | 11 | 14 | 27 | 29 => 32,
            2 => 112,
            3 | 16 | 21 | 33 => 24,
            4 => 56,
            7 | 9 | 32 => 48,
            10 => 64,
            12 | 17 | 18 | 22 | 30 | 31 => 16,
            13 => 72,
            23 => 40,
            _ => 0,
        }
    }

    unsafe extern "C" fn runtime_align(id: c_int) -> usize {
        if unsafe { runtime_size(id) } == 0 { 0 } else { 8 }
    }

    pub(crate) const SOURCE: &str = "739b7c9c9c8d18ab208f29a9bc7bb637b612b77a";
    unsafe extern "C" fn version() -> *const c_char { c"0.6.0".as_ptr() }
    unsafe extern "C" fn commit() -> *const c_char { c"739b7c9c9c8d".as_ptr() }

    pub(crate) struct Fixture {
        pub(crate) contract: Contract,
        pub(crate) package: Package,
        pub(crate) observed: Observations,
    }

    impl Fixture {
        pub(crate) fn base() -> Self {
            let contract = Contract {
                source: SOURCE.into(),
                version: "0.6.0".into(),
                build: Build::Cpu,
                required: Profile::default(),
                layouts: C_BASE.iter().copied().collect(),
                nemotron3_ext: None,
            };
            let package = Package { source: SOURCE.into(), build: Build::Cpu };
            let observed = Observations {
                version,
                commit,
                size: runtime_size,
                align: runtime_align,
                exports: Api::SYMBOLS.iter().chain(METADATA_SYMBOLS).map(|s| s.to_string()).collect(),
            };
            Self { contract, package, observed }
        }

        pub(crate) fn full() -> Self {
            let mut fixture = Self::base();
            fixture.contract.required = Profile { device: true, turn: true, diarize: true, nemotron3: true };
            fixture.contract.layouts.extend(C_GROUPS.iter().copied());
            fixture.contract.nemotron3_ext = Some(c_layout!(24, ext: 0, preset: 16));
            for group in [DEVICE_SYMBOLS, TURN_SYMBOLS, DIARIZE_SYMBOLS, NEMOTRON3_SYMBOLS] {
                fixture.observed.exports.extend(group.iter().map(|s| s.to_string()));
            }
            fixture
        }

        fn check(&self, failure: Option<&str>) {
            let mut initialized = None;
            let result = unsafe {
                strict(&self.contract, &self.package, &self.observed, |profile| {
                    initialized = Some(profile);
                    Ok(())
                })
            };
            if let Some(reason) = failure {
                assert_eq!(initialized, None, "{reason}");
                let error = result.unwrap_err();
                assert!(error.contains(reason), "expected {reason}, got {error}");
            } else {
                result.unwrap();
                assert_eq!(initialized, Some(self.contract.required));
            }
        }
    }

    #[test]
    fn exact_contract_reaches_init_only_for_declared_groups() {
        Fixture::full().check(None);
        let mut base = Fixture::base();
        base.check(None);
        for name in ["transcribe_device_count", "transcribe_turn_run", "transcribe_diarize_run",
                     "transcribe_nemotron3_diar_diarize_ext_init"] {
            base.observed.exports.insert(name.into());
        }
        base.check(None);
        base.contract.required.turn = true;
        base.check(Some("missing export"));
    }

    #[test]
    fn rejects_different_build_version_source_and_runtime_prefix() {
        unsafe extern "C" fn wrong_commit() -> *const c_char { c"739b7c9c9c80".as_ptr() }
        unsafe extern "C" fn short() -> *const c_char { c"739b7c9c9c8".as_ptr() }
        unsafe extern "C" fn long() -> *const c_char { c"739b7c9c9c8d1".as_ptr() }
        unsafe extern "C" fn upper() -> *const c_char { c"739B7C9C9C8D".as_ptr() }

        let mut fixture = Fixture::base();
        fixture.package.build = Build::Vulkan;
        fixture.check(Some("build"));
        let mut fixture = Fixture::base();
        fixture.contract.version = "0.6.1".into();
        fixture.check(Some("version"));
        for source in ["039b7c9c9c8d18ab208f29a9bc7bb637b612b77a", "739b7c9c9c8d18ab208f29a9bc7bb637b612b770"] {
            let mut fixture = Fixture::base();
            fixture.package.source = source.into();
            fixture.check(Some("full source SHA"));
        }
        for read in [wrong_commit as ReadString, short, long, upper] {
            let mut fixture = Fixture::base();
            fixture.observed.commit = read;
            fixture.check(Some("commit"));
        }
    }

    #[test]
    fn rejects_even_matching_malformed_full_revisions() {
        for source in ["", "unknown", &SOURCE[..12], &SOURCE[..39], &format!("{SOURCE}0"),
                       "739b7c9c9c8d18ab208f29a9bc7bb637b612b77A",
                       "739b7c9c9c8d18ab208f29a9bc7bb637b612b77g"] {
            let mut fixture = Fixture::base();
            fixture.contract.source = source.into();
            fixture.package.source = source.into();
            fixture.check(Some("full source SHA"));
        }
    }

    #[test]
    fn rejects_null_empty_unknown_and_non_utf8_borrowed_strings() {
        unsafe extern "C" fn null() -> *const c_char { std::ptr::null() }
        unsafe extern "C" fn empty() -> *const c_char { c"".as_ptr() }
        unsafe extern "C" fn unknown() -> *const c_char { c"unknown".as_ptr() }
        unsafe extern "C" fn invalid() -> *const c_char { c"\xff".as_ptr() }

        for read in [null as ReadString, empty, unknown, invalid] {
            let mut fixture = Fixture::base();
            fixture.observed.version = read;
            fixture.check(Some("version"));
            let mut fixture = Fixture::base();
            fixture.observed.commit = read;
            fixture.check(Some("commit"));
        }
    }

    #[test]
    fn every_api_metadata_and_required_group_symbol_is_mandatory() {
        for name in Fixture::full().observed.exports {
            let mut fixture = Fixture::full();
            assert!(fixture.observed.exports.remove(&name));
            fixture.check(Some(&format!("missing export {name}")));
        }
    }

    #[test]
    fn rejects_incomplete_or_unknown_c_matrix() {
        for &(id, _) in C_BASE.iter().chain(C_GROUPS) {
            let mut fixture = Fixture::full();
            fixture.contract.layouts.remove(&id).unwrap();
            fixture.check(Some(&format!("missing C layout for ABI ID {id}")));
        }
        let mut fixture = Fixture::base();
        fixture.contract.layouts.insert(999, C_BASE[0].1);
        fixture.check(Some("unexpected ABI ID 999"));
    }

    #[test]
    fn runtime_must_match_both_size_and_alignment() {
        unsafe extern "C" fn zero(_: c_int) -> usize { 0 }
        unsafe extern "C" fn old_run_size(id: c_int) -> usize {
            if id == 2 { size_of::<RunParams>() } else { unsafe { runtime_size(id) } }
        }
        unsafe extern "C" fn wrong_align(id: c_int) -> usize {
            if id == 33 { 4 } else { unsafe { runtime_align(id) } }
        }

        let mut fixture = Fixture::base();
        fixture.observed.size = zero;
        fixture.check(Some("ID 0 size 0"));
        fixture.observed.size = old_run_size;
        fixture.check(Some("ID 2 size"));
        let mut fixture = Fixture::full();
        fixture.observed.align = zero;
        fixture.check(Some("ID 0 alignment 0"));
        fixture.observed.align = wrong_align;
        fixture.check(Some("ID 33 alignment 4"));
    }

    #[test]
    fn equal_size_cannot_hide_wrong_offsets_or_legacy_padding() {
        let old = layout!(LoadParams, struct_size, backend, device, no_mmap);
        assert_eq!(old.size, C_BASE[0].1.size);
        for layout in [
            old,
            c_layout!(32, struct_size: 0, backend: 8, device: 16, no_mmap: 24, metadata_only: 26),
            c_layout!(32, struct_size: 0, backend: 8, device: 16, no_mmap: 24, padding: 25),
            Layout { align: 4, ..C_BASE[0].1 },
        ] {
            let mut fixture = Fixture::base();
            fixture.contract.layouts.insert(0, layout);
            fixture.check(Some("ID 0 C layout"));
        }
    }

    #[test]
    fn matching_runtime_and_c_values_cannot_override_rust_layout() {
        unsafe extern "C" fn wrong_size(_: c_int) -> usize { 40 }

        let mut fixture = Fixture::base();
        fixture.contract.layouts.get_mut(&0).unwrap().size = 40;
        fixture.observed.size = wrong_size;
        fixture.check(Some("ID 0 C layout"));
    }

    #[test]
    fn ext_header_alone_does_not_validate_the_typed_extension() {
        let mut fixture = Fixture::full();
        fixture.contract.nemotron3_ext = None;
        fixture.check(Some("extension layout"));
        fixture.contract.nemotron3_ext = Some(fixture.contract.layouts[&12]);
        fixture.check(Some("extension layout"));
        fixture.contract.nemotron3_ext = Some(c_layout!(24, ext: 0, preset: 12));
        fixture.check(Some("extension layout"));
        let mut fixture = Fixture::full();
        fixture.contract.required.diarize = false;
        fixture.check(Some("requires DIARIZE"));
    }
}
