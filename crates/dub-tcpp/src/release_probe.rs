use super::{open, release_abi as abi, text, Api, Build, Library, LIBRARY, OWN_GGML};
use std::collections::BTreeMap;
use std::ffi::c_int;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseProbe {
    pub version: String,
    pub commit: String,
    pub source_sha: String,
    pub build: Build,
    pub metadata_only: bool,
    pub device: bool,
    pub turn: bool,
    pub diar: bool,
}

#[cfg_attr(not(test), allow(dead_code, reason = "Awaiting verified package coordinates"))]
enum Generation {
    Legacy { commit: &'static str },
    Current(fn() -> abi::Contract),
}

struct Release {
    source: &'static str,
    os: &'static str,
    arch: &'static str,
    build: Build,
    version: &'static str,
    generation: Generation,
    members: &'static [(&'static str, u64)],
}

// UP verifies the container and member hashes before probing. A header or a dev
// build alone cannot bind any source revision to a distributed package.
const RELEASES: &[Release] = &[];

fn select<'a>(rows: &'a [Release], os: &str, arch: &str, build: Build, source: &str) -> Result<&'a Release, String> {
    if !abi::full_sha(source) {
        return Err("transcribe.cpp: invalid full source SHA".into());
    }
    rows.iter().find(|r| (r.source, r.os, r.arch, r.build) == (source, os, arch, build))
        .ok_or_else(|| format!("transcribe.cpp: unverified_release {source} {os}/{arch} {build:?}"))
}

#[derive(Clone, Copy)]
enum Request<'a> {
    Stable,
    Probe(&'a Release),
}

#[derive(Debug, PartialEq, Eq)]
struct Stamp {
    resolved: PathBuf,
    size: u64,
    modified: SystemTime,
}

#[derive(Debug, PartialEq, Eq)]
struct Key {
    dir: PathBuf,
    build: Option<Build>,
    source: Option<&'static str>,
    files: BTreeMap<String, Stamp>,
}

fn snapshot(dir: &Path, request: Request, library: &str) -> Result<Key, String> {
    let dir = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
    let (build, source, members) = match request {
        Request::Stable => (Build::ALL.into_iter().find(|b| dir.ends_with(b.dir())), None, None),
        Request::Probe(row) => (Some(row.build), Some(row.source), Some(row.members)),
    };
    let mut files = BTreeMap::new();
    let io_error = |e| format!("transcribe.cpp {}: {e}", dir.display());
    for item in fs::read_dir(&dir).map_err(io_error)? {
        let item = item.map_err(io_error)?;
        let name = item.file_name().into_string().map_err(|_| "transcribe.cpp: invalid member name")?;
        let lower = name.to_ascii_lowercase();
        let expected = members.and_then(|list| list.iter().find(|(n, _)| *n == name));
        if expected.is_none() {
            if !lower.ends_with(".dll") && !lower.ends_with(".dylib") && !lower.ends_with(".so") && !lower.contains(".so.") {
                continue;
            }
            if members.is_some() {
                return Err(format!("transcribe.cpp: unexpected member {name}"));
            }
        }
        let path = item.path();
        let resolved = path.canonicalize().map_err(io_error)?;
        if resolved.parent() != Some(dir.as_path()) {
            return Err(format!("transcribe.cpp: external member {name}"));
        }
        let meta = fs::metadata(&path).map_err(io_error)?;
        if !meta.is_file() || expected.is_some_and(|(_, bytes)| meta.len() != *bytes) {
            return Err(format!("transcribe.cpp: invalid member {name}"));
        }
        files.insert(name, Stamp { resolved, size: meta.len(), modified: meta.modified().map_err(io_error)? });
    }
    let require = |name: &str| files.get(name).ok_or_else(|| format!("transcribe.cpp: missing {}", dir.join(name).display()));
    let engine = require(library)?;
    if let Some(list) = members {
        for (name, _) in list {
            require(name)?;
        }
    } else {
        if let Some(name) = OWN_GGML {
            require(name)?;
        }
        if build.is_some_and(|b| engine.size != b.library_size()) {
            return Err(format!("transcribe.cpp: unexpected stable engine size in {}", dir.display()));
        }
    }
    Ok(Key { dir, source, build, files })
}

