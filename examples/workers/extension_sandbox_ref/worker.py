# SPDX-License-Identifier: MIT OR Apache-2.0
"""Mock extension worker. It runs the locked-down reference sandbox.

This example never starts Wasmtime, gRPC, Lua or OpenTelemetry, never
opens a file or a socket, and never uploads telemetry.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.extension import (
    GuestOp,
    MockExtensionAdapter,
    ReferenceSandbox,
    SandboxPolicy,
    scan_lua_source,
)


def main():
    adapter = MockExtensionAdapter()
    probe = adapter.probe()
    if not probe["available"] or probe["started_runtime"]:
        raise SystemExit("mock path is unavailable")
    adapter.start()
    sandbox = ReferenceSandbox(SandboxPolicy.locked_down())
    report = sandbox.run([GuestOp.alloc(32), GuestOp.step(4)])
    scan_lua_source("return 1")
    sys.stdout.write(f"sandbox:{report['memory_used']}:{report['cpu_used']}\n")


if __name__ == "__main__":
    main()
