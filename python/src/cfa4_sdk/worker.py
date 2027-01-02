# SPDX-License-Identifier: MIT OR Apache-2.0
"""Unified worker lifecycle for protocol v1–v5.

Messages are plain dicts, the same shape ``cfa4_ai`` already accepts. This
module does not replace ``cfa4_ai.worker.serve``; it is the Core contract
shared with the Rust crate.
"""

from cfa4_ai.protocol import (
    PROTOCOL_VERSION,
    ProtocolError,
    negotiate,
    validate,
)

_V4_FEATURES = {"matte", "recurrent", "seek"}


class SdkError(Exception):
    def __init__(self, kind, message, code=None, subcode=None):
        super().__init__(message)
        self.kind = kind
        self.code = code
        self.subcode = subcode

    def error_code(self):
        if self.kind in ("protocol", "lifecycle"):
            return "protocol"
        if self.kind == "unsupported":
            return "unsupported"
        if self.kind in ("invalid", "registry"):
            return "invalid_input"
        return self.code or "model_error"


class WorkerContext:
    def __init__(self, host, protocol):
        self.host = host
        self.protocol = protocol


class RunContext:
    def __init__(self, protocol):
        self.protocol = protocol
        self._cancelled = False

    @property
    def cancelled(self):
        return self._cancelled

    def request_cancel(self):
        self._cancelled = True


class LifecycleState:
    CREATED = "created"
    READY = "ready"
    SHUTDOWN = "shutdown"


class Worker:
    """Override the lifecycle hooks. Defaults reject work as unsupported."""

    def init(self, ctx):
        return None

    def caps(self, hello, protocol):
        raise SdkError("unsupported", "caps is not implemented")

    def load(self, request):
        raise SdkError("unsupported", f"{request.get('impl')} cannot be loaded")

    def run(self, request, ctx):
        raise SdkError("unsupported", f"{request.get('impl')} cannot run")

    def cancel(self, job):
        return None

    def unload(self, request):
        raise SdkError("unsupported", f"{request.get('impl')} cannot be unloaded")

    def shutdown(self):
        return None

    def capabilities(self):
        return []


class ReferenceWorker(Worker):
    """CPU-only template worker. It never loads a model file."""

    def __init__(self, name="cfa4-sdk-ref", version="0.2.0", impls=None):
        self.name = name
        self.version = version
        self.impls = list(impls or ["ref-cpu"])

    def caps(self, hello, protocol):
        return {
            "type": "caps",
            "id": 0,
            "reply_to": hello["id"],
            "protocol": protocol,
            "worker": {
                "name": self.name,
                "version": self.version,
                "license": "MIT OR Apache-2.0",
            },
            "impls": list(self.impls),
            "limits": {"max_jobs": 1},
            "devices": ["cpu"],
            "features": ["cancel", "progress"],
        }

    def load(self, request):
        if request["impl"] not in self.impls:
            raise SdkError("unsupported", "unknown implementation")
        if request["device"] != "cpu":
            raise SdkError("unsupported", "reference worker is CPU only")
        return {
            "type": "loaded",
            "id": 0,
            "reply_to": request["id"],
            "impl": request["impl"],
            "vram_mb": 0,
        }

    def run(self, request, ctx):
        if ctx.cancelled:
            raise SdkError("worker", "cancelled by host", code="cancelled")
        return {
            "type": "result",
            "id": 0,
            "reply_to": request["id"],
            "job": request["job"],
            "outputs": request["outputs"],
        }

    def unload(self, request):
        return {
            "type": "stats",
            "id": 0,
            "reply_to": request["id"],
            "loaded": [],
        }


