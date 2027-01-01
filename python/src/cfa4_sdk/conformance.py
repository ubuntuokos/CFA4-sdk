# SPDX-License-Identifier: MIT OR Apache-2.0
"""Conformance client: the Python verdict on a line, and the Rust runner's.

The Rust runner is the ``cfa4-sdk-conformance`` binary of this repository; it
is only started when the caller passes its path. No dependencies.
"""

import json
import subprocess
from pathlib import Path

from cfa4_ai.protocol import MAX_LINE_BYTES, ProtocolError, decode, encode


def check_line(line):
    """``{"ok", "code", "canonical"}`` for one line (bytes without its newline)."""
    try:
        canonical = json.loads(encode(decode(line)))
    except ProtocolError as error:
        return {"ok": False, "code": error.code, "canonical": None}
    return {"ok": True, "code": None, "canonical": canonical}


def _run(binary, args, data=b"", timeout=300):
    done = subprocess.run(
        [str(Path(binary).resolve()), *args],
        input=data,
        capture_output=True,
        timeout=timeout,
        check=True,
    )
    return done.stdout


def rust_verdicts(binary, lines):
    """The Rust SDK's verdict on each line. A line must not contain a newline."""
    for line in lines:
        if b"\n" in line:
            raise ValueError("a conformance case is a single line")
    output = _run(binary, ["verdicts"], b"".join(line + b"\n" for line in lines))
    verdicts = [json.loads(row) for row in output.splitlines()]
    if len(verdicts) != len(lines):
        raise RuntimeError(f"{len(verdicts)} verdicts for {len(lines)} cases")
    return verdicts


def rust_negotiations(binary, max_version):
    """``[host_min, host_max, worker_min, worker_max, chosen]`` rows."""
    output = _run(binary, ["negotiate", str(max_version)])
    return [json.loads(row) for row in output.splitlines()]


def rust_benchmark(binary, args=()):
    """The benchmark report (``schemas/benchmark.schema.json``)."""
    return json.loads(_run(binary, ["bench", *args]))


__all__ = [
    "MAX_LINE_BYTES",
    "check_line",
    "rust_benchmark",
    "rust_negotiations",
    "rust_verdicts",
]
