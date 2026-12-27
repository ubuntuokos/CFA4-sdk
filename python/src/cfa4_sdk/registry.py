# SPDX-License-Identifier: MIT OR Apache-2.0
"""Local SDK registry. Loading is file-based only: no network, no model download."""

from pathlib import Path

from .capability import CapabilityDescriptor, CapabilityError

MAX_RECORDS = 1024
_MAX_FILE_BYTES = 1_048_576


class RegistryError(ValueError):
    """A registry document or record that the SDK rejects."""


def _slug_ok(value):
    if not isinstance(value, str) or not value or len(value) > 64:
        return False
    first = value[0]
    if not (("a" <= first <= "z") or ("0" <= first <= "9")):
        return False
    return all(("a" <= c <= "z") or ("0" <= c <= "9") or c == "-" for c in value)


def _looks_like_network(value):
    lower = str(value).lower()
    return "://" in lower or lower.startswith(("http:", "https:"))


def _parse_toml(text):
    """Parse the restricted TOML subset used by registry.toml (stdlib only)."""
    try:
        import tomllib
    except ImportError:  # Python 3.10
        tomllib = None
    if tomllib is not None:
        return tomllib.loads(text)
    return _parse_toml_subset(text)


def _parse_toml_subset(text):
    document = {}
    current = document
    array_name = None
    for raw in text.splitlines():
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        if line.startswith("[[") and line.endswith("]]"):
            array_name = line[2:-2].strip()
            current = {}
            document.setdefault(array_name, []).append(current)
            continue
        if line.startswith("[") and line.endswith("]"):
            raise RegistryError("nested tables are not used by the F1 registry")
        if "=" not in line:
            raise RegistryError(f"invalid registry line: {raw}")
        key, value = line.split("=", 1)
        current[key.strip()] = _parse_toml_value(value.strip())
    return document


def _parse_toml_value(value):
    if value in ("true", "false"):
        return value == "true"
    if value.startswith('"') and value.endswith('"') and len(value) >= 2:
        return value[1:-1]
    if value.startswith("[") and value.endswith("]"):
        inner = value[1:-1].strip()
        if not inner:
            return []
        return [_parse_toml_value(part.strip()) for part in inner.split(",")]
    if value.isdigit() or (value.startswith("-") and value[1:].isdigit()):
        return int(value)
    raise RegistryError(f"unsupported TOML value: {value}")


class DonorMetadata:
    def __init__(
        self,
        id,
        name,
        category,
        phase,
        status,
        connection,
        version=None,
        commit=None,
        spdx=None,
        dependencies=None,
        notes=None,
    ):
        self.id = id
        self.name = name
        self.category = category
        self.phase = phase
        self.status = status
        self.connection = connection
        self.version = version
        self.commit = commit
        self.spdx = spdx
        self.dependencies = list(dependencies or [])
        self.notes = notes

    def validate(self):
        if not _slug_ok(self.id):
            raise RegistryError("donor id is not a slug")
        if not isinstance(self.name, str) or not self.name or len(self.name) > 128:
            raise RegistryError("donor name is empty or too long")
        if _looks_like_network(self.name):
            raise RegistryError("donor name must not be a URL")
        if self.status not in ("planned", "verified"):
            raise RegistryError("donor status must be planned or verified")
        if self.connection not in (
            "adapter",
            "external_process",
            "optional_runtime",
        ):
            raise RegistryError("unknown donor connection")
        if self.status == "planned":
            if self.version or self.commit or self.spdx:
                raise RegistryError(
                    "planned donor records must not invent version, commit or SPDX"
                )
        else:
            if not self.version or not self.commit or not self.spdx:
                raise RegistryError(
                    "verified donor records need version, commit and SPDX"
                )
            if len(str(self.spdx)) > 128:
                raise RegistryError("donor SPDX is too long")
        if len(self.dependencies) > 64:
            raise RegistryError("too many donor dependencies")

    def to_dict(self):
        data = {
            "id": self.id,
            "name": self.name,
            "category": self.category,
            "phase": self.phase,
            "status": self.status,
            "connection": self.connection,
            "dependencies": list(self.dependencies),
        }
        if self.version is not None:
            data["version"] = self.version
        if self.commit is not None:
            data["commit"] = self.commit
        if self.spdx is not None:
            data["spdx"] = self.spdx
        if self.notes is not None:
            data["notes"] = self.notes
        return data

    @classmethod
    def from_dict(cls, data):
        donor = cls(
            data.get("id"),
            data.get("name"),
            data.get("category"),
            data.get("phase"),
            data.get("status"),
            data.get("connection"),
            data.get("version"),
            data.get("commit"),
            data.get("spdx"),
            data.get("dependencies", []),
            data.get("notes"),
        )
        donor.validate()
        return donor


