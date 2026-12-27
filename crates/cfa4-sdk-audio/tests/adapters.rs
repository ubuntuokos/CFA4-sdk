// SPDX-License-Identifier: MIT OR Apache-2.0
//! Donor adapters stay behind a process boundary and never autostart.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_audio::adapters::{
    AudioAdapter, CpuRefAdapter, FluidSynthAdapter, JuceAdapter, LibSampleRateAdapter,
    LibSndFileAdapter, PipeWireAdapter, PortAudioAdapter, RnnoiseAdapter, RubberBandAdapter,
};
use cfa4_sdk_audio::{AudioBuffer, AudioError, ChannelLayout, PcmFormat, SampleRate};
use cfa4_sdk_core::ConnectionKind;

fn sample() -> AudioBuffer {
    AudioBuffer::new(
        2,
        ChannelLayout::Mono,
        SampleRate::new(48_000).unwrap(),
        PcmFormat::F32,
        vec![0.5, -0.25],
    )
    .unwrap()
}

#[test]
fn cpu_reference_gains_without_runtime() {
    let adapter = CpuRefAdapter::new();
    let probe = adapter.probe();
    assert!(probe.available);
    assert!(!probe.started_runtime);
    let out = adapter.gain(&sample(), 0.5).unwrap();
    assert_eq!(out.samples(), &[0.25, -0.125]);
}

#[test]
fn donor_adapters_do_not_autostart() {
    let adapters: [&dyn AudioAdapter; 8] = [
        &PipeWireAdapter::new(),
        &JuceAdapter::new(),
        &RnnoiseAdapter::new(),
        &RubberBandAdapter::new(),
        &LibSndFileAdapter::new(),
        &FluidSynthAdapter::new(),
        &PortAudioAdapter::new(),
        &LibSampleRateAdapter::new(),
    ];
    for adapter in adapters {
        let probe = adapter.probe();
        assert!(!probe.available, "{}", adapter.donor_id());
        assert!(!probe.started_runtime, "{}", adapter.donor_id());
        let err = adapter.gain(&sample(), 1.0).unwrap_err();
        assert!(matches!(err, AudioError::Unsupported { .. }));
    }
}

#[test]
fn gpl_donors_are_external_process() {
    assert_eq!(
        JuceAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        RubberBandAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        LibSndFileAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(
        FluidSynthAdapter::new().connection(),
        ConnectionKind::ExternalProcess
    );
    assert_eq!(PipeWireAdapter::new().connection(), ConnectionKind::Adapter);
    assert_eq!(
        PortAudioAdapter::new().connection(),
        ConnectionKind::Adapter
    );
}
