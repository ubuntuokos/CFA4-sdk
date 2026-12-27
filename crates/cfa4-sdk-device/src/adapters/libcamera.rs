// SPDX-License-Identifier: MIT OR Apache-2.0
//! libcamera adapter contract. The SDK never starts libcamera.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// External-process libcamera contract. F6 never opens a camera.
#[derive(Debug, Default, Clone, Copy)]
pub struct LibcameraAdapter;

impl LibcameraAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for LibcameraAdapter {
    fn donor_id(&self) -> &'static str {
        "libcamera"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("libcamera is not started by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("libcamera"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("libcamera"))
    }
}