class WorkerLifecycle:
    def __init__(self, worker):
        self.worker = worker
        self.state = LifecycleState.CREATED
        self.context = None
        self.loaded = {}
        self.cancelled = set()
        self.next_id = 0

    @property
    def protocol(self):
        return None if self.context is None else self.context.protocol

    def handle(self, message):
        try:
            validate(message)
        except ProtocolError as exc:
            raise SdkError("protocol", str(exc)) from None
        kind = message.get("type")
        handlers = {
            "hello": self._on_hello,
            "load": self._on_load,
            "run": self._on_run,
            "cancel": self._on_cancel,
            "unload": self._on_unload,
            "shutdown": self._on_shutdown,
        }
        handler = handlers.get(kind)
        if handler is None:
            raise SdkError("protocol", f"{kind} is not a host message")
        return handler(message)

    def _on_hello(self, hello):
        if self.state != LifecycleState.CREATED:
            raise SdkError("lifecycle", f"cannot init while the worker is {self.state}")
        offered = hello["protocol"]
        protocol = negotiate(offered["min"], offered["max"], 1, PROTOCOL_VERSION)
        if protocol is None:
            raise SdkError(
                "unsupported",
                f"none of protocols 1-{PROTOCOL_VERSION} offered",
            )
        ctx = WorkerContext(hello["host"], protocol)
        self.worker.init(ctx)
        caps = dict(self.worker.caps(hello, protocol))
        caps["reply_to"] = hello["id"]
        caps["protocol"] = protocol
        if protocol < 2:
            caps.pop("features", None)
        elif "features" in caps:
            features = [
                feature
                for feature in caps["features"]
                if (protocol >= 5 or feature != "stream")
                and (protocol >= 4 or feature not in _V4_FEATURES)
            ]
            if features:
                caps["features"] = features
            else:
                caps.pop("features", None)
        try:
            validate(caps)
        except ProtocolError as exc:
            raise SdkError("protocol", str(exc)) from None
        self.context = ctx
        self.state = LifecycleState.READY
        return [caps]

    def _on_load(self, load):
        self._require_ready("load")
        try:
            loaded = dict(self.worker.load(load))
        except SdkError as exc:
            return [self._error_reply(load["id"], None, exc)]
        loaded["type"] = "loaded"
        loaded["reply_to"] = load["id"]
        loaded["impl"] = load["impl"]
        self.loaded[(load["impl"], _device_key(load["device"]))] = loaded.get(
            "vram_mb", 0
        )
        return [loaded]

    def _on_run(self, run):
        self._require_ready("run")
        key = (run["impl"], _device_key(run["device"]))
        if key not in self.loaded:
            return [
                self._error_reply(
                    run["id"],
                    run["job"],
                    SdkError(
                        "unsupported",
                        f"{run['impl']} is not loaded on the requested device",
                    ),
                )
            ]
        protocol = 1 if self.context is None else self.context.protocol
        ctx = RunContext(protocol)
        if run["job"] in self.cancelled:
            ctx.request_cancel()
        try:
            result = dict(self.worker.run(run, ctx))
        except SdkError as exc:
            self.cancelled.discard(run["job"])
            return [self._error_reply(run["id"], run["job"], exc)]
        if ctx.cancelled or run["job"] in self.cancelled:
            self.cancelled.discard(run["job"])
            return [
                self._error_reply(
                    run["id"],
                    run["job"],
                    SdkError("worker", "cancelled by host", code="cancelled"),
                )
            ]
        result["type"] = "result"
        result["reply_to"] = run["id"]
        result["job"] = run["job"]
        result["outputs"] = run["outputs"]
        return [result]

    def _on_cancel(self, cancel):
        self._require_ready("cancel")
        self.cancelled.add(cancel["job"])
        self.worker.cancel(cancel["job"])
        return []

    def _on_unload(self, unload):
        self._require_ready("unload")
        try:
            stats = dict(self.worker.unload(unload))
        except SdkError as exc:
            return [self._error_reply(unload["id"], None, exc)]
        stats["type"] = "stats"
        stats["reply_to"] = unload["id"]
        if "device" in unload:
            self.loaded.pop((unload["impl"], _device_key(unload["device"])), None)
        else:
            self.loaded = {
                key: value
                for key, value in self.loaded.items()
                if key[0] != unload["impl"]
            }
        return [stats]

    def _on_shutdown(self, shutdown):
        if self.state == LifecycleState.SHUTDOWN:
            raise SdkError(
                "lifecycle", f"cannot shutdown while the worker is {self.state}"
            )
        self.worker.shutdown()
        self.loaded.clear()
        self.state = LifecycleState.SHUTDOWN
        return []

    def _require_ready(self, action):
        if self.state != LifecycleState.READY:
            raise SdkError(
                "lifecycle", f"cannot {action} while the worker is {self.state}"
            )

    def _error_reply(self, reply_to, job, err):
        message = {
            "type": "error",
            "id": self.next_id,
            "reply_to": reply_to,
            "code": err.error_code() if isinstance(err, SdkError) else "model_error",
            "message": str(err)[:2000],
            "retryable": False,
        }
        self.next_id = min(self.next_id + 1, (1 << 53) - 1)
        if job is not None:
            message["job"] = job
        protocol = 1 if self.context is None else self.context.protocol
        if protocol >= 5 and isinstance(err, SdkError) and err.subcode is not None:
            message["subcode"] = err.subcode
        code = message["code"]
        message["retryable"] = code in {"oom", "model_error", "crash"}
        return message


def _device_key(device):
    return (device,) if device in ("cpu", "npu") else ("gpu", device)
