// SPDX-License-Identifier: MIT OR Apache-2.0
//! OpenTelemetry adapter contract. Telemetry is off by default. Local
//! records stay in process. The SDK never uploads telemetry.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, ExtensionAdapter, refuse_donor, unavailable};
use crate::policy::SandboxPolicy;
use crate::{ExtensionError, ExtensionResult};

/// Maximum locally retained telemetry records.
pub const MAX_OTEL_RECORDS: usize = 256;
/// Maximum record name length.
pub const MAX_OTEL_NAME: usize = 64;

/// Local telemetry hook. Export never leaves the process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtelHook {
    local_enabled: bool,
    export_opt_in: bool,
    records: Vec<String>,
}

impl OtelHook {
    pub fn from_policy(policy: &SandboxPolicy) -> Self {
        Self {
            local_enabled: policy.telemetry_local(),
            export_opt_in: policy.telemetry_export(),
            records: Vec::new(),
        }
    }

    pub fn local_enabled(&self) -> bool {
        self.local_enabled
    }

    pub fn records(&self) -> &[String] {
        &self.records
    }

    pub fn record(&mut self, name: &str) -> ExtensionResult<()> {
        if !self.local_enabled {
            return Ok(());
        }
        if name.is_empty() || name.len() > MAX_OTEL_NAME {
            return Err(ExtensionError::invalid(
                "telemetry name length is out of range",
            ));
        }
        if self.records.len() >= MAX_OTEL_RECORDS {
            return Err(ExtensionError::limit("telemetry record limit exceeded"));
        }
        self.records.push(name.to_string());
        Ok(())
    }

    /// Return local records when export is opted in. Never opens a network
    /// connection and never uploads.
    pub fn export_local(&self) -> ExtensionResult<Vec<String>> {
        if !self.export_opt_in {
            return Err(ExtensionError::denied("telemetry export is disabled"));
        }
        Ok(self.records.clone())
    }

    pub fn upload(&self) -> ExtensionResult<()> {
        Err(ExtensionError::denied(
            "telemetry upload is disabled; F7 stays local",
        ))
    }
}

/// Optional-runtime OpenTelemetry contract. F7 never starts an exporter.
#[derive(Debug, Default, Clone, Copy)]
pub struct OpenTelemetryAdapter;

impl OpenTelemetryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ExtensionAdapter for OpenTelemetryAdapter {
    fn donor_id(&self) -> &'static str {
        "opentelemetry"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::OptionalRuntime
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("OpenTelemetry export is not started by the SDK")
    }

    fn start(&self) -> ExtensionResult<()> {
        Err(refuse_donor("OpenTelemetry"))
    }
}
