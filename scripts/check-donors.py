#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Validate the local donor registry against the F1 JSON Schemas.

The script reads files from this repository only. It never downloads a model,
opens a network connection, or enables an external runtime.
"""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGISTRY = ROOT / "docs" / "donors" / "registry.toml"
DONOR_SCHEMA = ROOT / "schemas" / "donor-record.schema.json"
REGISTRY_SCHEMA = ROOT / "schemas" / "sdk-registry.schema.json"

# Full licence names must not be copied into this MIT OR Apache-2.0 tree.
FORBIDDEN_SDK_LICENCE_MARKERS = (
    "General Public License",
    "Affero General Public License",
)


def load_json(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def main() -> int:
    try:
        from jsonschema import Draft202012Validator
    except ImportError:
        print("jsonschema is required to run check-donors.py", file=sys.stderr)
        return 2

    donor_schema = load_json(DONOR_SCHEMA)
    registry_schema = load_json(REGISTRY_SCHEMA)
    Draft202012Validator.check_schema(donor_schema)
    Draft202012Validator.check_schema(registry_schema)
    donor_validator = Draft202012Validator(donor_schema)
    registry_validator = Draft202012Validator(registry_schema)

    document = tomllib.loads(REGISTRY.read_text(encoding="utf-8"))
    errors = [error.message for error in registry_validator.iter_errors(document)]
    donors = document.get("donors", [])
    ids = []
    for donor in donors:
        ids.append(donor.get("id"))
        errors.extend(
            f"{donor.get('id')}: {error.message}"
            for error in donor_validator.iter_errors(donor)
        )
        if donor.get("status") == "planned":
            for field in ("version", "commit", "spdx"):
                if field in donor:
                    errors.append(
                        f"{donor.get('id')}: planned donor must not invent {field}"
                    )
        blob = json.dumps(donor, ensure_ascii=True)
        for marker in FORBIDDEN_SDK_LICENCE_MARKERS:
            if marker in blob:
                errors.append(
                    f"{donor.get('id')}: donor record must not copy licence text"
                )
        for value in donor.values():
            if isinstance(value, str) and (
                "://" in value or value.lower().startswith("http")
            ):
                errors.append(
                    f"{donor.get('id')}: registry values must not be download URLs"
                )

    if len(ids) != len(set(ids)):
        errors.append("duplicate donor id")
    if document.get("registry_version") != 1:
        errors.append("registry_version must be 1")

    if errors:
        for item in errors:
            print(item, file=sys.stderr)
        return 1
    print(f"donors: OK ({len(donors)} planned or verified records)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