class AdapterRecord:
    def __init__(self, id, capability_id, donor_id=None):
        self.id = id
        self.capability_id = capability_id
        self.donor_id = donor_id

    def validate(self):
        if not _slug_ok(self.id):
            raise RegistryError("adapter id is not a slug")
        if not self.capability_id:
            raise RegistryError("adapter capability_id is empty")

    @classmethod
    def from_dict(cls, data):
        adapter = cls(data.get("id"), data.get("capability_id"), data.get("donor_id"))
        adapter.validate()
        return adapter


class SdkRegistry:
    def __init__(self):
        self._adapters = {}
        self._capabilities = {}
        self._donors = {}

    @classmethod
    def load_toml(cls, path):
        path = Path(path)
        data = path.read_bytes()
        if len(data) > _MAX_FILE_BYTES:
            raise RegistryError("registry file is larger than 1 MiB")
        return cls.from_toml_str(data.decode("utf-8"))

    @classmethod
    def from_toml_str(cls, text):
        if len(text.encode("utf-8")) > _MAX_FILE_BYTES:
            raise RegistryError("registry file is larger than 1 MiB")
        try:
            document = _parse_toml(text)
        except (RegistryError, ValueError, TypeError, UnicodeError) as exc:
            raise RegistryError(f"registry TOML is invalid: {exc}") from None
        return cls.from_document(document)

    @classmethod
    def from_document(cls, document):
        if not isinstance(document, dict):
            raise RegistryError("registry document must be a table")
        if document.get("registry_version") != 1:
            raise RegistryError("unsupported registry_version")
        registry = cls()
        donors = document.get("donors", [])
        capabilities = document.get("capabilities", [])
        adapters = document.get("adapters", [])
        if (
            len(donors) > MAX_RECORDS
            or len(capabilities) > MAX_RECORDS
            or len(adapters) > MAX_RECORDS
        ):
            raise RegistryError("registry has too many records")
        for item in donors:
            registry.register_donor(
                item
                if isinstance(item, DonorMetadata)
                else DonorMetadata.from_dict(item)
            )
        for item in capabilities:
            registry.register_capability(
                item
                if isinstance(item, CapabilityDescriptor)
                else CapabilityDescriptor.from_dict(item)
            )
        for item in adapters:
            registry.register_adapter(
                item
                if isinstance(item, AdapterRecord)
                else AdapterRecord.from_dict(item)
            )
        return registry

    def register_donor(self, donor):
        donor.validate()
        if donor.id in self._donors:
            raise RegistryError("duplicate donor id")
        if len(self._donors) >= MAX_RECORDS:
            raise RegistryError("too many donors")
        self._donors[donor.id] = donor

    def register_capability(self, capability):
        try:
            capability.validate()
        except CapabilityError as exc:
            raise RegistryError(str(exc)) from None
        if capability.id in self._capabilities:
            raise RegistryError("duplicate capability id")
        self._capabilities[capability.id] = capability

    def register_adapter(self, adapter):
        adapter.validate()
        if adapter.donor_id and adapter.donor_id not in self._donors:
            raise RegistryError("adapter names an unknown donor")
        if self._capabilities and adapter.capability_id not in self._capabilities:
            raise RegistryError("adapter names an unknown capability")
        if adapter.id in self._adapters:
            raise RegistryError("duplicate adapter id")
        self._adapters[adapter.id] = adapter

    def donor(self, id):
        return self._donors.get(id)

    def capability(self, id):
        return self._capabilities.get(id)

    def adapter(self, id):
        return self._adapters.get(id)

    def donors(self):
        return list(self._donors.values())

    def capabilities(self):
        return list(self._capabilities.values())

    def adapters(self):
        return list(self._adapters.values())
