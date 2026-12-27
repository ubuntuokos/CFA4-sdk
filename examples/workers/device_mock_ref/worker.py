# SPDX-License-Identifier: MIT OR Apache-2.0
"""Mock device worker. It binds a granted mock camera and validates MIDI.

This example never opens a camera, USB device, HID node, MIDI port, OSC
socket or PTP transport, and never starts libcamera, libgphoto2, V4L2,
GenICam, libusb or HIDAPI.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.device import (  # noqa: E402
    DeviceCapability,
    DeviceDescriptor,
    HostGrant,
    MockDeviceAdapter,
    parse_midi,
)


def main():
    adapter = MockDeviceAdapter()
    descriptor = DeviceDescriptor(
        "cam-1",
        "device-mock",
        "camera",
        "Mock camera",
        [DeviceCapability("capture")],
    )
    adapter.insert(descriptor)
    probe = adapter.probe()
    if not probe["available"] or probe["opened_device"]:
        raise SystemExit("mock path is unavailable")
    session = adapter.bind(descriptor, HostGrant("cam-1", "token-1"))
    midi = parse_midi(bytes([0x90, 60, 100]))
    sys.stdout.write(
        f"{session.descriptor.id}:{midi['status']}:{midi['data'][0]}\n"
    )


if __name__ == "__main__":
    main()
