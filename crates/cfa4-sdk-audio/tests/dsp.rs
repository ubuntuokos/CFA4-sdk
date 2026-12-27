// SPDX-License-Identifier: MIT OR Apache-2.0
//! DSP, resample and synthesiser contract checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_audio::{
    AudioBuffer, ChannelLayout, CpuRefDsp, CpuRefSynth, DspProcessor, PcmFormat, SampleRate,
    SynthNote, Synthesizer, apply_gain_cpu, render_sine_cpu, resample_linear_cpu,
};

fn mono(samples: Vec<f32>, rate: u32) -> AudioBuffer {
    let frames = samples.len() as u32;
    AudioBuffer::new(
        frames,
        ChannelLayout::Mono,
        SampleRate::new(rate).unwrap(),
        PcmFormat::F32,
        samples,
    )
    .unwrap()
}

#[test]
fn cpu_gain_scales_samples() {
    let buffer = mono(vec![0.5, -0.25], 48_000);
    let out = apply_gain_cpu(&buffer, 0.5).unwrap();
    assert_eq!(out.samples(), &[0.25, -0.125]);
    let via_trait = CpuRefDsp.gain(&buffer, 0.5).unwrap();
    assert_eq!(via_trait.samples(), out.samples());
}

#[test]
fn identity_resample_keeps_frames() {
    let buffer = mono(vec![0.0, 1.0, 0.0, -1.0], 48_000);
    let out = resample_linear_cpu(&buffer, SampleRate::new(48_000).unwrap()).unwrap();
    assert_eq!(out.samples(), buffer.samples());
}

#[test]
fn downsample_halves_frame_count() {
    let buffer = mono(vec![0.0, 1.0, 0.0, -1.0], 48_000);
    let out = resample_linear_cpu(&buffer, SampleRate::new(24_000).unwrap()).unwrap();
    assert_eq!(out.frames(), 2);
    assert_eq!(out.sample_rate().hz(), 24_000);
}

#[test]
fn hostile_gain_and_synth_are_rejected() {
    let buffer = mono(vec![1.0], 48_000);
    assert!(apply_gain_cpu(&buffer, f32::NAN).is_err());
    assert!(apply_gain_cpu(&buffer, f32::INFINITY).is_err());
    assert!(SynthNote::new(f32::NAN, 8, 0.5).is_err());
    assert!(SynthNote::new(440.0, 0, 0.5).is_err());
}

#[test]
fn cpu_synth_renders_finite_mono() {
    let note = SynthNote::new(440.0, 16, 0.5).unwrap();
    let out = render_sine_cpu(note, SampleRate::new(48_000).unwrap()).unwrap();
    assert_eq!(out.frames(), 16);
    assert_eq!(out.channels(), 1);
    assert!(out.samples().iter().all(|sample| sample.is_finite()));
    let via_trait = CpuRefSynth
        .render(note, SampleRate::new(48_000).unwrap())
        .unwrap();
    assert_eq!(via_trait.samples(), out.samples());
}
