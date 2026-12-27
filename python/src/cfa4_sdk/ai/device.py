# SPDX-License-Identifier: MIT OR Apache-2.0
"""Vendor-neutral device and memory descriptors. CPU is always present."""

MAX_DEVICES = 64
MAX_MEMORY_BYTES = 64 * 1024 * 1024


class AiError(ValueError):
    """An AI descriptor or adapter call that the SDK rejects."""

    def __init__(self, message, kind="invalid"):
        super().__init__(message)
        self.kind = kind


class DeviceVendor:
    CPU = "cpu"
    NVIDIA = "nvidia"
    AMD = "amd"
    INTEL = "intel"


_VENDORS = {DeviceVendor.CPU, DeviceVendor.NVIDIA, DeviceVendor.AMD, DeviceVendor.INTEL}


class MemoryKind:
    HOST = "host"
    DEVICE = "device"
    SHARED = "shared"


_MEMORY_KINDS = {MemoryKind.HOST, MemoryKind.DEVICE, MemoryKind.SHARED}


class DeviceDescriptor:
    def __init__(self, device_id, vendor, name, memory_bytes):
        if not isinstance(device_id, str) or not device_id or len(device_id) > 64:
            raise AiError("device id length is out of range")
        if vendor not in _VENDORS:
            raise AiError("unknown device vendor")
        if not isinstance(name, str) or not name or len(name) > 128:
            raise AiError("device name length is out of range")
        if not isinstance(memory_bytes, int) or memory_bytes <= 0:
            raise AiError("device memory must be positive")
        self.id = device_id
        self.vendor = vendor
        self.name = name
        self.memory_bytes = memory_bytes

    @classmethod
    def cpu_host(cls):
        return cls("cpu-0", DeviceVendor.CPU, "CPU reference device", MAX_MEMORY_BYTES)


class MemoryDescriptor:
    def __init__(self, kind, size, device_id):
        if kind not in _MEMORY_KINDS:
            raise AiError("unknown memory kind")
        if not isinstance(size, int) or size <= 0 or size > MAX_MEMORY_BYTES:
            raise AiError("memory size is out of range")
        if not isinstance(device_id, str) or not device_id or len(device_id) > 64:
            raise AiError("memory device id length is out of range")
        self.kind = kind
        self.bytes = size
        self.device_id = device_id


class DeviceProbe:
    def enumerate(self):
        devices = [DeviceDescriptor.cpu_host()]
        if len(devices) > MAX_DEVICES:
            raise AiError("device list exceeds MAX_DEVICES")
        return devices

    @staticmethod
    def cpu_fallback_required(vendors):
        return any(vendor != DeviceVendor.CPU for vendor in vendors)
