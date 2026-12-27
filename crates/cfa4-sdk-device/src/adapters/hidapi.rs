// SPDX-License-Identifier: MIT OR Apache-2.0
//! HIDAPI adapter contract. The SDK never opens a HID device.
//! Only the BSD-3-Clause licence branch is in scope for this SDK.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// Adapter-boundary HIDAPI contract. F6 never opens hidraw.
#[derive(Debug, Default, Clone, Copy)]
pub struct HidapiAdapter;

impl HidapiAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for HidapiAdapter {
    fn donor_id(&self) -> &'static str {
        "hidapi"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("HIDAPI is not started by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("HIDAPI"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("HIDAPI"))
    }
}
