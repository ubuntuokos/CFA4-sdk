// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 Device and Control SDK: device descriptors, host permission grants,
//! capability queries and control-event validation for the F6 donors.
//! Donor source never enters this crate. The SDK never opens a device,
//! starts an external runtime, or downloads a model. Permission and user
//! approval stay with the CFA4 host; a worker may act only on an
//! explicitly granted descriptor.

pub mod adapters;
mod descriptor;
mod events;

use std::fmt;

pub use descriptor::{
    DeviceCapability, DeviceDescriptor, DeviceKind, DeviceSession, HostGrant, MAX_CAPABILITIES,
    MAX_DESCRIPTOR_ID, MAX_GRANT_TOKEN, MockDiscovery,
};
pub use events::{
    GenicamFeature, HidReport, MAX_EVENT_BYTES, MAX_HID_REPORT, MAX_OSC_PACKET, MAX_PTP_CONTAINER,
    MidiMessage, OscMessage, PtpContainer, UsbDeviceDescriptor, V4l2Format, parse_genicam_feature,
    parse_hid_report, parse_midi, parse_osc, parse_ptp_container, parse_usb_device_descriptor,
    parse_v4l2_format,
};

/// Recoverable device SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceError {
    Invalid { message: String },
    Unsupported { message: String },
    Denied { message: String },
}

impl DeviceError {
    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported {
            message: message.into(),
        }
    }

    pub fn denied(message: impl Into<String>) -> Self {
        Self::Denied {
            message: message.into(),
        }
    }
}

impl fmt::Display for DeviceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { message }
            | Self::Unsupported { message }
            | Self::Denied { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for DeviceError {}

pub type DeviceResult<T> = Result<T, DeviceError>;
