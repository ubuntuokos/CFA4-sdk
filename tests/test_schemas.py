# SPDX-License-Identifier: MIT OR Apache-2.0
"""Schema checks: the schemas are valid, the examples pass, broken input fails."""

import copy
import json
import tomllib
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
SCHEMAS = ROOT / "schemas"
EXAMPLES = ROOT / "examples"


def load_schema(name):
    schema = json.loads((SCHEMAS / name).read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema)


def jsonl(path):
    lines = path.read_text(encoding="utf-8").splitlines()
    return [json.loads(line) for line in lines if line.strip()]


class ManifestSchema(unittest.TestCase):
    validator = load_schema("manifest.schema.json")

    def manifests(self):
        paths = sorted((EXAMPLES / "manifests").glob("*.toml"))
        self.assertTrue(paths, "no example manifests")
        return [(p, tomllib.loads(p.read_text(encoding="utf-8"))) for p in paths]

    def assert_invalid(self, manifest, why):
        errors = list(self.validator.iter_errors(manifest))
        self.assertTrue(errors, f"accepted: {why}")

    def test_examples_are_valid(self):
        for path, manifest in self.manifests():
            with self.subTest(path.name):
                errors = [e.message for e in self.validator.iter_errors(manifest)]
                self.assertEqual(errors, [])

    def test_broken_manifests_are_rejected(self):
        base = dict(self.manifests())[EXAMPLES / "manifests" / "bgswap-onnx.toml"]
        cases = {
            "id outside the 200-type list format": ("capability", "id", "AI-76"),
            "unknown scope": ("capability", "scope", "everything"),
            "unknown runtime": ("runtime", "kind", "tensorflow"),
            "bad resolution key": ("resources", "vram_mb", {"huge": 100}),
            "negative VRAM": ("resources", "vram_mb", {"1080p": -1}),
            "commercial flag missing type": ("license", "commercial", "yes"),
            "family outside M1-M15": ("capability", "family", "M16"),
            "id with unknown list prefix": ("capability", "id", "AX-010"),
        }
        for why, (section, key, value) in cases.items():
            with self.subTest(why):
                broken = copy.deepcopy(base)
                broken[section][key] = value
                self.assert_invalid(broken, why)

        v2 = copy.deepcopy(base)
        v2["manifest_version"] = 2
        for tag in [
            "hu",
            "EN-US",
            "zh-Hans",
            "zh-Hant-TW",
            "tlh",
            "art-x-dothrak",
            "x-private",
            "de-CH-1996",
            "sl-rozaj-biske",
            "en-a-bbb-x-a-ccc",
        ]:
            with self.subTest(language=tag):
                ok = copy.deepcopy(v2)
                ok["capability"]["languages"] = [tag]
                self.assertEqual(
                    [e.message for e in self.validator.iter_errors(ok)], []
                )
        for tag in ["Hungarian", "en-a", "x", "en--us", "e", "en-x", "-en", "en-"]:
            with self.subTest(bad_language=tag):
                broken = copy.deepcopy(v2)
                broken["capability"]["languages"] = [tag]
                self.assert_invalid(broken, f"language tag {tag!r}")

        for why, value in [
            ("duplicate language", ["hu", "hu"]),
            ("empty language list", []),
        ]:
            with self.subTest(why):
                broken = copy.deepcopy(v2)
                broken["capability"]["languages"] = value
                self.assert_invalid(broken, why)

        broken = copy.deepcopy(base)
        broken["manifest_version"] = 4
        self.assert_invalid(broken, "unknown manifest version")

        npu = dict(self.manifests())[EXAMPLES / "manifests" / "ocr-npu-openvino.toml"]
        for why, change in [
            ("npu path before version 9", lambda m: m.update(manifest_version=8)),
            ("npu path with vram", lambda m: m["paths"][1].update(vram_mb={"any": 0})),
            (
                "npu path on another provider",
                lambda m: m["paths"][1].update(provider="cuda"),
            ),
            ("unknown path device", lambda m: m["paths"][1].update(device="tpu")),
            ("path without device and vram", lambda m: m["paths"][1].pop("device")),
        ]:
            broken = copy.deepcopy(npu)
            change(broken)
            self.assert_invalid(broken, why)

        # Version 1 keeps its original rules.
        for why, key, value in [
            ("languages in v1", "languages", ["hu"]),
            ("AU id in v1", "id", "AU-010"),
            ("M13 in v1", "family", "M13"),
        ]:
            with self.subTest(why):
                broken = copy.deepcopy(base)
                self.assertEqual(broken["manifest_version"], 1)
                broken["capability"][key] = value
                self.assert_invalid(broken, why)
        for key, value in [("id", "AU-010"), ("family", "M15")]:
            ok = copy.deepcopy(v2)
            ok["capability"][key] = value
            self.assertEqual([e.message for e in self.validator.iter_errors(ok)], [])

        broken = copy.deepcopy(base)
        del broken["capability"]["window"]
        self.assert_invalid(broken, "window scope without window")

        broken = copy.deepcopy(base)
        broken["weights"][0]["file"] = "../../etc/passwd"
        self.assert_invalid(broken, "weights path escaping the model folder")

        broken = copy.deepcopy(base)
        del broken["license"]["model"]
        self.assert_invalid(broken, "model licence missing")

        broken = copy.deepcopy(base)
        broken["capability"]["surprise"] = 1
        self.assert_invalid(broken, "unknown key")

    def test_version_3_licence_and_weights(self):
        manifests = dict(self.manifests())
        v3 = manifests[EXAMPLES / "manifests" / "vsr-onnx.toml"]
        self.assertEqual(v3["manifest_version"], 3)

        # The old licence and old weights are not version 3, and the reverse.
        v1 = manifests[EXAMPLES / "manifests" / "bgswap-onnx.toml"]
        for why, version, source in [
            ("v1 licence in v3", 3, v1),
            ("v3 licence in v2", 2, v3),
        ]:
            with self.subTest(why):
                broken = copy.deepcopy(v3)
                broken["manifest_version"] = version
                broken["license"] = copy.deepcopy(source["license"])
                if version == 2:
                    broken["weights"] = copy.deepcopy(v1["weights"])
                self.assert_invalid(broken, why)
        broken = copy.deepcopy(v3)
        broken["manifest_version"] = 2
        broken["license"] = copy.deepcopy(v1["license"])
        self.assert_invalid(broken, "v3 weight fields in v2")
        del broken["weights"]
        self.assertEqual([e.message for e in self.validator.iter_errors(broken)], [])

        for part in ["code", "dependencies", "weights", "dataset"]:
            with self.subTest(missing=part):
                broken = copy.deepcopy(v3)
                del broken["license"][part]
                self.assert_invalid(broken, f"licence part {part} missing")
            with self.subTest(boolean_commercial=part):
                broken = copy.deepcopy(v3)
                broken["license"][part]["commercial"] = True
                self.assert_invalid(broken, "commercial must be yes, no or unknown")
            with self.subTest(empty_spdx=part):
                broken = copy.deepcopy(v3)
                broken["license"][part]["spdx"] = ""
                self.assert_invalid(broken, "empty SPDX expression")

        for key in ["url", "revision", "format"]:
            with self.subTest(missing_weight=key):
                broken = copy.deepcopy(v3)
                del broken["weights"][0][key]
                self.assert_invalid(broken, f"weights without {key}")
        for revision in ["main", "master", "latest", "HEAD", "a/b", ""]:
            with self.subTest(revision=revision):
                broken = copy.deepcopy(v3)
                broken["weights"][0]["revision"] = revision
                self.assert_invalid(
                    broken, f"moving or malformed revision {revision!r}"
                )
        for fmt in ["onnx", "safetensors", "gguf", "pt", "bin", "ckpt"]:
            with self.subTest(format=fmt):
                ok = copy.deepcopy(v3)
                ok["weights"][0]["format"] = fmt
                self.assertEqual(
                    [e.message for e in self.validator.iter_errors(ok)], []
                )
        broken = copy.deepcopy(v3)
        broken["weights"][0]["format"] = "pickle"
        self.assert_invalid(broken, "unknown weight format")
        broken = copy.deepcopy(v3)
        broken["weights"][0]["file"] = "../model.onnx"
        self.assert_invalid(broken, "v3 weights path escaping the model folder")

    def test_version_4_frame_size_independent_resources(self):
        manifests = dict(self.manifests())
        v4 = manifests[EXAMPLES / "manifests" / "align-wav2vec2.toml"]
        self.assertEqual(v4["manifest_version"], 4)
        self.assertIn("any@fp32", v4["resources"]["vram_mb"])

        # "any" belongs to version 4 only.
        broken = copy.deepcopy(manifests[EXAMPLES / "manifests" / "vsr-onnx.toml"])
        broken["resources"]["vram_mb"] = {"any": 100}
        self.assert_invalid(broken, "any vram_mb in version 3")
        broken = copy.deepcopy(manifests[EXAMPLES / "manifests" / "tts-piper.toml"])
        broken["resources"]["vram_mb"] = {"any": 0}
        self.assert_invalid(broken, "any vram_mb in version 2")
        broken = copy.deepcopy(manifests[EXAMPLES / "manifests" / "vsr-onnx.toml"])
        broken["resources"]["fps_hint"] = {"any": 10}
        self.assert_invalid(broken, "any fps_hint in version 3")

        for key in ["anyp", "any@fp64", "Any", "any@"]:
            with self.subTest(key=key):
                broken = copy.deepcopy(v4)
                broken["resources"]["vram_mb"] = {key: 100}
                self.assert_invalid(broken, f"bad key {key}")

        # Version 4 keeps the version 3 licence and weights rules.
        broken = copy.deepcopy(v4)
        broken["license"] = {"code": "MIT", "model": "MIT", "commercial": True}
        self.assert_invalid(broken, "v1 licence in v4")
        broken = copy.deepcopy(v4)
        broken["weights"][0]["revision"] = "main"
        self.assert_invalid(broken, "floating revision in v4")

        # A v3 manifest with frame-size keys stays valid as v4.
        upgraded = copy.deepcopy(manifests[EXAMPLES / "manifests" / "vsr-onnx.toml"])
        upgraded["manifest_version"] = 4
        self.assertEqual([e.message for e in self.validator.iter_errors(upgraded)], [])

    def test_version_5_validated_paths(self):
        manifests = dict(self.manifests())
        v5 = manifests[EXAMPLES / "manifests" / "upscale-realesrgan.toml"]
        self.assertEqual(v5["manifest_version"], 5)
        self.assertEqual(sum(1 for p in v5["paths"] if p.get("reference")), 1)

        # paths belongs to version 5, and version 5 requires it.
        broken = copy.deepcopy(
            manifests[EXAMPLES / "manifests" / "align-wav2vec2.toml"]
        )
        broken["paths"] = copy.deepcopy(v5["paths"])
        self.assert_invalid(broken, "paths in version 4")
        broken = copy.deepcopy(v5)
        del broken["paths"]
        self.assert_invalid(broken, "version 5 without paths")
        broken = copy.deepcopy(v5)
        broken["paths"] = []
        self.assert_invalid(broken, "empty paths")

        # Exactly one reference path, without a tolerance; every other path has one.
        broken = copy.deepcopy(v5)
        for path in broken["paths"]:
            path.pop("reference", None)
        self.assert_invalid(broken, "no reference path")
        broken = copy.deepcopy(v5)
        broken["paths"][1]["reference"] = True
        del broken["paths"][1]["tolerance"]
        self.assert_invalid(broken, "two reference paths")
        broken = copy.deepcopy(v5)
        broken["paths"][0]["tolerance"] = {
            "metric": "exact",
            "value": 0,
            "automatic": True,
        }
        self.assert_invalid(broken, "tolerance on the reference path")
        broken = copy.deepcopy(v5)
        del broken["paths"][1]["tolerance"]
        self.assert_invalid(broken, "non-reference path without tolerance")
        broken = copy.deepcopy(v5)
        del broken["paths"][1]["tolerance"]["automatic"]
        self.assert_invalid(broken, "tolerance without automatic")

        for why, key, value in [
            ("unknown provider", "provider", "vulkan"),
            ("unknown offload", "offload", "full"),
            ("bad vram key", "vram_mb", {"2k": 100}),
            ("missing validation", "validated", None),
            (
                "unknown profile",
                "validated",
                {"device": "x", "date": "2026-11-07", "profile": "8gb"},
            ),
            (
                "bad date",
                "validated",
                {"device": "x", "date": "7 Nov", "profile": "minimum"},
            ),
        ]:
            with self.subTest(why=why):
                broken = copy.deepcopy(v5)
                if value is None:
                    del broken["paths"][0][key]
                else:
                    broken["paths"][0][key] = value
                self.assert_invalid(broken, why)

        # Version 5 keeps the version 3 licence and weights rules and the version 4 keys.
        broken = copy.deepcopy(v5)
        broken["weights"][0]["revision"] = "main"
        self.assert_invalid(broken, "floating revision in v5")
        upgraded = copy.deepcopy(
            manifests[EXAMPLES / "manifests" / "align-wav2vec2.toml"]
        )
        upgraded["manifest_version"] = 5
        upgraded["paths"] = [
            {
                "id": "cuda-fp32",
                "reference": True,
                "provider": "cuda",
                "precision": "fp32",
                "vram_mb": {"any": 1500},
                "validated": {
                    "device": "RTX 3060 12GB",
                    "date": "2026-11-07",
                    "profile": "minimum",
                },
            }
        ]
        self.assertEqual([e.message for e in self.validator.iter_errors(upgraded)], [])

    def test_version_6_has_no_edition(self):
        """CFA4 has no paid part (owner decision 2026-11-08): no edition field anywhere."""
        manifests = dict(self.manifests())
        v5 = manifests[EXAMPLES / "manifests" / "upscale-realesrgan.toml"]
        v6 = copy.deepcopy(v5)
        v6["manifest_version"] = 6
        self.assertEqual([e.message for e in self.validator.iter_errors(v6)], [])
        broken = copy.deepcopy(v6)
        del broken["paths"]
        self.assert_invalid(broken, "version 6 without paths")
        for version, base in [(6, v6), (5, v5)]:
            for edition in ("free", "paid"):
                with self.subTest(version=version, edition=edition):
                    broken = copy.deepcopy(base)
                    broken["capability"]["edition"] = edition
                    self.assert_invalid(broken, f"edition in version {version}")

    def test_version_8_llamacpp(self):
        """runtime.kind llamacpp exists from manifest version 8 (SDK S16); 8 is otherwise 7."""
        manifests = dict(self.manifests())
        v8 = manifests[EXAMPLES / "manifests" / "llm-llamacpp.toml"]
        self.assertEqual(v8["manifest_version"], 8)
        self.assertEqual(v8["runtime"]["kind"], "llamacpp")
        for version in (1, 2, 3, 4, 5, 6, 7):
            with self.subTest(version=version):
                broken = copy.deepcopy(v8)
                broken["manifest_version"] = version
                self.assert_invalid(broken, f"llamacpp in version {version}")
        broken = copy.deepcopy(v8)
        del broken["paths"][0]["validated"]["golden"]
        self.assert_invalid(broken, "version 8 path without golden")
        broken = copy.deepcopy(v8)
        broken["runtime"]["kind"] = "llama"
        self.assert_invalid(broken, "unknown runtime kind")
        # Older kinds stay valid in version 8.
        ok = copy.deepcopy(v8)
        ok["runtime"]["kind"] = "onnx"
        self.assertEqual([e.message for e in self.validator.iter_errors(ok)], [])

    def test_version_7_golden_check(self):
        """Every path records its golden-output check against the reference (2026-11-13)."""
        manifests = dict(self.manifests())
        v5 = manifests[EXAMPLES / "manifests" / "upscale-realesrgan.toml"]
        v7 = copy.deepcopy(v5)
        v7["manifest_version"] = 7
        golden = {"set": "upscale-golden", "cases": 24}
        worst = {"cuda-fp16-tiled": 47.5, "cpu-fp32": 72.0}
        for path in v7["paths"]:
            path["validated"]["golden"] = dict(golden)
            if not path.get("reference"):
                path["validated"]["golden"]["worst"] = worst[path["id"]]
        self.assertEqual([e.message for e in self.validator.iter_errors(v7)], [])
        for path in v7["paths"]:
            if not path.get("reference"):
                with self.subTest(path=path["id"]):
                    self.assertTrue(within_tolerance(path))

        # The golden check belongs to version 7, and version 7 requires it on every path.
        broken = copy.deepcopy(v5)
        broken["paths"][0]["validated"]["golden"] = dict(golden)
        self.assert_invalid(broken, "golden in version 5")
        for n in range(len(v7["paths"])):
            with self.subTest(missing=n):
                broken = copy.deepcopy(v7)
                del broken["paths"][n]["validated"]["golden"]
                self.assert_invalid(broken, "version 7 path without golden")
        broken = copy.deepcopy(v7)
        broken["paths"][0]["validated"]["golden"]["worst"] = 0
        self.assert_invalid(broken, "worst on the reference path")
        broken = copy.deepcopy(v7)
        del broken["paths"][1]["validated"]["golden"]["worst"]
        self.assert_invalid(broken, "non-reference path without worst")
        for why, key, value in [
            ("no cases", "cases", 0),
            ("bad set name", "set", "Golden Set"),
            ("negative worst", "worst", -1),
        ]:
            with self.subTest(why=why):
                broken = copy.deepcopy(v7)
                broken["paths"][1]["validated"]["golden"][key] = value
                self.assert_invalid(broken, why)

        # Out of tolerance is valid JSON but must never be accepted by a host.
        out = copy.deepcopy(v7["paths"][1])
        out["validated"]["golden"]["worst"] = 40.0
        self.assertFalse(within_tolerance(out))


