//! One slot per backend and verified physical device. Legacy callers share a separate slot per backend.

use crate::{AcppError, Backend, Server, ServerConfig};
use std::num::NonZeroU64;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// Opaque process-local tokens assigned by the host after resolving the device. Reuse physical across
/// visibility masks; change mapping for a different mask and package for changed contents at the same path.
/// The backend and local ordinal come from ServerConfig. The prepare hook must apply the resolved mapping.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DeviceKey {
    pub physical: NonZeroU64,
    pub mapping: NonZeroU64,
    pub package: NonZeroU64,
}

/// One host decision. Set cancelled permanently when superseded; busy vetoes even a temporary overlap
/// or release (including a live stream that no longer holds an Arc<Server>).
#[derive(Default)]
pub struct DeviceIntent {
    pub cancelled: AtomicBool,
    pub busy: AtomicBool,
}

impl DeviceIntent {
    fn check(&self) -> Result<(), AcppError> {
        if self.cancelled.load(Ordering::Acquire) {
            Err(AcppError::Cancelled)
        } else if self.busy.load(Ordering::Acquire) {
            Err(AcppError::Busy)
        } else {
            Ok(())
        }
    }
}

pub struct Servers {
    registry: Registry<Server>,
}

pub static SERVERS: Servers = Servers::new();

impl Servers {
    pub const fn new() -> Servers {
        Servers { registry: Registry::new() }
    }

    pub fn get(&self, config: &ServerConfig, ready_within: Duration, prepare: &dyn Fn(&mut Command)) -> Result<Arc<Server>, AcppError> {
        self.registry.get(None, config, ready_within, &DeviceIntent::default(), |check| {
            Server::start_registered(config, ready_within, prepare, check)
        })
    }

    /// Keep the returned Arc for the whole request or session. A different device never retires this one.
    pub fn get_on(
        &self,
        key: DeviceKey,
        config: &ServerConfig,
        ready_within: Duration,
        prepare: &dyn Fn(&mut Command),
        intent: &DeviceIntent,
    ) -> Result<Arc<Server>, AcppError> {
        self.registry.get(Some(key), config, ready_within, intent, |check| {
            Server::start_registered(config, ready_within, prepare, check)
        })
    }

    /// Only the legacy slot, never an arbitrary device of this backend.
    pub fn running(&self, backend: Backend) -> Option<Arc<Server>> {
        self.registry.legacy_running(backend)
    }

    /// Starting and Busy are distinct from an absent or exited process.
    pub fn running_on(&self, key: DeviceKey, config: &ServerConfig) -> Result<Option<Arc<Server>>, AcppError> {
        self.registry.running_on(key, config)
    }

    /// False if this exact generation is not running.
    pub fn stop_on(&self, key: DeviceKey, config: &ServerConfig, intent: &DeviceIntent) -> Result<bool, AcppError> {
        self.registry.service(Some(key), config, intent, None, None)
    }

    /// False if this exact generation is not running. Only models it carries are sent to the server.
    pub fn unload_on(&self, key: DeviceKey, config: &ServerConfig, ids: &[&str], intent: &DeviceIntent) -> Result<bool, AcppError> {
        self.registry.service(Some(key), config, intent, Some(ids), None)
    }

    pub fn stop_all(&self) {
        self.registry.stop_all();
    }

    /// Frees the memory of these models on every running server that carries them.
    pub fn unload(&self, ids: &[&str]) -> Vec<(u32, AcppError)> {
        self.registry.unload(ids)
    }
}

trait Process {
    fn config(&self) -> &ServerConfig;
    fn alive(&self) -> Result<bool, AcppError>;
    fn pid(&self) -> u32;
    fn kill(&self);
    fn unload(&self, ids: &[&str]) -> Result<(), AcppError>;
}

impl Process for Server {
    fn config(&self) -> &ServerConfig { self.config() }
    fn alive(&self) -> Result<bool, AcppError> { self.registry_alive() }
    fn pid(&self) -> u32 { self.pid() }
    fn kill(&self) { self.kill() }
    fn unload(&self, ids: &[&str]) -> Result<(), AcppError> { self.unload(ids) }
}