struct Table {
    size: abi::Measure,
    identity: Option<(abi::ReadString, abi::ReadString)>,
    align: Option<abi::Measure>,
    exports: std::collections::BTreeSet<String>,
}

impl Table {
    unsafe fn resolve(lib: &Library, request: Request) -> Result<Self, String> {
        macro_rules! symbol {
            ($name:literal, $ty:ty) => {
                *unsafe { lib.get::<$ty>(concat!($name, "\0").as_bytes()) }
                    .map_err(|e| format!("transcribe.cpp {}: {e}", $name))?
            };
        }
        let size = symbol!("transcribe_abi_struct_size", abi::Measure);
        let exports = abi::exports(|name| unsafe { lib.get::<*const ()>(name.as_bytes()) }.is_ok());
        let mut table = Self { size, identity: None, align: None, exports };
        if let Request::Probe(row) = request {
            let version = symbol!("transcribe_version", abi::ReadString);
            let commit = symbol!("transcribe_version_commit", abi::ReadString);
            table.identity = Some((version, commit));
            if matches!(row.generation, Generation::Current(_)) {
                table.align = Some(symbol!("transcribe_abi_struct_align", abi::Measure));
            }
        }
        Ok(table)
    }

    unsafe fn check(self, path: &Path, request: Request) -> Result<Option<ReleaseProbe>, String> {
        for name in Api::SYMBOLS {
            if !self.exports.contains(*name) {
                return Err(format!("transcribe.cpp: missing export {name}"));
            }
        }
        let Request::Probe(row) = request else {
            unsafe { abi::legacy(path, self.size, || Ok(())) }?;
            return Ok(None);
        };
        let mut profile = abi::Profile::default();
        let commit = match row.generation {
            Generation::Legacy { commit } => {
                let (version, revision) = self.identity.ok_or("transcribe.cpp: missing identity")?;
                if unsafe { abi::borrowed_string("version", version) }? != row.version
                    || unsafe { abi::borrowed_string("commit", revision) }? != commit
                    || !row.source.starts_with(commit)
                {
                    return Err("transcribe.cpp: legacy identity mismatch".into());
                }
                unsafe { abi::legacy(path, self.size, || Ok(())) }?;
                commit
            }
            Generation::Current(contract) => {
                let contract = contract();
                if contract.version != row.version {
                    return Err("transcribe.cpp: conflicting package version".into());
                }
                let package = abi::Package { source: row.source.into(), build: row.build };
                let (version, commit) = self.identity.ok_or("transcribe.cpp: missing identity")?;
                let observed = abi::Observations {
                    version, commit, size: self.size,
                    align: self.align.ok_or("transcribe.cpp: missing ABI alignment")?,
                    exports: self.exports,
                };
                unsafe {
                    abi::strict(&contract, &package, &observed, |validated| {
                        profile = validated;
                        Ok(())
                    })
                }?;
                &row.source[..12]
            }
        };
        Ok(Some(ReleaseProbe {
            version: row.version.into(), commit: commit.into(), source_sha: row.source.into(), build: row.build,
            metadata_only: matches!(row.generation, Generation::Current(_)),
            device: profile.device, turn: profile.turn, diar: profile.diarize,
        }))
    }
}

struct Loaded<L, A> {
    key: Key,
    _library: L,
    api: Option<A>,
    probe: Option<ReleaseProbe>,
}

// ggml cannot survive unloading and reinitializing a successful binding.
static LOADED: Mutex<Vec<Loaded<Library, Api>>> = Mutex::new(Vec::new());

