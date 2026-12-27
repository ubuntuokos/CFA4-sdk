# SPDX-License-Identifier: MIT OR Apache-2.0
"""CFA4 Extension SDK for Python: sandbox policy and adapter contracts."""

from .adapters import (
    GrpcAdapter,
    LuaAdapter,
    MockExtensionAdapter,
    OpenTelemetryAdapter,
    ProtobufAdapter,
    WasmtimeAdapter,
)
from .codecs import (
    MAX_GRPC_FRAME,
    MAX_LUA_SOURCE,
    MAX_PROTO_BYTES,
    decode_protobuf,
    parse_grpc_frame,
    scan_lua_source,
)
from .policy import (
    DEFAULT_CPU_STEPS,
    DEFAULT_MEMORY_BYTES,
    DEFAULT_WALL_MS,
    ExtensionError,
    SandboxPolicy,
)
from .sandbox import GuestOp, OtelHook, ReferenceSandbox

__all__ = [
    "DEFAULT_CPU_STEPS",
    "DEFAULT_MEMORY_BYTES",
    "DEFAULT_WALL_MS",
    "MAX_GRPC_FRAME",
    "MAX_LUA_SOURCE",
    "MAX_PROTO_BYTES",
    "ExtensionError",
    "GrpcAdapter",
    "GuestOp",
    "LuaAdapter",
    "MockExtensionAdapter",
    "OpenTelemetryAdapter",
    "OtelHook",
    "ProtobufAdapter",
    "ReferenceSandbox",
    "SandboxPolicy",
    "WasmtimeAdapter",
    "decode_protobuf",
    "parse_grpc_frame",
    "scan_lua_source",
]
