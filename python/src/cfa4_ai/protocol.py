# SPDX-License-Identifier: MIT OR Apache-2.0
"""Protocol version 2 (version 1 still accepted): decoding, validation and JSON-lines framing.

Messages are plain dicts shaped as in ``docs/protocol.md``. ``decode`` and
``encode`` accept exactly what ``protocol.schema.json`` accepts, like the Rust
crate ``cfa4-ai-protocol``.
"""

import json
import math
from importlib import resources

from ._schema import Validator

PROTOCOL_VERSION = 6
MIN_PROTOCOL_VERSION = 1
SOCKET_ENV = "CFA4_AI_SOCKET"
SHM_PREFIX = "/cfa4-ai-"
MAX_LINE_BYTES = 1 << 20
MAX_SAFE_INTEGER = (1 << 53) - 1
MAX_DEPTH = 64

ERROR_CODES = (
    "oom",
    "invalid_input",
    "model_error",
    "model_missing",
    "unsupported",
    "cancelled",
    "state_stale",
    "protocol",
    "crash",
)

_validator = Validator(
    json.loads(
        resources.files(__package__).joinpath("protocol.schema.json").read_text("utf-8")
    )
)


class ProtocolError(Exception):
    """A line that is not a valid protocol message.

    ``code`` is ``"line_too_long"``, ``"truncated"``, ``"json"`` or
    ``"invalid"``; ``field`` names the offending field for ``"invalid"``.
    After ``line_too_long`` the connection must be closed.
    """

    def __init__(self, code, message, field=None):
        super().__init__(message)
        self.code = code
        self.field = field


def _no_duplicates(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ProtocolError("json", f"duplicate key {key!r}")
        obj[key] = value
    return obj


def _no_constant(name):
    raise ProtocolError("json", f"{name} is not JSON")


def _finite(text):
    number = float(text)
    if not math.isfinite(number):
        raise ProtocolError("json", f"number out of range: {text[:32]}")
    return number


def _integer(text):
    """Integers beyond 64 bits become floats, as in the Rust crate."""
    number = int(text)
    return number if -(1 << 63) <= number < (1 << 64) else _finite(text)


def _check_depth(value):
    """Rejects nesting deeper than ``MAX_DEPTH`` without recursing."""
    stack = [(value, 1)]
    while stack:
        node, depth = stack.pop()
        if isinstance(node, (list, dict)):
            if depth > MAX_DEPTH:
                raise ProtocolError("json", f"nested deeper than {MAX_DEPTH} levels")
            children = node.values() if isinstance(node, dict) else node
            stack.extend((child, depth + 1) for child in children)


def _check_text(value, path="$"):
    """Rejects unpaired surrogates (``"\\ud800"``), which are not Unicode text."""
    if isinstance(value, str):
        try:
            value.encode("utf-8")
        except UnicodeEncodeError:
            raise ProtocolError(
                "json", f"{path}: unpaired surrogate in a string"
            ) from None
    elif isinstance(value, list):
        for item in value:
            _check_text(item, path)
    elif isinstance(value, dict):
        for key, item in value.items():
            _check_text(key, path)
            _check_text(item, path)


_MAX_U32 = (1 << 32) - 1
_MAX_U64 = (1 << 64) - 1
_U32_FIELDS = {
    "hello": (("protocol", "min"), ("protocol", "max")),
    "caps": (("protocol",),),
    "run": (("chunk", "index"), ("chunk", "count")),
}


def _check_limits(message):
    """Rejects integers the Rust types cannot hold (the schema leaves them open)."""
    stack = [value for key, value in message.items() if key != "params"]
    while stack:
        node = stack.pop()
        if isinstance(node, dict):
            stack.extend(node.values())
        elif isinstance(node, list):
            stack.extend(node)
        elif isinstance(node, (int, float)) and node > _MAX_U64:
            raise ProtocolError("json", "integer out of range")
    for path in _U32_FIELDS.get(message["type"], ()):
        node = message
        for key in path:
            node = node.get(key, 0) if isinstance(node, dict) else 0
        if node > _MAX_U32:
            raise ProtocolError("json", f"{'.'.join(path)}: integer out of range")


def _to_int(value):
    if isinstance(value, float) and value.is_integer():
        return int(value)
    if isinstance(value, list):
        return [_to_int(v) for v in value]
    if isinstance(value, dict):
        return {k: _to_int(v) for k, v in value.items()}
    return value


def _integral(message):
    """Turns schema-valid integral floats (``0.0``) into ints, outside ``params``."""
    return {k: v if k == "params" else _to_int(v) for k, v in message.items()}


def validate(message):
    """Raises ``ProtocolError`` unless ``message`` matches the schema."""
    for path, reason in _validator.errors(message):
        raise ProtocolError("invalid", f"{path}: {reason}", field=path)


def decode(line):
    """Parses and validates one line (bytes, with or without its newline)."""
    if isinstance(line, str):
        line = line.encode("utf-8")
    if line.endswith(b"\n"):
        line = line[:-1]
    if len(line) >= MAX_LINE_BYTES:
        raise ProtocolError("line_too_long", f"line longer than {MAX_LINE_BYTES} bytes")
    try:
        message = json.loads(
            line.decode("utf-8"),
            object_pairs_hook=_no_duplicates,
            parse_constant=_no_constant,
            parse_float=_finite,
            parse_int=_integer,
        )
    except (UnicodeDecodeError, ValueError, RecursionError) as e:
        raise ProtocolError("json", f"malformed message: {e}") from None
    _check_depth(message)
    _check_text(message)
    validate(message)
    _check_limits(message)
    return _integral(message)


def encode(message):
    """Validates and serializes one message as a line ending in ``\\n``."""
    _check_depth(message)
    _check_text(message)
    validate(message)
    _check_limits(message)
    try:
        line = json.dumps(
            message, ensure_ascii=False, separators=(",", ":"), allow_nan=False
        )
    except ValueError as e:
        raise ProtocolError("json", f"not a JSON message: {e}") from None
    data = line.encode("utf-8") + b"\n"
    if len(data) > MAX_LINE_BYTES:
        raise ProtocolError("line_too_long", f"line longer than {MAX_LINE_BYTES} bytes")
    return data


class MessageReader:
    """Reads messages from a binary stream, never buffering more than one line."""

    def __init__(self, stream):
        self._stream = stream

    def next_message(self):
        """The next message, or ``None`` at a clean end of stream."""
        while True:
            line = self._stream.readline(MAX_LINE_BYTES)
            if not line:
                return None
            if not line.endswith(b"\n"):
                if len(line) >= MAX_LINE_BYTES:
                    raise ProtocolError(
                        "line_too_long", f"line longer than {MAX_LINE_BYTES} bytes"
                    )
                raise ProtocolError("truncated", "stream ended inside a line")
            if line.strip():
                return decode(line)

    def __iter__(self):
        while (message := self.next_message()) is not None:
            yield message


def negotiate(
    host_min, host_max, worker_min=MIN_PROTOCOL_VERSION, worker_max=PROTOCOL_VERSION
):
    """The highest version both sides speak, or ``None``."""
    low = max(host_min, worker_min, 1)
    high = min(host_max, worker_max)
    return high if low <= high else None


def accepts(host_min, host_max, chosen):
    """Whether the version a worker chose is one the host offered."""
    return chosen >= 1 and host_min <= chosen <= host_max


def buffer_fits(buffer, segment_len):
    """Whether ``buffer`` lies inside a segment of ``segment_len`` bytes."""
    return buffer["offset"] + buffer["len"] <= segment_len
