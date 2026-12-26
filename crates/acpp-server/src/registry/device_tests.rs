use super::*;
use crate::ModelEntry;
use std::path::Path;
use std::thread;

const WAIT: Duration = Duration::from_secs(5);

fn key(physical: u64, mapping: u64, package: u64) -> DeviceKey {
    DeviceKey {
        physical: physical.try_into().unwrap(),
        mapping: mapping.try_into().unwrap(),
        package: package.try_into().unwrap(),
    }
}

fn config() -> ServerConfig {
    ServerConfig {
        exe: "audio.exe".into(),
        backend: Backend::Cuda,
        device: 0,
        threads: 4,
        models: vec![ModelEntry::higgs_tts("voice", Path::new("voice.gguf"))],
        data_dir: "shared".into(),
        log: false,
    }
}

#[derive(Default)]
struct Record {
    stopped: AtomicBool,
    unloaded: Mutex<Vec<String>>,
}

impl Record {
    fn stopped(&self) -> bool {
        self.stopped.load(Ordering::Acquire)
    }
}

struct Fake {
    config: ServerConfig,
    pid: u32,
    record: Arc<Record>,
}

impl Fake {
    fn new(config: &ServerConfig, pid: u32) -> Self {
        Self { config: config.clone(), pid, record: Arc::default() }
    }
}

impl Process for Fake {
    fn config(&self) -> &ServerConfig { &self.config }
    fn alive(&self) -> Result<bool, AcppError> { Ok(!self.record.stopped()) }
    fn pid(&self) -> u32 { self.pid }
    fn kill(&self) { self.record.stopped.store(true, Ordering::Release); }

    fn unload(&self, ids: &[&str]) -> Result<(), AcppError> {
        self.record.unloaded.lock().unwrap().extend(ids.iter().map(|id| id.to_string()));
        Ok(())
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        self.kill();
    }
}

fn cold(registry: &Registry<Fake>, key: Address, config: &ServerConfig, pid: u32) -> Arc<Record> {
    let server = registry.get(key, config, WAIT, &DeviceIntent::default(), |check| {
        check()?;
        Ok(Fake::new(config, pid))
    }).unwrap();
    assert_eq!(server.pid(), pid);
    server.record.clone()
}

fn warm(registry: &Registry<Fake>, key: Address, config: &ServerConfig) -> Arc<Fake> {
    registry.get(key, config, WAIT, &DeviceIntent::default(), |_| panic!("unexpected start")).unwrap()
}

#[test]
fn two_masks_local_zero_and_back_keep_both_sessions() {
    let registry = Registry::new();
    let config = config();
    let a = key(1, 10, 1);
    let b = key(2, 20, 1);
    let first = cold(&registry, Some(a), &config, 11);
    let live = warm(&registry, Some(a), &config);
    let intent = DeviceIntent::default();
    let failed = registry.get(Some(b), &config, WAIT, &intent, |_| {
        let nested = registry.get(Some(b), &config, WAIT, &intent, |_| panic!("recursive start"));
        assert!(matches!(nested, Err(AcppError::Starting)));
        Err(AcppError::Spawn { exe: "audio.exe".into(), error: "denied".into() })
    });
    assert!(matches!(failed, Err(AcppError::Spawn { .. })));
    assert!(registry.running_on(b, &config).unwrap().is_none());
    assert!(Arc::ptr_eq(&live, &warm(&registry, Some(a), &config)));
    let second = cold(&registry, Some(b), &config, 22);
    assert_eq!(warm(&registry, Some(b), &config).pid(), 22);
    assert!(Arc::ptr_eq(&live, &warm(&registry, Some(a), &config)));
    assert!(!first.stopped() && !second.stopped());
    assert!(registry.legacy_running(config.backend).is_none());
    registry.stop_all();
    assert!(first.stopped() && second.stopped());
    assert!(registry.running_on(a, &config).unwrap().is_none());
}

