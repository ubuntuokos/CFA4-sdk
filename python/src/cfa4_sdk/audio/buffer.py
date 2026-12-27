# SPDX-License-Identifier: MIT OR Apache-2.0
"""PCM buffers, channel layouts and sample rates. Input sizes are hostile."""

import math

MAX_CHANNELS = 32
MAX_FRAMES = 1_048_576
MAX_AUDIO_BYTES = 64 * 1024 * 1024
MIN_SAMPLE_RATE = 8_000
MAX_SAMPLE_RATE = 384_000


class AudioError(ValueError):
    """An audio descriptor or adapter call that the SDK rejects."""

    def __init__(self, message, kind="invalid"):
        super().__init__(message)
        self.kind = kind


class PcmFormat:
    F32 = "pcm-f32"
    I16 = "pcm-i16"
    I32 = "pcm-i32"


_PCM_BYTES = {
    PcmFormat.F32: 4,
    PcmFormat.I16: 2,
    PcmFormat.I32: 4,
}


class ChannelLayout:
    MONO = "mono"
    STEREO = "stereo"
    SURROUND_51 = "5.1"
    DISCRETE = "discrete"


_LAYOUT_CHANNELS = {
    ChannelLayout.MONO: 1,
    ChannelLayout.STEREO: 2,
    ChannelLayout.SURROUND_51: 6,
}


class SampleRate:
    def __init__(self, hz):
        if not isinstance(hz, int) or hz < MIN_SAMPLE_RATE or hz > MAX_SAMPLE_RATE:
            raise AudioError("sample rate is out of range")
        self.hz = hz

    def __eq__(self, other):
        return isinstance(other, SampleRate) and self.hz == other.hz


def checked_channels(channels):
    if not isinstance(channels, int) or channels <= 0 or channels > MAX_CHANNELS:
        raise AudioError("channel count is out of range")
    return channels


def layout_channels(layout, channels=None):
    if layout == ChannelLayout.DISCRETE:
        if channels is None:
            raise AudioError("discrete layout needs a channel count")
        return checked_channels(channels)
    expected = _LAYOUT_CHANNELS.get(layout)
    if expected is None:
        raise AudioError("unknown channel layout")
    if channels is not None and channels != expected:
        raise AudioError("channel layout does not match channel count")
    return expected


def expected_len(frames, channels):
    if not isinstance(frames, int) or frames <= 0 or frames > MAX_FRAMES:
        raise AudioError("frame count is out of range")
    channels = checked_channels(channels)
    samples = frames * channels
    if samples * 4 > MAX_AUDIO_BYTES:
        raise AudioError("audio buffer exceeds MAX_AUDIO_BYTES")
    return samples


class AudioBuffer:
    def __init__(self, frames, layout, sample_rate, pcm_format, samples, channels=None):
        if pcm_format not in _PCM_BYTES:
            raise AudioError("unknown PCM format")
        if not isinstance(sample_rate, SampleRate):
            raise AudioError("sample rate is out of range")
        count = layout_channels(layout, channels)
        expected = expected_len(frames, count)
        values = [float(value) for value in samples]
        if len(values) != expected:
            raise AudioError("audio sample length does not match frames and channels")
        for value in values:
            if not math.isfinite(value):
                raise AudioError("PCM sample must be finite")
        self.frames = frames
        self.layout = layout
        self.channels = count
        self.sample_rate = sample_rate
        self.format = pcm_format
        self.samples = values
