use std::cell::Cell;
use std::ffi::{c_char, c_void, CStr};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stats {
    loads: u32,
    loads_ex: u32,
    max_len: u32,
    prefill: u32,
    limit: u32,
    setters: u32,
    speaks: u32,
    frees: u32,
    audio_frees: u32,
}

static STATS: Mutex<Stats> = Mutex::new(Stats {
    loads: 0, loads_ex: 0, max_len: 0, prefill: 0, limit: 0,
    setters: 0, speaks: 0, frees: 0, audio_frees: 0,
});

#[no_mangle]
pub extern "C" fn mock_stats() -> Stats {
    *STATS.lock().unwrap()
}

thread_local! {
    static ERROR: Cell<&'static CStr> = const { Cell::new(c"no error") };
}

#[no_mangle]
pub extern "C" fn drama_last_error() -> *const c_char {
    ERROR.get().as_ptr()
}

#[no_mangle]
pub extern "C" fn drama_version() -> *const c_char {
    c"mock".as_ptr()
}

#[no_mangle]
pub extern "C" fn drama_sample_rate() -> u32 {
    24000
}

pub struct Handle {
    mode: i32,
    reject: bool,
    cancelled: AtomicBool,
}

unsafe fn load(dir: *const c_char, max_len: u32, prefill: u32, limit: Option<u32>) -> *mut Handle {
    let mut stats = STATS.lock().unwrap();
    stats.max_len = max_len;
    stats.prefill = prefill;
    if let Some(limit) = limit {
        stats.loads_ex += 1;
        stats.limit = limit;
    } else {
        stats.loads += 1;
    }
    let model = CStr::from_ptr(dir);
    if model == c"null" {
        ERROR.set(c"mock load failed");
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(Handle {
        mode: -1,
        reject: model == c"reject",
        cancelled: AtomicBool::new(false),
    }))
}

#[no_mangle]
pub unsafe extern "C" fn drama_load(dir: *const c_char, max_len: u32, prefill: u32) -> *mut Handle {
    load(dir, max_len, prefill, None)
}

#[cfg(load_ex)]
#[no_mangle]
pub unsafe extern "C" fn drama_load_ex(
    dir: *const c_char, max_len: u32, prefill: u32, limit: u32,
) -> *mut Handle {
    load(dir, max_len, prefill, Some(limit))
}

#[cfg(ipa)]
#[no_mangle]
pub unsafe extern "C" fn drama_set_ru_ipa_compat(engine: *mut Handle, enabled: i32) -> i32 {
    STATS.lock().unwrap().setters += 1;
    if engine.is_null() || (*engine).reject {
        ERROR.set(c"mock setter rejected mode");
        return 2;
    }
    (*engine).mode = enabled;
    0
}

#[no_mangle]
pub unsafe extern "C" fn drama_free(engine: *mut Handle) {
    STATS.lock().unwrap().frees += 1;
    ERROR.set(c"overwritten by free");
    if !engine.is_null() {
        drop(Box::from_raw(engine));
    }
}

#[no_mangle]
pub unsafe extern "C" fn drama_cancel(engine: *mut Handle) {
    (*engine).cancelled.store(true, Ordering::SeqCst);
}

#[no_mangle]
pub unsafe extern "C" fn drama_speak(
    engine: *mut Handle,
    text: *const c_char,
    wav: *const c_char,
    transcript: *const c_char,
    _params: *const c_void,
    audio: *mut *mut f32,
    len: *mut usize,
) -> i32 {
    STATS.lock().unwrap().speaks += 1;
    if (*engine).cancelled.swap(false, Ordering::SeqCst) {
        return 2;
    }
    if CStr::from_ptr(text) != c"слово [ˈslovə]"
        || CStr::from_ptr(wav) != c"ref.wav"
        || CStr::from_ptr(transcript) != c"эталон"
    {
        ERROR.set(c"unexpected speech input");
        return 1;
    }
    *audio = Box::into_raw(Box::new((*engine).mode as f32));
    *len = 1;
    0
}

#[cfg(stream)]
#[no_mangle]
pub unsafe extern "C" fn drama_speak_stream(
    engine: *mut Handle,
    text: *const c_char,
    wav: *const c_char,
    transcript: *const c_char,
    params: *const c_void,
    chunk: unsafe extern "C" fn(*const f32, usize, *mut c_void),
    user: *mut c_void,
    audio: *mut *mut f32,
    len: *mut usize,
) -> i32 {
    let code = drama_speak(engine, text, wav, transcript, params, audio, len);
    if code == 0 {
        chunk(*audio, *len, user);
    }
    code
}

#[no_mangle]
pub unsafe extern "C" fn drama_free_audio(audio: *mut f32, _len: usize) {
    STATS.lock().unwrap().audio_frees += 1;
    drop(Box::from_raw(audio));
}