#[test]
fn full_config_mapping_and_same_path_package_are_part_of_identity() {
    let registry = Registry::new();
    let original = config();
    let mut changed = original.clone();
    let a = key(1, 10, 1);
    let mut previous = cold(&registry, Some(a), &original, 1);
    for pid in 2..=5 {
        match pid {
            2 => changed.threads += 1,
            3 => {
                changed.models[0].load_options.insert("precision".into(), "f16".into());
            }
            4 => changed.exe = "new.exe".into(),
            _ => changed.device = 1,
        }
        assert!(registry.running_on(a, &changed).unwrap().is_none());
        let next = cold(&registry, Some(a), &changed, pid);
        assert!(previous.stopped());
        previous = next;
    }
    let remapped = cold(&registry, Some(key(1, 11, 1)), &changed, 6);
    assert!(previous.stopped());
    let updated = cold(&registry, Some(key(1, 11, 2)), &changed, 7);
    assert!(remapped.stopped() && !updated.stopped());
    assert!(registry.running_on(key(1, 11, 1), &changed).unwrap().is_none());
}

#[test]
fn spawn_and_readiness_failure_leave_the_old_pid_available() {
    let registry = Registry::new();
    let config = config();
    let a = key(1, 1, 1);
    let b = key(1, 1, 2);
    let intent = DeviceIntent::default();
    let old = cold(&registry, Some(a), &config, 1);
    let failed = registry.get(Some(b), &config, WAIT, &intent, |_| {
        Err(AcppError::Spawn { exe: "audio.exe".into(), error: "denied".into() })
    });
    assert!(matches!(failed, Err(AcppError::Spawn { .. })));
    assert_eq!(warm(&registry, Some(a), &config).pid(), 1);
    let child = Fake::new(&config, 2);
    let record = child.record.clone();
    let failed = registry.get(Some(b), &config, WAIT, &intent, |_| {
        let _child = child;
        assert_eq!(registry.running_on(a, &config)?.unwrap().pid(), 1);
        assert!(matches!(registry.running_on(b, &config), Err(AcppError::Starting)));
        Err(AcppError::NotReady { secs: 5, log: "not ready".into() })
    });
    assert!(matches!(failed, Err(AcppError::NotReady { .. })));
    assert!(record.stopped() && !old.stopped());
    assert!(registry.running_on(b, &config).unwrap().is_none());
    assert_eq!(warm(&registry, Some(a), &config).pid(), 1);
}

#[test]
fn busy_host_or_lease_vetoes_before_start_or_release() {
    let registry = Registry::new();
    let config = config();
    let a = key(1, 1, 1);
    let b = key(1, 1, 2);
    let old = cold(&registry, Some(a), &config, 1);
    let intent = DeviceIntent::default();
    let vetoed = || {
        let result = registry.get(Some(b), &config, WAIT, &intent, |_| panic!("must not start"));
        assert!(matches!(result, Err(AcppError::Busy)));
        for operation in [None, Some(["voice"].as_slice())] {
            assert!(matches!(registry.service(Some(a), &config, &intent, operation, None), Err(AcppError::Busy)));
        }
    };
    let active = warm(&registry, Some(a), &config);
    vetoed();
    drop(active);
    intent.busy.store(true, Ordering::Release);
    vetoed();
    assert!(old.unloaded.lock().unwrap().is_empty());
    assert!(!old.stopped());
}

#[test]
fn cancellation_and_late_host_veto_discard_only_candidate() {
    let registry = Registry::new();
    let config = config();
    let a = key(1, 1, 1);
    let b = key(1, 1, 2);
    let old = cold(&registry, Some(a), &config, 1);
    for cancel in [true, false] {
        let intent = DeviceIntent::default();
        let child = Fake::new(&config, 2);
        let record = child.record.clone();
        let result = registry.get(Some(b), &config, WAIT, &intent, |check| {
            check()?;
            let signal = if cancel { &intent.cancelled } else { &intent.busy };
            signal.store(true, Ordering::Release);
            assert!(check().is_err());
            Ok(child)
        });
        assert!(matches!((cancel, result), (true, Err(AcppError::Cancelled)) | (false, Err(AcppError::Busy))));
        assert!(record.stopped() && !old.stopped());
        assert_eq!(warm(&registry, Some(a), &config).pid(), 1);
    }
}

