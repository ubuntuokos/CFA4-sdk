// SPDX-License-Identifier: MIT OR Apache-2.0
//! V4L2 adapter contract. The SDK never opens a video node.

use cfa4_sdk_core::ConnectionKind;

use super::{AdapterProbe, DeviceAdapter, bind_granted, refuse_donor, unavailable};
use crate::DeviceResult;
use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant};

/// Adapter-boundary V4L2 contract. F6 never issues an ioctl.
#[derive(Debug, Default, Clone, Copy)]
pub struct V4l2Adapter;

impl V4l2Adapter {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceAdapter for V4l2Adapter {
    fn donor_id(&self) -> &'static str {
        "v4l2"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        unavailable("V4L2 is not opened by the SDK")
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Err(refuse_donor("V4L2"))
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)?;
        Err(refuse_donor("V4L2"))
    }
}
