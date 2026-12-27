// SPDX-License-Identifier: MIT OR Apache-2.0
//! libusb adapter contract. The SDK never opens a USB device.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// External-process libusb contract. F6 never claims a USB interface.
#[derive(Debug, Default, Clone, Copy)]
pub struct LibusbAdapter;

impl LibusbAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for LibusbAdapter {
    fn donor_id(&self) -> &'static str {
        "libusb"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("libusb is not started by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("libusb"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("libusb"))
    }
}
