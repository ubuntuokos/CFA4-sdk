# SPDX-License-Identifier: MIT OR Apache-2.0
"""Extension adapter contracts. Probe never starts a donor runtime."""

from .policy import ExtensionError


class MockExtensionAdapter:
    donor_id = "extension-mock"
    connection = "adapter"

    def probe(self):
        return {
            "available": True,
            "started_runtime": False,
            "detail": "mock sandbox path",
        }

    def start(self):
        return None


class _DonorAdapter:
    donor_id = ""
    connection = "adapter"
    _label = ""
    _detail = ""

    def probe(self):
        return {
            "available": False,
            "started_runtime": False,
            "detail": self._detail or f"{self._label} is not started by the SDK",
        }

    def start(self):
        raise ExtensionError(
            f"{self._label} stays behind an external adapter boundary; F7 does not start it",
            kind="unsupported",
        )


class WasmtimeAdapter(_DonorAdapter):
    donor_id = "wasmtime"
    _label = "Wasmtime"
    _detail = "Wasmtime is not started by the SDK"


class GrpcAdapter(_DonorAdapter):
    donor_id = "grpc"
    _label = "gRPC"
    _detail = "gRPC channels are not opened by the SDK"


class ProtobufAdapter(_DonorAdapter):
    donor_id = "protobuf"
    _label = "Protocol Buffers"
    _detail = "protoc is not started by the SDK"


class LuaAdapter(_DonorAdapter):
    donor_id = "lua"
    _label = "Lua"
    _detail = "Lua is not started by the SDK"


class OpenTelemetryAdapter(_DonorAdapter):
    donor_id = "opentelemetry"
    connection = "optional_runtime"
    _label = "OpenTelemetry"
    _detail = "OpenTelemetry export is not started by the SDK"
