// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 Extension SDK: capability-based sandbox contracts and adapter
//! interfaces for Wasmtime, gRPC, Protocol Buffers, Lua and OpenTelemetry.
//! Donor source never enters this crate. The SDK never links native
//! Wasmtime or other FFI, never starts an external runtime, never opens a
//! socket, and never uploads telemetry.

pub mod adapters;
mod policy;
mod sandbox;

use std::fmt;

pub use adapters::{
    GrpcFrame, LuaScan, OtelHook, ProtoField, decode_protobuf, parse_grpc_frame, scan_lua_source,
};
pub use policy::{
    DEFAULT_CPU_STEPS, DEFAULT_MEMORY_BYTES, DEFAULT_WALL_MS, MAX_ALLOWLIST, MAX_HOST, MAX_PATH,
    SandboxPolicy,
};
pub use sandbox::{GuestOp, ReferenceSandbox, SandboxReport};

/// Recoverable extension SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionError {
    Invalid { message: String },
    Unsupported { message: String },
    Denied { message: String },
    Limit { message: String },
}

impl ExtensionError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported {
            message: message.into(),
        }
    }

    pub fn denied(message: impl Into<String>) -> Self {
        Self::Denied {
            message: message.into(),
        }
    }

    pub fn limit(message: impl Into<String>) -> Self {
        Self::Limit {
            message: message.into(),
        }
    }
}

impl fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { message }
            | Self::Unsupported { message }
            | Self::Denied { message }
            | Self::Limit { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for ExtensionError {}

pub type ExtensionResult<T> = Result<T, ExtensionError>;
