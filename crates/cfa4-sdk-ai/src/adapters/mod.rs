// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts for AI and GPU donors. Probe never starts a runtime
//! and never downloads a model.

mod gpu_vendors;
mod llamacpp;
mod onnx;
mod vulkan;

pub use gpu_vendors::{
    CudaAdapter, CuvsAdapter, DeepStreamAdapter, MiGraphXAdapter, NvImageCodecAdapter,
    NvidiaOpticalFlowAdapter, OpenVinoAdapter, RocmHipAdapter, TensorRtAdapter, TensorRtLlmAdapter,
};
pub use llamacpp::LlamaCppAdapter;
pub use onnx::OnnxRuntimeAdapter;
pub use vulkan::VulkanComputeAdapter;

pub use crate::backend::{CpuRefBackend, CpuRefInference};
