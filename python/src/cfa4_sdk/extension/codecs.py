# SPDX-License-Identifier: MIT OR Apache-2.0
"""Bounded Protobuf, gRPC and Lua validators. No donor runtime is started."""

from .policy import ExtensionError

MAX_GRPC_FRAME = 1_048_576
MAX_PROTO_BYTES = 1_048_576
MAX_PROTO_FIELDS = 4_096
MAX_LUA_SOURCE = 65_536
_FORBIDDEN = (
    "os",
    "io",
    "package",
    "debug",
    "dofile",
    "loadfile",
    "load",
    "require",
)


def parse_grpc_frame(data):
    raw = bytes(data)
    if len(raw) < 5:
        raise ExtensionError("gRPC frame is truncated")
    flag = raw[0]
    if flag > 1:
        raise ExtensionError("gRPC compressed flag is invalid")
    declared = int.from_bytes(raw[1:5], "big")
    if declared > MAX_GRPC_FRAME:
        raise ExtensionError("gRPC frame exceeds the size limit", kind="limit")
    payload = raw[5:]
    if len(payload) != declared:
        raise ExtensionError("gRPC frame length does not match payload")
    return {"compressed": flag == 1, "payload": payload}


def decode_protobuf(data):
    raw = bytes(data)
    if len(raw) > MAX_PROTO_BYTES:
        raise ExtensionError("protobuf message exceeds the size limit", kind="limit")
    offset = 0
    fields = []
    while offset < len(raw):
        if len(fields) >= MAX_PROTO_FIELDS:
            raise ExtensionError("too many protobuf fields", kind="limit")
        key, offset = _read_varint(raw, offset)
        number = key >> 3
        wire = key & 0x07
        if number == 0:
            raise ExtensionError("protobuf field number is zero")
        if wire == 0:
            value, offset = _read_varint(raw, offset)
            payload = int(value).to_bytes(8, "little")
        elif wire == 1:
            payload, offset = _take(raw, offset, 8)
        elif wire == 2:
            length, offset = _read_varint(raw, offset)
            if length > MAX_PROTO_BYTES:
                raise ExtensionError(
                    "protobuf length-delimited field is too large",
                    kind="limit",
                )
            payload, offset = _take(raw, offset, length)
        elif wire == 5:
            payload, offset = _take(raw, offset, 4)
        else:
            raise ExtensionError("protobuf wire type is unsupported")
        fields.append({"number": number, "wire": wire, "value": payload})
    return fields


def _read_varint(raw, offset):
    value = 0
    for shift in range(10):
        if offset >= len(raw):
            raise ExtensionError("protobuf varint is truncated")
        byte = raw[offset]
        offset += 1
        value |= (byte & 0x7F) << (shift * 7)
        if byte & 0x80 == 0:
            return value, offset
    raise ExtensionError("protobuf varint is too long")


def _take(raw, offset, length):
    end = offset + length
    if end > len(raw):
        raise ExtensionError("protobuf field is truncated")
    return raw[offset:end], end


def scan_lua_source(source):
    if not isinstance(source, str):
        raise ExtensionError("Lua source must be text")
    if len(source) > MAX_LUA_SOURCE:
        raise ExtensionError("Lua source exceeds the size limit", kind="limit")
    if source.startswith("\x1b"):
        raise ExtensionError("Lua bytecode is denied", kind="denied")
    i = 0
    identifiers = 0
    n = len(source)
    while i < n:
        ch = source[i]
        if ch == "-" and i + 1 < n and source[i + 1] == "-":
            i = _skip_comment(source, i)
            continue
        if ch in ("'", '"'):
            i = _skip_string(source, i, ch)
            continue
        if ch.isalpha() or ch == "_":
            start = i
            i += 1
            while i < n and (source[i].isalnum() or source[i] == "_"):
                i += 1
            ident = source[start:i]
            identifiers += 1
            if ident in _FORBIDDEN:
                raise ExtensionError(
                    f"Lua identifier `{ident}` is denied",
                    kind="denied",
                )
            continue
        i += 1
    return {"identifiers": identifiers}


def _skip_comment(source, start):
    i = start + 2
    n = len(source)
    if i + 1 < n and source[i] == "[" and source[i + 1] == "[":
        i += 2
        while i + 1 < n:
            if source[i] == "]" and source[i + 1] == "]":
                return i + 2
            i += 1
        raise ExtensionError("Lua long comment is truncated")
    while i < n and source[i] != "\n":
        i += 1
    return i


def _skip_string(source, start, quote):
    i = start + 1
    n = len(source)
    while i < n:
        ch = source[i]
        if ch == "\\":
            i += 2
            continue
        if ch == quote:
            return i + 1
        i += 1
    raise ExtensionError("Lua string is truncated")