unsafe fn checked<'a, L, A>(
    cache: &'a mut Vec<Loaded<L, A>>,
    dir: &Path,
    library: &str,
    request: Request,
    resolve: impl FnOnce(&Path) -> Result<(L, Table), String>,
    initialize: impl FnOnce(&L, &Path) -> Result<A, String>,
) -> Result<&'a Loaded<L, A>, String> {
    let key = snapshot(dir, request, library)?;
    if let Some(index) = cache.iter().position(|entry| entry.key.dir == key.dir) {
        if cache[index].key != key {
            return Err(format!("transcribe.cpp: loaded package changed in {}", key.dir.display()));
        }
        return Ok(&cache[index]);
    }
    let path = key.dir.join(library);
    let (lib, table) = resolve(&path)?;
    let probe = unsafe { table.check(&path, request) }?;
    if snapshot(dir, request, library)? != key {
        return Err(format!("transcribe.cpp: package changed while opening {}", path.display()));
    }
    // A strict probe never constructs an Api with legacy parameter types.
    let api = match request {
        Request::Stable => Some(initialize(&lib, &path)?),
        Request::Probe(_) => None,
    };
    cache.push(Loaded { key, _library: lib, api, probe });
    Ok(cache.last().expect("just inserted"))
}

fn binding(dir: &Path, request: Request) -> Result<(Option<Api>, Option<ReleaseProbe>), String> {
    let mut cache = LOADED.lock().map_err(|_| "transcribe.cpp: poisoned library cache")?;
    let resolve = |path: &Path| {
        let lib = open(path)?;
        let table = unsafe { Table::resolve(&lib, request) }?;
        Ok((lib, table))
    };
    let initialize = |lib: &Library, path: &Path| {
        let api = unsafe { Api::resolve(lib) }?;
        if OWN_GGML.is_some() {
            let init = unsafe { lib.get::<unsafe extern "C" fn() -> c_int>(b"transcribe_init_backends_default\0") }
                .map_err(|e| format!("transcribe.cpp transcribe_init_backends_default: {e}"))?;
            let status = unsafe { init() };
            if status != 0 {
                return Err(format!("transcribe.cpp {}: no compute backend: {}", path.display(), text(unsafe { (api.status_string)(status) })));
            }
        }
        Ok(api)
    };
    let loaded = unsafe { checked(&mut cache, dir, LIBRARY, request, resolve, initialize) }?;
    Ok((loaded.api, loaded.probe.clone()))
}

pub(super) fn library(dir: &Path) -> Result<Api, String> {
    binding(dir, Request::Stable)?.0.ok_or_else(|| "transcribe.cpp: not a stable binding".into())
}

