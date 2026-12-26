use super::*;
use crate::{Backend, ModelEntry};
use std::cell::Cell;
use std::sync::Arc;
use std::thread;

struct Sandbox {
    config: ServerConfig,
    next: AtomicUsize,
}

impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let exe = std::env::current_exe().unwrap();
        let root = loop {
            let name = format!("acpp-test-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
            let path = exe.parent().unwrap().join(name);
            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("{}: {e}", path.display()),
            }
        };
        let config = ServerConfig {
            exe: root.join("absent.exe"),
            backend: Backend::Cpu,
            device: 3,
            threads: 2,
            models: vec![ModelEntry::parakeet_tdt("test", &root.join("unused.gguf"))],
            data_dir: root,
            log: false,
        };
        Self { config, next: AtomicUsize::new(0) }
    }

    fn name(&self, index: usize) -> PathBuf {
        self.config.data_dir.join(format!("instance-{}-{index}", std::process::id()))
    }

    fn reserve(&self) -> Attempt {
        Attempt::reserve(&self.config.data_dir, &self.next, &|| Ok(())).unwrap()
    }

    fn spawn(&self) -> Server {
        let server = Server::spawn_checked(&self.config, Some(self.reserve()), &pipe_input, &|| Ok(()), test_command).unwrap();
        assert_eq!(server.config(), &self.config);
        server
    }

    fn assert_empty(&self) {
        assert_eq!(fs::read_dir(&self.config.data_dir).unwrap().count(), 0);
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if !thread::panicking() {
            fs::remove_dir(&self.config.data_dir).unwrap();
        }
    }
}

fn pipe_input(cmd: &mut Command) {
    cmd.stdin(Stdio::piped());
}

fn test_command(_: &ServerConfig) -> Command {
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.args(["--exact", "process::retention_tests::exit_preserves_tail_in_both_modes", "--nocapture"])
        .env("ACPP_RETENTION_TEST_CHILD", "wait-for-eof");
    cmd
}

fn lines(prefix: &str) -> String {
    (1..=16).map(|i| format!("{prefix} {i}\r\n \t\n\n")).collect()
}

fn expected(prefix: &str) -> String {
    (5..=16).map(|i| format!("{prefix} {i}")).collect::<Vec<_>>().join(" | ")
}

fn allow_exit(server: &Server) {
    let mut process = server.process.lock().unwrap();
    drop(process.child.stdin.take().unwrap());
    assert_eq!(process.child.wait().unwrap().code(), Some(23));
}

fn assert_exited(server: &Server, expected: &str) {
    match server.check_alive() {
        Err(AcppError::Exited { code: Some(23), log }) => assert_eq!(log, expected),
        other => panic!("{other:?}"),
    }
}

#[test]
fn exit_preserves_tail_in_both_modes() {
    // Only the subprocess has this variable. Its stdout is the real Command redirection.
    if std::env::var("ACPP_RETENTION_TEST_CHILD").as_deref() == Ok("wait-for-eof") {
        io::stdout().write_all(lines("out").as_bytes()).unwrap();
        io::stdout().flush().unwrap();
        assert_eq!(io::stdin().read_line(&mut String::new()).unwrap(), 0);
        std::process::exit(23);
    }
    for trace in [false, true] {
        let mut sandbox = Sandbox::new();
        sandbox.config.log = trace;
        let server = sandbox.spawn();
        if trace {
            fs::write(&server.tail_path, lines("trace")).unwrap();
        }
        allow_exit(&server);
        assert!(!server.registry_alive().unwrap());
        let tail = expected(if trace { "trace" } else { "out" });
        assert_exited(&server, &tail);
        sandbox.assert_empty();
        assert_exited(&server, &tail);
    }
}

