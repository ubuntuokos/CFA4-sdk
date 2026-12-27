// SPDX-License-Identifier: MIT OR Apache-2.0
//! Device descriptors and host grants. Discovery never opens hardware.
//! A worker session binds only when the host grant matches the descriptor.

use crate::{DeviceError, DeviceResult};

/// Hard limits so a hostile descriptor cannot allocate without bound.
pub const MAX_DESCRIPTOR_ID: usize = 64;
pub const MAX_GRANT_TOKEN: usize = 64;
pub const MAX_CAPABILITIES: usize = 32;
pub const MAX_LABEL: usize = 128;

/// Device class used by discovery and capability queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Camera,
    Usb,
    Hid,
    Midi,
    Osc,
    Ptp,
    IndustrialCamera,
}

impl DeviceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Camera => "camera",
            Self::Usb => "usb",
            Self::Hid => "hid",
            Self::Midi => "midi",
            Self::Osc => "osc",
            Self::Ptp => "ptp",
            Self::IndustrialCamera => "industrial-camera",
        }
    }

    pub fn parse(value: &str) -> DeviceResult<Self> {
        match value {
            "camera" => Ok(Self::Camera),
            "usb" => Ok(Self::Usb),
            "hid" => Ok(Self::Hid),
            "midi" => Ok(Self::Midi),
            "osc" => Ok(Self::Osc),
            "ptp" => Ok(Self::Ptp),
            "industrial-camera" => Ok(Self::IndustrialCamera),
            _ => Err(DeviceError::invalid("unknown device kind")),
        }
    }
}

/// One capability advertised by a discovered device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceCapability {
    id: String,
}

impl DeviceCapability {
    pub fn new(id: impl Into<String>) -> DeviceResult<Self> {
        let id = id.into();
        validate_token(&id, MAX_DESCRIPTOR_ID, "capability id")?;
        Ok(Self { id })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
}

/// Host-visible device descriptor. Creating one does not open the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceDescriptor {
    id: String,
    donor_id: String,
    kind: DeviceKind,
    label: String,
    capabilities: Vec<DeviceCapability>,
}

impl DeviceDescriptor {
    pub fn new(
        id: impl Into<String>,
        donor_id: impl Into<String>,
        kind: DeviceKind,
        label: impl Into<String>,
        capabilities: Vec<DeviceCapability>,
    ) -> DeviceResult<Self> {
        let id = id.into();
        let donor_id = donor_id.into();
        let label = label.into();
        validate_token(&id, MAX_DESCRIPTOR_ID, "device id")?;
        validate_token(&donor_id, MAX_DESCRIPTOR_ID, "donor id")?;
        if label.is_empty() || label.len() > MAX_LABEL {
            return Err(DeviceError::invalid("device label length is out of range"));
        }
        if capabilities.len() > MAX_CAPABILITIES {
            return Err(DeviceError::invalid("too many device capabilities"));
        }
        Ok(Self {
            id,
            donor_id,
            kind,
            label,
            capabilities,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn donor_id(&self) -> &str {
        &self.donor_id
    }

    pub fn kind(&self) -> DeviceKind {
        self.kind
    }

    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn capabilities(&self) -> &[DeviceCapability] {
        &self.capabilities
    }
}

/// Explicit host grant. The SDK never invents a grant and never asks the
/// user; the CFA4 host owns permission and approval.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostGrant {
    device_id: String,
    token: String,
}

impl HostGrant {
    pub fn new(device_id: impl Into<String>, token: impl Into<String>) -> DeviceResult<Self> {
        let device_id = device_id.into();
        let token = token.into();
        validate_token(&device_id, MAX_DESCRIPTOR_ID, "grant device id")?;
        validate_token(&token, MAX_GRANT_TOKEN, "grant token")?;
        Ok(Self { device_id, token })
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }

    pub fn token(&self) -> &str {
        &self.token
    }
}

/// Bound worker session. Binding does not open hardware.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceSession {
    descriptor: DeviceDescriptor,
    grant: HostGrant,
}

impl DeviceSession {
    /// Bind a descriptor to an explicit host grant.
    ///
    /// Missing, empty or mismatched grants are denied. The session still
    /// does not open a device node, USB handle or network socket.
    pub fn bind(descriptor: DeviceDescriptor, grant: Option<HostGrant>) -> DeviceResult<Self> {
        let grant = grant.ok_or_else(|| {
            DeviceError::denied("worker requires an explicit host grant for this device")
        })?;
        if grant.device_id() != descriptor.id() {
            return Err(DeviceError::denied(
                "host grant does not match the device descriptor",
            ));
        }
        Ok(Self { descriptor, grant })
    }

    pub fn descriptor(&self) -> &DeviceDescriptor {
        &self.descriptor
    }

    pub fn grant(&self) -> &HostGrant {
        &self.grant
    }

    pub fn query_capabilities(&self) -> &[DeviceCapability] {
        self.descriptor.capabilities()
    }
}

/// In-memory mock discovery. Never enumerates real hardware.
#[derive(Debug, Default, Clone)]
pub struct MockDiscovery {
    devices: Vec<DeviceDescriptor>,
}

impl MockDiscovery {
    pub fn new() -> Self {
        Self {
            devices: Vec::new(),
        }
    }

    pub fn insert(&mut self, descriptor: DeviceDescriptor) -> DeviceResult<()> {
        if self.devices.len() >= MAX_CAPABILITIES {
            return Err(DeviceError::invalid("mock discovery is full"));
        }
        self.devices.push(descriptor);
        Ok(())
    }

    pub fn list(&self) -> &[DeviceDescriptor] {
        &self.devices
    }
}

fn validate_token(value: &str, max: usize, what: &str) -> DeviceResult<()> {
    if value.is_empty() || value.len() > max {
        return Err(DeviceError::invalid(format!(
            "{what} length is out of range"
        )));
    }
    if !value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
    {
        return Err(DeviceError::invalid(format!(
            "{what} contains a forbidden byte"
        )));
    }
    Ok(())
}
