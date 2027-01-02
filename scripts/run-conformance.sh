#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# Conformance, security and benchmark suite (CFA4-SDK-ECOSYSTEM-001 F8).
# Needs the Python packages of tests/requirements.txt; set PYTHON to pick the interpreter.
set -euo pipefail
cd "$(dirname "$0")/.."

python="${PYTHON:-.venv/bin/python}"
"$python" -c 'import jsonschema' || {
    echo "jsonschema is missing: $python -m pip install -r tests/requirements.txt" >&2
    exit 1
}

# Protocol rules, the sandbox limits, SHM names and the fuzzed hostile input.
cargo test --locked -p cfa4-ai-protocol -p cfa4-sdk-core -p cfa4-sdk-extension -p cfa4-sdk-conformance
cargo build --locked --release -p cfa4-sdk-conformance
export CFA4_CONFORMANCE_BIN="$PWD/target/release/cfa4-sdk-conformance"
PYTHONPATH=python/src "$python" -m unittest discover -s tests -p 'test_conformance_parity.py' -v

# Benchmark record of this machine (GPU paths stay NOT_RUN without hardware).
"$CFA4_CONFORMANCE_BIN" bench \
    --rustc "$(rustc --version)" \
    --commit "$(git rev-parse HEAD 2>/dev/null || echo unknown)"

# The SBOM has no timestamps: two runs must be byte-identical.
first="$(mktemp)"
second="$(mktemp)"
trap 'rm -f "$first" "$second"' EXIT
bash scripts/generate-sbom.sh "$first"
bash scripts/generate-sbom.sh "$second"
cmp "$first" "$second"
echo "conformance: PASS"
