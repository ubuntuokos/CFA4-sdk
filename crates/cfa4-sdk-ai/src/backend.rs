// SPDX-License-Identifier: MIT OR Apache-2.0
//! Unified compute and inference contracts. Probe never starts a runtime
//! and never downloads a model.

use crate::device::{DeviceDescriptor, DeviceProbe, DeviceVendor, MemoryDescriptor};
use crate::tensor::Tensor;
use crate::{AiError, AiResult};

/// Result of a local backend or adapter probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendProbe {
    pub available: bool,
    pub started_runtime: bool,
    pub detail: String,
}

/// Vendor-neutral compute backend. CPU is the required reference path.
pub trait ComputeBackend {
    fn backend_id(&self) -> &'static str;
    fn vendor(&self) -> DeviceVendor;
    fn probe(&self) -> BackendProbe;
    fn devices(&self) -> AiResult<Vec<DeviceDescriptor>>;
    fn allocate(&self, memory: &MemoryDescriptor) -> AiResult<Vec<u8>>;
}

/// Inference adapter. `load` never downloads weights.
pub trait InferenceAdapter {
    fn donor_id(&self) -> &'static str;
    fn connection(&self) -> cfa4_sdk_core::ConnectionKind;
    fn probe(&self) -> BackendProbe;
    fn load_local(&self, weights: &[u8]) -> AiResult<()>;
    fn infer(&self, input: &Tensor) -> AiResult<Tensor>;
}

/// In-process CPU reference backend. Needs no donor binary.
#[derive(Debug, Default, Clone, Copy)]
pub struct CpuRefBackend;

impl CpuRefBackend {
    pub fn new() -> Self {
        Self
    }
}

impl ComputeBackend for CpuRefBackend {
    fn backend_id(&self) -> &'static str {
        "cpu-ref"
    }

    fn vendor(&self) -> DeviceVendor {
        DeviceVendor::Cpu
    }

    fn probe(&self) -> BackendProbe {
        BackendProbe {
            available: true,
            started_runtime: false,
            detail: "CPU reference path".into(),
        }
    }

    fn devices(&self) -> AiResult<Vec<DeviceDescriptor>> {
        DeviceProbe::new().enumerate()
    }

    fn allocate(&self, memory: &MemoryDescriptor) -> AiResult<Vec<u8>> {
        if memory.kind() != crate::MemoryKind::Host {
            return Err(AiError::unsupported(
                "CPU reference backend allocates host memory only",
            ));
        }
        if memory.device_id() != "cpu-0" {
            return Err(AiError::invalid("CPU reference backend uses device cpu-0"));
        }
        Ok(vec![0; memory.bytes()])
    }
}

/// CPU reference inference: scale by 2. Local weights are accepted and ignored
/// after a non-empty check; nothing is downloaded.
#[derive(Debug, Default, Clone, Copy)]
pub struct CpuRefInference;

impl CpuRefInference {
    pub fn new() -> Self {
        Self
    }
}

impl InferenceAdapter for CpuRefInference {
    fn donor_id(&self) -> &'static str {
        "cpu-ref"
    }

    fn connection(&self) -> cfa4_sdk_core::ConnectionKind {
        cfa4_sdk_core::ConnectionKind::Adapter
    }

    fn probe(&self) -> BackendProbe {
        BackendProbe {
            available: true,
            started_runtime: false,
            detail: "CPU reference inference".into(),
        }
    }

    fn load_local(&self, weights: &[u8]) -> AiResult<()> {
        if weights.is_empty() {
            return Err(AiError::invalid("local weights must not be empty"));
        }
        if weights.len() > crate::MAX_TENSOR_BYTES {
            return Err(AiError::invalid("local weights exceed MAX_TENSOR_BYTES"));
        }
        Ok(())
    }

    fn infer(&self, input: &Tensor) -> AiResult<Tensor> {
        input.scale_cpu(2.0)
    }
}

/// Choose a backend. GPU requests fall back to CPU unless a measured GPU
/// backend is supplied by the caller. This helper never enables a runtime.
pub fn negotiate_backend<'a>(
    requested: DeviceVendor,
    cpu: &'a dyn ComputeBackend,
    gpu: Option<&'a dyn ComputeBackend>,
) -> AiResult<&'a dyn ComputeBackend> {
    if requested == DeviceVendor::Cpu {
        if cpu.vendor() != DeviceVendor::Cpu {
            return Err(AiError::invalid("CPU fallback backend must be CPU"));
        }
        return Ok(cpu);
    }
    if let Some(backend) = gpu {
        let probe = backend.probe();
        if probe.available && !probe.started_runtime && backend.vendor() == requested {
            return Ok(backend);
        }
    }
    if cpu.vendor() != DeviceVendor::Cpu || !cpu.probe().available {
        return Err(AiError::unsupported(
            "GPU path unavailable and CPU fallback is missing",
        ));
    }
    Ok(cpu)
}

pub(crate) fn unavailable(detail: &str) -> BackendProbe {
    BackendProbe {
        available: false,
        started_runtime: false,
        detail: detail.to_string(),
    }
}

pub(crate) fn refuse_donor(name: &str) -> AiError {
    AiError::unsupported(format!(
        "{name} stays behind an external adapter boundary; F3 does not start it"
    ))
}

pub(crate) fn refuse_download() -> AiError {
    AiError::unsupported("F3 never downloads a model or enables a runtime")
}
