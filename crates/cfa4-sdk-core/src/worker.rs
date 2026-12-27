// SPDX-License-Identifier: MIT OR Apache-2.0
//! Unified worker trait and lifecycle. The host still speaks protocol
//! v1–v5; this module maps those messages onto `init`, `caps`, `load`,
//! `run`, `cancel`, `unload` and `shutdown`.

use std::collections::{BTreeMap, BTreeSet};

use cfa4_ai_protocol::{
    Caps, Device, ErrorCode, ErrorMessage, Feature, Hello, Limits, Load, Loaded, Message,
    PROTOCOL_VERSION, Run, RunResult, Shutdown, Stats, Unload, WorkerInfo, negotiate, validate,
};

use crate::capability::CapabilityDescriptor;
use crate::error::{SdkError, SdkResult};

/// Session data filled in by `hello` / `init`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkerContext {
    pub host: String,
    pub protocol: u32,
}

/// Cooperative cancel and negotiated protocol for one `run`.
#[derive(Debug, Clone)]
pub struct RunContext {
    pub protocol: u32,
    cancelled: bool,
}

impl RunContext {
    pub fn new(protocol: u32) -> Self {
        Self {
            protocol,
            cancelled: false,
        }
    }

    pub fn cancelled(&self) -> bool {
        self.cancelled
    }

    pub fn request_cancel(&mut self) {
        self.cancelled = true;
    }
}

/// Lifecycle state of a worker process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifecycleState {
    Created,
    Ready,
    Shutdown,
}

impl LifecycleState {
    fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Ready => "ready",
            Self::Shutdown => "shutdown",
        }
    }
}

/// Unified worker contract. Implementations stay free of I/O policy: the
/// lifecycle validates protocol messages and never downloads a model.
pub trait Worker {
    fn init(&mut self, ctx: &WorkerContext) -> SdkResult<()>;
    fn caps(&self, hello: &Hello, protocol: u32) -> SdkResult<Caps>;
    fn load(&mut self, request: &Load) -> SdkResult<Loaded>;
    fn run(&mut self, request: &Run, ctx: &RunContext) -> SdkResult<RunResult>;
    fn cancel(&mut self, job: &str) -> SdkResult<()>;
    fn unload(&mut self, request: &Unload) -> SdkResult<Stats>;
    fn shutdown(&mut self) -> SdkResult<()>;

    fn capabilities(&self) -> &[CapabilityDescriptor] {
        &[]
    }
}

/// Drives a [`Worker`] from protocol messages.
pub struct WorkerLifecycle<W: Worker> {
    worker: W,
    state: LifecycleState,
    context: Option<WorkerContext>,
    loaded: BTreeMap<(String, Device), u64>,
    cancelled: BTreeSet<String>,
    next_id: u64,
}

impl<W: Worker> WorkerLifecycle<W> {
    pub fn new(worker: W) -> Self {
        Self {
            worker,
            state: LifecycleState::Created,
            context: None,
            loaded: BTreeMap::new(),
            cancelled: BTreeSet::new(),
            next_id: 0,
        }
    }

    pub fn state(&self) -> LifecycleState {
        self.state
    }

    pub fn worker(&self) -> &W {
        &self.worker
    }

    pub fn protocol(&self) -> Option<u32> {
        self.context.as_ref().map(|ctx| ctx.protocol)
    }

    /// Handles one already-decoded protocol message and returns the replies.
    pub fn handle(&mut self, message: Message) -> SdkResult<Vec<Message>> {
        validate(&message).map_err(|e| SdkError::protocol(e.to_string()))?;
        match message {
            Message::Hello(hello) => self.on_hello(hello),
            Message::Load(load) => self.on_load(load),
            Message::Run(run) => self.on_run(run),
            Message::Cancel(cancel) => self.on_cancel(&cancel.job),
            Message::Unload(unload) => self.on_unload(unload),
            Message::Shutdown(shutdown) => self.on_shutdown(shutdown),
            other => Err(SdkError::protocol(format!(
                "{} is not a host message",
                other.kind()
            ))),
        }
    }