/// Checks ABI compatibility, not model support. The installer must first verify
/// the package and member hashes and keep the installation immutable during use.
pub fn probe_release(engine_dir: &Path, build: Build, expected_sha: &str) -> Result<ReleaseProbe, String> {
    let row = select(RELEASES, std::env::consts::OS, std::env::consts::ARCH, build, expected_sha)?;
    binding(engine_dir, Request::Probe(row))?.1.ok_or_else(|| "transcribe.cpp: missing release identity".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use abi::tests::{old_size, Fixture, SOURCE};
    use std::cell::Cell;
    use std::ffi::c_char;

    const LINUX: &str = "libtranscribe.so";
    const MAC: &str = "libtranscribe_engine.dylib";
    const OLD: &[(&str, u64)] = &[
        (LINUX, 1), ("libtranscribe-ggml.so.0", 2), ("libtranscribe-ggml-base.so.0", 3),
        ("libtranscribe-ggml-cpu.so", 4),
    ];
    const NEW: &[(&str, u64)] = &[
        (LINUX, 1), ("libtranscribe-ggml.so.1", 2), ("libtranscribe-ggml-base.so.1", 3),
        ("libtranscribe-ggml-cpu.so", 4),
    ];

    fn candidate() -> Release {
        Release {
            source: SOURCE, os: "linux", arch: "x86_64", build: Build::Cpu, version: "0.6.0",
            generation: Generation::Current(|| Fixture::full().contract), members: NEW,
        }
    }

    fn legacy() -> Release {
        Release {
            generation: Generation::Legacy { commit: &SOURCE[..12] },
            members: OLD, ..candidate()
        }
    }

    fn table() -> Table {
        let observed = Fixture::full().observed;
        Table {
            size: observed.size, align: Some(observed.align),
            identity: Some((observed.version, observed.commit)), exports: observed.exports,
        }
    }

    fn old_table() -> Table {
        let mut table = table();
        table.size = old_size::<-1, 0>;
        table.align = None;
        table.exports.retain(|name| Api::SYMBOLS.contains(&name.as_str()) || name.starts_with("transcribe_version"));
        table
    }

    thread_local! {
        static CALLS: Cell<[usize; 5]> = const { Cell::new([0; 5]) };
    }

    fn count(index: usize) {
        CALLS.with(|calls| {
            let mut values = calls.get();
            values[index] += 1;
            calls.set(values);
        });
    }

    unsafe extern "C" fn params(_: *mut crate::RunParams) { count(0); }
    unsafe extern "C" fn backend() -> c_int { count(1); 0 }
    unsafe extern "C" fn load(_: *const c_char, _: *const crate::LoadParams, _: *mut *mut crate::RawModel) -> c_int {
        count(2);
        0
    }
    unsafe extern "C" fn session(_: *mut crate::RawModel, _: *const std::ffi::c_void, _: *mut *mut crate::RawSession) -> c_int {
        count(3);
        0
    }
    unsafe extern "C" fn run(_: *mut crate::RawSession, _: *const f32, _: c_int, _: *const crate::RunParams) -> c_int {
        count(4);
        0
    }

    struct Installation {
        dir: PathBuf,
        cache: Vec<Loaded<(), ()>>,
    }

    impl Installation {
        fn new(name: &str, members: &[(&str, u64)]) -> Self {
            let dir = std::env::temp_dir().join(format!("dub-probe-{}-{name}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            for (file, size) in members {
                fs::File::create(dir.join(file)).unwrap().set_len(*size).unwrap();
            }
            Self { dir, cache: Vec::new() }
        }

        fn check(&mut self, library: &str, request: Request, table: Table) -> Result<Option<ReleaseProbe>, String> {
            use std::ptr::{null, null_mut};
            CALLS.set([0; 5]);
            let before = self.cache.len();
            let result = unsafe {
                checked(&mut self.cache, &self.dir.join("."), library, request, |_| Ok(((), table)), |_, _| {
                    backend();
                    params(null_mut());
                    load(null(), null(), null_mut());
                    session(null_mut(), null(), null_mut());
                    run(null_mut(), null(), 0, null());
                    Ok(())
                })
            }.map(|entry| entry.probe.clone());
            if result.is_err() {
                assert_eq!(before, self.cache.len());
            }
            let initialized = matches!(request, Request::Stable) && self.cache.len() > before;
            assert_eq!(CALLS.get(), [usize::from(initialized); 5]);
            result
        }

        fn probe(&mut self, row: &Release, table: Table) -> Result<ReleaseProbe, String> {
            self.check(LINUX, Request::Probe(row), table).map(Option::unwrap)
        }
    }

    impl Drop for Installation {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.dir).unwrap();
        }
    }

    #[test]
    fn unverified_dev_and_wrong_target_never_open() {
        assert!(probe_release(Path::new("absent"), Build::Cpu, SOURCE).unwrap_err().contains("unverified_release"));
        let rows = [candidate()];
        assert!(select(&rows, "linux", "x86_64", Build::Cpu, SOURCE).is_ok());
        let tail = format!("{}0", &SOURCE[..39]);
        for source in [&SOURCE[..12], &tail] {
            assert!(select(&rows, "linux", "x86_64", Build::Cpu, source).is_err());
        }
        assert!(select(&rows, "windows", "x86_64", Build::Cpu, SOURCE).is_err());
        assert!(select(&rows, "linux", "aarch64", Build::Cpu, SOURCE).is_err());
        assert!(select(&rows, "linux", "x86_64", Build::Cuda, SOURCE).is_err());
    }

    #[test]
    fn linux_zero_legacy_and_mac_without_modules() {
        let mut old = Installation::new("old", OLD);
        let probe = old.probe(&legacy(), old_table()).unwrap();
        assert!(!probe.metadata_only && !probe.device && !probe.turn && !probe.diar);
        let mac = Release { os: "macos", members: &[(MAC, 1)], ..legacy() };
        let mut installed = Installation::new("mac", mac.members);
        assert_eq!(installed.check(MAC, Request::Probe(&mac), old_table()).unwrap(), Some(probe));
    }

    #[test]
    fn linux_one_requires_private_pair_and_module_even_on_cache_hit() {
        let mut install = Installation::new("new", NEW);
        let row = candidate();
        let probe = install.probe(&row, table()).unwrap();
        assert!(probe.metadata_only && probe.device && probe.turn && probe.diar);
        assert_eq!(probe.source_sha, SOURCE);
        for index in [2, 1, 3] {
            let path = install.dir.join(NEW[index].0);
            let saved = install.dir.join("saved");
            fs::rename(&path, &saved).unwrap();
            assert!(install.probe(&row, table()).unwrap_err().contains("missing"));
            fs::rename(saved, path).unwrap();
        }
        for name in ["libtranscribe-ggml-base.so.0", "libggml.so", "libtranscribe-ggml.so.0"] {
            let path = install.dir.join(name);
            fs::write(&path, b"x").unwrap();
            assert!(install.probe(&row, table()).unwrap_err().contains("unexpected"));
            fs::remove_file(path).unwrap();
        }
        assert_eq!(install.probe(&row, table()).unwrap(), probe);
    }

    #[test]
    fn changed_source_build_or_qwen_role_cannot_reuse_old_binding() {
        let mut install = Installation::new("role", OLD);
        let probe = install.probe(&legacy(), old_table()).unwrap();
        let other = Release { source: "739b7c9c9c8d18ab208f29a9bc7bb637b612b770", ..legacy() };
        let qwen = Release { build: Build::Vulkan, ..legacy() };
        for row in [other, qwen] {
            assert!(install.probe(&row, old_table()).unwrap_err().contains("changed"));
        }
        let engine = install.dir.join(LINUX);
        let saved = install.dir.join("saved");
        fs::rename(&engine, &saved).unwrap();
        fs::write(&engine, b"foreign").unwrap();
        assert!(install.probe(&legacy(), old_table()).unwrap_err().contains("invalid member"));
        fs::remove_file(&engine).unwrap();
        fs::rename(saved, engine).unwrap();
        assert_eq!(install.probe(&legacy(), old_table()).unwrap(), probe);
    }

    #[test]
    fn strict_rejects_identity_symbols_size_alignment_and_padding_before_init() {
        unsafe extern "C" fn zero(_: c_int) -> usize { 0 }
        unsafe extern "C" fn wrong(_: c_int) -> usize { 4 }
        unsafe extern "C" fn unknown() -> *const c_char { c"unknown".as_ptr() }
        let mut install = Installation::new("bad", NEW);
        let row = candidate();
        let mut missing = table();
        missing.exports.remove("transcribe_stream_feed");
        let mut version = table();
        version.identity.as_mut().unwrap().0 = unknown;
        for (symbols, error) in [
            (missing, "missing export"), (version, "version"),
            (Table { size: zero, ..table() }, "size 0"),
            (Table { size: old_size::<-1, 0>, ..table() }, "size"),
            (Table { align: Some(wrong), ..table() }, "alignment"),
        ] {
            assert!(install.probe(&row, symbols).unwrap_err().contains(error));
        }
        let shifted = Release {
            generation: Generation::Current(|| {
                let mut contract = Fixture::full().contract;
                contract.layouts.get_mut(&0).unwrap().fields = &[
                    ("struct_size", 0), ("backend", 8), ("device", 16), ("no_mmap", 24), ("metadata_only", 26),
                ];
                contract
            }), ..candidate()
        };
        assert!(install.probe(&shifted, table()).unwrap_err().contains("C layout"));
        let mut missing = table();
        missing.exports.remove("transcribe_turn_run");
        assert!(install.probe(&row, missing).unwrap_err().contains("missing export"));
        assert!(install.cache.is_empty());
    }

    #[test]
    fn stable_only_initializes_once_after_legacy_validation() {
        let mut install = Installation::new("stable", &[(LIBRARY, 1)]);
        if let Some(ggml) = OWN_GGML {
            fs::write(install.dir.join(ggml), b"x").unwrap();
        }
        assert!(install.check(LIBRARY, Request::Stable, table()).unwrap_err().contains("run params"));
        install.check(LIBRARY, Request::Stable, old_table()).unwrap();
        install.check(LIBRARY, Request::Stable, old_table()).unwrap();
        fs::write(install.dir.join(LIBRARY), b"replacement").unwrap();
        assert!(install.check(LIBRARY, Request::Stable, old_table()).unwrap_err().contains("changed"));
    }
}
