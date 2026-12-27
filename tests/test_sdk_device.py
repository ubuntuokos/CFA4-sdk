# SPDX-License-Identifier: MIT OR Apache-2.0
"""Device SDK: Python parity with the Rust descriptor, grant and event contracts."""

import struct
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.device import (
    DeviceCapability,
    DeviceDescriptor,
    DeviceError,
    DeviceSession,
    HostGrant,
    LibcameraAdapter,
    LibusbAdapter,
    MidiAdapter,
    MockDeviceAdapter,
    OscAdapter,
    PtpAdapter,
    V4l2Adapter,
    parse_midi,
    parse_osc,
    parse_ptp_container,
    parse_usb_device_descriptor,
    parse_v4l2_format,
)
from cfa4_sdk.registry import SdkRegistry


def camera():
    return DeviceDescriptor(
        "cam-1",
        "device-mock",
        "camera",
        "Mock camera",
        [DeviceCapability("capture")],
    )


class DescriptorApi(unittest.TestCase):
    def test_bind_requires_matching_grant(self):
        with self.assertRaises(DeviceError) as missing:
            DeviceSession.bind(camera(), None)
        self.assertEqual(missing.exception.kind, "denied")
        with self.assertRaises(DeviceError) as mismatch:
            DeviceSession.bind(camera(), HostGrant("other", "token-1"))
        self.assertEqual(mismatch.exception.kind, "denied")
        session = DeviceSession.bind(camera(), HostGrant("cam-1", "token-1"))
        self.assertEqual(len(session.query_capabilities()), 1)

    def test_hostile_descriptor_is_rejected(self):
        with self.assertRaises(DeviceError):
            DeviceDescriptor("", "libcamera", "camera", "x", [])
        with self.assertRaises(DeviceError):
            HostGrant("cam-1", "")


class EventApi(unittest.TestCase):
    def test_midi_osc_v4l2_usb_ptp(self):
        midi = parse_midi(bytes([0x90, 60, 100]))
        self.assertEqual(midi["data"], [60, 100])
        packet = b"/gain\0\0\0" + b",i\0\0" + struct.pack(">i", 7)
        osc = parse_osc(packet)
        self.assertEqual(osc["ints"], [7])
        fmt = parse_v4l2_format("YUYV", 1920, 1080)
        self.assertEqual(fmt["width"], 1920)
        usb = bytearray(18)
        usb[0] = 18
        usb[1] = 1
        usb[8] = 0x34
        usb[9] = 0x12
        parsed = parse_usb_device_descriptor(usb)
        self.assertEqual(parsed["vendor_id"], 0x1234)
        container = struct.pack("<IHHI", 12, 1, 0x1001, 9)
        ptp = parse_ptp_container(container)
        self.assertEqual(ptp["transaction_id"], 9)

    def test_hostile_events_are_rejected(self):
        with self.assertRaises(DeviceError):
            parse_midi(bytes([0x90, 0x80, 1]))
        with self.assertRaises(DeviceError):
            parse_osc(b"gain")
        with self.assertRaises(DeviceError):
            parse_v4l2_format("YUYV", 0, 1080)
        with self.assertRaises(DeviceError):
            parse_usb_device_descriptor(b"short")
        with self.assertRaises(DeviceError):
            parse_ptp_container(b"short")


class AdapterApi(unittest.TestCase):
    def test_mock_and_donor_adapters(self):
        adapter = MockDeviceAdapter()
        adapter.insert(camera())
        probe = adapter.probe()
        self.assertTrue(probe["available"])
        self.assertFalse(probe["opened_device"])
        with self.assertRaises(DeviceError) as denied:
            adapter.bind(camera(), None)
        self.assertEqual(denied.exception.kind, "denied")
        for donor in (
            LibcameraAdapter(),
            LibusbAdapter(),
            V4l2Adapter(),
            MidiAdapter(),
            OscAdapter(),
            PtpAdapter(),
        ):
            probe = donor.probe()
            self.assertFalse(probe["available"], donor.donor_id)
            self.assertFalse(probe["opened_device"], donor.donor_id)
            with self.assertRaises(DeviceError):
                donor.discover()
        self.assertEqual(LibcameraAdapter().connection, "external_process")
        self.assertEqual(LibusbAdapter().connection, "external_process")
        self.assertEqual(V4l2Adapter().connection, "adapter")


class RegistryF6(unittest.TestCase):
    def test_verified_f6_donors(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        expected = {
            "libcamera": ("0.8.0", "df8e348d64b4932a0676256ed24f0da3ee9438bc"),
            "libgphoto2": ("2.5.34", "a4ec9cc8b799d3e620c89feeaeb3ec86f362a12f"),
            "v4l2": ("7.0", "028ef9c96e96197026887c0f092424679298aae8"),
            "genicam": (
                "2026.07",
                "e74b8d982c3e7697399b03c254b6e8c596eddf0279959eba7de18734e279b64f",
            ),
            "libusb": ("1.0.30", "87a55632db62c9bdc58cd31d3ccfa673f1bb017f"),
            "hidapi": ("0.16.0", "750c87abb03282a237297052b84522e6bb3c0616"),
            "midi": ("M1-v4.2.1", "MIDI-1.0-Detailed-Specification-96-1-4"),
            "osc": ("1.0", "OSC-Specification-1.0-2002-03-26"),
            "ptp": ("ISO-15740-2013", "USB-IF-Still-Image-1.0-2000-07-11"),
        }
        for donor_id, (version, commit) in expected.items():
            donor = registry.donor(donor_id)
            self.assertIsNotNone(donor, donor_id)
            self.assertEqual(donor.status, "verified")
            self.assertEqual(donor.version, version)
            self.assertEqual(donor.commit, commit)
            self.assertTrue(donor.spdx)


class MockWorker(unittest.TestCase):
    def test_example_worker_module_loads(self):
        path = ROOT / "examples" / "workers" / "device_mock_ref" / "worker.py"
        self.assertTrue(path.is_file())
        text = path.read_text(encoding="utf-8")
        self.assertIn("SPDX-License-Identifier: MIT OR Apache-2.0", text)
        self.assertIn("MockDeviceAdapter", text)


if __name__ == "__main__":
    unittest.main()
