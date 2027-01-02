# SPDX-License-Identifier: MIT OR Apache-2.0
"""F8 conformance: the Rust and Python SDKs give the same answer on the same
bytes, every manifest and host version keeps its verdicts, and the benchmark
report matches its schema.

The Rust side needs the ``cfa4-sdk-conformance`` binary in
``CFA4_CONFORMANCE_BIN`` (``scripts/run-conformance.sh`` sets it).
"""

import json
import os
import sys
import tomllib
import unittest
from pathlib import Path

from jsonschema import Draft202012Validator

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))
sys.path.insert(0, str(ROOT / "tests"))

import cfa4_ai
from cfa4_ai.protocol import MAX_LINE_BYTES, PROTOCOL_VERSION, negotiate
from cfa4_sdk import conformance
from test_python_sdk import mutations

EXAMPLES = ROOT / "examples"
BINARY = os.environ.get("CFA4_CONFORMANCE_BIN")

# Byte sequences a JSON mutation cannot produce.
HOSTILE = [
    b"",
    b" ",
    b"not json",
    b"null",
    b"[]",
    b"\xff\xfe",
    b'\xef\xbb\xbf{"type":"shutdown","id":1}',
    b'{"type":"shutdown","id":1} ',
    b'{"type":"shutdown","id":1}\r',
    b'{"type":"shutdown","id":1}\t\x00',
    b'{"type":"shutdown","id":1}{}',
    b'{"type":"shutdown","id":1,"id":2}',
    b'{"type":"shutdown","id":NaN}',
    b'{"type":"shutdown","id":Infinity}',
    b'{"type":"shutdown","id":1e400}',
    b'{"type":"shutdown","id":1e2}',
    b'{"type":"shutdown","id":1.0}',
    b'{"type":"shutdown","id":-0}',
    b'{"type":"shutdown","id":-0.0}',
    b'{"type":"shutdown","id":9007199254740991}',
    b'{"type":"shutdown","id":9007199254740992}',
    b'{"type":"shutdown","id":18446744073709551616}',
    b'{"type":"shutdown","id":' + b"9" * 5000 + b"}",
    b'{"type":"error","id":1,"code":"crash","message":"\\ud800"}',
    b'{"type":"error","id":1,"code":"crash","message":"\\u0000"}',
    b'["shutdown",1]',
    b"[" * 100000,
    b" " * MAX_LINE_BYTES,
]


def jsonl(path):
    text = path.read_text(encoding="utf-8")
    return [json.loads(line) for line in text.splitlines() if line.strip()]


def nested(depth):
    """A ``run`` message whose free-form ``params`` are ``depth`` levels deep."""
    run = next(
        m for m in jsonl(EXAMPLES / "messages" / "session.jsonl") if m["type"] == "run"
    )
    value = 1
    for _ in range(depth):
        value = {"a": value}
    run["params"] = {"a": value}
    return json.dumps(run).encode()


def free_form_numbers():
    """Numbers inside ``params``, where the SDKs do not narrow the type."""
    run = next(
        m for m in jsonl(EXAMPLES / "messages" / "session.jsonl") if m["type"] == "run"
    )
    line = json.dumps({**run, "params": {"n": "@"}}).encode()
    for number in [b"2.0", b"-0", b"1e400", b"18446744073709551616", b"9" * 40]:
        yield line.replace(b'"@"', number)


def corpus():
    messages = []
    for name in ("session.jsonl", "full.jsonl", "invalid.jsonl"):
        messages += jsonl(EXAMPLES / "messages" / name)
    cases = []
    for message in messages:
        for candidate in [message, *mutations(message)]:
            cases.append(json.dumps(candidate).encode())
    cases += HOSTILE
    cases += [nested(depth) for depth in (1, 32, 60, 62, 64, 100, 127, 200)]
    cases += free_form_numbers()
    return cases


@unittest.skipUnless(BINARY, "CFA4_CONFORMANCE_BIN is not set")
class RustPythonParity(unittest.TestCase):
    def test_same_verdict_and_canonical_json(self):
        cases = corpus()
        self.assertGreater(len(cases), 4000)
        different = []
        for case, rust in zip(cases, conformance.rust_verdicts(BINARY, cases)):
            python = conformance.check_line(case)
            same = python["ok"] == rust["ok"] and (
                python["canonical"] == rust["canonical"]
            )
            if "line_too_long" in (python["code"], rust["code"]):
                same = same and python["code"] == rust["code"]
            if not same:
                different.append((case[:160], python, rust))
        self.assertEqual(different[:10], [], f"{len(different)} differences")

    def test_same_version_negotiation(self):
        top = PROTOCOL_VERSION + 2
        rows = conformance.rust_negotiations(BINARY, top)
        self.assertEqual(len(rows), (top + 1) ** 4)
        for host_min, host_max, worker_min, worker_max, chosen in rows:
            self.assertEqual(
                negotiate(host_min, host_max, worker_min, worker_max),
                chosen,
                (host_min, host_max, worker_min, worker_max),
            )

    def test_benchmark_report_is_valid_and_reproducible(self):
        schema = json.loads(
            (ROOT / "schemas" / "benchmark.schema.json").read_text(encoding="utf-8")
        )
        Draft202012Validator.check_schema(schema)
        args = ("--iterations", "2", "--samples", "2")
        first = conformance.rust_benchmark(BINARY, args)
        second = conformance.rust_benchmark(BINARY, args)
        for report in (first, second):
            errors = [
                e.message for e in Draft202012Validator(schema).iter_errors(report)
            ]
            self.assertEqual(errors, [])
        self.assertEqual(first["output_checksum"], second["output_checksum"])


class VersionMatrix(unittest.TestCase):
    """Every example manifest, relabelled to every version: the pinned set of
    accepting versions is the compatibility contract. A schema change that moves
    a verdict has to change the table in the same commit. Host reports carry no
    version field; ``test_schemas.py`` keeps the older report shapes valid."""

    def accepting(self, manifest):
        schema = json.loads(
            (ROOT / "schemas" / "manifest.schema.json").read_text(encoding="utf-8")
        )
        validator = Draft202012Validator(schema)
        return [
            version
            for version in range(13)
            if validator.is_valid({**manifest, "manifest_version": version})
        ]

    def test_manifest_versions(self):
        table = json.loads(
            (ROOT / "tests" / "conformance" / "manifest-versions.json").read_text(
                encoding="utf-8"
            )
        )
        paths = sorted((EXAMPLES / "manifests").glob("*.toml"))
        self.assertEqual([p.stem for p in paths], sorted(table))
        for path in paths:
            manifest = tomllib.loads(path.read_text(encoding="utf-8"))
            with self.subTest(path.stem):
                actual = self.accepting(manifest)
                self.assertIn(manifest["manifest_version"], actual)
                self.assertEqual(actual, table[path.stem])


class SharedMemoryNames(unittest.TestCase):
    def test_python_refuses_names_outside_dev_shm(self):
        for name in [
            "/etc/passwd",
            "/cfa4-ai-../etc/passwd",
            "/cfa4-ai-a/b",
            "cfa4-ai-a",
        ]:
            buffer = {"shm": name, "offset": 0, "len": 1}
            with self.subTest(name), self.assertRaises(cfa4_ai.ProtocolError):
                from cfa4_ai.shm import MappedBuffer

                MappedBuffer(buffer, writable=False)


if __name__ == "__main__":
    unittest.main()
