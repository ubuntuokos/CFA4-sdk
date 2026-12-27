# SPDX-License-Identifier: MIT OR Apache-2.0
"""CPU reference audio worker. It applies gain without any donor binary.

This example never starts PipeWire, JUCE, RNNoise, Rubber Band, libsndfile,
FluidSynth, PortAudio, libsamplerate or any other F5 donor runtime.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.audio import (  # noqa: E402
    AudioBuffer,
    ChannelLayout,
    CpuRefAdapter,
    PcmFormat,
    SampleRate,
)


def gain_mono(samples, factor):
    buffer = AudioBuffer(
        len(samples),
        ChannelLayout.MONO,
        SampleRate(48_000),
        PcmFormat.F32,
        samples,
    )
    return CpuRefAdapter().gain(buffer, factor)


def main():
    adapter = CpuRefAdapter()
    probe = adapter.probe()
    if not probe["available"] or probe["started_runtime"]:
        raise SystemExit("CPU reference path is unavailable")
    out = gain_mono([0.5, -0.25], 0.5)
    sys.stdout.write(",".join(f"{sample:.3f}" for sample in out.samples) + "\n")


if __name__ == "__main__":
    main()
