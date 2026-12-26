use drama::{DramaEngine, DramaError, Params};
use libloading::Library;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[repr(C)]
#[derive(Debug, Default, PartialEq)]
struct Stats {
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

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove mock library directory");
    }
}

struct Fixture {
    library: Library,
    dll: PathBuf,
    // Fields drop in declaration order: unload the DLL before removing its directory.
    _dir: TempDir,
}

impl Fixture {
    fn build(variant: &str, flags: &[&str]) -> Self {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let name = format!("drama_{variant}_{}_{nonce}", std::process::id());
        let path = std::path::absolute(env::temp_dir().join(&name)).unwrap();
        fs::create_dir(&path).expect("create private mock library directory");
        let dir = TempDir(path);
        let dll = dir.0.join(format!("{}{}{}", env::consts::DLL_PREFIX, name, env::consts::DLL_SUFFIX));
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/native_fixture/mock.rs");
        let mut rustc = Command::new("rustc");
        rustc.current_dir(&dir.0).args(["--edition=2021", "--crate-type=cdylib"]);
        for flag in flags {
            rustc.arg("--cfg").arg(flag);
        }
        let output = rustc.arg(source).arg("-o").arg(&dll).output().expect("run rustc");
        assert!(output.status.success(), "rustc: {}", String::from_utf8_lossy(&output.stderr));
        let library = unsafe { Library::new(&dll) }.expect("open mock library");
        Self { library, dll, _dir: dir }
    }

    fn stats(&self) -> Stats {
        unsafe { self.library.get::<unsafe extern "C" fn() -> Stats>(b"mock_stats\0").unwrap()() }
    }

    fn load(&self, model: &str, limit: u32, ipa: Option<bool>) -> Result<DramaEngine, DramaError> {
        DramaEngine::load_limited_with_ipa(&self.dll, &[], Path::new(model), 1234, limit, ipa)
    }
}

fn speak(engine: &DramaEngine) -> Result<Vec<f32>, DramaError> {
    engine.speak("слово [ˈslovə]", Path::new("ref.wav"), "эталон", &Params::default())
}

#[test]
fn legacy_load_only() {
    let fixture = Fixture::build("legacy", &[]);
    let model = Path::new("model");
    for mode in [false, true] {
        assert!(matches!(fixture.load("model", 0, Some(mode)),
            Err(DramaError::Load(msg)) if msg.contains("drama_set_ru_ipa_compat")));
    }
    assert!(matches!(DramaEngine::load_limited(&fixture.dll, &[], model, 2048, 1),
        Err(DramaError::Load(msg)) if msg.contains("drama_load_ex")));
    assert_eq!(fixture.stats(), Stats::default());

    let engine = DramaEngine::load(&fixture.dll, &[], model, 2048).unwrap();
    assert_eq!(engine.ipa_mode(), None);
    assert_eq!(engine.version(), "mock");
    assert_eq!(engine.sample_rate(), 24000);
    assert_eq!(engine.experts().unwrap(), None);
    assert!(!engine.supports_streaming());
    let stream = engine.speak_stream("text", Path::new("ref.wav"), "ref", &Params::default(), &|_| {});
    assert!(matches!(stream, Err(DramaError::Engine(msg)) if msg.contains("drama_speak_stream")));
    assert_eq!(speak(&engine).unwrap(), [-1.0]);
    drop(engine);
    let limited = DramaEngine::load_limited(&fixture.dll, &[], model, 1024, 0).unwrap();
    assert_eq!(speak(&limited).unwrap(), [-1.0]);
    drop(limited);
    assert_eq!(fixture.stats(), Stats {
        loads: 2, max_len: 1024, prefill: 512, speaks: 2, frees: 2, audio_frees: 2,
        ..Stats::default()
    });
}

#[test]
fn legacy_load_ex() {
    let fixture = Fixture::build("extended", &["load_ex"]);
    for mode in [false, true] {
        assert!(matches!(fixture.load("model", 4096, Some(mode)),
            Err(DramaError::Load(msg)) if msg.contains("drama_set_ru_ipa_compat")));
    }
    assert_eq!(fixture.stats(), Stats::default());
    let model = Path::new("model");
    drop(DramaEngine::load(&fixture.dll, &[], model, 2048).unwrap());
    assert_eq!(fixture.stats(), Stats {
        loads_ex: 1, max_len: 2048, prefill: 512, frees: 1, ..Stats::default()
    });
    let engine = DramaEngine::load_limited(&fixture.dll, &[], model, 3072, 4096).unwrap();
    assert_eq!(engine.ipa_mode(), None);
    assert_eq!(speak(&engine).unwrap(), [-1.0]);
    drop(engine);
    assert_eq!(fixture.stats(), Stats {
        loads_ex: 2, max_len: 3072, prefill: 512, limit: 4096, speaks: 1, frees: 2,
        audio_frees: 1, ..Stats::default()
    });
}

