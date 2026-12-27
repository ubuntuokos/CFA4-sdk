# SPDX-License-Identifier: MIT OR Apache-2.0
"""In-process reference sandbox and local telemetry hook."""

from .policy import ExtensionError

MAX_OTEL_RECORDS = 256
MAX_OTEL_NAME = 64


class GuestOp:
    def __init__(self, kind, **fields):
        self.kind = kind
        self.fields = fields

    @classmethod
    def alloc(cls, size):
        return cls("alloc", bytes=size)

    @classmethod
    def step(cls, count):
        return cls("step", count=count)

    @classmethod
    def wait_ms(cls, millis):
        return cls("wait_ms", millis=millis)

    @classmethod
    def open_file(cls, path):
        return cls("open_file", path=path)

    @classmethod
    def connect(cls, host):
        return cls("connect", host=host)


class ReferenceSandbox:
    def __init__(self, policy):
        self.policy = policy
        self.memory_used = 0
        self.cpu_used = 0
        self.wall_used_ms = 0

    def report(self):
        return {
            "memory_used": self.memory_used,
            "cpu_used": self.cpu_used,
            "wall_used_ms": self.wall_used_ms,
        }

    def apply(self, op):
        if op.kind == "alloc":
            self._alloc(op.fields["bytes"])
        elif op.kind == "step":
            self._step(op.fields["count"])
        elif op.kind == "wait_ms":
            self._wait_ms(op.fields["millis"])
        elif op.kind == "open_file":
            self.policy.check_fs(op.fields["path"])
        elif op.kind == "connect":
            self.policy.check_net(op.fields["host"])
        else:
            raise ExtensionError("unknown guest operation")

    def run(self, ops):
        for op in ops:
            self.apply(op)
        return self.report()

    def _alloc(self, size):
        if not isinstance(size, int) or size <= 0:
            raise ExtensionError("allocation size is zero")
        nxt = self.memory_used + size
        if nxt > self.policy.max_memory_bytes:
            raise ExtensionError("memory limit exceeded", kind="limit")
        self.memory_used = nxt

    def _step(self, count):
        if not isinstance(count, int) or count <= 0:
            raise ExtensionError("CPU step count is zero")
        nxt = self.cpu_used + count
        if nxt > self.policy.max_cpu_steps:
            raise ExtensionError("CPU limit exceeded", kind="limit")
        self.cpu_used = nxt

    def _wait_ms(self, millis):
        if not isinstance(millis, int) or millis < 0:
            raise ExtensionError("time wait is invalid")
        nxt = self.wall_used_ms + millis
        if nxt > self.policy.max_wall_ms:
            raise ExtensionError("time limit exceeded", kind="limit")
        self.wall_used_ms = nxt


class OtelHook:
    def __init__(self, policy):
        self.local_enabled = policy.telemetry_local
        self.export_opt_in = policy.telemetry_export
        self.records = []

    def record(self, name):
        if not self.local_enabled:
            return
        if not isinstance(name, str) or not name or len(name) > MAX_OTEL_NAME:
            raise ExtensionError("telemetry name length is out of range")
        if len(self.records) >= MAX_OTEL_RECORDS:
            raise ExtensionError("telemetry record limit exceeded", kind="limit")
        self.records.append(name)

    def export_local(self):
        if not self.export_opt_in:
            raise ExtensionError("telemetry export is disabled", kind="denied")
        return list(self.records)

    def upload(self):
        raise ExtensionError(
            "telemetry upload is disabled; F7 stays local",
            kind="denied",
        )
