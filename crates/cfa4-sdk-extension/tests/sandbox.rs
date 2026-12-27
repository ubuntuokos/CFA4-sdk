// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sandbox escape, memory, CPU and time limits.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_extension::{ExtensionError, GuestOp, ReferenceSandbox, SandboxPolicy};

#[test]
fn default_policy_denies_file_and_network() {
    let mut sandbox = ReferenceSandbox::new(SandboxPolicy::locked_down());
    let file = sandbox
        .apply(GuestOp::OpenFile {
            path: "secret.txt".into(),
        })
        .unwrap_err();
    assert!(matches!(file, ExtensionError::Denied { .. }));
    let net = sandbox
        .apply(GuestOp::Connect {
            host: "example.com".into(),
        })
        .unwrap_err();
    assert!(matches!(net, ExtensionError::Denied { .. }));
}

#[test]
fn path_traversal_and_absolute_paths_are_denied() {
    let policy = SandboxPolicy::locked_down()
        .allow_fs_prefix("work")
        .unwrap();
    assert!(policy.check_fs("work/ok.txt").is_ok());
    assert!(policy.check_fs("../etc/passwd").is_err());
    assert!(policy.check_fs("/etc/passwd").is_err());
    assert!(policy.check_fs("work/../secret").is_err());
}

#[test]
fn granted_network_host_is_accepted() {
    let policy = SandboxPolicy::locked_down()
        .allow_net_host("localhost")
        .unwrap();
    assert!(policy.check_net("localhost").is_ok());
    assert!(policy.check_net("example.com").is_err());
}

#[test]
fn memory_overflow_is_rejected() {
    let policy = SandboxPolicy::locked_down().with_memory_bytes(16).unwrap();
    let mut sandbox = ReferenceSandbox::new(policy);
    sandbox.apply(GuestOp::Alloc { bytes: 8 }).unwrap();
    let err = sandbox.apply(GuestOp::Alloc { bytes: 16 }).unwrap_err();
    assert!(matches!(err, ExtensionError::Limit { .. }));
}

#[test]
fn cpu_and_time_limits_are_enforced() {
    let policy = SandboxPolicy::locked_down()
        .with_cpu_steps(4)
        .unwrap()
        .with_wall_ms(10)
        .unwrap();
    let mut sandbox = ReferenceSandbox::new(policy);
    sandbox.apply(GuestOp::Step { count: 4 }).unwrap();
    let cpu = sandbox.apply(GuestOp::Step { count: 1 }).unwrap_err();
    assert!(matches!(cpu, ExtensionError::Limit { .. }));
    let mut sandbox = ReferenceSandbox::new(SandboxPolicy::locked_down().with_wall_ms(10).unwrap());
    sandbox.apply(GuestOp::WaitMs { millis: 10 }).unwrap();
    let time = sandbox.apply(GuestOp::WaitMs { millis: 1 }).unwrap_err();
    assert!(matches!(time, ExtensionError::Limit { .. }));
}

#[test]
fn hostile_limits_are_rejected() {
    assert!(SandboxPolicy::locked_down().with_memory_bytes(0).is_err());
    assert!(SandboxPolicy::locked_down().with_cpu_steps(0).is_err());
    assert!(SandboxPolicy::locked_down().with_wall_ms(0).is_err());
}
