// SPDX-License-Identifier: MIT OR Apache-2.0
//! Adapter contracts for vision and 3D donors. Probe never starts a runtime.

use cfa4_sdk_core::ConnectionKind;

use crate::image::ImageBuffer;
use crate::scene3d::{Hit, Ray, Scene3d, intersect_cpu};
use crate::{VisionError, VisionResult};

/// Result of a local probe. `started_runtime` stays false in F4.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterProbe {
    pub available: bool,
    pub started_runtime: bool,
    pub detail: String,
}

/// Common adapter surface. Implementations never download a donor SDK.
pub trait VisionAdapter {
    fn donor_id(&self) -> &'static str;
    fn connection(&self) -> ConnectionKind;
    fn probe(&self) -> AdapterProbe;
    fn invert(&self, image: &ImageBuffer) -> VisionResult<ImageBuffer>;
    fn intersect(&self, scene: &Scene3d, ray: &Ray) -> VisionResult<Option<Hit>>;
}

fn unavailable(detail: &str) -> AdapterProbe {
    AdapterProbe {
        available: false,
        started_runtime: false,
        detail: detail.to_string(),
    }
}

fn refuse_donor(name: &str) -> VisionError {
    VisionError::unsupported(format!(
        "{name} stays behind an external adapter boundary; F4 does not start it"
    ))
}

/// In-process CPU reference adapter. Needs no donor binary.
#[derive(Debug, Default, Clone, Copy)]
pub struct CpuRefAdapter;

impl CpuRefAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl VisionAdapter for CpuRefAdapter {
    fn donor_id(&self) -> &'static str {
        "cpu-ref"
    }

    fn connection(&self) -> ConnectionKind {
        ConnectionKind::Adapter
    }

    fn probe(&self) -> AdapterProbe {
        AdapterProbe {
            available: true,
            started_runtime: false,
            detail: "CPU reference path".into(),
        }
    }

    fn invert(&self, image: &ImageBuffer) -> VisionResult<ImageBuffer> {
        image.invert_cpu()
    }

    fn intersect(&self, scene: &Scene3d, ray: &Ray) -> VisionResult<Option<Hit>> {
        intersect_cpu(scene, ray)
    }
}

macro_rules! donor_adapter {
    ($name:ident, $id:expr, $label:expr, $connection:expr) => {
        #[derive(Debug, Default, Clone, Copy)]
        pub struct $name;

        impl $name {
            pub fn new() -> Self {
                Self
            }
        }

        impl VisionAdapter for $name {
            fn donor_id(&self) -> &'static str {
                $id
            }

            fn connection(&self) -> ConnectionKind {
                $connection
            }

            fn probe(&self) -> AdapterProbe {
                unavailable(concat!($label, " is not started by the SDK"))
            }

            fn invert(&self, _image: &ImageBuffer) -> VisionResult<ImageBuffer> {
                Err(refuse_donor($label))
            }

            fn intersect(&self, _scene: &Scene3d, _ray: &Ray) -> VisionResult<Option<Hit>> {
                Err(refuse_donor($label))
            }
        }
    };
}

donor_adapter!(OpenCvAdapter, "opencv", "OpenCV", ConnectionKind::Adapter);
donor_adapter!(KorniaAdapter, "kornia", "Kornia", ConnectionKind::Adapter);
donor_adapter!(
    ColmapAdapter,
    "colmap",
    "COLMAP",
    ConnectionKind::ExternalProcess
);
donor_adapter!(Open3dAdapter, "open3d", "Open3D", ConnectionKind::Adapter);
donor_adapter!(
    OpenUsdAdapter,
    "openusd",
    "OpenUSD",
    ConnectionKind::Adapter
);
donor_adapter!(
    OpenImageIoAdapter,
    "openimageio",
    "OpenImageIO",
    ConnectionKind::Adapter
);
donor_adapter!(
    OpenExrAdapter,
    "openexr",
    "OpenEXR",
    ConnectionKind::Adapter
);
donor_adapter!(
    OpenColorIoAdapter,
    "opencolorio",
    "OpenColorIO",
    ConnectionKind::Adapter
);
donor_adapter!(
    MaterialXAdapter,
    "materialx",
    "MaterialX",
    ConnectionKind::Adapter
);
donor_adapter!(
    AlembicAdapter,
    "alembic",
    "Alembic",
    ConnectionKind::Adapter
);
donor_adapter!(
    OpenImageDenoiseAdapter,
    "openimagedenoise",
    "OpenImageDenoise",
    ConnectionKind::Adapter
);
donor_adapter!(EmbreeAdapter, "embree", "Embree", ConnectionKind::Adapter);
