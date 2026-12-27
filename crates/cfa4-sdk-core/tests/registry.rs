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
        if donor.phase == "F2" {
            assert_eq!(donor.status, cfa4_sdk_core::DonorStatus::Verified);
            assert!(donor.version.is_some());
            assert!(donor.commit.is_some());
            assert!(donor.spdx.is_some());
        } else if donor.phase == "F3" {
            match donor.id.as_str() {
                "cuda" | "rocm-hip" | "tensorrt" | "nvidia-optical-flow" => {
                    assert_eq!(donor.status, cfa4_sdk_core::DonorStatus::Planned);
                    assert!(donor.version.is_none());
                    assert!(donor.commit.is_none());
                    assert!(donor.spdx.is_none());
                }
                _ => {
                    assert_eq!(donor.status, cfa4_sdk_core::DonorStatus::Verified);
                    assert!(donor.version.is_some());
                    assert!(donor.commit.is_some());
                    assert!(donor.spdx.is_some());
                }
            }
        } else if donor.phase == "F4"
            || donor.phase == "F5"
            || donor.phase == "F6"
            || donor.phase == "F7"
        {
            assert_eq!(donor.status, cfa4_sdk_core::DonorStatus::Verified);
            assert!(donor.version.is_some());
            assert!(donor.commit.is_some());
            assert!(donor.spdx.is_some());
        } else {
            assert_eq!(donor.status, cfa4_sdk_core::DonorStatus::Planned);
            assert!(donor.version.is_none());
            assert!(donor.commit.is_none());
            assert!(donor.spdx.is_none());
        }
    }
}