def within_tolerance(path):
    """The host rule the schema cannot state: a path's worst golden deviation is in tolerance."""
    tolerance = path["tolerance"]
    worst = path["validated"]["golden"]["worst"]
    if tolerance["metric"] == "psnr_db":
        return worst >= tolerance["value"]
    if tolerance["metric"] == "exact":
        return worst == 0
    return worst <= tolerance["value"]


class ProtocolSchema(unittest.TestCase):
    validator = load_schema("protocol.schema.json")

    def test_session_example_is_valid(self):
        for n, message in enumerate(jsonl(EXAMPLES / "messages" / "session.jsonl"), 1):
            with self.subTest(line=n, type=message.get("type")):
                errors = [e.message for e in self.validator.iter_errors(message)]
                self.assertEqual(errors, [])

    def test_full_example_is_valid(self):
        for n, message in enumerate(jsonl(EXAMPLES / "messages" / "full.jsonl"), 1):
            with self.subTest(line=n, type=message.get("type")):
                errors = [e.message for e in self.validator.iter_errors(message)]
                self.assertEqual(errors, [])

    def test_session_example_covers_every_message_type(self):
        schema = self.validator.schema
        defined = {
            schema["$defs"][ref["$ref"].rsplit("/", 1)[-1]]["properties"]["type"][
                "const"
            ]
            for ref in schema["oneOf"]
        }
        used = {m["type"] for m in jsonl(EXAMPLES / "messages" / "session.jsonl")}
        self.assertEqual(defined, used)

    def test_full_example_uses_every_property(self):
        """full.jsonl sets every optional field, so typed SDKs round-trip all of them."""
        defs = self.validator.schema["$defs"]
        messages = jsonl(EXAMPLES / "messages" / "full.jsonl")
        for ref in self.validator.schema["oneOf"]:
            name = ref["$ref"].rsplit("/", 1)[-1]
            kind = defs[name]["properties"]["type"]["const"]
            used = set().union(*(m.keys() for m in messages if m["type"] == kind))
            with self.subTest(type=kind):
                self.assertEqual(set(defs[name]["properties"]), used)
        buffers = [
            b
            for m in messages
            for key in ("inputs", "outputs")
            for b in m.get(key, {}).values()
        ]
        self.assertEqual(
            set(defs["buffer"]["properties"]), set().union(*(b.keys() for b in buffers))
        )

    def test_invalid_messages_are_rejected(self):
        for n, message in enumerate(jsonl(EXAMPLES / "messages" / "invalid.jsonl"), 1):
            with self.subTest(line=n, type=message.get("type")):
                self.assertFalse(self.validator.is_valid(message))


