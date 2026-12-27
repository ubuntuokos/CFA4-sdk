// SPDX-License-Identifier: MIT OR Apache-2.0
//! GenICam adapter contract. The SDK never loads GenApi.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// Adapter-boundary GenICam contract. F6 never loads a transport layer.
#[derive(Debug, Default, Clone, Copy)]
pub struct GenicamAdapter;

impl GenicamAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for GenicamAdapter {
    fn donor_id(&self) -> &'static str {
        "genicam"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("GenICam is not started by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("GenICam"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("GenICam"))
    }
}
