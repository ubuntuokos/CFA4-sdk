// SPDX-License-Identifier: MIT OR Apache-2.0
//! libgphoto2 adapter contract. The SDK never starts libgphoto2.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// External-process libgphoto2 contract. F6 never opens a camera.
#[derive(Debug, Default, Clone, Copy)]
pub struct Libgphoto2Adapter;

impl Libgphoto2Adapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for Libgphoto2Adapter {
    fn donor_id(&self) -> &'static str {
        "libgphoto2"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::ExternalProcess
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("libgphoto2 is not started by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("libgphoto2"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("libgphoto2"))
    }
}