class HostSchema(unittest.TestCase):
    validator = load_schema("host.schema.json")

    def reports(self):
        return jsonl(EXAMPLES / "host" / "reports.jsonl")

    def test_examples_are_valid(self):
        for n, report in enumerate(self.reports(), 1):
            with self.subTest(line=n, type=report.get("type")):
                errors = [e.message for e in self.validator.iter_errors(report)]
                self.assertEqual(errors, [])

    def test_examples_cover_every_state_and_property(self):
        defs = self.validator.schema["$defs"]
        reports = self.reports()
        statuses = [r for r in reports if r["type"] == "job_status"]
        routes = [r for r in reports if r["type"] == "route_decision"]
        self.assertEqual({s["state"] for s in statuses}, set(defs["state"]["enum"]))
        self.assertEqual(set(defs["jobStatus"]["properties"]), set().union(*statuses))
        self.assertEqual(set(defs["routeDecision"]["properties"]), set().union(*routes))
        candidates = [c for r in routes for c in r["candidates"]]
        self.assertEqual(set(defs["candidate"]["properties"]), set().union(*candidates))
        checks = [c for x in candidates for c in x["failed"]] + [
            c for s in statuses for c in s.get("blocked", [])
        ]
        self.assertEqual(set(defs["check"]["properties"]), set().union(*checks))

    def test_chosen_is_a_passing_candidate(self):
        for n, route in enumerate(
            r for r in self.reports() if r["type"] == "route_decision"
        ):
            with self.subTest(route=n):
                passing = [c["impl"] for c in route["candidates"] if c["ok"]]
                if route["chosen"] is None:
                    self.assertEqual(passing, [])
                else:
                    self.assertEqual(route["chosen"], passing[0])

    def test_ranges_and_outlook_are_consistent(self):
        """Host rules the schema cannot state: min_s <= max_s, and outlook follows the result."""
        for n, report in enumerate(self.reports(), 1):
            ranges = []
            if report["type"] == "job_status":
                ranges = [report[k] for k in ("estimate", "remaining") if k in report]
            else:
                ranges = [
                    c["estimate"]
                    for c in report["candidates"]
                    if "min_s" in c.get("estimate", {})
                ]
                if report.get("outlook") is not None and report["chosen"] is not None:
                    chosen = next(
                        c for c in report["candidates"] if c["impl"] == report["chosen"]
                    )
                    self.assertEqual(
                        report["outlook"], chosen.get("outlook", report["outlook"])
                    )
            for r in ranges:
                with self.subTest(line=n):
                    self.assertLessEqual(r["min_s"], r["max_s"])

    def test_invalid_reports_are_rejected(self):
        for n, report in enumerate(jsonl(EXAMPLES / "host" / "invalid.jsonl"), 1):
            with self.subTest(line=n, type=report.get("type")):
                self.assertFalse(self.validator.is_valid(report))


class SdkRegistrySchema(unittest.TestCase):
    def test_schemas_are_valid(self):
        for name in ("donor-record.schema.json", "sdk-registry.schema.json"):
            schema = json.loads((SCHEMAS / name).read_text(encoding="utf-8"))
            Draft202012Validator.check_schema(schema)

    def test_f1_registry_matches_schema(self):
        schema = json.loads(
            (SCHEMAS / "sdk-registry.schema.json").read_text(encoding="utf-8")
        )
        validator = Draft202012Validator(schema)
        document = tomllib.loads(
            (ROOT / "docs" / "donors" / "registry.toml").read_text(encoding="utf-8")
        )
        errors = [error.message for error in validator.iter_errors(document)]
        self.assertEqual(errors, [])
        donor_schema = json.loads(
            (SCHEMAS / "donor-record.schema.json").read_text(encoding="utf-8")
        )
        donor_validator = Draft202012Validator(donor_schema)
        for donor in document.get("donors", []):
            with self.subTest(donor=donor.get("id")):
                self.assertEqual(
                    [error.message for error in donor_validator.iter_errors(donor)],
                    [],
                )


if __name__ == "__main__":
    unittest.main()
