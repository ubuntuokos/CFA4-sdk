// SPDX-License-Identifier: MIT OR Apache-2.0
//! Wasmtime adapter contract. The SDK never links native Wasmtime.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, ExtensionAdapter, refuse_donor, unavailable};
use crate::ExtensionResult;

/// Adapter-boundary Wasmtime contract. F7 does not instantiate a module.
#[derive(Debug, Default, Clone, Copy)]
pub struct WasmtimeAdapter;

impl WasmtimeAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl ExtensionAdapter for WasmtimeAdapter {
    fn donor_id(&self) -> &'static str {
        "wasmtime"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("Wasmtime is not started by the SDK")
    }

    fn start(&self) -> ExtensionResult<()> {
        Err(refuse_donor("Wasmtime"))
    }
}
