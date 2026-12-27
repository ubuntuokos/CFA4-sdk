// SPDX-License-Identifier: MIT OR Apache-2.0
//! Capability-based sandbox policy. The default grants no filesystem,
//! network or telemetry export. Every identifier from the caller is hostile.

use crate::{ExtensionError, ExtensionResult};

/// Default guest memory ceiling.
pub const DEFAULT_MEMORY_BYTES: u64 = 1_048_576;
/// Default guest CPU step budget.
pub const DEFAULT_CPU_STEPS: u64 = 100_000;
/// Default guest wall-clock budget in milliseconds.
pub const DEFAULT_WALL_MS: u64 = 1_000;
/// Maximum allow-list entries.
pub const MAX_ALLOWLIST: usize = 32;
/// Maximum path length.
pub const MAX_PATH: usize = 256;
/// Maximum host length.
pub const MAX_HOST: usize = 253;

/// Host-issued sandbox limits. Creating a policy does not start a runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxPolicy {
    max_memory_bytes: u64,
    max_cpu_steps: u64,
    max_wall_ms: u64,
    fs_allow: Vec<String>,
    net_allow: Vec<String>,
    telemetry_local: bool,
    telemetry_export: bool,
}

impl Default for SandboxPolicy {
    fn default() -> Self {
        Self {
            max_memory_bytes: DEFAULT_MEMORY_BYTES,
            max_cpu_steps: DEFAULT_CPU_STEPS,
            max_wall_ms: DEFAULT_WALL_MS,
            fs_allow: Vec::new(),
            net_allow: Vec::new(),
            telemetry_local: false,
            telemetry_export: false,
        }
    }
}

impl SandboxPolicy {
    /// Zero external access: no files, no network, telemetry off.
    pub fn locked_down() -> Self {
        Self::default()
    }

    pub fn max_memory_bytes(&self) -> u64 {
        self.max_memory_bytes
    }

    pub fn max_cpu_steps(&self) -> u64 {
        self.max_cpu_steps
    }

    pub fn max_wall_ms(&self) -> u64 {
        self.max_wall_ms
    }

    pub fn fs_allow(&self) -> &[String] {
        &self.fs_allow
    }

    pub fn net_allow(&self) -> &[String] {
        &self.net_allow
    }

    pub fn telemetry_local(&self) -> bool {
        self.telemetry_local
    }

    pub fn telemetry_export(&self) -> bool {
        self.telemetry_export
    }

    pub fn with_memory_bytes(mut self, bytes: u64) -> ExtensionResult<Self> {
        if bytes == 0 || bytes > 64 * 1024 * 1024 {
            return Err(ExtensionError::invalid("memory limit is out of range"));
        }
        self.max_memory_bytes = bytes;
        Ok(self)
    }

    pub fn with_cpu_steps(mut self, steps: u64) -> ExtensionResult<Self> {
        if steps == 0 || steps > 10_000_000 {
            return Err(ExtensionError::invalid("CPU step limit is out of range"));
        }
        self.max_cpu_steps = steps;
        Ok(self)
    }

    pub fn with_wall_ms(mut self, wall_ms: u64) -> ExtensionResult<Self> {
        if wall_ms == 0 || wall_ms > 60_000 {
            return Err(ExtensionError::invalid("time limit is out of range"));
        }
        self.max_wall_ms = wall_ms;
        Ok(self)
    }

    pub fn allow_fs_prefix(mut self, prefix: impl Into<String>) -> ExtensionResult<Self> {
        let prefix = prefix.into();
        validate_rel_path(&prefix)?;
        if self.fs_allow.len() >= MAX_ALLOWLIST {
            return Err(ExtensionError::invalid("filesystem allow-list is full"));
        }
        if !self.fs_allow.iter().any(|item| item == &prefix) {
            self.fs_allow.push(prefix);
        }
        Ok(self)
    }

    pub fn allow_net_host(mut self, host: impl Into<String>) -> ExtensionResult<Self> {
        let host = host.into();
        validate_host(&host)?;
        if self.net_allow.len() >= MAX_ALLOWLIST {
            return Err(ExtensionError::invalid("network allow-list is full"));
        }
        if !self.net_allow.iter().any(|item| item == &host) {
            self.net_allow.push(host);
        }
        Ok(self)
    }

    pub fn with_telemetry_local(mut self, enabled: bool) -> Self {
        self.telemetry_local = enabled;
        if !enabled {
            self.telemetry_export = false;
        }
        self
    }

    pub fn with_telemetry_export(mut self, enabled: bool) -> ExtensionResult<Self> {
        if enabled && !self.telemetry_local {
            return Err(ExtensionError::denied(
                "telemetry export requires local telemetry to be enabled first",
            ));
        }
        self.telemetry_export = enabled;
        Ok(self)
    }

    pub fn check_fs(&self, path: &str) -> ExtensionResult<()> {
        validate_rel_path(path)?;
        if self
            .fs_allow
            .iter()
            .any(|prefix| path_is_under(path, prefix))
        {
            Ok(())
        } else {
            Err(ExtensionError::denied("filesystem access is denied"))
        }
    }

    pub fn check_net(&self, host: &str) -> ExtensionResult<()> {
        validate_host(host)?;
        if self.net_allow.iter().any(|allowed| allowed == host) {
            Ok(())
        } else {
            Err(ExtensionError::denied("network access is denied"))
        }
    }
}

pub(crate) fn validate_rel_path(path: &str) -> ExtensionResult<()> {
    if path.is_empty() || path.len() > MAX_PATH {
        return Err(ExtensionError::invalid("path length is out of range"));
    }
    if path.starts_with('/') || path.starts_with('\\') || path.contains('\0') {
        return Err(ExtensionError::denied("absolute or hostile path is denied"));
    }
    if path
        .split(['/', '\\'])
        .any(|part| part == ".." || part.is_empty())
    {
        return Err(ExtensionError::denied("path traversal is denied"));
    }
    Ok(())
}

pub(crate) fn validate_host(host: &str) -> ExtensionResult<()> {
    if host.is_empty() || host.len() > MAX_HOST {
        return Err(ExtensionError::invalid("host length is out of range"));
    }
    if host.contains('\0') || host.contains('/') || host.contains(':') || host.contains(' ') {
        return Err(ExtensionError::invalid("host is invalid"));
    }
    if !host
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
    {
        return Err(ExtensionError::invalid("host is invalid"));
    }
    Ok(())
}

fn path_is_under(path: &str, prefix: &str) -> bool {
    path == prefix || path.starts_with(&format!("{prefix}/"))
}