type Address = Option<DeviceKey>;
type Reply<P> = Result<Arc<P>, AcppError>;

fn same_slot(a: Address, b: Address) -> bool {
    a.map(|k| k.physical) == b.map(|k| k.physical)
}

struct Resident<P> {
    key: Address,
    server: Arc<P>,
    servicing: bool,
}

struct Starting<P> {
    key: Address,
    config: ServerConfig,
    owner: std::thread::ThreadId,
    stopped: Arc<AtomicBool>,
    waiters: Vec<mpsc::Sender<Reply<P>>>,
}

struct State<P> {
    running: Vec<Resident<P>>,
    starting: Vec<Starting<P>>,
}

struct Registry<P> {
    state: Mutex<State<P>>,
}

impl<P: Process> State<P> {
    fn resident(&mut self, key: Address, backend: Backend) -> Option<&mut Resident<P>> {
        self.running.iter_mut().find(|r| same_slot(key, r.key) && r.server.config().backend == backend)
    }

    fn pending(&mut self, key: Address, backend: Backend) -> Option<&mut Starting<P>> {
        self.starting.iter_mut().find(|s| same_slot(key, s.key) && s.config.backend == backend)
    }
}

impl<P: Process> Registry<P> {
    const fn new() -> Self {
        Self { state: Mutex::new(State { running: Vec::new(), starting: Vec::new() }) }
    }

