// SPDX-License-Identifier: MIT OR Apache-2.0
//! PCM, layout, sample-rate and hostile input checks.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_audio::{
    AudioBuffer, AudioError, ChannelLayout, MAX_CHANNELS, MAX_FRAMES, PcmFormat, SampleRate,
};

fn stereo_48k(samples: Vec<f32>) -> AudioBuffer {
    AudioBuffer::new(
        2,
        ChannelLayout::Stereo,
        SampleRate::new(48_000).unwrap(),
        PcmFormat::F32,
        samples,
    )
    .unwrap()
}

#[test]
fn pcm_round_trip_and_layout() {
    let buffer = stereo_48k(vec![0.5, -0.25, 0.0, 1.0]);
    assert_eq!(buffer.frames(), 2);
    assert_eq!(buffer.channels(), 2);
    assert_eq!(buffer.layout(), ChannelLayout::Stereo);
    assert_eq!(buffer.format().as_str(), "pcm-f32");
    assert_eq!(PcmFormat::parse("pcm-f32").unwrap(), PcmFormat::F32);
    assert_eq!(
        ChannelLayout::parse("stereo", 2).unwrap(),
        ChannelLayout::Stereo
    );
}

#[test]
fn hostile_sizes_are_rejected() {
    assert!(SampleRate::new(0).is_err());
    assert!(SampleRate::new(1).is_err());
    assert!(ChannelLayout::discrete(0).is_err());
    assert!(ChannelLayout::discrete(MAX_CHANNELS + 1).is_err());
    assert!(AudioBuffer::expected_len(0, ChannelLayout::Mono).is_err());
    assert!(AudioBuffer::expected_len(MAX_FRAMES + 1, ChannelLayout::Mono).is_err());
    assert!(
        AudioBuffer::new(
            1,
            ChannelLayout::Mono,
            SampleRate::new(48_000).unwrap(),
            PcmFormat::F32,
            vec![0.0, 1.0],
        )
        .is_err()
    );
}

#[test]
fn nan_and_inf_samples_are_rejected() {
    let rate = SampleRate::new(48_000).unwrap();
    let nan = AudioBuffer::new(1, ChannelLayout::Mono, rate, PcmFormat::F32, vec![f32::NAN]);
    assert!(matches!(nan, Err(AudioError::Invalid { .. })));
    let inf = AudioBuffer::new(
        1,
        ChannelLayout::Mono,
        rate,
        PcmFormat::F32,
        vec![f32::INFINITY],
    );
    assert!(inf.is_err());
}
