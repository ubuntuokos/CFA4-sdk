# SPDX-License-Identifier: MIT OR Apache-2.0
"""SDK Core: Python parity with the Rust lifecycle, capabilities and registry."""

import json
import subprocess
import sys
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

import cfa4_ai
import cfa4_sdk
from cfa4_ai import decode, validate
from cfa4_sdk import (
    CapabilityDescriptor,
    ExecutionPath,
    PortDescriptor,
    ReferenceWorker,
    SdkRegistry,
    WorkerLifecycle,
)
from cfa4_sdk.capability import CapabilityError
from cfa4_sdk.registry import RegistryError

MESSAGES = ROOT / "examples" / "messages"


def jsonl(name):
    return [
        json.loads(line)
        for line in (MESSAGES / name).read_text(encoding="utf-8").splitlines()
        if line.strip()
    ]


class PublicApi(unittest.TestCase):
    def test_cfa4_ai_public_api_is_unchanged(self):
        self.assertEqual(
            set(cfa4_ai.__all__),
            {
                "ERROR_CODES",
                "MAX_LINE_BYTES",
                "MAX_SAFE_INTEGER",
                "MIN_PROTOCOL_VERSION",
                "PROTOCOL_VERSION",
                "SHM_PREFIX",
                "SOCKET_ENV",
                "Job",
                "MappedBuffer",
                "MessageReader",
                "ProtocolError",
                "Worker",
                "WorkerError",
                "accepts",
                "buffer_fits",
                "decode",
                "encode",
                "negotiate",
                "serve",
                "validate",
            },
        )

    def test_sdk_package_has_no_third_party_imports(self):
        for path in (ROOT / "python" / "src" / "cfa4_sdk").rglob("*.py"):
            text = path.read_text(encoding="utf-8")
            self.assertNotIn("import jsonschema", text)
            self.assertNotIn("import requests", text)


class CapabilityApi(unittest.TestCase):
    def descriptor(self):
        return CapabilityDescriptor(
            "AI-010",
            "M1",
            "invert",
            inputs=[PortDescriptor("src", "frame")],
            outputs=[PortDescriptor("out", "frame")],
            paths=[
                ExecutionPath(
                    "cpu-fp32", "cpu", "fp32", reference=True, cpu_fallback=True
                )
            ],
            features=["cancel"],
        )

    def test_valid_descriptor(self):
        descriptor = self.descriptor()
        descriptor.validate()
        round_trip = CapabilityDescriptor.from_dict(descriptor.to_dict())
        self.assertEqual(round_trip.id, "AI-010")

    def test_gpu_without_cpu_fallback_is_rejected(self):
        descriptor = self.descriptor()
        descriptor.paths = [ExecutionPath("cuda-fp16", "cuda", "fp16", reference=True)]
        with self.assertRaises(CapabilityError):
            descriptor.validate()