    fn on_hello(&mut self, hello: Hello) -> SdkResult<Vec<Message>> {
        if self.state != LifecycleState::Created {
            return Err(SdkError::Lifecycle {
                state: self.state.as_str(),
                action: "init",
            });
        }
        let protocol = negotiate(hello.protocol, 1, PROTOCOL_VERSION).ok_or_else(|| {
            SdkError::unsupported(format!("none of protocols 1-{PROTOCOL_VERSION} offered"))
        })?;
        let ctx = WorkerContext {
            host: hello.host.clone(),
            protocol,
        };
        self.worker.init(&ctx)?;
        let mut caps = self.worker.caps(&hello, protocol)?;
        caps.reply_to = hello.id;
        caps.protocol = protocol;
        if protocol < 2 {
            caps.features = None;
        } else if let Some(features) = caps.features.as_mut() {
            features.retain(|feature| protocol >= 5 || *feature != Feature::Stream);
            if protocol < 4 {
                features.retain(|feature| {
                    !matches!(feature, Feature::Matte | Feature::Recurrent | Feature::Seek)
                });
            }
        }
        validate(&Message::Caps(caps.clone())).map_err(|e| SdkError::protocol(e.to_string()))?;
        self.context = Some(ctx);
        self.state = LifecycleState::Ready;
        Ok(vec![Message::Caps(caps)])
    }

    fn on_load(&mut self, load: Load) -> SdkResult<Vec<Message>> {
        self.require_ready("load")?;
        match self.worker.load(&load) {
            Ok(mut loaded) => {
                loaded.reply_to = load.id;
                loaded.implementation = load.implementation.clone();
                self.loaded
                    .insert((load.implementation, load.device), loaded.vram_mb);
                Ok(vec![Message::Loaded(loaded)])
            }
            Err(err) => Ok(vec![self.error_reply(load.id, None, err)]),
        }
    }

    fn on_run(&mut self, run: Run) -> SdkResult<Vec<Message>> {
        self.require_ready("run")?;
        if !self
            .loaded
            .contains_key(&(run.implementation.clone(), run.device))
        {
            return Ok(vec![self.error_reply(
                run.id,
                Some(run.job.clone()),
                SdkError::unsupported(format!(
                    "{} is not loaded on the requested device",
                    run.implementation
                )),
            )]);
        }
        let protocol = self.context.as_ref().map(|ctx| ctx.protocol).unwrap_or(1);
        let mut ctx = RunContext::new(protocol);
        if self.cancelled.contains(&run.job) {
            ctx.request_cancel();
        }
        match self.worker.run(&run, &ctx) {
            Ok(mut result) => {
                if ctx.cancelled() || self.cancelled.contains(&run.job) {
                    self.cancelled.remove(&run.job);
                    return Ok(vec![self.error_reply(
                        run.id,
                        Some(run.job),
                        SdkError::worker(ErrorCode::Cancelled, "cancelled by host"),
                    )]);
                }
                result.reply_to = run.id;
                result.job = run.job;
                result.outputs = run.outputs;
                Ok(vec![Message::Result(result)])
            }
            Err(err) => {
                self.cancelled.remove(&run.job);
                Ok(vec![self.error_reply(run.id, Some(run.job), err)])
            }
        }
    }

    fn on_cancel(&mut self, job: &str) -> SdkResult<Vec<Message>> {
        self.require_ready("cancel")?;
        self.cancelled.insert(job.to_owned());
        self.worker.cancel(job)?;
        Ok(Vec::new())
    }

    fn on_unload(&mut self, unload: Unload) -> SdkResult<Vec<Message>> {
        self.require_ready("unload")?;
        match self.worker.unload(&unload) {
            Ok(mut stats) => {
                stats.reply_to = Some(unload.id);
                if let Some(device) = unload.device {
                    self.loaded.remove(&(unload.implementation.clone(), device));
                } else {
                    self.loaded
                        .retain(|(implementation, _), _| implementation != &unload.implementation);
                }
                Ok(vec![Message::Stats(stats)])
            }
            Err(err) => Ok(vec![self.error_reply(unload.id, None, err)]),
        }
    }

