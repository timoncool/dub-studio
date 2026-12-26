//! A server process, started with its config on a free port and stopped with the studio.

use crate::{AcppError, ServerConfig};
use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// A running `audiocpp_server`. Dropping it stops the process.
pub struct Server {
    process: Mutex<Process>,
    pid: u32,
    tail_path: PathBuf,
    pub(crate) config: ServerConfig,
    pub(crate) base: String,
    pub(crate) http: reqwest::blocking::Client,
}

struct Process {
    child: Child,
    attempt: Option<Attempt>,
    last_log: Option<String>,
}

fn io_error(path: &Path, error: io::Error) -> AcppError {
    AcppError::Io(format!("{}: {error}", path.display()))
}

#[cfg(unix)]
fn same_object(left: &File, right: &File) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    let a = left.metadata()?;
    let b = right.metadata()?;
    Ok((a.dev(), a.ino()) == (b.dev(), b.ino()))
}

#[cfg(windows)]
fn same_object(left: &File, right: &File) -> io::Result<bool> {
    use std::os::windows::io::{AsRawHandle, RawHandle};

    #[repr(C)]
    #[derive(PartialEq)]
    struct FileIdInfo {
        volume: u64,
        id: [u8; 16],
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(handle: RawHandle, class: i32, info: *mut FileIdInfo, size: u32) -> i32;
    }
    fn identity(file: &File) -> io::Result<FileIdInfo> {
        let mut info = FileIdInfo { volume: 0, id: [0; 16] };
        // FileIdInfo (18) fills one FILE_ID_INFO while the borrowed handle remains open.
        let ok = unsafe {
            GetFileInformationByHandleEx(file.as_raw_handle(), 18, &mut info, std::mem::size_of::<FileIdInfo>() as u32)
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }
        if info.id == [0; 16] {
            return Err(io::Error::other("missing file identity"));
        }
        Ok(info)
    }
    Ok(identity(left)? == identity(right)?)
}

// Pin the object, not just its ID: the filesystem can recycle an ID after the last handle closes.
struct OwnedPath {
    path: PathBuf,
    pin: File,
}

enum Access {
    Inspect,
    Read,
    Remove,
}

impl OwnedPath {
    fn open(path: &Path, directory: bool, access: Access) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // OPEN_REPARSE_POINT | BACKUP_SEMANTICS; attribute-only pins don't keep the log open for data.
            options.custom_flags(0x00200000 | 0x02000000);
            match access {
                Access::Inspect => { options.access_mode(0x80); }
                Access::Read => {}
                Access::Remove => {
                    // DELETE | FILE_READ_ATTRIBUTES, excluding renames until disposition is set.
                    options.access_mode(0x10000 | 0x80).share_mode(0x1 | 0x2);
                }
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let _ = access;
            let metadata = fs::symlink_metadata(path)?;
            if (directory && !metadata.is_dir()) || (!directory && !metadata.is_file()) {
                return Err(io::Error::other("unexpected file type"));
            }
            #[cfg(target_os = "linux")]
            options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
            #[cfg(target_os = "macos")]
            options.custom_flags(0x100 | 0x4); // O_NOFOLLOW | O_NONBLOCK
        }
        let file = options.open(path)?;
        let metadata = file.metadata()?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            if metadata.file_attributes() & 0x400 != 0 {
                return Err(io::Error::other("unexpected reparse point"));
            }
        }
        if (directory && !metadata.is_dir()) || (!directory && !metadata.is_file()) {
            return Err(io::Error::other("unexpected file type"));
        }
        Ok(file)
    }

    fn verified(&self, access: Access) -> io::Result<File> {
        let current = Self::open(&self.path, self.pin.metadata()?.is_dir(), access)?;
        if !same_object(&self.pin, &current)? {
            return Err(io::Error::other("launch path replaced"));
        }
        Ok(current)
    }

    fn remove(&self) -> io::Result<()> {
        let verified = self.verified(Access::Remove)?;
        #[cfg(windows)]
        {
            use std::os::windows::io::{AsRawHandle, RawHandle};
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn SetFileInformationByHandle(handle: RawHandle, class: i32, info: *const u8, size: u32) -> i32;
            }
            // FileDispositionInfo (4) takes one BOOLEAN. Delete the verified object without reopening its name.
            let delete = 1u8;
            if unsafe { SetFileInformationByHandle(verified.as_raw_handle(), 4, &delete, 1) } == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }
        #[cfg(unix)]
        if verified.metadata()?.is_dir() {
            fs::remove_dir(&self.path)
        } else {
            fs::remove_file(&self.path)
        }
    }
}

