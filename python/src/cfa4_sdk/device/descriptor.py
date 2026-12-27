# SPDX-License-Identifier: MIT OR Apache-2.0
"""Device descriptors and host grants. Discovery never opens hardware."""

MAX_DESCRIPTOR_ID = 64
MAX_GRANT_TOKEN = 64
MAX_CAPABILITIES = 32
MAX_LABEL = 128

_KINDS = {
    "camera",
    "usb",
    "hid",
    "midi",
    "osc",
    "ptp",
    "industrial-camera",
}


class DeviceError(ValueError):
    """A device descriptor, grant or event that the SDK rejects."""

    def __init__(self, message, kind="invalid"):
        super().__init__(message)
        self.kind = kind


def _token_ok(value, max_len):
    if not isinstance(value, str) or not value or len(value) > max_len:
        return False
    return all(
        ("0" <= c <= "9") or ("A" <= c <= "Z") or ("a" <= c <= "z") or c in "-_."
        for c in value
    )


class DeviceCapability:
    def __init__(self, capability_id):
        if not _token_ok(capability_id, MAX_DESCRIPTOR_ID):
            raise DeviceError("capability id is invalid")
        self.id = capability_id


class DeviceDescriptor:
    def __init__(self, device_id, donor_id, kind, label, capabilities):
        if not _token_ok(device_id, MAX_DESCRIPTOR_ID):
            raise DeviceError("device id is invalid")
        if not _token_ok(donor_id, MAX_DESCRIPTOR_ID):
            raise DeviceError("donor id is invalid")
        if kind not in _KINDS:
            raise DeviceError("unknown device kind")
        if not isinstance(label, str) or not label or len(label) > MAX_LABEL:
            raise DeviceError("device label length is out of range")
        if not isinstance(capabilities, list) or len(capabilities) > MAX_CAPABILITIES:
            raise DeviceError("too many device capabilities")
        self.id = device_id
        self.donor_id = donor_id
        self.kind = kind
        self.label = label
        self.capabilities = list(capabilities)


class HostGrant:
    def __init__(self, device_id, token):
        if not _token_ok(device_id, MAX_DESCRIPTOR_ID):
            raise DeviceError("grant device id is invalid")
        if not _token_ok(token, MAX_GRANT_TOKEN):
            raise DeviceError("grant token is invalid")
        self.device_id = device_id
        self.token = token


class DeviceSession:
    def __init__(self, descriptor, grant):
        self.descriptor = descriptor
        self.grant = grant

    @classmethod
    def bind(cls, descriptor, grant):
        if grant is None:
            raise DeviceError(
                "worker requires an explicit host grant for this device",
                kind="denied",
            )
        if grant.device_id != descriptor.id:
            raise DeviceError(
                "host grant does not match the device descriptor",
                kind="denied",
            )
        return cls(descriptor, grant)

    def query_capabilities(self):
        return list(self.descriptor.capabilities)


class MockDiscovery:
    def __init__(self):
        self._devices = []

    def insert(self, descriptor):
        if len(self._devices) >= MAX_CAPABILITIES:
            raise DeviceError("mock discovery is full")
        self._devices.append(descriptor)

    def list(self):
        return list(self._devices)
