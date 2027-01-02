#!/usr/bin/env bash
# SPDX-License-Identifier: MIT OR Apache-2.0
# CycloneDX 1.6 SBOM of the SDK from Cargo.lock, the Python package and the donor
# registry (donors are listed as "excluded": the SDK does not ship them). No
# timestamps or random ids, so the output is reproducible.
#   scripts/generate-sbom.sh [output.cdx.json]
set -euo pipefail
cd "$(dirname "$0")/.."

out="${1:-/dev/stdout}"
metadata="$(mktemp)"
trap 'rm -f "$metadata"' EXIT
cargo metadata --locked --format-version 1 > "$metadata"

python3 -I - "$metadata" > "$out" <<'PY'
import json
import sys
import tomllib
from pathlib import Path

metadata = json.loads(Path(sys.argv[1]).read_text("utf-8"))
project = tomllib.loads(Path("python/pyproject.toml").read_text("utf-8"))["project"]
registry = tomllib.loads(Path("docs/donors/registry.toml").read_text("utf-8"))
members = set(metadata["workspace_members"])

components = []
for package in metadata["packages"]:
    name, version = package["name"], package["version"]
    component = {
        "type": "library",
        "bom-ref": f"pkg:cargo/{name}@{version}",
        "name": name,
        "version": version,
        "purl": f"pkg:cargo/{name}@{version}",
        "scope": "required",
    }
    if package["id"] not in members:
        component["properties"] = [{"name": "cfa4:source", "value": "crates.io"}]
    if package["license"]:
        component["licenses"] = [{"expression": package["license"].replace("/", " OR ")}]
    components.append(component)

name, version = project["name"], project["version"]
components.append(
    {
        "type": "library",
        "bom-ref": f"pkg:pypi/{name}@{version}",
        "name": name,
        "version": version,
        "purl": f"pkg:pypi/{name}@{version}",
        "scope": "required",
        "licenses": [{"expression": project["license"]}],
    }
)

for donor in registry["donors"]:
    component = {
        "type": "library",
        "bom-ref": f"donor:{donor['id']}",
        "name": donor["name"],
        "scope": "excluded",
        "properties": [
            {"name": "cfa4:donor-status", "value": donor["status"]},
            {"name": "cfa4:connection", "value": donor.get("connection", "none")},
        ],
    }
    if "version" in donor:
        component["version"] = donor["version"]
    if "spdx" in donor:
        component["licenses"] = [{"expression": donor["spdx"]}]
    components.append(component)

components.sort(key=lambda c: c["bom-ref"])
json.dump(
    {
        "bomFormat": "CycloneDX",
        "specVersion": "1.6",
        "version": 1,
        "metadata": {"component": {"type": "application", "name": "cfa4-sdk"}},
        "components": components,
    },
    sys.stdout,
    indent=2,
    ensure_ascii=False,
)
sys.stdout.write("\n")
PY
