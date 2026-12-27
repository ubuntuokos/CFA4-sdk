# SPDX-License-Identifier: MIT OR Apache-2.0
"""Vision SDK: Python parity with the Rust image, scene and adapter contracts."""

import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.registry import SdkRegistry
from cfa4_sdk.vision3d import (
    MATTE_FEATURE,
    MATTE_PROTOCOL_VERSION,
    RECURRENT_FEATURE,
    SEEK_FEATURE,
    STATE_STALE_ERROR,
    ColmapAdapter,
    ColorSpace,
    ColorTransform,
    CpuRefAdapter,
    EmbreeAdapter,
    ImageBuffer,
    ImageFormat,
    Material,
    MatteFormat,
    MattePlane,
    Mesh,
    OpenCvAdapter,
    Ray,
    Scene3d,
    Vec3,
    VisionError,
)


class ImageApi(unittest.TestCase):
    def test_invert_and_matte(self):
        image = ImageBuffer(1, 1, ImageFormat.RGB8, bytes([10, 20, 30]))
        inverted = CpuRefAdapter().invert(image)
        self.assertEqual(inverted.data, bytes([245, 235, 225]))
        matte = image.to_matte_cpu()
        self.assertEqual(matte.format, MatteFormat.GRAY8)
        self.assertTrue(matte.straight_alpha())

    def test_hostile_sizes_are_rejected(self):
        with self.assertRaises(VisionError):
            ImageBuffer(0, 1, ImageFormat.RGB8, b"")
        with self.assertRaises(VisionError):
            ImageBuffer(1, 1, ImageFormat.RGB8, bytes([1, 2]))
        with self.assertRaises(VisionError):
            MattePlane(1, 1, MatteFormat.GRAY32F, struct.pack("<f", float("nan")))


class ColorAndSceneApi(unittest.TestCase):
    def test_identity_colour_transform(self):
        transform = ColorTransform(ColorSpace.REC709, ColorSpace.REC709)
        self.assertEqual(transform.apply_cpu_rgb8([1, 2, 3]), [1, 2, 3])

    def test_cpu_ray_hits_triangle(self):
        mesh = Mesh(
            [Vec3(0.0, 0.0, 0.0), Vec3(1.0, 0.0, 0.0), Vec3(0.0, 1.0, 0.0)],
            [0, 1, 2],
        )
        scene = Scene3d([mesh], [Material("default", [1.0, 1.0, 1.0])])
        ray = Ray(Vec3(0.25, 0.25, 1.0), Vec3(0.0, 0.0, -1.0))
        hit = CpuRefAdapter().intersect(scene, ray)
        self.assertIsNotNone(hit)
        self.assertEqual(hit.mesh, 0)

    def test_hostile_geometry_is_rejected(self):
        with self.assertRaises(VisionError):
            Vec3(float("nan"), 0.0, 0.0)
        with self.assertRaises(VisionError):
            Mesh([Vec3(0.0, 0.0, 0.0)], [0, 1, 2])
        with self.assertRaises(VisionError):
            Ray(Vec3(0.0, 0.0, 0.0), Vec3(0.0, 0.0, 0.0))


class AdapterApi(unittest.TestCase):
    def test_donor_adapters_do_not_autostart(self):
        image = ImageBuffer(1, 1, ImageFormat.RGB8, bytes([1, 2, 3]))
        for adapter in (OpenCvAdapter(), ColmapAdapter(), EmbreeAdapter()):
            probe = adapter.probe()
            self.assertFalse(probe["available"], adapter.donor_id)
            self.assertFalse(probe["started_runtime"], adapter.donor_id)
            with self.assertRaises(VisionError):
                adapter.invert(image)
        self.assertEqual(ColmapAdapter().connection, "external_process")
        self.assertEqual(OpenCvAdapter().connection, "adapter")


class MatteV4(unittest.TestCase):
    def test_v4_contract_constants_and_samples(self):
        self.assertEqual(MATTE_PROTOCOL_VERSION, 4)
        self.assertEqual(MATTE_FEATURE, "matte")
        self.assertEqual(RECURRENT_FEATURE, "recurrent")
        self.assertEqual(SEEK_FEATURE, "seek")
        self.assertEqual(STATE_STALE_ERROR, "state_stale")
        schema = (ROOT / "schemas" / "protocol.schema.json").read_text(encoding="utf-8")
        self.assertIn('"matte"', schema)
        self.assertIn('"recurrent"', schema)
        self.assertIn("gray32f", schema)
        self.assertIn("state_stale", schema)
        sample = (ROOT / "examples" / "messages" / "full.jsonl").read_text(
            encoding="utf-8"
        )
        self.assertIn('"state":"recover"', sample)


class RegistryF4(unittest.TestCase):
    def test_verified_f4_donors(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        expected = {
            "opencv": ("5.1.0", "e4f78fbcf1a773fbed69e14500e8b734963eb585"),
            "kornia": ("0.9.2", "0de67ad8f09aa3146ff2fcae57c5ff2970f774bd"),
            "colmap": ("4.2.1", "bd1fcf654d2dd8fefa1466999c190a246f83f4b9"),
            "open3d": ("0.20.0", "b6c5e196384ad71e75b6e6f9c5da22d046221f1d"),
            "openusd": ("26.11.1", "96c1989167d2aaab5bd34627f32a321a6b79866b"),
            "openimageio": ("3.2.3.0", "3b65ccf4fcc1290e0c7d4088a1999491f2408fa5"),
            "openexr": ("3.5.5", "486e238dd28ba6fed22528005b05f9f15bef0cc0"),
            "opencolorio": ("2.6.0", "10a43ec1df03d072ca9a9e2fb3f26e454b0900d8"),
            "materialx": ("1.39.6", "670d0928feb760bdc7c52f86690aa0837afe35cd"),
            "alembic": ("1.8.13", "2bcc4e59d5ca66c41badad7713786c79dc030d4e"),
            "openimagedenoise": ("2.5.1", "6602ee2ca38a1a2a02135beed8f6e68eed630180"),
            "embree": ("4.5.0", "3b7e4ee746ce8ed25b206fb2f4d2709e9f8109ce"),
        }
        for donor_id, (version, commit) in expected.items():
            donor = registry.donor(donor_id)
            self.assertIsNotNone(donor, donor_id)
            self.assertEqual(donor.status, "verified")
            self.assertEqual(donor.version, version)
            self.assertEqual(donor.commit, commit)
            self.assertTrue(donor.spdx)


class CpuRefWorker(unittest.TestCase):
    def test_example_worker_module_loads(self):
        path = ROOT / "examples" / "workers" / "vision_cpu_ref" / "worker.py"
        self.assertTrue(path.is_file())
        text = path.read_text(encoding="utf-8")
        self.assertIn("SPDX-License-Identifier: MIT OR Apache-2.0", text)
        self.assertIn("CpuRefAdapter", text)


if __name__ == "__main__":
    unittest.main()