struct Attempt {
    directory: OwnedPath,
    files: Vec<OwnedPath>,
    child_active: bool,
}

impl Attempt {
    fn reserve(root: &Path, next: &AtomicUsize, check: &dyn Fn() -> Result<(), AcppError>) -> Result<Self, AcppError> {
        check()?;
        fs::create_dir_all(root).map_err(|e| io_error(root, e))?;
        loop {
            check()?;
            let path = root.join(format!("instance-{}-{}", std::process::id(), next.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => {
                    let pin = OwnedPath::open(&path, true, Access::Inspect).map_err(|e| io_error(&path, e))?;
                    return Ok(Self { directory: OwnedPath { path, pin }, files: Vec::new(), child_active: false });
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(io_error(&path, e)),
            }
        }
    }

    fn create(&mut self, path: &Path) -> Result<File, AcppError> {
        self.directory.verified(Access::Inspect).map_err(|e| io_error(&self.directory.path, e))?;
        let file = File::create_new(path).map_err(|e| io_error(path, e))?;
        let pin = OwnedPath::open(path, false, Access::Inspect).map_err(|e| io_error(path, e))?;
        if !same_object(&file, &pin).map_err(|e| io_error(path, e))? {
            return Err(io_error(path, io::Error::other("new launch file replaced")));
        }
        self.files.push(OwnedPath { path: path.to_owned(), pin });
        Ok(file)
    }

    fn verify(&self) -> Result<(), AcppError> {
        for entry in std::iter::once(&self.directory).chain(&self.files) {
            entry.verified(Access::Inspect).map_err(|e| io_error(&entry.path, e))?;
        }
        Ok(())
    }

    fn open_log(&self, path: &Path) -> io::Result<File> {
        self.directory.verified(Access::Inspect)?;
        let file = self.files.iter().find(|f| f.path == path).ok_or_else(|| io::Error::other("unowned log"))?;
        file.verified(Access::Read)
    }
}

impl Drop for Attempt {
    fn drop(&mut self) {
        if self.child_active {
            return;
        }
        for file in self.files.drain(..) {
            if let Err(error) = self.directory.verified(Access::Inspect).and_then(|_| file.remove()) {
                let _ = writeln!(io::stderr(), "audiocpp_server cleanup: {}", io_error(&file.path, error));
            }
        }
        let path = &self.directory.path;
        if let Err(error) = self.directory.remove() {
            let _ = writeln!(io::stderr(), "audiocpp_server cleanup: {}", io_error(path, error));
        }
    }
}

fn log_tail(file: File) -> io::Result<String> {
    let mut lines = std::collections::VecDeque::with_capacity(12);
    let mut reader = BufReader::new(file);
    let mut bytes = Vec::new();
    while reader.read_until(b'\n', &mut bytes)? != 0 {
        let text = String::from_utf8_lossy(&bytes);
        if let Some(line) = text.lines().next().filter(|line| !line.trim().is_empty()) {
            if lines.len() == 12 {
                lines.pop_front();
            }
            lines.push_back(line.to_owned());
        }
        bytes.clear();
    }
    Ok(lines.make_contiguous().join(" | "))
}

impl Process {
    fn tail(&self, path: &Path) -> String {
        if let Some(log) = &self.last_log {
            return log.clone();
        }
        let file = match &self.attempt {
            Some(attempt) => attempt.open_log(path),
            None => File::open(path),
        };
        file.and_then(log_tail).unwrap_or_else(|e| format!("no log at {} ({e})", path.display()))
    }

    fn exited(&mut self, path: &Path) {
        if self.attempt.is_some() {
            self.last_log = Some(self.tail(path));
            if let Some(mut attempt) = self.attempt.take() {
                attempt.child_active = false;
            }
        }
    }
}

fn platform_defaults(cmd: &mut Command, exe_dir: Option<&Path>) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = exe_dir;
        cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    #[cfg(unix)]
    {
        if let Some(dir) = exe_dir {
            let mut paths = vec![dir.to_path_buf()];
            if let Some(cur) = std::env::var_os("LD_LIBRARY_PATH") {
                paths.extend(std::env::split_paths(&cur));
            }
            if let Ok(joined) = std::env::join_paths(paths) {
                cmd.env("LD_LIBRARY_PATH", joined);
            }
        }
        dub_core::proc::outside_appimage(cmd);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::process::CommandExt;
        let parent = std::process::id() as libc::pid_t;
        // The flag lives in the thread and survives exec only if set in pre_exec; only async-signal-safe calls here.
        unsafe {
            cmd.pre_exec(move || {
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                if libc::getppid() != parent {
                    return Err(std::io::Error::other("the studio exited while the server was starting"));
                }
                Ok(())
            });
        }
    }
}

fn free_port() -> Result<u16, AcppError> {
    let l = std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| AcppError::Io(format!("a free port: {e}")))?;
    l.local_addr().map(|a| a.port()).map_err(|e| AcppError::Io(format!("a free port: {e}")))
}