#[test]
fn ipa_without_load_ex() {
    let fixture = Fixture::build("basic_ipa", &["ipa"]);
    assert!(matches!(fixture.load("model", 1, Some(true)),
        Err(DramaError::Load(msg)) if msg.contains("drama_load_ex")));
    for mode in [None, Some(false)] {
        assert!(matches!(fixture.load("bad\0dir", 0, mode),
            Err(DramaError::Engine(msg)) if msg.contains("model_dir contains NUL")));
    }
    assert_eq!(fixture.stats(), Stats::default());
    let engine = fixture.load("model", 0, Some(false)).unwrap();
    assert_eq!(speak(&engine).unwrap(), [0.0]);
    drop(engine);
    assert_eq!(fixture.stats(), Stats {
        loads: 1, max_len: 1234, prefill: 512, setters: 1, speaks: 1, frees: 1,
        audio_frees: 1, ..Stats::default()
    });
}

#[test]
fn load_and_setter_failures() {
    let fixture = Fixture::build("failure", &["ipa", "load_ex"]);
    for mode in [None, Some(true)] {
        assert!(matches!(fixture.load("null", 3000, mode),
            Err(DramaError::Engine(msg)) if msg.contains("mock load failed")));
    }
    assert_eq!(fixture.stats(), Stats {
        loads_ex: 2, max_len: 1234, prefill: 512, limit: 3000, ..Stats::default()
    });
    let live = fixture.load("model", 3000, Some(true)).unwrap();
    assert!(matches!(fixture.load("reject", 3000, Some(false)),
        Err(DramaError::Engine(msg)) if msg.contains("drama_set_ru_ipa_compat")
            && msg.contains("mock setter rejected mode")));
    assert_eq!(fixture.stats(), Stats {
        loads_ex: 4, max_len: 1234, prefill: 512, limit: 3000, setters: 2, frees: 1,
        ..Stats::default()
    });
    assert_eq!(speak(&live).unwrap(), [1.0]);
    drop(live);
    assert_eq!(fixture.stats(), Stats {
        loads_ex: 4, max_len: 1234, prefill: 512, limit: 3000, setters: 2,
        speaks: 1, frees: 2, audio_frees: 1, ..Stats::default()
    });
}

#[test]
fn ipa_per_handle() {
    let fixture = Fixture::build("modern", &["ipa", "load_ex", "stream"]);
    let plain = DramaEngine::load_limited(&fixture.dll, &[], Path::new("model"), 1024, 512).unwrap();
    assert_eq!(plain.ipa_mode(), None);
    assert_eq!(fixture.stats().setters, 0);
    let native = fixture.load("model", 1024, Some(false)).unwrap();
    assert_eq!(native.ipa_mode(), Some(false));
    assert_eq!(fixture.stats().setters, 1);
    let compat = fixture.load("model", 2048, Some(true)).unwrap();
    assert_eq!(compat.ipa_mode(), Some(true));
    let initial = Stats {
        loads_ex: 3, max_len: 1234, prefill: 512, limit: 2048, setters: 2,
        ..Stats::default()
    };
    assert_eq!(fixture.stats(), initial);
    let chunks = Mutex::new(Vec::new());
    let audio = compat.speak_stream(
        "слово [ˈslovə]", Path::new("ref.wav"), "эталон", &Params::default(),
        &|samples| chunks.lock().unwrap().extend_from_slice(samples),
    ).unwrap();
    assert_eq!(audio, [1.0]);
    assert_eq!(chunks.into_inner().unwrap(), audio);
    assert_eq!(speak(&native).unwrap(), [0.0]);
    assert_eq!(speak(&plain).unwrap(), [-1.0]);
    native.cancel();
    assert_eq!(speak(&compat).unwrap(), [1.0]);
    assert!(matches!(speak(&native), Err(DramaError::Cancelled)));
    assert_eq!(fixture.stats().audio_frees, 4);
    assert_eq!(speak(&native).unwrap(), [0.0]);
    let error = compat.speak("bad", Path::new("ref.wav"), "эталон", &Params::default());
    assert!(matches!(error, Err(DramaError::Engine(msg)) if msg.contains("unexpected speech input")));
    assert_eq!(speak(&compat).unwrap(), [1.0]);
    drop((plain, native, compat));
    assert_eq!(fixture.stats(), Stats { speaks: 8, frees: 3, audio_frees: 6, ..initial });
}
