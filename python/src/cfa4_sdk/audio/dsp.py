# SPDX-License-Identifier: MIT OR Apache-2.0
"""DSP and synthesiser contracts. The CPU reference path never panics."""

import math

from .buffer import (
    MAX_FRAMES,
    AudioBuffer,
    AudioError,
    ChannelLayout,
    PcmFormat,
    SampleRate,
)


class SynthNote:
    def __init__(self, frequency_hz, duration_frames, amplitude):
        if not isinstance(frequency_hz, (int, float)) or not math.isfinite(
            frequency_hz
        ):
            raise AudioError("synth frequency must be finite and positive")
        if frequency_hz <= 0.0:
            raise AudioError("synth frequency must be finite and positive")
        if (
            not isinstance(duration_frames, int)
            or duration_frames <= 0
            or duration_frames > MAX_FRAMES
        ):
            raise AudioError("synth duration is out of range")
        if not isinstance(amplitude, (int, float)) or not math.isfinite(amplitude):
            raise AudioError("synth amplitude must be finite")
        self.frequency_hz = float(frequency_hz)
        self.duration_frames = duration_frames
        self.amplitude = float(amplitude)


def apply_gain_cpu(buffer, factor):
    if not isinstance(factor, (int, float)) or not math.isfinite(factor):
        raise AudioError("gain factor must be finite")
    out = []
    for sample in buffer.samples:
        scaled = sample * float(factor)
        if not math.isfinite(scaled):
            raise AudioError("gained PCM sample overflowed")
        out.append(scaled)
    return AudioBuffer(
        buffer.frames,
        buffer.layout,
        buffer.sample_rate,
        buffer.format,
        out,
        channels=buffer.channels,
    )


def resample_linear_cpu(buffer, target):
    if not isinstance(target, SampleRate):
        raise AudioError("sample rate is out of range")
    if buffer.sample_rate == target:
        return AudioBuffer(
            buffer.frames,
            buffer.layout,
            buffer.sample_rate,
            buffer.format,
            list(buffer.samples),
            channels=buffer.channels,
        )
    src_rate = buffer.sample_rate.hz
    dst_rate = target.hz
    dst_frames = (buffer.frames * dst_rate) // src_rate
    if dst_frames <= 0:
        raise AudioError("resample produced no frames")
    if dst_frames > MAX_FRAMES:
        raise AudioError("resample exceeds MAX_FRAMES")
    channels = buffer.channels
    out = [0.0] * (dst_frames * channels)
    last_src = buffer.frames - 1
    for dst_index in range(dst_frames):
        src_pos = dst_index * src_rate / dst_rate
        left = math.floor(src_pos)
        frac = src_pos - left
        left_frame = 0 if left < 0 else min(int(left), last_src)
        right_frame = min(left_frame + 1, last_src)
        for channel in range(channels):
            left_sample = buffer.samples[left_frame * channels + channel]
            right_sample = buffer.samples[right_frame * channels + channel]
            mixed = left_sample + (right_sample - left_sample) * frac
            if not math.isfinite(mixed):
                raise AudioError("resampled PCM sample is not finite")
            out[dst_index * channels + channel] = mixed
    return AudioBuffer(
        dst_frames,
        buffer.layout,
        target,
        buffer.format,
        out,
        channels=channels,
    )


def render_sine_cpu(note, sample_rate):
    if not isinstance(note, SynthNote):
        raise AudioError("synth note is invalid")
    if not isinstance(sample_rate, SampleRate):
        raise AudioError("sample rate is out of range")
    samples = []
    rate = float(sample_rate.hz)
    for frame in range(note.duration_frames):
        phase = frame * note.frequency_hz / rate
        sample = math.sin(phase * math.tau) * note.amplitude
        if not math.isfinite(sample):
            raise AudioError("synth sample is not finite")
        samples.append(sample)
    return AudioBuffer(
        note.duration_frames,
        ChannelLayout.MONO,
        sample_rate,
        PcmFormat.F32,
        samples,
    )
