# SPDX-License-Identifier: MIT OR Apache-2.0
"""CFA4 Audio SDK for Python: PCM buffers, DSP, synthesis and adapters."""

from .adapters import (
    CpuRefAdapter,
    FluidSynthAdapter,
    JuceAdapter,
    LibSampleRateAdapter,
    LibSndFileAdapter,
    PipeWireAdapter,
    PortAudioAdapter,
    RnnoiseAdapter,
    RubberBandAdapter,
)
from .buffer import (
    MAX_AUDIO_BYTES,
    MAX_CHANNELS,
    MAX_FRAMES,
    MAX_SAMPLE_RATE,
    MIN_SAMPLE_RATE,
    AudioBuffer,
    AudioError,
    ChannelLayout,
    PcmFormat,
    SampleRate,
)
from .dsp import SynthNote, apply_gain_cpu, render_sine_cpu, resample_linear_cpu

ALIGN_CAPABILITY_ID = "AU-037"
TTS_CAPABILITY_ID = "AU-010"
PCM_F32_FORMAT = "pcm-f32"

__all__ = [
    "ALIGN_CAPABILITY_ID",
    "MAX_AUDIO_BYTES",
    "MAX_CHANNELS",
    "MAX_FRAMES",
    "MAX_SAMPLE_RATE",
    "MIN_SAMPLE_RATE",
    "PCM_F32_FORMAT",
    "TTS_CAPABILITY_ID",
    "AudioBuffer",
    "AudioError",
    "ChannelLayout",
    "CpuRefAdapter",
    "FluidSynthAdapter",
    "JuceAdapter",
    "LibSampleRateAdapter",
    "LibSndFileAdapter",
    "PcmFormat",
    "PipeWireAdapter",
    "PortAudioAdapter",
    "RnnoiseAdapter",
    "RubberBandAdapter",
    "SampleRate",
    "SynthNote",
    "apply_gain_cpu",
    "render_sine_cpu",
    "resample_linear_cpu",
]
