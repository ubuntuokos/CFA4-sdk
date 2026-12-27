# SPDX-License-Identifier: MIT OR Apache-2.0
"""Device adapter contracts. Probe never opens hardware."""

from .descriptor import DeviceError, DeviceSession, MockDiscovery


class MockDeviceAdapter:
    donor_id = "device-mock"
    connection = "adapter"

    def __init__(self):
        self._discovery = MockDiscovery()

    def insert(self, descriptor):
        self._discovery.insert(descriptor)

    def probe(self):
        return {
            "available": True,
            "opened_device": False,
            "detail": "mock discovery path",
        }

    def discover(self):
        return self._discovery.list()

    def bind(self, descriptor, grant):
        return DeviceSession.bind(descriptor, grant)


class _DonorAdapter:
    donor_id = ""
    connection = "adapter"
    _label = ""

    def probe(self):
        return {
            "available": False,
            "opened_device": False,
            "detail": f"{self._label} is not started by the SDK",
        }

    def discover(self):
        raise DeviceError(
            f"{self._label} stays behind an external adapter boundary; F6 does not open it",
            kind="unsupported",
        )

    def bind(self, descriptor, grant):
        DeviceSession.bind(descriptor, grant)
        raise DeviceError(
            f"{self._label} stays behind an external adapter boundary; F6 does not open it",
            kind="unsupported",
        )


class LibcameraAdapter(_DonorAdapter):
    donor_id = "libcamera"
    connection = "external_process"
    _label = "libcamera"


class Libgphoto2Adapter(_DonorAdapter):
    donor_id = "libgphoto2"
    connection = "external_process"
    _label = "libgphoto2"


class V4l2Adapter(_DonorAdapter):
    donor_id = "v4l2"
    _label = "V4L2"

    def probe(self):
        return {
            "available": False,
            "opened_device": False,
            "detail": "V4L2 is not opened by the SDK",
        }


class GenicamAdapter(_DonorAdapter):
    donor_id = "genicam"
    _label = "GenICam"


class LibusbAdapter(_DonorAdapter):
    donor_id = "libusb"
    connection = "external_process"
    _label = "libusb"


class HidapiAdapter(_DonorAdapter):
    donor_id = "hidapi"
    _label = "HIDAPI"


class MidiAdapter(_DonorAdapter):
    donor_id = "midi"
    _label = "MIDI"

    def probe(self):
        return {
            "available": False,
            "opened_device": False,
            "detail": "MIDI ports are not opened by the SDK",
        }


class OscAdapter(_DonorAdapter):
    donor_id = "osc"
    _label = "OSC"

    def probe(self):
        return {
            "available": False,
            "opened_device": False,
            "detail": "OSC sockets are not opened by the SDK",
        }


class PtpAdapter(_DonorAdapter):
    donor_id = "ptp"
    _label = "PTP"

    def probe(self):
        return {
            "available": False,
            "opened_device": False,
            "detail": "PTP transports are not opened by the SDK",
        }