fn server_command(config: &ServerConfig) -> Command {
    let mut cmd = Command::new(&config.exe);
    cmd.arg("--config").arg(config.config_path()).arg("--no-ui");
    if config.log {
        cmd.arg("--log").arg("--log-file").arg(config.log_path());
    }
    cmd
}

impl Server {
    /// Writes the config, starts the server and waits until `/health` answers. The process has no console window,
    /// finds the libraries beside the program and dies with the studio (Windows: the studio's job object, which its
    /// children join; Linux: the parent-death signal). `prepare` adds what else the studio puts on its processes; the
    /// server's output goes to [`ServerConfig::output_path`].
    pub fn start(config: &ServerConfig, ready_within: Duration, prepare: &dyn Fn(&mut Command)) -> Result<Server, AcppError> {
        fs::create_dir_all(&config.data_dir).map_err(|e| io_error(&config.data_dir, e))?;
        Self::spawn_checked(config, None, prepare, &|| Ok(()), server_command)?
            .wait_ready(ready_within, &|| Ok(()), Self::healthy)
    }

    pub(crate) fn start_registered(
        config: &ServerConfig,
        ready_within: Duration,
        prepare: &dyn Fn(&mut Command),
        check: &dyn Fn() -> Result<(), AcppError>,
    ) -> Result<Server, AcppError> {
        // Two devices or generations may share the same logical data directory, even during a failed start.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let attempt = Attempt::reserve(&config.data_dir, &NEXT, check)?;
        Self::spawn_checked(config, Some(attempt), prepare, check, server_command)?
            .wait_ready(ready_within, check, Self::healthy)
    }

    fn spawn_checked(
        config: &ServerConfig,
        mut attempt: Option<Attempt>,
        prepare: &dyn Fn(&mut Command),
        check: &dyn Fn() -> Result<(), AcppError>,
        command: fn(&ServerConfig) -> Command,
    ) -> Result<Server, AcppError> {
        check()?;
        let mut instance = config.clone();
        if let Some(owned) = &attempt {
            instance.data_dir.clone_from(&owned.directory.path);
        }
        let port = free_port()?;
        let cfg_path = instance.config_path();
        let body = serde_json::to_vec_pretty(&config.json(port)).map_err(|e| AcppError::Io(e.to_string()))?;
        let out_path = instance.output_path();
        let out = if let Some(owned) = &mut attempt {
            owned.create(&cfg_path)?.write_all(&body).map_err(|e| io_error(&cfg_path, e))?;
            if config.log {
                owned.create(&instance.log_path())?;
            }
            owned.create(&out_path)?
        } else {
            fs::write(&cfg_path, body).map_err(|e| io_error(&cfg_path, e))?;
            let _ = fs::remove_file(config.log_path());
            File::create(&out_path).map_err(|e| io_error(&out_path, e))?
        };
        let err = out.try_clone().map_err(|e| io_error(&out_path, e))?;
        let mut cmd = command(&instance);
        if let Some(dir) = config.exe.parent() {
            cmd.current_dir(dir);
        }
        cmd.stdin(Stdio::null()).stdout(out).stderr(err);
        platform_defaults(&mut cmd, config.exe.parent());
        prepare(&mut cmd);
        let http = reqwest::blocking::Client::builder()
            .no_proxy()
            .timeout(None)
            .build()
            .map_err(|e| AcppError::Io(format!("HTTP client: {e}")))?;
        check()?;
        if let Some(owned) = &attempt {
            owned.verify()?;
        }
        let child = cmd.spawn().map_err(|e| AcppError::Spawn { exe: config.exe.display().to_string(), error: e.to_string() })?;
        drop(cmd);
        if let Some(owned) = &mut attempt {
            owned.child_active = true;
        }
        Ok(Server {
            pid: child.id(),
            process: Mutex::new(Process { child, attempt, last_log: None }),
            tail_path: instance.tail_path(),
            config: config.clone(),
            base: format!("http://127.0.0.1:{port}"),
            http,
        })
    }

