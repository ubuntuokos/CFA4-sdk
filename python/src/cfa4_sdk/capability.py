# SPDX-License-Identifier: MIT OR Apache-2.0
"""Capability descriptors and execution paths. Protocol and manifest versions stay unchanged."""

MAX_PORTS = 64
MAX_PATHS = 32
MAX_FEATURES = 32

_PROVIDERS = (
    "cpu",
    "cuda",
    "rocm",
    "openvino",
    "migraphx",
    "tensorrt",
    "vulkan",
)
_PRECISIONS = ("fp32", "fp16", "bf16", "fp8", "int8", "int4")


class CapabilityError(ValueError):
    """A descriptor that the Capability API rejects."""


def _slug_ok(value):
    if not isinstance(value, str) or not value or len(value) > 64:
        return False
    first = value[0]
    if not (("a" <= first <= "z") or ("0" <= first <= "9")):
        return False
    return all(("a" <= c <= "z") or ("0" <= c <= "9") or c == "-" for c in value)


def _capability_id_ok(value):
    return (
        isinstance(value, str)
        and len(value) == 6
        and value[0].isascii()
        and value[0].isupper()
        and value[1].isascii()
        and value[1].isupper()
        and value[2] == "-"
        and value[3:].isdigit()
    )


class PortDescriptor:
    def __init__(self, name, kind):
        self.name = name
        self.kind = kind

    def validate(self):
        if not _slug_ok(self.name):
            raise CapabilityError("port name is not a slug")
        if not isinstance(self.kind, str) or not self.kind or len(self.kind) > 32:
            raise CapabilityError("port kind is empty or too long")

    def to_dict(self):
        return {"name": self.name, "kind": self.kind}

    @classmethod
    def from_dict(cls, data):
        if not isinstance(data, dict) or set(data) - {"name", "kind"}:
            raise CapabilityError("port has unknown fields")
        port = cls(data.get("name"), data.get("kind"))
        port.validate()
        return port


class ExecutionPath:
    def __init__(self, id, provider, precision, reference=False, cpu_fallback=False):
        self.id = id
        self.provider = provider
        self.precision = precision
        self.reference = bool(reference)
        self.cpu_fallback = bool(cpu_fallback)

    def validate(self):
        if not _slug_ok(self.id):
            raise CapabilityError("execution path id is not a slug")
        if self.provider not in _PROVIDERS:
            raise CapabilityError("unknown execution path provider")
        if self.precision not in _PRECISIONS:
            raise CapabilityError("unknown execution path precision")
        if self.cpu_fallback and self.provider != "cpu":
            raise CapabilityError("cpu_fallback requires provider cpu")

    def to_dict(self):
        return {
            "id": self.id,
            "provider": self.provider,
            "precision": self.precision,
            "reference": self.reference,
            "cpu_fallback": self.cpu_fallback,
        }

    @classmethod
    def from_dict(cls, data):
        if not isinstance(data, dict):
            raise CapabilityError("execution path must be an object")
        allowed = {"id", "provider", "precision", "reference", "cpu_fallback"}
        if set(data) - allowed:
            raise CapabilityError("execution path has unknown fields")
        path = cls(
            data.get("id"),
            data.get("provider"),
            data.get("precision"),
            data.get("reference", False),
            data.get("cpu_fallback", False),
        )
        path.validate()
        return path


class CapabilityDescriptor:
    def __init__(
        self,
        id,
        family,
        name,
        inputs=None,
        outputs=None,
        paths=None,
        features=None,
    ):
        self.id = id
        self.family = family
        self.name = name
        self.inputs = list(inputs or [])
        self.outputs = list(outputs or [])
        self.paths = list(paths or [])
        self.features = list(features or [])

    def validate(self):
        if not _capability_id_ok(self.id):
            raise CapabilityError("capability id must look like AI-010")
        if (
            not isinstance(self.family, str)
            or not (2 <= len(self.family) <= 8)
            or not self.family.isalnum()
        ):
            raise CapabilityError("capability family is invalid")
        if not isinstance(self.name, str) or not self.name or len(self.name) > 128:
            raise CapabilityError("capability name is empty or too long")
        if len(self.inputs) > MAX_PORTS or len(self.outputs) > MAX_PORTS:
            raise CapabilityError("too many ports")
        if len(self.paths) > MAX_PATHS:
            raise CapabilityError("too many execution paths")
        if len(self.features) > MAX_FEATURES:
            raise CapabilityError("too many features")
        for port in [*self.inputs, *self.outputs]:
            if not isinstance(port, PortDescriptor):
                raise CapabilityError("port must be a PortDescriptor")
            port.validate()
        saw_cpu = False
        references = 0
        for path in self.paths:
            if not isinstance(path, ExecutionPath):
                raise CapabilityError("path must be an ExecutionPath")
            path.validate()
            if path.provider == "cpu":
                saw_cpu = True
            if path.reference:
                references += 1
        if self.paths and not saw_cpu:
            raise CapabilityError(
                "a capability with execution paths needs a CPU fallback"
            )
        if self.paths and references != 1:
            raise CapabilityError(
                "a capability with execution paths needs exactly one reference path"
            )

    def to_dict(self):
        return {
            "id": self.id,
            "family": self.family,
            "name": self.name,
            "inputs": [port.to_dict() for port in self.inputs],
            "outputs": [port.to_dict() for port in self.outputs],
            "paths": [path.to_dict() for path in self.paths],
            "features": list(self.features),
        }

    @classmethod
    def from_dict(cls, data):
        if not isinstance(data, dict):
            raise CapabilityError("capability must be an object")
        allowed = {
            "id",
            "family",
            "name",
            "inputs",
            "outputs",
            "paths",
            "features",
        }
        if set(data) - allowed:
            raise CapabilityError("capability has unknown fields")
        descriptor = cls(
            data.get("id"),
            data.get("family"),
            data.get("name"),
            [PortDescriptor.from_dict(item) for item in data.get("inputs", [])],
            [PortDescriptor.from_dict(item) for item in data.get("outputs", [])],
            [ExecutionPath.from_dict(item) for item in data.get("paths", [])],
            list(data.get("features", [])),
        )
        descriptor.validate()
        return descriptor
