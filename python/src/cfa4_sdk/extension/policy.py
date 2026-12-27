# SPDX-License-Identifier: MIT OR Apache-2.0
"""Capability-based sandbox policy. Default grants no external access."""

DEFAULT_MEMORY_BYTES = 1_048_576
DEFAULT_CPU_STEPS = 100_000
DEFAULT_WALL_MS = 1_000
MAX_ALLOWLIST = 32
MAX_PATH = 256
MAX_HOST = 253


class ExtensionError(ValueError):
    """A sandbox, codec or adapter failure."""

    def __init__(self, message, kind="invalid"):
        super().__init__(message)
        self.kind = kind


def _validate_rel_path(path):
    if not isinstance(path, str) or not path or len(path) > MAX_PATH:
        raise ExtensionError("path length is out of range")
    if path.startswith(("/", "\\")) or "\0" in path:
        raise ExtensionError("absolute or hostile path is denied", kind="denied")
    parts = path.replace("\\", "/").split("/")
    if any(part in ("", "..") for part in parts):
        raise ExtensionError("path traversal is denied", kind="denied")


def _validate_host(host):
    if not isinstance(host, str) or not host or len(host) > MAX_HOST:
        raise ExtensionError("host length is out of range")
    if any(ch in host for ch in ("\0", "/", ":", " ")):
        raise ExtensionError("host is invalid")
    if not all(
        ("0" <= ch <= "9") or ("A" <= ch <= "Z") or ("a" <= ch <= "z") or ch in ".-"
        for ch in host
    ):
        raise ExtensionError("host is invalid")


class SandboxPolicy:
    def __init__(self):
        self.max_memory_bytes = DEFAULT_MEMORY_BYTES
        self.max_cpu_steps = DEFAULT_CPU_STEPS
        self.max_wall_ms = DEFAULT_WALL_MS
        self.fs_allow = []
        self.net_allow = []
        self.telemetry_local = False
        self.telemetry_export = False

    @classmethod
    def locked_down(cls):
        return cls()

    def with_memory_bytes(self, size):
        if not isinstance(size, int) or size <= 0 or size > 64 * 1024 * 1024:
            raise ExtensionError("memory limit is out of range")
        self.max_memory_bytes = size
        return self

    def with_cpu_steps(self, steps):
        if not isinstance(steps, int) or steps <= 0 or steps > 10_000_000:
            raise ExtensionError("CPU step limit is out of range")
        self.max_cpu_steps = steps
        return self

    def with_wall_ms(self, wall_ms):
        if not isinstance(wall_ms, int) or wall_ms <= 0 or wall_ms > 60_000:
            raise ExtensionError("time limit is out of range")
        self.max_wall_ms = wall_ms
        return self

    def allow_fs_prefix(self, prefix):
        _validate_rel_path(prefix)
        if len(self.fs_allow) >= MAX_ALLOWLIST:
            raise ExtensionError("filesystem allow-list is full")
        if prefix not in self.fs_allow:
            self.fs_allow.append(prefix)
        return self

    def allow_net_host(self, host):
        _validate_host(host)
        if len(self.net_allow) >= MAX_ALLOWLIST:
            raise ExtensionError("network allow-list is full")
        if host not in self.net_allow:
            self.net_allow.append(host)
        return self

    def with_telemetry_local(self, enabled):
        self.telemetry_local = bool(enabled)
        if not self.telemetry_local:
            self.telemetry_export = False
        return self

    def with_telemetry_export(self, enabled):
        if enabled and not self.telemetry_local:
            raise ExtensionError(
                "telemetry export requires local telemetry to be enabled first",
                kind="denied",
            )
        self.telemetry_export = bool(enabled)
        return self

    def check_fs(self, path):
        _validate_rel_path(path)
        for prefix in self.fs_allow:
            if path == prefix or path.startswith(prefix + "/"):
                return
        raise ExtensionError("filesystem access is denied", kind="denied")

    def check_net(self, host):
        _validate_host(host)
        if host in self.net_allow:
            return
        raise ExtensionError("network access is denied", kind="denied")
