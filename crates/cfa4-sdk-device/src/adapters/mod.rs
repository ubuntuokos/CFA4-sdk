// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts for device donors. Probe never opens hardware.

mod genicam;
mod hidapi;
mod libcamera;
mod libgphoto2;
mod libusb;
mod midi;
mod osc;
mod ptp;
mod v4l2;

use cfa4_sdk_core::ConnectionKind;

use crate::descriptor::{DeviceDescriptor, DeviceSession, HostGrant, MockDiscovery};
use crate::{DeviceError, DeviceResult};

pub use genicam::GenicamAdapter;
pub use hidapi::HidapiAdapter;
pub use libcamera::LibcameraAdapter;
pub use libgphoto2::Libgphoto2Adapter;
pub use libusb::LibusbAdapter;
pub use midi::MidiAdapter;
pub use osc::OscAdapter;
pub use ptp::PtpAdapter;
pub use v4l2::V4l2Adapter;

/// Result of a local probe. `opened_device` stays false in F6.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProbe {
    pub available: bool,
    pub opened_device: bool,
    pub detail: String,
}

/// Common adapter surface. Implementations never download a donor SDK
/// and never open a device node, USB handle or network socket.
pub trait DeviceAdapter {
    fn donor_id(&self) -> &'static str;
    fn connection(&self) -> ConnectionKind;
    fn probe(&self) -> AdapterProbe;
    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>>;
    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession>;
}

pub(crate) fn unavailable(detail: &str) -> AdapterProbe {
    AdapterProbe {
        available: false,
        opened_device: false,
        detail: detail.to_string(),
    }
}

pub(crate) fn refuse_donor(name: &str) -> DeviceError {
    DeviceError::unsupported(format!(
        "{name} stays behind an external adapter boundary; F6 does not open it"
    ))
}

pub(crate) fn bind_granted(
    descriptor: DeviceDescriptor,
    grant: Option<HostGrant>,
) -> DeviceResult<DeviceSession> {
    DeviceSession::bind(descriptor, grant)
}

/// In-process mock adapter. Needs no donor binary and no hardware.
#[derive(Debug, Default, Clone)]
pub struct MockDeviceAdapter {
    discovery: MockDiscovery,
}

impl MockDeviceAdapter {
    pub fn new() -> Self {
        Self {
            discovery: MockDiscovery::new(),
        }
    }

    pub fn insert(&mut self, descriptor: DeviceDescriptor) -> DeviceResult<()> {
        self.discovery.insert(descriptor)
    }
}

impl DeviceAdapter for MockDeviceAdapter {
    fn donor_id(&self) -> &'static str {
        "device-mock"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        AdapterProbe {
            available: true,
            opened_device: false,
            detail: "mock discovery path".into(),
        }
    }

    fn discover(&self) -> DeviceResult<Vec<DeviceDescriptor>> {
        Ok(self.discovery.list().to_vec())
    }

    fn bind(
        &self,
        descriptor: DeviceDescriptor,
        grant: Option<HostGrant>,
    ) -> DeviceResult<DeviceSession> {
        bind_granted(descriptor, grant)
    }
}
