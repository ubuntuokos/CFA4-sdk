// SPDX-License-Identifier: MIT OR Apache-2.0
//! Donor adapters stay behind a process boundary and never start a runtime.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use cfa4_sdk_core::ConnectionKind;
use cfa4_sdk_extension::ExtensionError;
use cfa4_sdk_extension::SandboxPolicy;
use cfa4_sdk_extension::adapters::{
    ExtensionAdapter, GrpcAdapter, LuaAdapter, MockExtensionAdapter, OpenTelemetryAdapter,
    OtelHook, ProtobufAdapter, WasmtimeAdapter,
};

#[test]
fn mock_adapter_starts_without_runtime() {
    let adapter = MockExtensionAdapter::new();
    let probe = adapter.probe();
    assert!(probe.available);
    assert!(!probe.started_runtime);
    adapter.start().unwrap();
}

#[test]
fn donor_adapters_do_not_start_runtimes() {
    let adapters: [&dyn ExtensionAdapter; 5] = [
        &WasmtimeAdapter::new(),
        &GrpcAdapter::new(),
        &ProtobufAdapter::new(),
        &LuaAdapter::new(),
        &OpenTelemetryAdapter::new(),
    ];
    for adapter in adapters {
        let probe = adapter.probe();
        assert!(!probe.available, "{}", adapter.donor_id());
        assert!(!probe.started_runtime, "{}", adapter.donor_id());
        let err = adapter.start().unwrap_err();
        assert!(matches!(err, ExtensionError::Unsupported { .. }));
    }
}

#[test]
fn telemetry_is_off_by_default_and_never_uploads() {
    let mut hook = OtelHook::from_policy(&SandboxPolicy::locked_down());
    assert!(!hook.local_enabled());
    hook.record("span").unwrap();
    assert!(hook.records().is_empty());
    let denied = hook.export_local().unwrap_err();
    assert!(matches!(denied, ExtensionError::Denied { .. }));
    assert!(hook.upload().is_err());
}

#[test]
fn local_telemetry_can_be_enabled_without_export() {
    let policy = SandboxPolicy::locked_down().with_telemetry_local(true);
    let mut hook = OtelHook::from_policy(&policy);
    hook.record("span").unwrap();
    assert_eq!(hook.records(), ["span"]);
    assert!(hook.export_local().is_err());
    assert!(hook.upload().is_err());
}

#[test]
fn export_opt_in_stays_local() {
    let policy = SandboxPolicy::locked_down()
        .with_telemetry_local(true)
        .with_telemetry_export(true)
        .unwrap();
    let mut hook = OtelHook::from_policy(&policy);
    hook.record("span").unwrap();
    assert_eq!(hook.export_local().unwrap(), vec!["span".to_string()]);
    assert!(hook.upload().is_err());
}

#[test]
fn opentelemetry_is_optional_runtime() {
    assert_eq!(
        OpenTelemetryAdapter::new().connection(),
        ConnectionKind::OptionalRuntime
    );
    assert_eq!(WasmtimeAdapter::new().connection(), ConnectionKind::Adapter);
}
