# SPDX-License-Identifier: MIT OR Apache-2.0
"""CPU reference media worker. It inverts rgb8 frames without any donor binary.

This example never starts FFmpeg, GStreamer, MLT or OpenTimelineIO.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.media import CpuRefAdapter, PixelFormat, Timestamp, VideoFrame  # noqa: E402


def invert_rgb8(width, height, data):
    frame = VideoFrame(width, height, PixelFormat.RGB8, Timestamp(0, 24), data)
    return CpuRefAdapter().invert(frame)


def main():
    adapter = CpuRefAdapter()
    probe = adapter.probe()
    if not probe["available"] or probe["started_runtime"]:
        raise SystemExit("CPU reference path is unavailable")
    out = invert_rgb8(1, 1, bytes([10, 20, 30]))
    sys.stdout.write(out.data.hex() + "\n")


if __name__ == "__main__":
    main()
