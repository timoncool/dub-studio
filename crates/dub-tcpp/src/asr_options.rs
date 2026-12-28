use super::{string, Api, CheckedModel, DeviceInfo, DeviceKey, EngineRef, StrictCapabilities, ASR};
use crate::release_abi::{Ext, StrictRunParams};
use crate::{
    language_of, release_probe, LegacyAsr, LegacyStream, Library, Limits, RawModel, RawSession,
    RawWord, StreamParams, StreamText, StreamUpdate, TcppAsr, TcppStream, Word,
};
use std::ffi::{c_char, c_int, c_void, CString};
use std::mem::{align_of, offset_of, size_of, MaybeUninit};
use std::path::Path;
use std::ptr::{null, null_mut};

pub use super::Timing;

#[derive(Clone, Debug, Default)]
pub struct AsrOptions {
    pub language: Option<String>,
    pub vocabulary: Vec<String>,
    pub buffered: Option<BufferedContext>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BufferedContext {
    pub left_ms: u32,
    pub chunk_ms: u32,
    pub right_ms: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Transcript {
    pub text: String,
    pub detected_language: Option<String>,
    pub timing: Timing,
    pub words: Vec<Word>,
}

const PKBS: u32 = 0x53424B50;
const ABORTED: c_int = 13;
const AUTO: c_int = 1;

#[repr(C)]
struct BufferedExt {
    ext: Ext,
    left_ms: i32,
    chunk_ms: i32,
    right_ms: i32,
}

// ABI_EXT measures the header only, not the typed PKBS payload.
const _: () = {
    assert!(size_of::<BufferedExt>() == 32 && align_of::<BufferedExt>() == 8);
    assert!(offset_of!(BufferedExt, ext) == 0 && offset_of!(Ext, kind) == 8);
    assert!(offset_of!(BufferedExt, left_ms) == 16);
    assert!(offset_of!(BufferedExt, chunk_ms) == 20);
    assert!(offset_of!(BufferedExt, right_ms) == 24);
};

type Session = *const RawSession;
type Mutable = *mut RawSession;

macro_rules! asr_symbols {
    ($($name:ident: $ty:ty,)+) => {
        struct Functions {
            $($name: $ty,)+
        }

        impl Functions {
            unsafe fn resolve(lib: &Library) -> Result<Self, String> {
                Ok(Self {
                    $($name: *unsafe { lib.get(concat!("transcribe_", stringify!($name), "\0").as_bytes()) }
                        .map_err(|e| format!("transcribe.cpp transcribe_{}: {e}", stringify!($name)))?,)+
                })
            }

            #[cfg(test)]
            fn fixture() -> Self {
                Self { $($name: tests::$name,)+ }
            }
        }
    };
}

asr_symbols! {
    abi_struct_size: crate::release_abi::Measure,
    abi_struct_align: crate::release_abi::Measure,
    session_init: unsafe extern "C" fn(*mut RawModel, *const c_void, *mut Mutable) -> c_int,
    session_free: unsafe extern "C" fn(Mutable),
    session_limits_init: unsafe extern "C" fn(*mut Limits),
    session_get_limits: unsafe extern "C" fn(Session, *mut Limits) -> c_int,
    run_params_init: unsafe extern "C" fn(*mut StrictRunParams),
    run: unsafe extern "C" fn(Mutable, *const f32, c_int, *const StrictRunParams) -> c_int,
    full_text: unsafe extern "C" fn(Session) -> *const c_char,
    detected_language: unsafe extern "C" fn(Session) -> *const c_char,
    returned_timestamp_kind: unsafe extern "C" fn(Session) -> c_int,
    n_words: unsafe extern "C" fn(Session) -> c_int,
    word_init: unsafe extern "C" fn(*mut RawWord),
    get_word: unsafe extern "C" fn(Session, c_int, *mut RawWord) -> c_int,
    run_batch: unsafe extern "C" fn(Mutable, *const *const f32, *const c_int, c_int, *const StrictRunParams) -> c_int,
    batch_n_results: unsafe extern "C" fn(Session) -> c_int,
    batch_status: unsafe extern "C" fn(Session, c_int) -> c_int,
    batch_full_text: unsafe extern "C" fn(Session, c_int) -> *const c_char,
    batch_detected_language: unsafe extern "C" fn(Session, c_int) -> *const c_char,
    batch_returned_timestamp_kind: unsafe extern "C" fn(Session, c_int) -> c_int,
    batch_n_words: unsafe extern "C" fn(Session, c_int) -> c_int,
    batch_get_word: unsafe extern "C" fn(Session, c_int, c_int, *mut RawWord) -> c_int,
    stream_params_init: unsafe extern "C" fn(*mut StreamParams),
    stream_update_init: unsafe extern "C" fn(*mut StreamUpdate),
    stream_text_init: unsafe extern "C" fn(*mut StreamText),
    stream_begin: unsafe extern "C" fn(Mutable, *const StrictRunParams, *const StreamParams) -> c_int,
    stream_feed: unsafe extern "C" fn(Mutable, *const f32, c_int, *mut StreamUpdate) -> c_int,
    stream_finalize: unsafe extern "C" fn(Mutable, *mut StreamUpdate) -> c_int,
    stream_get_text: unsafe extern "C" fn(Session, *mut StreamText) -> c_int,
    stream_reset: unsafe extern "C" fn(Mutable),
    parakeet_buffered_stream_ext_init: unsafe extern "C" fn(*mut BufferedExt),
}

pub(crate) enum Binding {
    Legacy(LegacyAsr),
    Selected(Box<Selected>),
}

pub(crate) enum StreamBinding {
    Legacy(LegacyStream),
    Selected(Box<Selected>, Inputs),
}

pub(crate) struct Selected {
    model: CheckedModel,
    functions: Functions,
    session: Mutable,
    languages: Vec<String>,
    vocabulary: bool,
    buffered: bool,
    streaming: bool,
    limit_ms: i64,
    active: bool,
}

impl Drop for Selected {
    fn drop(&mut self) {
        if !self.session.is_null() {
            unsafe { (self.functions.session_free)(self.session) };
        }
    }
}

impl Selected {
    fn load(engine: &EngineRef<'_>, path: &Path, device: Option<&DeviceKey>) -> Result<Box<Self>, String> {
        let functions = release_probe::verified(engine, |lib, probe| {
            Api::require_profile(probe)?;
            unsafe { Functions::resolve(lib) }
        })?;
        Self::open(super::load_selected(engine, path, device)?, functions)
    }

    fn open(model: CheckedModel, functions: Functions) -> Result<Box<Self>, String> {
        let raw = model.raw();
        let api = model.api();
        if unsafe { (api.model_roles)(raw) } & ASR == 0 {
            return Err("transcribe.cpp: model has no ASR role".into());
        }
        let mut caps = initialized!(api.capabilities_init, StrictCapabilities);
        api.check("model_get_capabilities", unsafe { (api.model_get_capabilities)(raw, &mut caps) })?;
        if caps.native_sample_rate != 16000 || caps.max_audio_ms < 0 {
            return Err(format!("transcribe.cpp: invalid ASR audio profile: {} Hz, {} ms", caps.native_sample_rate, caps.max_audio_ms));
        }
        if !(0..=65536).contains(&caps.n_languages) || (caps.n_languages > 0 && caps.languages.is_null()) {
            return Err("transcribe.cpp: invalid ASR language list".into());
        }
        let mut languages = Vec::new();
        for i in 0..caps.n_languages as usize {
            let lang = unsafe { string(*caps.languages.add(i), "language") }?;
            if lang.trim().is_empty() {
                return Err("transcribe.cpp: empty language".into());
            }
            languages.push(lang);
        }
        let arch = unsafe { string((api.model_arch_string)(raw), "architecture") }?;
        let variant = unsafe { string((api.model_variant_string)(raw), "variant") }?;
        if arch.trim().is_empty() {
            return Err("transcribe.cpp: empty architecture".into());
        }
        let vocabulary = arch == "parakeet"
            && matches!(variant.split('-').next(), Some("tdt" | "rnnt"))
            && !variant.contains("ctc")
            && unsafe { (api.model_supports)(raw, 7) };
        let buffered = caps.supports_streaming && unsafe { (api.model_accepts_ext_kind)(raw, 1, PKBS) };
        let mut selected = Box::new(Self {
            model, functions, session: null_mut(), languages, vocabulary, buffered,
            streaming: caps.supports_streaming, limit_ms: caps.max_audio_ms, active: false,
        });
        let f = &selected.functions;
        api.check("session_init", unsafe { (f.session_init)(raw, null(), &mut selected.session) })?;
        if selected.session.is_null() {
            return Err("transcribe.cpp: null ASR session".into());
        }
        let mut limits = initialized!(f.session_limits_init, Limits);
        api.check("session_get_limits", unsafe { (f.session_get_limits)(selected.session, &mut limits) })?;
        let effective = limits.effective_max_audio_ms;
        if effective < 0 {
            return Err("transcribe.cpp: negative ASR session limit".into());
        }
        if effective > 0 && (selected.limit_ms == 0 || effective < selected.limit_ms) {
            selected.limit_ms = effective;
        }
        Ok(selected)
    }

    fn inputs(&self, options: &AsrOptions, live: bool) -> Result<Inputs, String> {
        if self.active {
            return Err("transcribe.cpp: the model is busy with live recognition".into());
        }
        if live && !self.streaming {
            return Err("transcribe.cpp: streaming not supported".into());
        }
        if let Some(ctx) = options.buffered {
            if !live || !self.buffered {
                return Err("transcribe.cpp: buffered context requires a PKBS stream".into());
            }
            let sum = ctx.left_ms.checked_add(ctx.chunk_ms).and_then(|s| s.checked_add(ctx.right_ms));
            if ctx.chunk_ms == 0 || [ctx.left_ms, ctx.chunk_ms, ctx.right_ms].iter().any(|x| x % 80 != 0)
                || sum.is_none_or(|s| s > 120000)
            {
                return Err("transcribe.cpp: invalid PKBS context (80 ms frames, positive chunk, window <= 120000 ms)".into());
            }
        }
        let hint = options.language.as_deref().unwrap_or_default();
        if hint.contains('\0') {
            return Err("transcribe.cpp: NUL in language".into());
        }
        let language = language_of(&self.languages, hint)?.map(CString::new).transpose().map_err(|e| e.to_string())?;
        if !options.vocabulary.is_empty() && (live || !self.vocabulary) {
            return Err("transcribe.cpp: vocabulary requires supported offline Parakeet TDT/RNN-T".into());
        }
        i32::try_from(options.vocabulary.len()).map_err(|_| "transcribe.cpp: too many terms")?;
        let mut terms = Vec::new();
        for term in &options.vocabulary {
            if term.trim().is_empty() || term.len() > i32::MAX as usize {
                return Err("transcribe.cpp: invalid vocabulary term length".into());
            }
            terms.push(CString::new(term.as_str()).map_err(|e| format!("transcribe.cpp vocabulary: {e}"))?);
        }
        let pointers = terms.iter().map(|term| term.as_ptr()).collect();
        Ok(Inputs { language, terms, pointers, buffered: options.buffered })
    }

    fn samples(&self, pcm: &[f32]) -> Result<c_int, String> {
        let len = sample_count(pcm)?;
        if len == 0 {
            return Err("transcribe.cpp: empty ASR input".into());
        }
        if self.limit_ms > 0 && i64::from(len) > self.limit_ms.saturating_mul(16) {
            return Err(format!("transcribe.cpp: input exceeds ASR limit of {} ms", self.limit_ms));
        }
        Ok(len)
    }
}

fn sample_count(pcm: &[f32]) -> Result<c_int, String> {
    let len = c_int::try_from(pcm.len()).map_err(|_| "transcribe.cpp: too many PCM samples")?;
    if pcm.iter().any(|x| !x.is_finite()) {
        return Err("transcribe.cpp: non-finite PCM sample".into());
    }
    Ok(len)
}

pub(crate) struct Inputs {
    language: Option<CString>,
    terms: Vec<CString>,
    pointers: Vec<*const c_char>,
    buffered: Option<BufferedContext>,
}

impl Inputs {
    fn params(&self, f: &Functions) -> Result<StrictRunParams, String> {
        let mut params = initialized!(f.run_params_init, StrictRunParams);
        params.timestamps = AUTO;
        params.language = self.language.as_ref().map_or(null(), |s| s.as_ptr());
        params.n_vocabulary = self.terms.len() as i32;
        params.vocabulary = if self.terms.is_empty() { null() } else { self.pointers.as_ptr() };
        Ok(params)
    }
}

impl Selected {
    fn transcript(&self, index: Option<c_int>, samples: c_int) -> Result<Transcript, String> {
        let f = &self.functions;
        let session = self.session;
        let (full, detected, kind) = unsafe {
            match index {
                Some(i) => (
                    (f.batch_full_text)(session, i),
                    (f.batch_detected_language)(session, i),
                    (f.batch_returned_timestamp_kind)(session, i),
                ),
                None => ((f.full_text)(session), (f.detected_language)(session), (f.returned_timestamp_kind)(session)),
            }
        };
        let text = unsafe { string(full, "full_text") }?;
        let detected = unsafe { string(detected, "detected_language") }?;
        let timing = match kind {
            0 => Timing::None,
            2 => Timing::Segment,
            3 => Timing::Word,
            4 => Timing::Token,
            _ => return Err(format!("transcribe.cpp: invalid returned timestamp kind {kind}")),
        };
        let mut result = Transcript {
            text, detected_language: (!detected.is_empty()).then_some(detected), timing, words: Vec::new(),
        };
        if matches!(timing, Timing::None | Timing::Segment) {
            return Ok(result);
        }
        let count = unsafe {
            match index {
                Some(i) => (f.batch_n_words)(session, i),
                None => (f.n_words)(session),
            }
        };
        if !(0..=samples).contains(&count) {
            return Err(format!("transcribe.cpp: invalid word count {count}"));
        }
        for j in 0..count {
            let mut row = initialized!(f.word_init, RawWord);
            let status = unsafe {
                match index {
                    Some(i) => (f.batch_get_word)(session, i, j, &mut row),
                    None => (f.get_word)(session, j, &mut row),
                }
            };
            self.model.api().check("get_word", status)?;
            let word = unsafe { string(row.text, "word") }?;
            if row.t0_ms < 0 || row.t1_ms < row.t0_ms || row.t1_ms > (i64::from(samples) + 15) / 16 {
                return Err(format!("transcribe.cpp: invalid word times {}..{} ms", row.t0_ms, row.t1_ms));
            }
            if !word.trim().is_empty() {
                result.words.push(Word {
                    word: word.trim().to_owned(), start: row.t0_ms as f64 / 1000., end: row.t1_ms as f64 / 1000.,
                });
            }
        }
        Ok(result)
    }

    fn transcribe(&mut self, pcm: &[f32], options: &AsrOptions) -> Result<Transcript, String> {
        let len = self.samples(pcm)?;
        let inputs = self.inputs(options, false)?;
        let params = inputs.params(&self.functions)?;
        let status = unsafe { (self.functions.run)(self.session, pcm.as_ptr(), len, &params) };
        self.model.api().check("run", status)?;
        self.transcript(None, len)
    }

    fn batch(&mut self, pieces: &[&[f32]], options: &AsrOptions) -> Result<Vec<Result<Transcript, String>>, String> {
        let inputs = self.inputs(options, false)?;
        c_int::try_from(pieces.len()).map_err(|_| "transcribe.cpp: too many batch inputs")?;
        let mut pointers = Vec::new();
        let mut lengths = Vec::new();
        let mut slots = Vec::new();
        for piece in pieces {
            slots.push(self.samples(piece).map(|len| {
                pointers.push(piece.as_ptr());
                lengths.push(len);
                (lengths.len() as c_int - 1, len)
            }));
        }
        let api = self.model.api();
        let f = &self.functions;
        let count = lengths.len() as c_int;
        if count > 0 {
            let params = inputs.params(f)?;
            let status = unsafe { (f.run_batch)(self.session, pointers.as_ptr(), lengths.as_ptr(), count, &params) };
            if status != ABORTED {
                api.check("run_batch", status)?;
            }
            let actual = unsafe { (f.batch_n_results)(self.session) };
            if actual != count {
                return Err(format!("transcribe.cpp: expected {count} batch results, got {actual}"));
            }
        }
        Ok(slots.into_iter().map(|slot| {
            let (i, len) = slot?;
            api.check("batch_status", unsafe { (f.batch_status)(self.session, i) })?;
            self.transcript(Some(i), len)
        }).collect())
    }

    fn begin(&mut self, inputs: &Inputs) -> Result<(), String> {
        let f = &self.functions;
        let run = inputs.params(f)?;
        let mut params = initialized!(f.stream_params_init, StreamParams);
        let mut ext = MaybeUninit::<BufferedExt>::zeroed();
        if let Some(ctx) = inputs.buffered {
            const ABI_EXT: c_int = 12;
            if unsafe { (f.abi_struct_size)(ABI_EXT) } != size_of::<Ext>()
                || unsafe { (f.abi_struct_align)(ABI_EXT) } != align_of::<Ext>()
            {
                return Err("transcribe.cpp: incompatible extension header ABI".into());
            }
            unsafe { (f.parakeet_buffered_stream_ext_init)(ext.as_mut_ptr()) };
            let ext = unsafe { ext.assume_init_mut() };
            if ext.ext.size != size_of::<BufferedExt>() as u64 || ext.ext.kind != PKBS {
                return Err("transcribe.cpp: invalid PKBS extension header".into());
            }
            ext.left_ms = ctx.left_ms as i32;
            ext.chunk_ms = ctx.chunk_ms as i32;
            ext.right_ms = ctx.right_ms as i32;
            params.family = std::ptr::from_ref(ext).cast();
        }
        self.model.api().check("stream_begin", unsafe { (f.stream_begin)(self.session, &run, &params) })?;
        self.active = true;
        Ok(())
    }

    fn advance(&mut self, inputs: &Inputs, pcm: Option<&[f32]>) -> Result<String, String> {
        let len = pcm.map(sample_count).transpose()?;
        if !self.active {
            if pcm.is_none() {
                return Ok(String::new());
            }
            self.begin(inputs)?;
        }
        let f = &self.functions;
        let api = self.model.api();
        let mut update = initialized!(f.stream_update_init, StreamUpdate);
        match pcm.zip(len) {
            Some((piece, n)) if n > 0 => api.check("stream_feed", unsafe {
                (f.stream_feed)(self.session, piece.as_ptr(), n, &mut update)
            })?,
            None => api.check("stream_finalize", unsafe { (f.stream_finalize)(self.session, &mut update) })?,
            _ => {}
        }
        let mut snapshot = initialized!(f.stream_text_init, StreamText);
        api.check("stream_get_text", unsafe { (f.stream_get_text)(self.session, &mut snapshot) })?;
        let text = unsafe { string(snapshot.full_text, "stream full_text") }?;
        if text.len() as u64 != snapshot.full_text_bytes {
            return Err("transcribe.cpp: invalid stream text length".into());
        }
        Ok(text)
    }

    fn update(&mut self, inputs: &Inputs, pcm: Option<&[f32]>) -> Result<String, String> {
        let result = self.advance(inputs, pcm);
        if result.is_err() || (pcm.is_none() && self.active) {
            unsafe { (self.functions.stream_reset)(self.session) };
            self.active = false;
        }
        result
    }
}

impl TcppAsr {
    pub fn load_selected(engine: &EngineRef<'_>, model: &Path, device: Option<&DeviceKey>) -> Result<Self, String> {
        Ok(Self { binding: Binding::Selected(Selected::load(engine, model, device)?), streaming: false })
    }

    pub(crate) fn legacy(&self) -> Result<&LegacyAsr, String> {
        match &self.binding {
            Binding::Legacy(asr) => Ok(asr),
            Binding::Selected(_) => Err("transcribe.cpp: selected model requires new_selected".into()),
        }
    }

    fn selected(&mut self) -> Result<&mut Selected, String> {
        self.busy()?;
        match &mut self.binding {
            Binding::Legacy(_) => Err("transcribe.cpp: full transcription requires load_selected".into()),
            Binding::Selected(asr) => Ok(asr),
        }
    }

    pub fn actual_device(&self) -> Option<&DeviceInfo> {
        match &self.binding {
            Binding::Legacy(_) => None,
            Binding::Selected(asr) => Some(&asr.model.device),
        }
    }

    pub fn actual_backend(&self) -> &str {
        match &self.binding {
            Binding::Legacy(_) => "",
            Binding::Selected(asr) => &asr.model.backend,
        }
    }

    pub fn transcribe(&mut self, pcm: &[f32], options: &AsrOptions) -> Result<Transcript, String> {
        self.selected()?.transcribe(pcm, options)
    }

    pub fn transcribe_batch(&mut self, pieces: &[&[f32]], options: &AsrOptions) -> Result<Vec<Result<Transcript, String>>, String> {
        self.selected()?.batch(pieces, options)
    }

    pub fn words(&mut self, pcm: &[f32], lang: &str) -> Result<Vec<Word>, String> {
        self.busy()?;
        match &mut self.binding {
            Binding::Legacy(asr) => asr.words(pcm, lang),
            Binding::Selected(asr) => {
                let options = AsrOptions { language: Some(lang.into()), ..Default::default() };
                Ok(asr.transcribe(pcm, &options)?.words)
            }
        }
    }

    pub fn words_batch(&mut self, pieces: &[&[f32]], lang: &str) -> Result<Vec<Result<Vec<Word>, String>>, String> {
        self.busy()?;
        match &mut self.binding {
            Binding::Legacy(asr) => asr.words_batch(pieces, lang),
            Binding::Selected(asr) => {
                let options = AsrOptions { language: Some(lang.into()), ..Default::default() };
                Ok(asr.batch(pieces, &options)?.into_iter().map(|item| item.map(|t| t.words)).collect())
            }
        }
    }
}

impl TcppStream {
    pub fn new_selected(
        engine: &EngineRef<'_>, model: &Path, device: Option<&DeviceKey>, options: &AsrOptions,
    ) -> Result<Self, String> {
        Self::from_selected(Selected::load(engine, model, device)?, options)
    }

    fn from_selected(asr: Box<Selected>, options: &AsrOptions) -> Result<Self, String> {
        let inputs = asr.inputs(options, true)?;
        Ok(Self { binding: StreamBinding::Selected(asr, inputs) })
    }

    pub fn actual_device(&self) -> Option<&DeviceInfo> {
        match &self.binding {
            StreamBinding::Legacy(_) => None,
            StreamBinding::Selected(asr, _) => Some(&asr.model.device),
        }
    }

    pub fn actual_backend(&self) -> &str {
        match &self.binding {
            StreamBinding::Legacy(_) => "",
            StreamBinding::Selected(asr, _) => &asr.model.backend,
        }
    }

    pub fn feed(&mut self, pcm: &[f32]) -> Result<String, String> {
        match &mut self.binding {
            StreamBinding::Legacy(stream) => stream.feed(pcm),
            StreamBinding::Selected(asr, inputs) => asr.update(inputs, Some(pcm)),
        }
    }

    pub fn finish(&mut self) -> Result<String, String> {
        match &mut self.binding {
            StreamBinding::Legacy(stream) => stream.finish(),
            StreamBinding::Selected(asr, inputs) => asr.update(inputs, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::ffi::CStr;

    #[derive(Default, Copy, Clone)]
    struct Calls {
        sessions: usize,
        released: usize,
        order: u32,
        runs: usize,
        batches: usize,
        results: usize,
        words: usize,
        begins: usize,
        feeds: usize,
        resets: usize,
        terms: bool,
        auto: bool,
        hint: bool,
        pkbs: bool,
    }

    thread_local! {
        static CALLS: Cell<Calls> = Cell::new(Calls::default());
        static MODE: Cell<&'static str> = const { Cell::new("") };
        static LANGS: [*const c_char; 2] = [c"en".as_ptr(), c"ru-RU".as_ptr()];
    }

    fn record(change: impl FnOnce(&mut Calls)) {
        let mut calls = CALLS.get();
        change(&mut calls);
        CALLS.set(calls);
    }

    macro_rules! init {
        ($name:ident, $ty:ty) => {
            pub(super) unsafe extern "C" fn $name(out: *mut $ty) {
                unsafe { (*out).struct_size = size_of::<$ty>() as u64 };
            }
        };
    }

    init!(run_params_init, StrictRunParams);
    init!(word_init, RawWord);
    init!(session_limits_init, Limits);
    init!(stream_params_init, StreamParams);
    init!(stream_update_init, StreamUpdate);
    init!(stream_text_init, StreamText);

    pub(super) unsafe extern "C" fn abi_struct_size(id: c_int) -> usize {
        if id == 12 { 16 } else { 0 }
    }
    pub(super) unsafe extern "C" fn abi_struct_align(id: c_int) -> usize {
        if id == 12 { 8 } else { 0 }
    }

    unsafe extern "C" fn arch(_: *const RawModel) -> *const c_char {
        match MODE.get() {
            "gigaam" => c"gigaam",
            "cohere" => c"cohere_v2",
            _ => c"parakeet",
        }.as_ptr()
    }

    unsafe extern "C" fn variant(_: *const RawModel) -> *const c_char {
        match MODE.get() {
            "ctc" => c"ctc-0.6b",
            "rnnt" => c"rnnt-0.6b",
            "unified" => c"nemotron-labs-unified-asr-0.6b",
            _ => c"tdt-0.6b-v2",
        }.as_ptr()
    }

    unsafe extern "C" fn caps(_: *const RawModel, out: *mut StrictCapabilities) -> c_int {
        let caps = unsafe { &mut *out };
        caps.native_sample_rate = 16000;
        caps.supports_streaming = MODE.get() != "cohere";
        caps.supports_language_detect = true;
        caps.languages = LANGS.with(|languages| languages.as_ptr());
        caps.n_languages = if MODE.get() == "cohere" { 1 } else { 2 };
        0
    }

    unsafe extern "C" fn accepts(_: *const RawModel, slot: c_int, kind: u32) -> bool {
        slot == 1 && kind == if MODE.get() == "unified" { PKBS } else { 0x54534B50 }
    }

    unsafe extern "C" fn supports(_: *const RawModel, feature: c_int) -> bool {
        feature == 7 && MODE.get() != "unsupported"
    }

    unsafe extern "C" fn free_model(_: *mut RawModel) {
        record(|c| c.order = c.order * 10 + 2);
    }

    pub(super) unsafe extern "C" fn session_init(_: *mut RawModel, _: *const c_void, out: *mut Mutable) -> c_int {
        record(|c| c.sessions += 1);
        if MODE.get() != "null" {
            unsafe { *out = std::ptr::dangling_mut() };
        }
        if MODE.get() == "init failure" { 5 } else { 0 }
    }

    pub(super) unsafe extern "C" fn session_free(_: Mutable) {
        record(|c| {
            c.released += 1;
            c.order = c.order * 10 + 1;
        });
    }

    pub(super) unsafe extern "C" fn session_get_limits(_: Session, out: *mut Limits) -> c_int {
        unsafe { (*out).effective_max_audio_ms = 1000 };
        0
    }

    unsafe fn inspect(params: *const StrictRunParams) -> c_int {
        let p = unsafe { &*params };
        if p.timestamps != AUTO || !p.prompt.is_null() || p.transcript_style != 0 {
            return 5;
        }
        let hint = !p.language.is_null() && unsafe { CStr::from_ptr(p.language) } == c"ru-RU";
        let terms = match p.n_vocabulary {
            0 if p.vocabulary.is_null() => false,
            3 if !p.vocabulary.is_null() => {
                for (i, term) in [c"ёж", c"Dub Studio", c"ёж"].iter().enumerate() {
                    let ptr = unsafe { *p.vocabulary.add(i) };
                    if ptr.is_null() || unsafe { CStr::from_ptr(ptr) } != *term {
                        return 5;
                    }
                }
                true
            }
            _ => return 5,
        };
        record(|c| {
            c.terms = terms;
            c.auto = p.language.is_null();
            c.hint = hint;
        });
        0
    }

    pub(super) unsafe extern "C" fn run(_: Mutable, _: *const f32, _: c_int, p: *const StrictRunParams) -> c_int {
        record(|c| c.runs += 1);
        unsafe { inspect(p) }
    }

    pub(super) unsafe extern "C" fn full_text(_: Session) -> *const c_char { c"Привет, мир!".as_ptr() }
    pub(super) unsafe extern "C" fn detected_language(_: Session) -> *const c_char { c"".as_ptr() }
    pub(super) unsafe extern "C" fn returned_timestamp_kind(_: Session) -> c_int {
        match MODE.get() {
            "gigaam" => 0,
            "segment" => 2,
            _ => 3,
        }
    }
    pub(super) unsafe extern "C" fn n_words(_: Session) -> c_int {
        record(|c| c.words += 1);
        1
    }
    pub(super) unsafe extern "C" fn get_word(_: Session, _: c_int, out: *mut RawWord) -> c_int {
        unsafe {
            (*out).text = c"Привет".as_ptr();
            (*out).t0_ms = 10;
            (*out).t1_ms = 50;
        }
        0
    }

    pub(super) unsafe extern "C" fn run_batch(
        _: Mutable, _: *const *const f32, _: *const c_int, n: c_int, p: *const StrictRunParams,
    ) -> c_int {
        record(|c| c.batches += 1);
        if n != 3 || unsafe { inspect(p) } != 0 {
            return 5;
        }
        match MODE.get() {
            "failure" => 9,
            "abort" => ABORTED,
            _ => 0,
        }
    }
    pub(super) unsafe extern "C" fn batch_n_results(_: Session) -> c_int {
        record(|c| c.results += 1);
        if MODE.get() == "short" { 2 } else { 3 }
    }
    pub(super) unsafe extern "C" fn batch_status(_: Session, i: c_int) -> c_int {
        match (i, MODE.get()) {
            (1, "abort") => ABORTED,
            (1, _) => 4,
            _ => 0,
        }
    }
    pub(super) unsafe extern "C" fn batch_full_text(_: Session, i: c_int) -> *const c_char {
        if i == 0 { c"first!" } else { c"last." }.as_ptr()
    }
    pub(super) unsafe extern "C" fn batch_detected_language(_: Session, i: c_int) -> *const c_char {
        if i == 0 { c"" } else { c"en" }.as_ptr()
    }
    pub(super) unsafe extern "C" fn batch_returned_timestamp_kind(_: Session, i: c_int) -> c_int {
        if i == 0 { 2 } else { 4 }
    }
    pub(super) unsafe extern "C" fn batch_n_words(_: Session, i: c_int) -> c_int {
        if i == 2 { 1 } else { -1 }
    }
    pub(super) unsafe extern "C" fn batch_get_word(_: Session, i: c_int, j: c_int, out: *mut RawWord) -> c_int {
        if (i, j) != (2, 0) { return 5; }
        unsafe {
            (*out).text = c"last".as_ptr();
            (*out).t1_ms = 20;
        }
        0
    }

    pub(super) unsafe extern "C" fn parakeet_buffered_stream_ext_init(out: *mut BufferedExt) {
        unsafe { (*out).ext = Ext { size: 32, kind: PKBS } };
    }
    pub(super) unsafe extern "C" fn stream_begin(_: Mutable, run: *const StrictRunParams, params: *const StreamParams) -> c_int {
        if unsafe { inspect(run) } != 0 { return 5; }
        let family = unsafe { (*params).family };
        let pkbs = !family.is_null() && unsafe {
            let ext = &*family.cast::<BufferedExt>();
            ext.ext.kind == PKBS && ext.ext.size == 32 && (ext.left_ms, ext.chunk_ms, ext.right_ms) == (5600, 1040, 1040)
        };
        record(|c| {
            c.begins += 1;
            c.pkbs = pkbs;
        });
        0
    }
    pub(super) unsafe extern "C" fn stream_feed(_: Mutable, _: *const f32, _: c_int, _: *mut StreamUpdate) -> c_int {
        record(|c| c.feeds += 1);
        if CALLS.get().hint && MODE.get() != "abort" { 0 } else { ABORTED }
    }
    pub(super) unsafe extern "C" fn stream_finalize(_: Mutable, _: *mut StreamUpdate) -> c_int { 0 }
    pub(super) unsafe extern "C" fn stream_get_text(_: Session, out: *mut StreamText) -> c_int {
        unsafe {
            (*out).full_text = c"live".as_ptr();
            (*out).full_text_bytes = 4;
        }
        0
    }
    pub(super) unsafe extern "C" fn stream_reset(_: Mutable) { record(|c| c.resets += 1); }

    fn open(mode: &'static str) -> Result<Box<Selected>, String> {
        CALLS.set(Calls::default());
        MODE.set(mode);
        let mut api = Api::fixture();
        api.model_arch_string = arch;
        api.model_variant_string = variant;
        api.model_free = free_model;
        api.model_get_capabilities = caps;
        api.model_accepts_ext_kind = accepts;
        api.model_supports = supports;
        Selected::open(api.selected(Path::new("fixture"), None)?, Functions::fixture())
    }

    fn offline(mode: &'static str) -> TcppAsr {
        TcppAsr { binding: Binding::Selected(open(mode).unwrap()), streaming: false }
    }

    const PCM: &[f32] = &[0.; 1600];
    const CONTEXT: BufferedContext = BufferedContext { left_ms: 5600, chunk_ms: 1040, right_ms: 1040 };

    #[test]
    fn gigaam_and_segment_keep_text_without_words_or_invented_language() {
        for (mode, timing) in [("gigaam", Timing::None), ("segment", Timing::Segment)] {
            let mut asr = offline(mode);
            let result = asr.transcribe(PCM, &AsrOptions { language: Some("auto".into()), ..Default::default() }).unwrap();
            assert_eq!(result.text, "Привет, мир!");
            assert_eq!(result.timing, timing);
            assert_eq!(result.detected_language, None);
            assert!(result.words.is_empty() && CALLS.get().auto);
            assert_eq!(CALLS.get().words, 0);
        }
    }

    #[test]
    fn cohere_rejects_ru_live_and_excess_audio_before_run() {
        let mut asr = offline("cohere");
        let ru = AsrOptions { language: Some("ru".into()), ..Default::default() };
        assert!(asr.transcribe(PCM, &ru).is_err());
        assert!(asr.transcribe(&[0.; 16001], &Default::default()).is_err());
        assert_eq!(CALLS.get().runs, 0);
        assert!(TcppStream::from_selected(open("cohere").unwrap(), &Default::default()).is_err());
        assert_eq!(CALLS.get().begins, 0);
    }

    #[test]
    fn batch_indexes_partial_errors_abort_and_whole_call_failure() {
        for mode in ["cohere", "abort", "failure", "short"] {
            let mut asr = offline(mode);
            let result = asr.transcribe_batch(&[PCM, PCM, PCM], &Default::default());
            if mode == "failure" || mode == "short" {
                assert!(result.is_err());
                assert_eq!(CALLS.get().results, usize::from(mode == "short"));
                continue;
            }
            let [first, error, last]: [_; 3] = result.unwrap().try_into().unwrap();
            let first = first.unwrap();
            assert_eq!(first.text, "first!");
            assert!(first.words.is_empty() && first.detected_language.is_none());
            assert!(error.unwrap_err().contains(if mode == "abort" { "13" } else { "4" }));
            let last = last.unwrap();
            assert_eq!(last.text, "last.");
            assert_eq!(last.detected_language.as_deref(), Some("en"));
            assert_eq!(last.timing, Timing::Token);
            assert_eq!(last.words[0].word, "last");
            assert_eq!(last.words[0].end, 0.02);
        }
    }

    #[test]
    fn ordered_utf8_terms_shared_by_batch_but_not_ctc_or_live() {
        let options = AsrOptions {
            vocabulary: vec!["ёж".into(), "Dub Studio".into(), "ёж".into()],
            ..Default::default()
        };
        for mode in ["tdt", "rnnt"] {
            let mut asr = offline(mode);
            assert_eq!(asr.transcribe(PCM, &options).unwrap().words[0].start, 0.01);
            assert!(CALLS.get().terms);
            assert!(asr.words(PCM, "auto").is_ok());
            assert!(!CALLS.get().terms);
            assert!(asr.transcribe_batch(&[PCM; 3], &options).is_ok());
            assert!(CALLS.get().terms);
            assert!(asr.words_batch(&[PCM; 3], "auto").is_ok());
            assert!(!CALLS.get().terms);
        }
        for mode in ["ctc", "unsupported", "cohere"] {
            let mut asr = offline(mode);
            assert!(asr.transcribe(PCM, &options).is_err());
            assert!(asr.transcribe_batch(&[PCM; 3], &options).is_err());
            assert_eq!((CALLS.get().runs, CALLS.get().batches), (0, 0));
        }
        assert!(TcppStream::from_selected(open("tdt").unwrap(), &options).is_err());
        assert_eq!(CALLS.get().begins, 0);
        let mut asr = offline("tdt");
        for term in [" ", "a\0b"] {
            let bad = AsrOptions { vocabulary: vec![term.into()], ..Default::default() };
            assert!(asr.transcribe(PCM, &bad).is_err());
        }
        assert_eq!(CALLS.get().runs, 0);
    }

    #[test]
    fn unified_deferred_hint_pkbs_busy_and_reset() {
        let options = AsrOptions { language: Some("ru".into()), buffered: Some(CONTEXT), ..Default::default() };
        let mut stream = TcppStream::from_selected(open("unified").unwrap(), &options).unwrap();
        drop(options);
        assert_eq!(stream.actual_backend(), "cpu");
        assert_eq!(stream.actual_device().unwrap().key.kind, "cpu");
        assert_eq!(CALLS.get().begins, 0);
        assert_eq!(stream.feed(PCM).unwrap(), "live");
        assert_eq!(stream.feed(PCM).unwrap(), "live");
        let calls = CALLS.get();
        assert!(calls.hint && calls.pkbs);
        assert_eq!((calls.begins, calls.feeds), (1, 2));
        let StreamBinding::Selected(asr, _) = &mut stream.binding else { panic!() };
        assert!(asr.transcribe(PCM, &Default::default()).unwrap_err().contains("busy"));
        assert_eq!(stream.finish().unwrap(), "live");
        assert_eq!(stream.finish().unwrap(), "");
        MODE.set("abort");
        assert!(stream.feed(PCM).is_err());
        MODE.set("unified");
        assert_eq!(stream.feed(PCM).unwrap(), "live");
        assert_eq!((CALLS.get().begins, CALLS.get().resets), (3, 2));
        drop(stream);
        assert_eq!(CALLS.get().order, 12);
    }

    #[test]
    fn pkst_offline_and_invalid_windows_refused() {
        let mut options = AsrOptions { buffered: Some(CONTEXT), ..Default::default() };
        assert!(TcppStream::from_selected(open("pkst").unwrap(), &options).is_err());
        let mut asr = offline("unified");
        assert!(asr.transcribe(PCM, &options).is_err());
        assert!(asr.transcribe_batch(&[PCM; 3], &options).is_err());
        for ctx in [
            BufferedContext { chunk_ms: 0, ..CONTEXT },
            BufferedContext { right_ms: 13, ..CONTEXT },
            BufferedContext { left_ms: u32::MAX - 15, ..CONTEXT },
            BufferedContext { left_ms: 120000, ..CONTEXT },
        ] {
            options.buffered = Some(ctx);
            assert!(TcppStream::from_selected(open("unified").unwrap(), &options).is_err());
            assert_eq!(CALLS.get().begins, 0);
        }
    }

    #[test]
    fn release_session_before_model_even_on_init_failure() {
        assert!(open("null").is_err());
        assert_eq!(CALLS.get().order, 2);
        assert!(open("init failure").is_err());
        assert_eq!(CALLS.get().order, 12);
        let mut asr = offline("tdt");
        assert_eq!(asr.actual_backend(), "cpu");
        assert_eq!(asr.actual_device().unwrap().key.kind, "cpu");
        asr.streaming = true;
        assert!(asr.words(PCM, "en").is_err());
        assert!(asr.transcribe_batch(&[PCM; 3], &Default::default()).is_err());
        drop(asr);
        let calls = CALLS.get();
        assert_eq!((calls.sessions, calls.released, calls.order), (1, 1, 12));
    }
}