    fn healthy(&self) -> bool {
        self.http.get(format!("{}/health", self.base)).timeout(Duration::from_secs(2)).send()
            .is_ok_and(|r| r.status().is_success())
    }

    fn wait_ready(self, within: Duration, check: &dyn Fn() -> Result<(), AcppError>, healthy: fn(&Self) -> bool) -> Result<Self, AcppError> {
        let deadline = Instant::now() + within;
        loop {
            check()?;
            self.check_alive()?;
            if healthy(&self) {
                return Ok(self);
            }
            if Instant::now() >= deadline {
                let log = self.process.lock().unwrap_or_else(|e| e.into_inner()).tail(&self.tail_path);
                return Err(AcppError::NotReady { secs: within.as_secs(), log });
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// An error with the log when the process has ended.
    pub fn check_alive(&self) -> Result<(), AcppError> {
        let mut process = self.process.lock().unwrap_or_else(|e| e.into_inner());
        match process.child.try_wait() {
            Ok(None) => Ok(()),
            Ok(Some(status)) => {
                process.exited(&self.tail_path);
                Err(AcppError::Exited { code: status.code(), log: process.tail(&self.tail_path) })
            }
            Err(e) => Err(AcppError::Io(format!("audiocpp_server: {e}"))),
        }
    }

    pub fn alive(&self) -> bool {
        self.check_alive().is_ok()
    }

    pub(crate) fn registry_alive(&self) -> Result<bool, AcppError> {
        let mut process = self.process.try_lock().map_err(|_| AcppError::Busy)?;
        process.child.try_wait().map(|status| status.is_none()).map_err(|e| AcppError::Io(format!("audiocpp_server: {e}")))
    }

    pub fn pid(&self) -> u32 {
        self.pid
    }

    pub fn config(&self) -> &ServerConfig {
        &self.config
    }

    /// Frees the memory of these models; their next request loads them again.
    pub fn unload(&self, ids: &[&str]) -> Result<(), AcppError> {
        let resp = self
            .http
            .post(format!("{}/v1/tasks/unload_models", self.base))
            .timeout(Duration::from_secs(120))
            .json(&json!({ "model_ids": ids }))
            .send()
            .map_err(|e| AcppError::Io(format!("audiocpp_server unload: {e}")))?;
        let v = crate::speech::json_or_error(resp)?;
        match v.get("not_found").and_then(Value::as_array) {
            Some(missing) if !missing.is_empty() => Err(AcppError::Protocol(format!("unload: unknown models {missing:?}"))),
            _ => Ok(()),
        }
    }

    /// Ends the process; a request running on it fails, and every later one too.
    pub fn kill(&self) {
        let mut process = self.process.lock().unwrap_or_else(|e| e.into_inner());
        if !matches!(process.child.try_wait(), Ok(Some(_))) {
            if let Err(error) = process.child.kill() {
                if !matches!(process.child.try_wait(), Ok(Some(_))) {
                    let _ = writeln!(io::stderr(), "audiocpp_server {} kill: {error}", self.pid);
                    return;
                }
            }
        }
        match process.child.wait() {
            Ok(_) => process.exited(&self.tail_path),
            Err(error) => {
                let _ = writeln!(io::stderr(), "audiocpp_server {} wait: {error}", self.pid);
            }
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.kill();
    }
}

#[cfg(test)]
mod retention_tests;
