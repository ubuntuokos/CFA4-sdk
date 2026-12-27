# SPDX-License-Identifier: MIT OR Apache-2.0
"""Audio adapter contracts. Probe never starts a donor runtime."""

from .buffer import AudioError
from .dsp import apply_gain_cpu, render_sine_cpu, resample_linear_cpu


class CpuRefAdapter:
    donor_id = "cpu-ref"
    connection = "adapter"

    def probe(self):
        return {
            "available": True,
            "started_runtime": False,
            "detail": "CPU reference path",
        }

    def gain(self, buffer, factor):
        return apply_gain_cpu(buffer, factor)

    def resample(self, buffer, target):
        return resample_linear_cpu(buffer, target)

    def render(self, note, sample_rate):
        return render_sine_cpu(note, sample_rate)


class _DonorAdapter:
    donor_id = ""
    connection = "adapter"
    _label = ""

    def probe(self):
        return {
            "available": False,
            "started_runtime": False,
            "detail": f"{self._label} is not started by the SDK",
        }

    def gain(self, buffer, factor):
        raise AudioError(
            f"{self._label} stays behind an external adapter boundary; F5 does not start it",
            kind="unsupported",
        )

    def resample(self, buffer, target):
        raise AudioError(
            f"{self._label} stays behind an external adapter boundary; F5 does not start it",
            kind="unsupported",
        )

    def render(self, note, sample_rate):
        raise AudioError(
            f"{self._label} stays behind an external adapter boundary; F5 does not start it",
            kind="unsupported",
        )


class PipeWireAdapter(_DonorAdapter):
    donor_id = "pipewire"
    _label = "PipeWire"


class JuceAdapter(_DonorAdapter):
    donor_id = "juce"
    connection = "external_process"
    _label = "JUCE"


class RnnoiseAdapter(_DonorAdapter):
    donor_id = "rnnoise"
    _label = "RNNoise"


class RubberBandAdapter(_DonorAdapter):
    donor_id = "rubberband"
    connection = "external_process"
    _label = "Rubber Band"


class LibSndFileAdapter(_DonorAdapter):
    donor_id = "libsndfile"
    connection = "external_process"
    _label = "libsndfile"


class FluidSynthAdapter(_DonorAdapter):
    donor_id = "fluidsynth"
    connection = "external_process"
    _label = "FluidSynth"


class PortAudioAdapter(_DonorAdapter):
    donor_id = "portaudio"
    _label = "PortAudio"


class LibSampleRateAdapter(_DonorAdapter):
    donor_id = "libsamplerate"
    _label = "libsamplerate"
