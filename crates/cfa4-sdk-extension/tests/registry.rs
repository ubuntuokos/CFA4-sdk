// SPDX-License-Identifier: MIT OR Apache-2.0
//! F7 donor records load from the local registry.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::PathBuf;

use cfa4_sdk_core::{DonorStatus, SdkRegistry};

#[test]
fn f7_donors_are_verified() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/donors/registry.toml");
    let registry = SdkRegistry::load_toml(&path).unwrap();
    let expected = [
        (
            "wasmtime",
            "52.0.1",
            "f2806c6e85233af950703a0b7df4a804458563ed",
        ),
        ("grpc", "1.86.1", "a06dd0e97b42bebc077fb49c369bffe8308c578e"),
        (
            "protobuf",
            "37.1",
            "cd9ea386b0feb3983d4e9ea59bd5c07bd36f8183",
        ),
        (
            "lua",
            "5.5.1",
            "1c4b4068d67061f2a2231ad2b5422e77acea1487ea9890f6320af614f4373dce",
        ),
        (
            "opentelemetry",
            "1.64.0",
            "652afd3c1d6da789bd2df9ba1b72820283701bb4",
        ),
    ];
    for (id, version, commit) in expected {
        let donor = registry.donor(id).unwrap();
        assert_eq!(donor.status, DonorStatus::Verified);
        assert_eq!(donor.version.as_deref(), Some(version));
        assert_eq!(donor.commit.as_deref(), Some(commit));
        assert!(donor.spdx.is_some());
    }
}
