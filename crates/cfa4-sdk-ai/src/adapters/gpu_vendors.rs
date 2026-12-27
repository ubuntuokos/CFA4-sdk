// SPDX-License-Identifier: MIT OR Apache-2.0
//! GPU vendor adapter contracts. Closed NVIDIA SDKs stay outside this repo.
//! Probe never starts a runtime.

use cfa4_sdk_core::ConnectionKind;

use crate::AiResult;
use crate::backend::{BackendProbe, ComputeBackend, refuse_donor, unavailable};
use crate::device::{DeviceDescriptor, DeviceVendor, MemoryDescriptor};

macro_rules! gpu_backend {
    ($name:ident, $id:expr, $label:expr, $vendor:expr, $connection:expr) => {
        #[derive(Debug, Default, Clone, Copy)]
        pub struct $name;

        impl $name {
            pub fn new() -> Self {
                Self
            }

            pub fn donor_id(&self) -> &'static str {
                $id
            }

            pub fn connection(&self) -> ConnectionKind {
                $connection
            }
        }

        impl ComputeBackend for $name {
            fn backend_id(&self) -> &'static str {
                $id
            }

            fn vendor(&self) -> DeviceVendor {
                $vendor
            }

            fn probe(&self) -> BackendProbe {
                unavailable(concat!($label, " is not started by the SDK"))
            }

            fn devices(&self) -> AiResult<Vec<DeviceDescriptor>> {
                Ok(Vec::new())
            }

            fn allocate(&self, _memory: &MemoryDescriptor) -> AiResult<Vec<u8>> {
                Err(refuse_donor($label))
            }
        }
    };
}

gpu_backend!(
    CudaAdapter,
    "cuda",
    "CUDA",
    DeviceVendor::Nvidia,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    RocmHipAdapter,
    "rocm-hip",
    "ROCm/HIP",
    DeviceVendor::Amd,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    MiGraphXAdapter,
    "migraphx",
    "MIGraphX",
    DeviceVendor::Amd,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    OpenVinoAdapter,
    "openvino",
    "OpenVINO",
    DeviceVendor::Intel,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    TensorRtAdapter,
    "tensorrt",
    "TensorRT",
    DeviceVendor::Nvidia,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    TensorRtLlmAdapter,
    "tensorrt-llm",
    "TensorRT-LLM",
    DeviceVendor::Nvidia,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    DeepStreamAdapter,
    "deepstream",
    "DeepStream",
    DeviceVendor::Nvidia,
    ConnectionKind::ExternalProcess
);
gpu_backend!(
    CuvsAdapter,
    "cuvs",
    "cuVS",
    DeviceVendor::Nvidia,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    NvImageCodecAdapter,
    "nvimagecodec",
    "nvImageCodec",
    DeviceVendor::Nvidia,
    ConnectionKind::OptionalRuntime
);
gpu_backend!(
    NvidiaOpticalFlowAdapter,
    "nvidia-optical-flow",
    "NVIDIA Optical Flow SDK",
    DeviceVendor::Nvidia,
    ConnectionKind::OptionalRuntime
);
