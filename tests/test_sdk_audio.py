# SPDX-License-Identifier: MIT OR Apache-2.0
"""Audio SDK: Python parity with the Rust PCM, DSP and adapter contracts."""

import math
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "python" / "src"))

from cfa4_sdk.audio import (
    ALIGN_CAPABILITY_ID,
    PCM_F32_FORMAT,
    TTS_CAPABILITY_ID,
    AudioBuffer,
    AudioError,
    ChannelLayout,
    CpuRefAdapter,
    FluidSynthAdapter,
    JuceAdapter,
    PcmFormat,
    PipeWireAdapter,
    RubberBandAdapter,
    SampleRate,
    SynthNote,
)
from cfa4_sdk.registry import SdkRegistry


def mono(samples, rate=48_000):
    return AudioBuffer(
        len(samples),
        ChannelLayout.MONO,
        SampleRate(rate),
        PcmFormat.F32,
        samples,
    )


class BufferApi(unittest.TestCase):
    def test_pcm_round_trip(self):
        buffer = AudioBuffer(
            2,
            ChannelLayout.STEREO,
            SampleRate(48_000),
            PcmFormat.F32,
            [0.5, -0.25, 0.0, 1.0],
        )
        self.assertEqual(buffer.channels, 2)
        self.assertEqual(buffer.format, "pcm-f32")

    def test_hostile_sizes_are_rejected(self):
        with self.assertRaises(AudioError):
            SampleRate(0)
        with self.assertRaises(AudioError):
            AudioBuffer(0, ChannelLayout.MONO, SampleRate(48_000), PcmFormat.F32, [])
        with self.assertRaises(AudioError):
            AudioBuffer(
                1, ChannelLayout.MONO, SampleRate(48_000), PcmFormat.F32, [0.0, 1.0]
            )

    def test_nan_and_inf_are_rejected(self):
        with self.assertRaises(AudioError):
            mono([float("nan")])
        with self.assertRaises(AudioError):
            mono([float("inf")])


class DspApi(unittest.TestCase):
    def test_cpu_gain_and_resample(self):
        gained = CpuRefAdapter().gain(mono([0.5, -0.25]), 0.5)
        self.assertEqual(gained.samples, [0.25, -0.125])
        down = CpuRefAdapter().resample(mono([0.0, 1.0, 0.0, -1.0]), SampleRate(24_000))
        self.assertEqual(down.frames, 2)
        self.assertEqual(down.sample_rate.hz, 24_000)

    def test_cpu_synth_and_hostile_gain(self):
        note = SynthNote(440.0, 16, 0.5)
        rendered = CpuRefAdapter().render(note, SampleRate(48_000))
        self.assertEqual(rendered.frames, 16)
        self.assertTrue(all(math.isfinite(sample) for sample in rendered.samples))
        with self.assertRaises(AudioError):
            CpuRefAdapter().gain(mono([1.0]), float("nan"))
        with self.assertRaises(AudioError):
            SynthNote(float("nan"), 8, 0.5)


class AdapterApi(unittest.TestCase):
    def test_donor_adapters_do_not_autostart(self):
        buffer = mono([0.5, -0.25])
        for adapter in (
            PipeWireAdapter(),
            JuceAdapter(),
            RubberBandAdapter(),
            FluidSynthAdapter(),
        ):
            probe = adapter.probe()
            self.assertFalse(probe["available"], adapter.donor_id)
            self.assertFalse(probe["started_runtime"], adapter.donor_id)
            with self.assertRaises(AudioError):
                adapter.gain(buffer, 1.0)
        self.assertEqual(JuceAdapter().connection, "external_process")
        self.assertEqual(RubberBandAdapter().connection, "external_process")
        self.assertEqual(PipeWireAdapter().connection, "adapter")


class ManifestApi(unittest.TestCase):
    def test_existing_audio_manifests_are_unchanged(self):
        align = (ROOT / "examples" / "manifests" / "align-wav2vec2.toml").read_text(
            encoding="utf-8"
        )
        tts = (ROOT / "examples" / "manifests" / "tts-piper.toml").read_text(
            encoding="utf-8"
        )
        self.assertIn('id        = "AU-037"', align)
        self.assertIn('format = "pcm-f32"', align)
        self.assertIn('id        = "AU-010"', tts)
        self.assertEqual(ALIGN_CAPABILITY_ID, "AU-037")
        self.assertEqual(TTS_CAPABILITY_ID, "AU-010")
        self.assertEqual(PCM_F32_FORMAT, "pcm-f32")


class RegistryF5(unittest.TestCase):
    def test_verified_f5_donors(self):
        registry = SdkRegistry.load_toml(ROOT / "docs" / "donors" / "registry.toml")
        expected = {
            "pipewire": ("1.6.12", "d3069f761fe7d6e54980d55d59de22ce8cdf6bb4"),
            "juce": ("9.0.7", "ae9ad0d7bc5f7a96d11c69b23c1560132aadb99a"),
            "rnnoise": ("0.2", "904a876dce1f9ab8860c0a5000ed151f9f6eef58"),
            "rubberband": ("4.0.0", "1d95888bec3ae0a17c0c4af791810d5a63f6bc35"),
            "libsndfile": ("1.2.2", "72f6af15e8f85157bd622ed45b979025828b7001"),
            "fluidsynth": ("2.6.4", "38a823746e55b19aa703efaecd5933e214bc2d6f"),
            "portaudio": ("19.7.0", "147dd722548358763a8b649b3e4b41dfffbcfbb6"),
            "libsamplerate": ("0.2.2", "c96f5e3de9c4488f4e6c97f59f5245f22fda22f7"),
        }
        for donor_id, (version, commit) in expected.items():
            donor = registry.donor(donor_id)
            self.assertIsNotNone(donor, donor_id)
            self.assertEqual(donor.status, "verified")
            self.assertEqual(donor.version, version)
            self.assertEqual(donor.commit, commit)
            self.assertTrue(donor.spdx)


class CpuRefWorker(unittest.TestCase):
    def test_example_worker_module_loads(self):
        path = ROOT / "examples" / "workers" / "audio_cpu_ref" / "worker.py"
        self.assertTrue(path.is_file())
        text = path.read_text(encoding="utf-8")
        self.assertIn("SPDX-License-Identifier: MIT OR Apache-2.0", text)
        self.assertIn("CpuRefAdapter", text)


if __name__ == "__main__":
    unittest.main()
