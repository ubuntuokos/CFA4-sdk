// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts for extension donors. Probe never starts a runtime.

mod grpc;
mod lua;
mod otel;
mod protobuf;
mod wasmtime;

use cfa4_sdk_core::ConnectionKind;

use crate::{ExtensionError, ExtensionResult};

pub use grpc::{GrpcAdapter, GrpcFrame, MAX_GRPC_FRAME, parse_grpc_frame};
pub use lua::{LuaAdapter, LuaScan, MAX_LUA_SOURCE, scan_lua_source};
pub use otel::{MAX_OTEL_RECORDS, OpenTelemetryAdapter, OtelHook};
pub use protobuf::{MAX_PROTO_BYTES, ProtoField, ProtobufAdapter, decode_protobuf};
pub use wasmtime::WasmtimeAdapter;

/// Result of a local probe. `started_runtime` stays false in F7.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProbe {
    pub available: bool,
    pub started_runtime: bool,
    pub detail: String,
}

/// Common adapter surface. Implementations never download a donor SDK
/// and never start Wasmtime, gRPC, Lua or an OpenTelemetry exporter.
pub trait ExtensionAdapter {
    fn donor_id(&self) -> &'static str;
    fn connection(&self) -> ConnectionKind;
    fn probe(&self) -> AdapterProbe;
    fn start(&self) -> ExtensionResult<()>;
}

pub(crate) fn unavailable(detail: &str) -> AdapterProbe {
    AdapterProbe {
        available: false,
        started_runtime: false,
        detail: detail.to_string(),
    }
}

pub(crate) fn refuse_donor(name: &str) -> ExtensionError {
    ExtensionError::unsupported(format!(
        "{name} stays behind an external adapter boundary; F7 does not start it"
    ))
}

/// In-process mock adapter. Needs no donor binary.
#[derive(Debug, Default, Clone, Copy)]
pub struct MockExtensionAdapter;

impl MockExtensionAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ExtensionAdapter for MockExtensionAdapter {
    fn donor_id(&self) -> &'static str {
        "extension-mock"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        AdapterProbe {
            available: true,
            started_runtime: false,
            detail: "mock sandbox path".into(),
        }
    }

    fn start(&self) -> ExtensionResult<()> {
        Ok(())
    }
}