class RegistryApi(unittest.TestCase):
    def test_f1_registry_loads_locally(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        donors = registry.donors()
        self.assertGreaterEqual(len(donors), 1)
        for donor in donors:
            if donor.phase == "F2":
                self.assertEqual(donor.status, "verified")
                self.assertTrue(donor.version)
                self.assertTrue(donor.commit)
                self.assertTrue(donor.spdx)
            elif donor.phase == "F3":
                if donor.id in {"cuda", "rocm-hip", "tensorrt", "nvidia-optical-flow"}:
                    self.assertEqual(donor.status, "planned")
                    self.assertIsNone(donor.version)
                    self.assertIsNone(donor.commit)
                    self.assertIsNone(donor.spdx)
                else:
                    self.assertEqual(donor.status, "verified")
                    self.assertTrue(donor.version)
                    self.assertTrue(donor.commit)
                    self.assertTrue(donor.spdx)
            elif donor.phase in {"F4", "F5", "F6", "F7"}:
                self.assertEqual(donor.status, "verified")
                self.assertTrue(donor.version)
                self.assertTrue(donor.commit)
                self.assertTrue(donor.spdx)
            else:
                self.assertEqual(donor.status, "planned")
                self.assertIsNone(donor.version)
                self.assertIsNone(donor.commit)
                self.assertIsNone(donor.spdx)

    def test_planned_donor_cannot_invent_licence(self):
        registry = SdkRegistry()
        with self.assertRaises(RegistryError):
            registry.register_donor(
                cfa4_sdk.DonorMetadata(
                    "example",
                    "Example",
                    "media",
                    "F2",
                    "planned",
                    "adapter",
                    version="1.0",
                )
            )


class LifecycleApi(unittest.TestCase):
    def worker(self):
        return WorkerLifecycle(
            ReferenceWorker(impls=["ref-cpu", "bgswap-onnx", "llm-llamacpp"])
        )

    def test_protocol_v1_caps_omit_features(self):
        lifecycle = self.worker()
        replies = lifecycle.handle(
            decode(
                b'{"type":"hello","id":0,"protocol":{"min":1,"max":1},"host":"cfa4"}'
            )
        )
        self.assertEqual(replies[0]["protocol"], 1)
        self.assertNotIn("features", replies[0])
        validate(replies[0])

    def test_protocol_v5_lifecycle(self):
        lifecycle = self.worker()
        hello = decode(
            b'{"type":"hello","id":0,"protocol":{"min":1,"max":5},"host":"cfa4 0.1.0"}'
        )
        caps = lifecycle.handle(hello)[0]
        self.assertEqual(caps["protocol"], 5)
        validate(caps)
        loaded = lifecycle.handle(
            {
                "type": "load",
                "id": 1,
                "impl": "ref-cpu",
                "device": "cpu",
                "precision": "fp32",
            }
        )[0]
        validate(loaded)
        run = next(
            message for message in jsonl("session.jsonl") if message["type"] == "run"
        )
        run = dict(run)
        run["impl"] = "ref-cpu"
        run["device"] = "cpu"
        result = lifecycle.handle(run)[0]
        self.assertEqual(result["type"], "result")
        validate(result)
        self.assertEqual(lifecycle.handle({"type": "shutdown", "id": 7}), [])
        self.assertEqual(lifecycle.state, "shutdown")

    def test_load_before_hello_is_rejected(self):
        lifecycle = self.worker()
        with self.assertRaises(cfa4_sdk.SdkError):
            lifecycle.handle(
                {"type": "load", "id": 1, "impl": "ref-cpu", "device": "cpu"}
            )


class ProtocolParity(unittest.TestCase):
    def test_existing_examples_still_decode(self):
        for name in ("session.jsonl", "full.jsonl"):
            for message in jsonl(name):
                decoded = decode(json.dumps(message).encode("utf-8"))
                self.assertEqual(decoded["type"], message["type"])
        for message in jsonl("invalid.jsonl"):
            with self.assertRaises(cfa4_ai.ProtocolError):
                decode(json.dumps(message).encode("utf-8"))

    def test_rust_and_python_share_protocol_versions(self):
        self.assertEqual(cfa4_sdk.PROTOCOL_VERSION, 5)
        self.assertEqual(cfa4_sdk.MIN_PROTOCOL_VERSION, 1)
        self.assertEqual(cfa4_ai.PROTOCOL_VERSION, cfa4_sdk.PROTOCOL_VERSION)


class SchemaAndDonors(unittest.TestCase):
    def test_new_schemas_are_valid(self):
        for name in ("donor-record.schema.json", "sdk-registry.schema.json"):
            schema = json.loads((ROOT / "schemas" / name).read_text(encoding="utf-8"))
            Draft202012Validator.check_schema(schema)

    def test_check_donors_script(self):
        completed = subprocess.run(
            [sys.executable, str(ROOT / "scripts" / "check-donors.py")],
            check=False,
            capture_output=True,
            text=True,
        )
        self.assertEqual(completed.returncode, 0, completed.stderr)


if __name__ == "__main__":
    unittest.main()
