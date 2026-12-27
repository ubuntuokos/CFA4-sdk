# SPDX-License-Identifier: MIT OR Apache-2.0
"""CFA4 AI and GPU SDK for Python: backends, devices and adapter contracts."""

from .adapters import (
    CpuRefBackend,
    CpuRefInference,
    CudaAdapter,
    CuvsAdapter,
    DeepStreamAdapter,
    LlamaCppAdapter,
    MiGraphXAdapter,
    NvidiaOpticalFlowAdapter,
    NvImageCodecAdapter,
    OnnxRuntimeAdapter,
    OpenVinoAdapter,
    RocmHipAdapter,
    TensorRtAdapter,
    TensorRtLlmAdapter,
    VulkanComputeAdapter,
)
from .backend import negotiate_backend
from .device import (
    MAX_DEVICES,
    MAX_MEMORY_BYTES,
    AiError,
    DeviceDescriptor,
    DeviceProbe,
    DeviceVendor,
    MemoryDescriptor,
    MemoryKind,
)
from .tensor import MAX_RANK, MAX_TENSOR_BYTES, Tensor, TensorDType

LLAMACPP_PROTOCOL_VERSION = 5
LLAMACPP_MANIFEST_VERSION = 8
LLAMACPP_STREAM_FEATURE = "stream"

__all__ = [
    "LLAMACPP_MANIFEST_VERSION",
    "LLAMACPP_PROTOCOL_VERSION",
    "LLAMACPP_STREAM_FEATURE",
    "MAX_DEVICES",
    "MAX_MEMORY_BYTES",
    "MAX_RANK",
    "MAX_TENSOR_BYTES",
    "AiError",
    "CpuRefBackend",
    "CpuRefInference",
    "CudaAdapter",
    "CuvsAdapter",
    "DeepStreamAdapter",
    "DeviceDescriptor",
    "DeviceProbe",
    "DeviceVendor",
    "LlamaCppAdapter",
    "MemoryDescriptor",
    "MemoryKind",
    "MiGraphXAdapter",
    "NvImageCodecAdapter",
    "NvidiaOpticalFlowAdapter",
    "OnnxRuntimeAdapter",
    "OpenVinoAdapter",
    "RocmHipAdapter",
    "Tensor",
    "TensorDType",
    "TensorRtAdapter",
    "TensorRtLlmAdapter",
    "VulkanComputeAdapter",
    "negotiate_backend",
]
