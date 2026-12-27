// SPDX-License-Identifier: MIT OR Apache-2.0
//! Vendor-neutral device and memory descriptors. CPU is always present.
//! GPU vendors are described, never claimed as supported without evidence.

use crate::{AiError, AiResult};

/// Maximum devices a probe may return. Hostile lists cannot grow without bound.
pub const MAX_DEVICES: usize = 64;
/// Hard cap for one memory allocation described by this SDK.
pub const MAX_MEMORY_BYTES: usize = 64 * 1024 * 1024;

/// Compute vendor. NVIDIA is never the only path: CPU is required.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceVendor {
    Cpu,
    Nvidia,
    Amd,
    Intel,
}

impl DeviceVendor {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Nvidia => "nvidia",
            Self::Amd => "amd",
            Self::Intel => "intel",
        }
    }

    pub fn parse(value: &str) -> AiResult<Self> {
        match value {
            "cpu" => Ok(Self::Cpu),
            "nvidia" => Ok(Self::Nvidia),
            "amd" => Ok(Self::Amd),
            "intel" => Ok(Self::Intel),
            _ => Err(AiError::invalid("unknown device vendor")),
        }
    }
}

/// Where a buffer lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryKind {
    Host,
    Device,
    Shared,
}

impl MemoryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Host => "host",
            Self::Device => "device",
            Self::Shared => "shared",
        }
    }

    pub fn parse(value: &str) -> AiResult<Self> {
        match value {
            "host" => Ok(Self::Host),
            "device" => Ok(Self::Device),
            "shared" => Ok(Self::Shared),
            _ => Err(AiError::invalid("unknown memory kind")),
        }
    }
}

/// One compute device. Sizes from the caller are hostile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceDescriptor {
    id: String,
    vendor: DeviceVendor,
    name: String,
    memory_bytes: u64,
}

impl DeviceDescriptor {
    pub fn new(
        id: impl Into<String>,
        vendor: DeviceVendor,
        name: impl Into<String>,
        memory_bytes: u64,
    ) -> AiResult<Self> {
        let id = id.into();
        let name = name.into();
        if id.is_empty() || id.len() > 64 {
            return Err(AiError::invalid("device id length is out of range"));
        }
        if name.is_empty() || name.len() > 128 {
            return Err(AiError::invalid("device name length is out of range"));
        }
        if memory_bytes == 0 {
            return Err(AiError::invalid("device memory must be positive"));
        }
        Ok(Self {
            id,
            vendor,
            name,
            memory_bytes,
        })
    }

    pub fn cpu_host() -> Self {
        Self {
            id: "cpu-0".into(),
            vendor: DeviceVendor::Cpu,
            name: "CPU reference device".into(),
            memory_bytes: MAX_MEMORY_BYTES as u64,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn vendor(&self) -> DeviceVendor {
        self.vendor
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn memory_bytes(&self) -> u64 {
        self.memory_bytes
    }
}

/// Bounded memory request for a backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemoryDescriptor {
    kind: MemoryKind,
    bytes: usize,
    device_id: String,
}

impl MemoryDescriptor {
    pub fn new(kind: MemoryKind, bytes: usize, device_id: impl Into<String>) -> AiResult<Self> {
        let device_id = device_id.into();
        if bytes == 0 || bytes > MAX_MEMORY_BYTES {
            return Err(AiError::invalid("memory size is out of range"));
        }
        if device_id.is_empty() || device_id.len() > 64 {
            return Err(AiError::invalid("memory device id length is out of range"));
        }
        Ok(Self {
            kind,
            bytes,
            device_id,
        })
    }

    pub fn kind(&self) -> MemoryKind {
        self.kind
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }

    pub fn device_id(&self) -> &str {
        &self.device_id
    }
}

/// Local device probe. It never starts a GPU runtime.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeviceProbe;

impl DeviceProbe {
    pub fn new() -> Self {
        Self
    }

    /// Always returns the CPU device. GPU entries stay absent until a
    /// measured probe exists; this method never claims NVIDIA, AMD or Intel
    /// hardware support.
    pub fn enumerate(&self) -> AiResult<Vec<DeviceDescriptor>> {
        let devices = vec![DeviceDescriptor::cpu_host()];
        if devices.len() > MAX_DEVICES {
            return Err(AiError::invalid("device list exceeds MAX_DEVICES"));
        }
        Ok(devices)
    }

    pub fn cpu_fallback_required(vendors: &[DeviceVendor]) -> bool {
        vendors.iter().any(|vendor| *vendor != DeviceVendor::Cpu)
    }
}
