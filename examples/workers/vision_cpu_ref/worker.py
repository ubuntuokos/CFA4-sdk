# SPDX-License-Identifier: MIT OR Apache-2.0
"""CPU reference vision worker. It inverts rgb8 without any donor binary.

This example never starts OpenCV, COLMAP, OpenUSD, Embree or any other
F4 donor runtime.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.vision3d import CpuRefAdapter, ImageBuffer, ImageFormat  # noqa: E402


def invert_rgb8(width, height, data):
    image = ImageBuffer(width, height, ImageFormat.RGB8, data)
    return CpuRefAdapter().invert(image)


def main():
    adapter = CpuRefAdapter()
    probe = adapter.probe()
    if not probe["available"] or probe["started_runtime"]:
        raise SystemExit("CPU reference path is unavailable")
    out = invert_rgb8(1, 1, bytes([10, 20, 30]))
    sys.stdout.write(out.data.hex() + "\n")


if __name__ == "__main__":
    main()
