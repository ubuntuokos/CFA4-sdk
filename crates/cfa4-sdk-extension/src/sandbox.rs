// SPDX-License-Identifier: MIT OR Apache-2.0
//! In-process reference sandbox. Guest operations are checked against the
//! policy. The sandbox never opens a file, never connects a socket and
//! never starts Wasmtime, Lua or another donor runtime.

use crate::policy::SandboxPolicy;
use crate::{ExtensionError, ExtensionResult};

/// One guest request evaluated by the reference sandbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuestOp {
    Alloc { bytes: u64 },
    Step { count: u64 },
    WaitMs { millis: u64 },
    OpenFile { path: String },
    Connect { host: String },
}

/// Snapshot after a successful run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxReport {
    pub memory_used: u64,
    pub cpu_used: u64,
    pub wall_used_ms: u64,
}

/// Deterministic sandbox used by tests and the mock worker.
#[derive(Debug, Clone)]
pub struct ReferenceSandbox {
    policy: SandboxPolicy,
    memory_used: u64,
    cpu_used: u64,
    wall_used_ms: u64,
}

impl ReferenceSandbox {
    pub fn new(policy: SandboxPolicy) -> Self {
        Self {
            policy,
            memory_used: 0,
            cpu_used: 0,
            wall_used_ms: 0,
        }
    }

    pub fn policy(&self) -> &SandboxPolicy {
        &self.policy
    }

    pub fn report(&self) -> SandboxReport {
        SandboxReport {
            memory_used: self.memory_used,
            cpu_used: self.cpu_used,
            wall_used_ms: self.wall_used_ms,
        }
    }

    pub fn apply(&mut self, op: GuestOp) -> ExtensionResult<()> {
        match op {
            GuestOp::Alloc { bytes } => self.alloc(bytes),
            GuestOp::Step { count } => self.step(count),
            GuestOp::WaitMs { millis } => self.wait_ms(millis),
            GuestOp::OpenFile { path } => self.policy.check_fs(&path),
            GuestOp::Connect { host } => self.policy.check_net(&host),
        }
    }

    pub fn run(&mut self, ops: &[GuestOp]) -> ExtensionResult<SandboxReport> {
        for op in ops {
            self.apply(op.clone())?;
        }
        Ok(self.report())
    }

    fn alloc(&mut self, bytes: u64) -> ExtensionResult<()> {
        if bytes == 0 {
            return Err(ExtensionError::invalid("allocation size is zero"));
        }
        let next = self
            .memory_used
            .checked_add(bytes)
            .ok_or_else(|| ExtensionError::limit("memory accounting overflow"))?;
        if next > self.policy.max_memory_bytes() {
            return Err(ExtensionError::limit("memory limit exceeded"));
        }
        self.memory_used = next;
        Ok(())
    }

    fn step(&mut self, count: u64) -> ExtensionResult<()> {
        if count == 0 {
            return Err(ExtensionError::invalid("CPU step count is zero"));
        }
        let next = self
            .cpu_used
            .checked_add(count)
            .ok_or_else(|| ExtensionError::limit("CPU accounting overflow"))?;
        if next > self.policy.max_cpu_steps() {
            return Err(ExtensionError::limit("CPU limit exceeded"));
        }
        self.cpu_used = next;
        Ok(())
    }

    fn wait_ms(&mut self, millis: u64) -> ExtensionResult<()> {
        let next = self
            .wall_used_ms
            .checked_add(millis)
            .ok_or_else(|| ExtensionError::limit("time accounting overflow"))?;
        if next > self.policy.max_wall_ms() {
            return Err(ExtensionError::limit("time limit exceeded"));
        }
        self.wall_used_ms = next;
        Ok(())
    }
}
