// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lifecycle against protocol v1–v5 messages from the shared examples.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::PathBuf;

use cfa4_ai_protocol::{Device, Load, Message, Precision, decode};
use cfa4_sdk_core::{LifecycleState, ReferenceWorker, WorkerLifecycle};

fn example(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/messages")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn host_messages(name: &str) -> Vec<Message> {
    example(name)
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| decode(line.as_bytes()).unwrap())
        .filter(|message| {
            matches!(
                message.kind(),
                "hello" | "load" | "run" | "cancel" | "unload" | "shutdown"
            )
        })
        .collect()
}

#[test]
fn protocol_v1_hello_omits_features() {
    let hello =
        decode(br#"{"type":"hello","id":0,"protocol":{"min":1,"max":1},"host":"cfa4"}"#).unwrap();
    let mut lifecycle = WorkerLifecycle::new(ReferenceWorker::new(
        "cfa4-sdk-ref",
        "0.2.0",
        vec!["ref-cpu".into()],
    ));
    let replies = lifecycle.handle(hello).unwrap();
    match replies.first() {
        Some(Message::Caps(caps)) => {
            assert_eq!(caps.protocol, 1);
            assert!(caps.features.is_none());
        }
        other => panic!("expected caps, got {other:?}"),
    }
}

#[test]
fn protocol_v5_session_lifecycle() {
    let mut lifecycle = WorkerLifecycle::new(ReferenceWorker::new(
        "cfa4-sdk-ref",
        "0.2.0",
        vec![
            "bgswap-onnx".into(),
            "llm-llamacpp".into(),
            "ref-cpu".into(),
        ],
    ));
    let hello =
        decode(br#"{"type":"hello","id":0,"protocol":{"min":1,"max":5},"host":"cfa4 0.1.0"}"#)
            .unwrap();
    let caps = lifecycle.handle(hello).unwrap();
    assert!(matches!(caps.first(), Some(Message::Caps(_))));
    assert_eq!(lifecycle.state(), LifecycleState::Ready);
    assert_eq!(lifecycle.protocol(), Some(5));

    let load = Message::Load(Load {
        id: 1,
        implementation: "ref-cpu".into(),
        device: Device::Cpu,
        precision: Some(Precision::Fp32),
        weights_dir: None,
    });
    let loaded = lifecycle.handle(load).unwrap();
    assert!(matches!(loaded.first(), Some(Message::Loaded(_))));

    let run = host_messages("session.jsonl")
        .into_iter()
        .find(|message| message.kind() == "run")
        .unwrap();
    // The example run names bgswap-onnx on GPU 0; load that impl on CPU for the reference worker.
    if let Message::Run(mut request) = run {
        request.implementation = "ref-cpu".into();
        request.device = Device::Cpu;
        let result = lifecycle.handle(Message::Run(request)).unwrap();
        assert!(matches!(result.first(), Some(Message::Result(_))));
    } else {
        panic!("session example has no run");
    }

    let shutdown = decode(br#"{"type":"shutdown","id":7}"#).unwrap();
    assert!(lifecycle.handle(shutdown).unwrap().is_empty());
    assert_eq!(lifecycle.state(), LifecycleState::Shutdown);
}

#[test]
fn load_before_hello_is_rejected() {
    let mut lifecycle = WorkerLifecycle::new(ReferenceWorker::default());
    let load = decode(br#"{"type":"load","id":1,"impl":"ref-cpu","device":"cpu"}"#).unwrap();
    assert!(lifecycle.handle(load).is_err());
}

#[test]
fn existing_protocol_examples_still_decode() {
    for file in ["session.jsonl", "full.jsonl"] {
        for line in example(file).lines().filter(|line| !line.trim().is_empty()) {
            decode(line.as_bytes()).unwrap();
        }
    }
    for line in example("invalid.jsonl")
        .lines()
        .filter(|line| !line.trim().is_empty())
    {
        assert!(decode(line.as_bytes()).is_err());
    }
}
