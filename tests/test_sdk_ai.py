# SPDX-License-Identifier: MIT OR Apache-2.0
"""AI SDK: Python parity with the Rust backend, tensor and adapter contracts."""

import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.ai import (
    AiError,
    CpuRefBackend,
    CpuRefInference,
    CudaAdapter,
    DeepStreamAdapter,
    DeviceProbe,
    DeviceVendor,
    LlamaCppAdapter,
    MemoryDescriptor,
    MemoryKind,
    OnnxRuntimeAdapter,
    Tensor,
    TensorDType,
    VulkanComputeAdapter,
    negotiate_backend,
)
from cfa4_sdk.registry import SdkRegistry


class TensorApi(unittest.TestCase):
    def test_scale_cpu(self):
        tensor = Tensor([2], TensorDType.F32, [1.5, -2.0])
        out = tensor.scale_cpu(2.0)
        self.assertEqual(out.data, [3.0, -4.0])

    def test_hostile_shapes_are_rejected(self):
        with self.assertRaises(AiError):
            Tensor([], TensorDType.F32, [])
        with self.assertRaises(AiError):
            Tensor([0], TensorDType.F32, [])
        with self.assertRaises(AiError):
            Tensor([2], TensorDType.F32, [1.0])
        with self.assertRaises(AiError):
            Tensor.zeros([2**32 - 1, 2**32 - 1], TensorDType.F32)


class BackendApi(unittest.TestCase):
    def test_cpu_probe_lists_only_cpu(self):
        devices = DeviceProbe().enumerate()
        self.assertEqual(len(devices), 1)
        self.assertEqual(devices[0].vendor, DeviceVendor.CPU)

    def test_cpu_backend_allocates_host_memory(self):
        backend = CpuRefBackend()
        self.assertTrue(backend.probe()["available"])
        memory = MemoryDescriptor(MemoryKind.HOST, 16, "cpu-0")
        self.assertEqual(len(backend.allocate(memory)), 16)

    def test_gpu_falls_back_to_cpu(self):
        chosen = negotiate_backend(DeviceVendor.NVIDIA, CpuRefBackend(), CudaAdapter())
        self.assertEqual(chosen.backend_id, "cpu-ref")

    def test_cpu_inference_scales_without_download(self):
        adapter = CpuRefInference()
        adapter.load_local(b"local-ref")
        out = adapter.infer(Tensor([2], TensorDType.F32, [1.0, 2.0]))
        self.assertEqual(out.data, [2.0, 4.0])


class AdapterApi(unittest.TestCase):
    def test_donor_adapters_do_not_autostart_runtime(self):
        tensor = Tensor([1], TensorDType.F32, [1.0])
        for adapter in (OnnxRuntimeAdapter(), LlamaCppAdapter()):
            probe = adapter.probe()
            self.assertFalse(probe["available"], adapter.donor_id)
            self.assertFalse(probe["started_runtime"], adapter.donor_id)
            with self.assertRaises(AiError):
                adapter.load_local(b"x")
            with self.assertRaises(AiError):
                adapter.infer(tensor)
        for backend in (CudaAdapter(), DeepStreamAdapter(), VulkanComputeAdapter()):
            probe = backend.probe()
            self.assertFalse(probe["available"], backend.backend_id)
            self.assertFalse(probe["started_runtime"], backend.backend_id)
            self.assertEqual(backend.devices(), [])

    def test_llamacpp_preserves_v5_and_v8(self):
        adapter = LlamaCppAdapter()
        self.assertEqual(adapter.protocol_version, 5)
        self.assertEqual(adapter.manifest_version, 8)
        self.assertEqual(adapter.stream_feature, "stream")
        self.assertEqual(adapter.runtime_kind, "llamacpp")
        text = (ROOT / "examples" / "manifests" / "llm-llamacpp.toml").read_text(
            encoding="utf-8"
        )
        self.assertIn("manifest_version = 8", text)
        self.assertIn('kind      = "llamacpp"', text)
        self.assertIn("protocol  = 5", text)

    def test_connection_kinds(self):
        self.assertEqual(LlamaCppAdapter().connection, "external_process")
        self.assertEqual(DeepStreamAdapter().connection, "external_process")
        self.assertEqual(VulkanComputeAdapter().connection, "adapter")
        self.assertEqual(OnnxRuntimeAdapter().connection, "optional_runtime")


class RegistryF3(unittest.TestCase):
    def test_verified_and_planned_f3_donors(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        verified = {
            "onnxruntime": ("1.32.0", "fab30a46491a40f5e4c968b80e8a59acbbb91b53"),
            "llamacpp": ("1.2.0", "7b923e60af99239b876f33c192b736623ab573cf"),
            "migraphx": ("2.19.0", "92f34981c5fdf2bb6ced168404193b216aab8afe"),
            "openvino": ("2026.5.1", "ab249a03430353404a8946c3dca889f7a469d78f"),
            "tensorrt-llm": ("1.3.0", "c66df86d8aab46949d25e072edce20a541f7aea6"),
            "deepstream": ("9.2.0", "2a77198174b5d815a57c9ebd1bfd89ca7700ccb2"),
            "cuvs": ("26.12.00", "696ea9c35cc89cb07c1c10d11b8fec274e4186e5"),
            "nvimagecodec": ("0.10.1", "66a43a0f88de8896392e58b2027ea6e8cf4b7a25"),
            "vulkan-compute": (
                "1.4.370.0",
                "ca4ece43971296ea761ab4d80425b2bdc142db71",
            ),
        }
        planned = {"cuda", "rocm-hip", "tensorrt", "nvidia-optical-flow"}
        for donor_id, (version, commit) in verified.items():
            donor = registry.donor(donor_id)
            self.assertIsNotNone(donor, donor_id)
            self.assertEqual(donor.status, "verified")
            self.assertEqual(donor.version, version)
            self.assertEqual(donor.commit, commit)
            self.assertTrue(donor.spdx)
        for donor_id in planned:
            donor = registry.donor(donor_id)
            self.assertEqual(donor.status, "planned")
            self.assertIsNone(donor.version)


class CpuRefWorker(unittest.TestCase):
    def test_example_worker_module_loads(self):
        path = ROOT / "examples" / "workers" / "ai_cpu_ref" / "worker.py"
        self.assertTrue(path.is_file())
        text = path.read_text(encoding="utf-8")
        self.assertIn("SPDX-License-Identifier: MIT OR Apache-2.0", text)
        self.assertIn("CpuRefInference", text)


if __name__ == "__main__":
    unittest.main()
