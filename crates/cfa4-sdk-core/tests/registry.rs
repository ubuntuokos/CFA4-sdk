// SPDX-License-Identifier: MIT OR Apache-2.0
//! Local registry loads the F1 donor file and never needs the network.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use cfa4_sdk_core::SdkRegistry;

#[test]
fn f1_registry_toml_loads_locally() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/donors/registry.toml");
    let registry = SdkRegistry::load_toml(&path).unwrap();
    assert!(registry.donors().count() >= 1);
    for donor in registry.donors() {
        assert!(donor.version.is_none());
        assert!(donor.commit.is_none());
        assert!(donor.spdx.is_none());
    }
}
