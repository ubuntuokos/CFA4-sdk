# SPDX-License-Identifier: MIT OR Apache-2.0
"""AI adapter contracts. Probe never starts a donor runtime or downloads a model."""

from .device import AiError, DeviceProbe, DeviceVendor, MemoryKind
from .tensor import MAX_TENSOR_BYTES


class CpuRefBackend:
    backend_id = "cpu-ref"
    vendor = DeviceVendor.CPU

    def probe(self):
        return {
            "available": True,
            "started_runtime": False,
            "detail": "CPU reference path",
        }

    def devices(self):
        return DeviceProbe().enumerate()

    def allocate(self, memory):
        if memory.kind != MemoryKind.HOST:
            raise AiError(
                "CPU reference backend allocates host memory only",
                kind="unsupported",
            )
        if memory.device_id != "cpu-0":
            raise AiError("CPU reference backend uses device cpu-0")
        return bytes(memory.bytes)


class CpuRefInference:
    donor_id = "cpu-ref"
    connection = "adapter"

    def probe(self):
        return {
            "available": True,
            "started_runtime": False,
            "detail": "CPU reference inference",
        }

    def load_local(self, weights):
        if not weights:
            raise AiError("local weights must not be empty")
        if len(weights) > MAX_TENSOR_BYTES:
            raise AiError("local weights exceed MAX_TENSOR_BYTES")

    def infer(self, tensor):
        return tensor.scale_cpu(2.0)


class _DonorInference:
    donor_id = ""
    connection = "optional_runtime"
    _label = ""

    def probe(self):
        return {
            "available": False,
            "started_runtime": False,
            "detail": f"{self._label} is not started by the SDK",
        }

    def load_local(self, weights):
        raise AiError(
            "F3 never downloads a model or enables a runtime",
            kind="unsupported",
        )

    def infer(self, tensor):
        raise AiError(
            f"{self._label} stays behind an external adapter boundary; F3 does not start it",
            kind="unsupported",
        )


class OnnxRuntimeAdapter(_DonorInference):
    donor_id = "onnxruntime"
    connection = "optional_runtime"
    _label = "ONNX Runtime"


class LlamaCppAdapter(_DonorInference):
    donor_id = "llamacpp"
    connection = "external_process"
    _label = "llama.cpp"

    protocol_version = 5
    manifest_version = 8
    stream_feature = "stream"
    runtime_kind = "llamacpp"


class _GpuBackend:
    backend_id = ""
    vendor = DeviceVendor.CPU
    connection = "optional_runtime"
    _label = ""

    def donor_id(self):
        return self.backend_id

    def probe(self):
        return {
            "available": False,
            "started_runtime": False,
            "detail": f"{self._label} is not started by the SDK",
        }

    def devices(self):
        return []

    def allocate(self, memory):
        raise AiError(
            f"{self._label} stays behind an external adapter boundary; F3 does not start it",
            kind="unsupported",
        )


class CudaAdapter(_GpuBackend):
    backend_id = "cuda"
    vendor = DeviceVendor.NVIDIA
    _label = "CUDA"


class RocmHipAdapter(_GpuBackend):
    backend_id = "rocm-hip"
    vendor = DeviceVendor.AMD
    _label = "ROCm/HIP"


class MiGraphXAdapter(_GpuBackend):
    backend_id = "migraphx"
    vendor = DeviceVendor.AMD
    _label = "MIGraphX"


class OpenVinoAdapter(_GpuBackend):
    backend_id = "openvino"
    vendor = DeviceVendor.INTEL
    _label = "OpenVINO"


class TensorRtAdapter(_GpuBackend):
    backend_id = "tensorrt"
    vendor = DeviceVendor.NVIDIA
    _label = "TensorRT"


class TensorRtLlmAdapter(_GpuBackend):
    backend_id = "tensorrt-llm"
    vendor = DeviceVendor.NVIDIA
    _label = "TensorRT-LLM"


class DeepStreamAdapter(_GpuBackend):
    backend_id = "deepstream"
    vendor = DeviceVendor.NVIDIA
    connection = "external_process"
    _label = "DeepStream"


class CuvsAdapter(_GpuBackend):
    backend_id = "cuvs"
    vendor = DeviceVendor.NVIDIA
    _label = "cuVS"


class NvImageCodecAdapter(_GpuBackend):
    backend_id = "nvimagecodec"
    vendor = DeviceVendor.NVIDIA
    _label = "nvImageCodec"


class NvidiaOpticalFlowAdapter(_GpuBackend):
    backend_id = "nvidia-optical-flow"
    vendor = DeviceVendor.NVIDIA
    _label = "NVIDIA Optical Flow SDK"


class VulkanComputeAdapter(_GpuBackend):
    backend_id = "vulkan-compute"
    vendor = DeviceVendor.CPU
    connection = "adapter"
    _label = "Vulkan Compute"