    fn get(
        &self,
        key: Address,
        config: &ServerConfig,
        within: Duration,
        intent: &DeviceIntent,
        start: impl FnOnce(&dyn Fn() -> Result<(), AcppError>) -> Result<P, AcppError>,
    ) -> Reply<P> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        intent.check()?;
        if let Some(r) = state.resident(key, config.backend) {
            if r.servicing {
                return Err(AcppError::Busy);
            }
            if r.server.alive()? {
                if key == r.key && config == r.server.config() {
                    return Ok(r.server.clone());
                }
                if Arc::get_mut(&mut r.server).is_none() {
                    return Err(AcppError::Busy);
                }
            }
        }
        // A prepare hook may itself consult another slot. Two owners must never wait on each other.
        let owner = std::thread::current().id();
        let nested = state.starting.iter().any(|s| s.owner == owner);
        if let Some(pending) = state.pending(key, config.backend) {
            if pending.key != key || &pending.config != config {
                return Err(AcppError::Busy);
            }
            if nested {
                return Err(AcppError::Starting);
            }
            let (tx, rx) = mpsc::channel();
            pending.waiters.push(tx);
            drop(state);
            let since = Instant::now();
            loop {
                intent.check()?;
                let remaining = within.saturating_sub(since.elapsed());
                match rx.recv_timeout(remaining.min(Duration::from_millis(50))) {
                    Ok(reply) => {
                        intent.check()?;
                        return reply;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Err(AcppError::Cancelled),
                    Err(mpsc::RecvTimeoutError::Timeout) if remaining.is_zero() => {
                        return Err(AcppError::NotReady { secs: within.as_secs(), log: "waiting for another start".into() });
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                }
            }
        }
        let stopped = Arc::new(AtomicBool::new(false));
        state.starting.push(Starting {
            key,
            config: config.clone(),
            owner,
            stopped: stopped.clone(),
            waiters: Vec::new(),
        });
        drop(state);

        let check = || if stopped.load(Ordering::Acquire) { Err(AcppError::Cancelled) } else { intent.check() };
        let started = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| start(&check)));
        let candidate = match started {
            Ok(result) => result.map(Arc::new),
            Err(panic) => {
                self.state.lock().unwrap_or_else(|e| e.into_inner()).starting.retain(|s| !Arc::ptr_eq(&s.stopped, &stopped));
                std::panic::resume_unwind(panic);
            }
        };
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let Some(index) = state.starting.iter().position(|s| Arc::ptr_eq(&s.stopped, &stopped)) else {
            return Err(AcppError::Cancelled);
        };
        let pending = state.starting.swap_remove(index);
        let mut retired = None;
        let reply = (|| {
            check()?;
            let server = candidate.as_ref().map_err(Clone::clone)?;
            let next = Resident { key, server: server.clone(), servicing: false };
            if let Some(r) = state.resident(key, config.backend) {
                // The previous generation was still available throughout readiness.
                if r.server.alive()? && Arc::get_mut(&mut r.server).is_none() {
                    return Err(AcppError::Busy);
                }
                retired = Some(std::mem::replace(r, next));
            } else {
                state.running.push(next);
            }
            Ok(server.clone())
        })();
        drop(state);
        for waiter in pending.waiters {
            // The receiver may already have timed out or cancelled its own intent.
            let _ = waiter.send(reply.clone());
        }
        drop(retired);
        reply
    }

    fn legacy_running(&self, backend: Backend) -> Option<Arc<P>> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.resident(None, backend).filter(|r| !r.servicing).map(|r| r.server.clone())
    }

    fn running_on(&self, key: DeviceKey, config: &ServerConfig) -> Result<Option<Arc<P>>, AcppError> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let key = Some(key);
        if let Some(s) = state.pending(key, config.backend) {
            if s.key == key && &s.config == config {
                return Err(AcppError::Starting);
            }
        }
        if let Some(r) = state.resident(key, config.backend) {
            if r.key == key && r.server.config() == config {
                if r.servicing {
                    return Err(AcppError::Busy);
                }
                if r.server.alive()? {
                    return Ok(Some(r.server.clone()));
                }
            }
        }
        Ok(None)
    }

    fn service(
        &self,
        key: Address,
        config: &ServerConfig,
        intent: &DeviceIntent,
        unload: Option<&[&str]>,
        expected_pid: Option<u32>,
    ) -> Result<bool, AcppError> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        intent.check()?;
        if let Some(s) = state.pending(key, config.backend) {
            return Err(if s.key == key && &s.config == config { AcppError::Starting } else { AcppError::Busy });
        }
        let Some(r) = state.resident(key, config.backend) else { return Ok(false) };
        if r.key != key || r.server.config() != config || expected_pid.is_some_and(|pid| pid != r.server.pid()) {
            return Ok(false);
        }
        if r.servicing || Arc::get_mut(&mut r.server).is_none() {
            return Err(AcppError::Busy);
        }
        if !r.server.alive()? {
            return Ok(false);
        }
        r.servicing = true;
        let server = r.server.clone();
        drop(state);
        let result = match unload {
            Some(ids) => {
                let present: Vec<_> = ids.iter().copied().filter(|id| config.model(id).is_some()).collect();
                if present.is_empty() { Ok(()) } else { server.unload(&present) }
            }
            None => Ok(server.kill()),
        };
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(index) = state.running.iter().position(|r| Arc::ptr_eq(&r.server, &server)) {
            if unload.is_some() {
                state.running[index].servicing = false;
            } else {
                state.running.swap_remove(index);
            }
        }
        result.map(|()| true)
    }

    fn unload(&self, ids: &[&str]) -> Vec<(u32, AcppError)> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let targets: Vec<_> = state.running.iter()
            .filter(|r| ids.iter().any(|id| r.server.config().model(id).is_some()))
            .map(|r| (r.key, r.server.config().clone(), r.server.pid()))
            .collect();
        drop(state);
        let mut failed = Vec::new();
        for (key, config, pid) in targets {
            if let Err(e) = self.service(key, &config, &DeviceIntent::default(), Some(ids), Some(pid)) {
                failed.push((pid, e));
            }
        }
        failed
    }

    fn stop_all(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        for pending in state.starting.drain(..) {
            pending.stopped.store(true, Ordering::Release);
        }
        let running = std::mem::take(&mut state.running);
        drop(state);
        for r in running {
            r.server.kill();
        }
    }
}

#[cfg(test)]
mod device_tests;