#[test]
fn collisions_skip_old_directory_and_file_without_touching_bytes() {
    let mut sandbox = Sandbox::new();
    sandbox.config.log = true;
    let old = ServerConfig { data_dir: sandbox.name(0), ..sandbox.config.clone() };
    fs::create_dir(&old.data_dir).unwrap();
    let files = [old.config_path(), old.output_path(), old.log_path(), sandbox.name(1)];
    for (i, path) in files.iter().enumerate() {
        fs::write(path, [0xff, i as u8]).unwrap();
    }
    let verify = || {
        for (i, path) in files.iter().enumerate() {
            assert_eq!(fs::read(path).unwrap(), [0xff, i as u8]);
        }
    };
    verify();
    let server = sandbox.spawn();
    assert_eq!(server.tail_path.parent().unwrap(), sandbox.name(2));
    verify();
    drop(server);
    verify();
    for path in files {
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(old.data_dir).unwrap();
}

#[test]
fn cancellation_before_creation_and_between_collisions_and_io_failure() {
    let sandbox = Sandbox::new();
    let absent = sandbox.config.data_dir.join("not-created");
    let config = ServerConfig { data_dir: absent.clone(), ..sandbox.config.clone() };
    let result = Server::start_registered(&config, Duration::ZERO, &|_| panic!(), &|| Err(AcppError::Cancelled));
    assert!(matches!(result, Err(AcppError::Cancelled)));
    assert!(!absent.try_exists().unwrap());
    let occupied = sandbox.name(0);
    fs::write(&occupied, b"old").unwrap();
    let check = || if sandbox.next.load(Ordering::Relaxed) == 0 { Ok(()) } else { Err(AcppError::Busy) };
    assert!(matches!(Attempt::reserve(&sandbox.config.data_dir, &sandbox.next, &check), Err(AcppError::Busy)));
    assert_eq!(sandbox.next.load(Ordering::Relaxed), 1);
    assert!(matches!(Attempt::reserve(&occupied, &sandbox.next, &|| Ok(())), Err(AcppError::Io(_))));
    assert_eq!(fs::read(&occupied).unwrap(), b"old");
    fs::remove_file(occupied).unwrap();
}

#[test]
fn cancellation_prepare_unwind_and_spawn_retries_leave_no_files() {
    let mut sandbox = Sandbox::new();
    sandbox.config.log = true;
    let config = &sandbox.config;
    let prepared = Cell::new(false);
    let prepare = |cmd: &mut Command| {
        let args: Vec<_> = cmd.get_args().collect();
        let path = Path::new(args[1]);
        let instance = ServerConfig { data_dir: path.parent().unwrap().into(), ..config.clone() };
        assert_eq!(args[0], "--config");
        assert_eq!(args[2], "--no-ui");
        assert_eq!(args[3], "--log");
        assert_eq!(args[4], "--log-file");
        assert_eq!(Path::new(args[5]), instance.log_path());
        assert!(path.is_file() && instance.output_path().is_file() && instance.log_path().is_file());
        let body: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(body, config.json(body["port"].as_u64().unwrap() as u16));
        prepared.set(true);
    };
    let check = || if prepared.get() { Err(AcppError::Cancelled) } else { Ok(()) };
    let result = Server::start_registered(config, Duration::ZERO, &prepare, &check);
    assert!(prepared.get() && matches!(result, Err(AcppError::Cancelled)));
    sandbox.assert_empty();
    let unwind = std::panic::catch_unwind(|| {
        Server::start_registered(config, Duration::ZERO, &|_| panic!("prepare"), &|| Ok(()))
    });
    assert!(unwind.is_err());
    sandbox.assert_empty();
    for _ in 0..4 {
        let result = Server::start_registered(config, Duration::ZERO, &prepare, &|| Ok(()));
        assert!(matches!(result, Err(AcppError::Spawn { exe, .. }) if exe == config.exe.display().to_string()));
        sandbox.assert_empty();
    }
}

#[test]
fn existing_trace_is_not_replaced_and_partial_setup_is_released() {
    let mut sandbox = Sandbox::new();
    sandbox.config.log = true;
    let attempt = sandbox.reserve();
    let instance = ServerConfig { data_dir: attempt.directory.path.clone(), ..sandbox.config.clone() };
    fs::write(instance.log_path(), b"foreign").unwrap();
    let result = Server::spawn_checked(&sandbox.config, Some(attempt), &|_| panic!(), &|| Ok(()), server_command);
    assert!(matches!(result, Err(AcppError::Io(_))));
    assert!(!instance.config_path().try_exists().unwrap());
    assert_eq!(fs::read(instance.log_path()).unwrap(), b"foreign");
    fs::remove_file(instance.log_path()).unwrap();
    fs::remove_dir(instance.data_dir).unwrap();
}

#[test]
fn readiness_failures_and_drop_spare_another_running_generation() {
    let mut sandbox = Sandbox::new();
    sandbox.config.log = true;
    let first = sandbox.spawn();
    let second = sandbox.spawn().wait_ready(Duration::ZERO, &|| Ok(()), |_| true).unwrap();
    assert_ne!(first.tail_path.parent(), second.tail_path.parent());
    assert!(first.alive() && second.alive());
    fs::write(&second.tail_path, b"resident").unwrap();
    fs::write(&first.tail_path, lines("timeout")).unwrap();
    let timed_out = first.wait_ready(Duration::ZERO, &|| Ok(()), |_| false);
    assert!(matches!(timed_out, Err(AcppError::NotReady { secs: 0, log }) if log == expected("timeout")));
    assert!(!sandbox.name(0).try_exists().unwrap());
    for i in 2..6 {
        let candidate = sandbox.spawn();
        if i % 2 == 0 {
            let cancelled = candidate.wait_ready(Duration::ZERO, &|| Err(AcppError::Cancelled), |_| panic!());
            assert!(matches!(cancelled, Err(AcppError::Cancelled)));
        } else {
            drop(candidate.wait_ready(Duration::ZERO, &|| Ok(()), |_| true).unwrap());
        }
        assert!(!sandbox.name(i).try_exists().unwrap());
        assert!(second.alive());
        assert_eq!(fs::read(&second.tail_path).unwrap(), b"resident");
    }
    drop(second);
    sandbox.assert_empty();
}

#[test]
fn kill_with_outstanding_arc_releases_once_and_never_revisits_the_name() {
    let mut sandbox = Sandbox::new();
    sandbox.config.log = true;
    let server = Arc::new(sandbox.spawn());
    let lease = server.clone();
    let guard = lease.process.lock().unwrap();
    assert!(matches!(server.registry_alive(), Err(AcppError::Busy)));
    drop(guard);
    fs::write(&server.tail_path, b"original").unwrap();
    server.kill();
    sandbox.assert_empty();
    fs::create_dir(sandbox.name(0)).unwrap();
    fs::write(&lease.tail_path, b"new").unwrap();
    server.kill();
    drop(server);
    assert!(matches!(lease.check_alive(), Err(AcppError::Exited { log, .. }) if log == "original"));
    drop(lease);
    let new_log = sandbox.name(0).join("audiocpp_server.log");
    assert_eq!(fs::read(&new_log).unwrap(), b"new");
    fs::remove_file(new_log).unwrap();
    fs::remove_dir(sandbox.name(0)).unwrap();
}

#[test]
fn direct_start_never_claims_an_instance_named_directory() {
    let sandbox = Sandbox::new();
    let direct = ServerConfig { data_dir: sandbox.name(0), ..sandbox.config.clone() };
    let result = Server::start(&direct, Duration::ZERO, &|_| {});
    assert!(matches!(result, Err(AcppError::Spawn { .. })));
    assert!(direct.config_path().is_file() && direct.output_path().is_file());
    let server = Server::spawn_checked(&direct, None, &pipe_input, &|| Ok(()), test_command).unwrap();
    assert_eq!(server.config(), &direct);
    allow_exit(&server);
    assert_exited(&server, &expected("out"));
    drop(server);
    fs::remove_file(direct.config_path()).unwrap();
    fs::remove_file(direct.output_path()).unwrap();
    fs::remove_dir(direct.data_dir).unwrap();
}

#[test]
fn foreign_files_including_unowned_log_survive() {
    let sandbox = Sandbox::new();
    let server = sandbox.spawn();
    let instance = ServerConfig { data_dir: sandbox.name(0), ..sandbox.config.clone() };
    let foreign = [instance.data_dir.join("user"), instance.log_path()];
    for path in &foreign {
        fs::write(path, b"user").unwrap();
    }
    drop(server);
    assert!(!instance.config_path().try_exists().unwrap());
    assert!(!instance.output_path().try_exists().unwrap());
    for path in foreign {
        assert_eq!(fs::read(&path).unwrap(), b"user");
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(instance.data_dir).unwrap();
}

#[test]
fn replaced_directory_rejects_even_the_original_files() {
    let sandbox = Sandbox::new();
    let server = sandbox.spawn();
    allow_exit(&server);
    let instance = ServerConfig { data_dir: sandbox.name(0), ..sandbox.config.clone() };
    let root = &sandbox.config;
    fs::rename(instance.config_path(), root.config_path()).unwrap();
    fs::rename(instance.output_path(), root.output_path()).unwrap();
    let moved = root.data_dir.join("original");
    fs::rename(&instance.data_dir, &moved).unwrap();
    fs::create_dir(&instance.data_dir).unwrap();
    fs::rename(root.config_path(), instance.config_path()).unwrap();
    fs::rename(root.output_path(), instance.output_path()).unwrap();
    assert!(matches!(server.check_alive(), Err(AcppError::Exited { log, .. }) if log.starts_with("no log at ")));
    drop(server);
    assert!(fs::read_to_string(instance.output_path()).unwrap().contains("out 16"));
    fs::remove_file(instance.output_path()).unwrap();
    fs::remove_file(instance.config_path()).unwrap();
    fs::remove_dir(instance.data_dir).unwrap();
    fs::remove_dir(moved).unwrap();
}

#[test]
fn replaced_trace_and_external_sentinel_are_never_read_or_deleted() {
    let mut sandbox = Sandbox::new();
    sandbox.config.log = true;
    let sentinel = sandbox.config.data_dir.join("sentinel");
    fs::write(&sentinel, b"private bytes").unwrap();
    for link in [false, true] {
        let server = sandbox.spawn();
        allow_exit(&server);
        let trace = server.tail_path.clone();
        let moved = sandbox.config.data_dir.join("original");
        fs::rename(&trace, &moved).unwrap();
        if link {
            #[cfg(unix)]
            std::os::unix::fs::symlink(&sentinel, &trace).unwrap();
            #[cfg(windows)]
            if let Err(error) = std::os::windows::fs::symlink_file(&sentinel, &trace) {
                assert!(error.raw_os_error() == Some(1314) || error.kind() == io::ErrorKind::PermissionDenied, "{error}");
                fs::hard_link(&sentinel, &trace).unwrap();
            }
        } else {
            fs::copy(&sentinel, &trace).unwrap();
        }
        assert!(matches!(server.check_alive(), Err(AcppError::Exited { log, .. })
            if log.starts_with("no log at ") && !log.contains("private bytes")));
        drop(server);
        assert_eq!(fs::read(&trace).unwrap(), b"private bytes");
        assert_eq!(fs::read(&sentinel).unwrap(), b"private bytes");
        fs::remove_file(trace.clone()).unwrap();
        fs::remove_file(moved).unwrap();
        fs::remove_dir(trace.parent().unwrap()).unwrap();
    }
    fs::remove_file(sentinel).unwrap();
}
