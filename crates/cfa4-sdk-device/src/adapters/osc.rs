// SPDX-License-Identifier: MIT OR Apache-2.0
//! OSC adapter contract. The SDK never opens a UDP or TCP socket.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// Adapter-boundary OSC contract. F6 validates packets only.
#[derive(Debug, Default, Clone, Copy)]
pub struct OscAdapter;

impl OscAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for OscAdapter {
    fn donor_id(&self) -> &'static str {
        "osc"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("OSC sockets are not opened by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("OSC"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("OSC"))
    }
}