#[test]
fn independent_device_and_old_session_can_enter_during_readiness() {
    let registry = Registry::new();
    let config = config();
    let a = key(1, 1, 1);
    let b = key(1, 1, 2);
    let other = key(2, 2, 1);
    let old = cold(&registry, Some(a), &config, 1);
    let (entered, started) = mpsc::channel();
    let (release, go) = mpsc::channel();
    let child = Fake::new(&config, 2);
    let record = child.record.clone();
    thread::scope(|scope| {
        let worker = scope.spawn(|| {
            registry.get(Some(b), &config, WAIT, &DeviceIntent::default(), move |_| {
                entered.send(()).unwrap();
                go.recv_timeout(WAIT).unwrap();
                Ok(child)
            })
        });
        started.recv_timeout(WAIT).unwrap();
        let active = warm(&registry, Some(a), &config);
        cold(&registry, Some(other), &config, 3);
        release.send(()).unwrap();
        assert!(matches!(worker.join().unwrap(), Err(AcppError::Busy)));
        assert_eq!(active.pid(), 1);
        assert!(!old.stopped() && record.stopped());
    });
}

#[test]
fn one_start_for_two_callers_and_shutdown_wakes_waiter_without_resurrection() {
    for shutdown in [false, true] {
        let registry = Registry::new();
        let config = config();
        let target = Some(key(1, 1, 1));
        let intent = DeviceIntent::default();
        let child = Fake::new(&config, 1);
        let record = child.record.clone();
        let (entered, started) = mpsc::channel();
        let (release, go) = mpsc::channel();
        thread::scope(|scope| {
            let owner = scope.spawn(|| {
                registry.get(target, &config, WAIT, &intent, move |_| {
                    entered.send(()).unwrap();
                    go.recv_timeout(WAIT).unwrap();
                    Ok(child)
                })
            });
            started.recv_timeout(WAIT).unwrap();
            let waiter = scope.spawn(|| registry.get(target, &config, WAIT, &intent, |_| panic!("second start")));
            let deadline = Instant::now() + WAIT;
            while registry.state.lock().unwrap().starting[0].waiters.is_empty() {
                assert!(Instant::now() < deadline);
                thread::yield_now();
            }
            if shutdown {
                registry.stop_all();
                assert!(matches!(waiter.join().unwrap(), Err(AcppError::Cancelled)));
                cold(&registry, target, &config, 2);
                release.send(()).unwrap();
                assert!(matches!(owner.join().unwrap(), Err(AcppError::Cancelled)));
                assert!(record.stopped());
                assert_eq!(warm(&registry, target, &config).pid(), 2);
            } else {
                release.send(()).unwrap();
                let first = owner.join().unwrap().unwrap();
                assert!(Arc::ptr_eq(&first, &waiter.join().unwrap().unwrap()));
                assert!(!record.stopped());
            }
        });
    }
}

#[test]
fn exact_unload_stop_and_legacy_lifecycle() {
    let registry = Registry::new();
    let config = config();
    let a = key(1, 1, 1);
    let b = key(2, 2, 1);
    let stale = key(1, 1, 2);
    let first = cold(&registry, Some(a), &config, 1);
    let second = cold(&registry, Some(b), &config, 2);
    let legacy = cold(&registry, None, &config, 3);
    assert_eq!(registry.legacy_running(config.backend).unwrap().pid(), 3);
    assert_eq!(warm(&registry, None, &config).pid(), 3);
    let intent = DeviceIntent::default();
    let unload = ["other", "voice"];
    for operation in [Some(unload.as_slice()), None] {
        assert!(!registry.service(Some(stale), &config, &intent, operation, None).unwrap());
        assert!(registry.service(Some(a), &config, &intent, operation, None).unwrap());
    }
    assert_eq!(*first.unloaded.lock().unwrap(), ["voice"]);
    assert!(first.stopped() && !second.stopped() && !legacy.stopped());
    assert!(second.unloaded.lock().unwrap().is_empty());
    assert!(legacy.unloaded.lock().unwrap().is_empty());
    assert!(registry.unload(&unload).is_empty());
    assert_eq!(*second.unloaded.lock().unwrap(), ["voice"]);
    assert_eq!(*legacy.unloaded.lock().unwrap(), ["voice"]);
    let changed = ServerConfig { device: 1, ..config.clone() };
    let failed = registry.get(None, &changed, WAIT, &intent, |_| Err(AcppError::Cancelled));
    assert!(matches!(failed, Err(AcppError::Cancelled)));
    assert_eq!(warm(&registry, None, &config).pid(), 3);
    let replacement = cold(&registry, None, &changed, 4);
    assert!(legacy.stopped() && !second.stopped());
    registry.stop_all();
    assert!(replacement.stopped() && second.stopped());
}
