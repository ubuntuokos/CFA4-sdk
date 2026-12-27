// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 AI and GPU SDK: compute backends, device and memory descriptors,
//! and inference adapter contracts. Donor source never enters this crate.
//! External runtimes are never started automatically and models are never
//! downloaded.

pub mod adapters;
mod backend;
mod device;
mod tensor;

use std::fmt;

pub use backend::{
    BackendProbe, ComputeBackend, CpuRefBackend, CpuRefInference, InferenceAdapter,
    negotiate_backend,
};
pub use device::{
    DeviceDescriptor, DeviceProbe, DeviceVendor, MAX_DEVICES, MAX_MEMORY_BYTES, MemoryDescriptor,
    MemoryKind,
};
pub use tensor::{MAX_RANK, MAX_TENSOR_BYTES, Tensor, TensorDType};

/// Recoverable AI SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiError {
    Invalid { message: String },
    Unsupported { message: String },
}

impl AiError {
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
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid { message } | Self::Unsupported { message } => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for AiError {}

pub type AiResult<T> = Result<T, AiError>;

/// Protocol version that the llama.cpp adapter must keep speaking.
pub const LLAMACPP_PROTOCOL_VERSION: u32 = 5;
/// Manifest version that keeps `runtime.kind = "llamacpp"`.
pub const LLAMACPP_MANIFEST_VERSION: u32 = 8;
/// Protocol feature used by the existing llama.cpp stream contract.
pub const LLAMACPP_STREAM_FEATURE: &str = "stream";
