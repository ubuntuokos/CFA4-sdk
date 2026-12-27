// SPDX-License-Identifier: MIT OR Apache-2.0
//! PTP adapter contract. The SDK never opens a camera or a PTP clock.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// Adapter-boundary PTP contract. F6 validates containers only.
#[derive(Debug, Default, Clone, Copy)]
pub struct PtpAdapter;

impl PtpAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for PtpAdapter {
    fn donor_id(&self) -> &'static str {
        "ptp"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("PTP transports are not opened by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("PTP"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("PTP"))
    }
}
