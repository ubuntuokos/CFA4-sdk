# SPDX-License-Identifier: MIT OR Apache-2.0
"""Backend negotiation. GPU requests fall back to CPU without starting a runtime."""

from .device import AiError, DeviceVendor


def negotiate_backend(requested, cpu, gpu=None):
    if requested == DeviceVendor.CPU:
        if cpu.vendor != DeviceVendor.CPU:
            raise AiError("CPU fallback backend must be CPU")
        return cpu
    if gpu is not None:
        probe = gpu.probe()
        if (
            probe["available"]
            and not probe["started_runtime"]
            and gpu.vendor == requested
        ):
            return gpu
    if cpu.vendor != DeviceVendor.CPU or not cpu.probe()["available"]:
        raise AiError(
            "GPU path unavailable and CPU fallback is missing",
            kind="unsupported",
        )
    return cpu