    fn on_shutdown(&mut self, _shutdown: Shutdown) -> SdkResult<Vec<Message>> {
        if self.state == LifecycleState::Shutdown {
            return Err(SdkError::Lifecycle {
                state: self.state.as_str(),
                action: "shutdown",
            });
        }
        self.worker.shutdown()?;
        self.loaded.clear();
        self.state = LifecycleState::Shutdown;
        Ok(Vec::new())
    }

    fn require_ready(&self, action: &'static str) -> SdkResult<()> {
        if self.state == LifecycleState::Ready {
            Ok(())
        } else {
            Err(SdkError::Lifecycle {
                state: self.state.as_str(),
                action,
            })
        }
    }

    fn error_reply(&mut self, reply_to: u64, job: Option<String>, err: SdkError) -> Message {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let code = err.error_code();
        let subcode = match &err {
            SdkError::Worker { subcode, .. } => subcode.clone(),
            _ => None,
        };
        let protocol = self.context.as_ref().map(|ctx| ctx.protocol).unwrap_or(1);
        Message::Error(ErrorMessage {
            id,
            reply_to: Some(reply_to),
            job,
            code,
            message: err.to_string().chars().take(2000).collect(),
            retryable: Some(matches!(
                code,
                ErrorCode::Oom | ErrorCode::ModelError | ErrorCode::Crash
            )),
            subcode: if protocol >= 5 { subcode } else { None },
        })
    }
}

/// Minimal worker used by tests and as a template. It never loads a model.
#[derive(Debug, Default)]
pub struct ReferenceWorker {
    name: String,
    version: String,
    impls: Vec<String>,
}

impl ReferenceWorker {
    pub fn new(name: impl Into<String>, version: impl Into<String>, impls: Vec<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            impls,
        }
    }
}

impl Worker for ReferenceWorker {
    fn init(&mut self, _ctx: &WorkerContext) -> SdkResult<()> {
        if self.name.is_empty() {
            self.name = "cfa4-sdk-ref".into();
        }
        if self.version.is_empty() {
            self.version = "0.2.0".into();
        }
        if self.impls.is_empty() {
            self.impls.push("ref-cpu".into());
        }
        Ok(())
    }

    fn caps(&self, hello: &Hello, protocol: u32) -> SdkResult<Caps> {
        Ok(Caps {
            id: 0,
            reply_to: hello.id,
            protocol,
            worker: WorkerInfo {
                name: self.name.clone(),
                version: self.version.clone(),
                license: Some("MIT OR Apache-2.0".into()),
            },
            impls: self.impls.clone(),
            limits: Limits {
                max_jobs: 1,
                max_buffer_bytes: None,
            },
            devices: Some(vec![Device::Cpu]),
            features: Some(vec![Feature::Cancel, Feature::Progress]),
        })
    }

    fn load(&mut self, request: &Load) -> SdkResult<Loaded> {
        if !self
            .impls
            .iter()
            .any(|item| item == &request.implementation)
        {
            return Err(SdkError::unsupported("unknown implementation"));
        }
        if request.device != Device::Cpu {
            return Err(SdkError::unsupported("reference worker is CPU only"));
        }
        Ok(Loaded {
            id: 0,
            reply_to: request.id,
            implementation: request.implementation.clone(),
            vram_mb: 0,
        })
    }

    fn run(&mut self, request: &Run, ctx: &RunContext) -> SdkResult<RunResult> {
        if ctx.cancelled() {
            return Err(SdkError::worker(ErrorCode::Cancelled, "cancelled by host"));
        }
        Ok(RunResult {
            id: 0,
            reply_to: request.id,
            job: request.job.clone(),
            outputs: request.outputs.clone(),
            metrics: None,
            watermarked: None,
            state: None,
        })
    }

    fn cancel(&mut self, _job: &str) -> SdkResult<()> {
        Ok(())
    }

    fn unload(&mut self, request: &Unload) -> SdkResult<Stats> {
        Ok(Stats {
            id: 0,
            reply_to: Some(request.id),
            loaded: Vec::new(),
            rss_mb: None,
        })
    }

    fn shutdown(&mut self) -> SdkResult<()> {
        Ok(())
    }
}
