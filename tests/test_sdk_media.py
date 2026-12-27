# SPDX-License-Identifier: MIT OR Apache-2.0
"""Media SDK: Python parity with the Rust frame, timeline and adapter contracts."""

import json
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.media import (
    CpuRefAdapter,
    FfmpegAdapter,
    GstreamerAdapter,
    MediaError,
    MltAdapter,
    OtioAdapter,
    PixelFormat,
    Timeline,
    TimelineSegment,
    Timestamp,
    VideoFrame,
)
from cfa4_sdk.registry import SdkRegistry


class FrameApi(unittest.TestCase):
    def test_rgb8_frame(self):
        frame = VideoFrame(
            2, 1, PixelFormat.RGB8, Timestamp(0, 24), bytes([1, 2, 3, 4, 5, 6])
        )
        self.assertEqual(frame.byte_len, 6)

    def test_hostile_dimensions_are_rejected(self):
        with self.assertRaises(MediaError):
            VideoFrame(0, 1, PixelFormat.RGB8, Timestamp(0, 24), b"")
        with self.assertRaises(MediaError):
            VideoFrame.expected_len(2**32 - 1, 2**32 - 1, PixelFormat.RGBA8)
        with self.assertRaises(MediaError):
            VideoFrame(2, 2, PixelFormat.RGB8, Timestamp(0, 24), b"\x00\x00\x00")

    def test_zero_rate_is_rejected(self):
        with self.assertRaises(MediaError):
            Timestamp(1, 0)


class TimelineApi(unittest.TestCase):
    def sample(self):
        timeline = Timeline("demo", 24)
        timeline.push(TimelineSegment("clip-a", 0, 24, "media-a"))
        timeline.push(TimelineSegment("clip-b", 24, 48, "media-b"))
        return timeline

    def test_json_round_trip(self):
        timeline = self.sample()
        back = Timeline.from_json(timeline.to_json())
        self.assertEqual(back.to_dict(), timeline.to_dict())

    def test_edl_and_otio_round_trip(self):
        timeline = self.sample()
        edl = Timeline.from_edl(timeline.to_edl())
        self.assertEqual(edl.segments[0].source, "media-a")
        otio = Timeline.from_otio_json(timeline.to_otio_json())
        self.assertEqual(otio.segments[1].source, "media-b")
        self.assertIn("Timeline.1", timeline.to_otio_json())

    def test_hostile_timeline_is_rejected(self):
        with self.assertRaises(MediaError):
            Timeline.from_json("{not json")
        with self.assertRaises(MediaError):
            Timeline.from_otio_json(json.dumps({"OTIO_SCHEMA": "Timeline.1"}))
        with self.assertRaises(MediaError):
            TimelineSegment("clip", 0, 0, "src")


class AdapterApi(unittest.TestCase):
    def frame(self):
        return VideoFrame(1, 1, PixelFormat.RGB8, Timestamp(0, 24), bytes([10, 20, 30]))

    def test_cpu_ref_inverts_without_external_binary(self):
        adapter = CpuRefAdapter()
        self.assertTrue(adapter.probe()["available"])
        out = adapter.invert(self.frame())
        self.assertEqual(out.data, bytes([245, 235, 225]))

    def test_donor_adapters_do_not_autostart_runtime(self):
        for adapter in (
            GstreamerAdapter(),
            FfmpegAdapter(),
            MltAdapter(),
            OtioAdapter(),
        ):
            probe = adapter.probe()
            self.assertFalse(probe["available"], adapter.donor_id)
            self.assertFalse(probe["started_runtime"], adapter.donor_id)
            with self.assertRaises(MediaError):
                adapter.invert(self.frame())

    def test_ffmpeg_and_mlt_are_external_process(self):
        self.assertEqual(FfmpegAdapter().connection, "external_process")
        self.assertEqual(MltAdapter().connection, "external_process")

    def test_otio_adapter_round_trip(self):
        timeline = Timeline("otio-demo", 25)
        timeline.push(TimelineSegment("a", 0, 25, "src"))
        adapter = OtioAdapter()
        decoded = adapter.decode_timeline(adapter.encode_timeline(timeline))
        self.assertEqual(decoded.segments[0].source, "src")


class RegistryF2(unittest.TestCase):
    def test_f2_media_donors_are_verified(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        expected = {
            "gstreamer": ("1.28.10", "fea5694389465beb0db27ded66e40c9be4e705bf"),
            "ffmpeg": ("9.1", "74e4393595cf2b5857f0da925c4e0dd74ea306e5"),
            "mlt": ("7.42.0", "11e84ecf42e1a7bc885953afa58ba35d228a76ad"),
            "opentimelineio": ("0.18.1", "44236713c1db295a6ffc66189ae98dbdfd0cb9c4"),
        }
        for donor_id, (version, commit) in expected.items():
            donor = registry.donor(donor_id)
            self.assertIsNotNone(donor, donor_id)
            self.assertEqual(donor.status, "verified")
            self.assertEqual(donor.version, version)
            self.assertEqual(donor.commit, commit)
            self.assertTrue(donor.spdx)
        for donor in registry.donors():
            if donor.phase not in {"F2", "F3", "F4", "F5", "F6", "F7"}:
                self.assertEqual(donor.status, "planned")
                self.assertIsNone(donor.version)


class CpuRefWorker(unittest.TestCase):
    def test_example_worker_module_loads(self):
        path = ROOT / "examples" / "workers" / "media_cpu_ref" / "worker.py"
        self.assertTrue(path.is_file())
        text = path.read_text(encoding="utf-8")
        self.assertIn("SPDX-License-Identifier: MIT OR Apache-2.0", text)
        self.assertIn("CpuRefAdapter", text)


if __name__ == "__main__":
    unittest.main()
