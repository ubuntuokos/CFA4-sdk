// SPDX-License-Identifier: MIT OR Apache-2.0
//! Colour and EXR channel descriptors. OCIO/EXR runtimes stay outside.

use crate::{VisionError, VisionResult};

/// Named colour spaces used by the F4 descriptors. Unknown names fail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorSpace {
    Rec709,
    Linear,
    AcesCg,
    Raw,
}

impl ColorSpace {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Rec709 => "rec709",
            Self::Linear => "linear",
            Self::AcesCg => "acescg",
            Self::Raw => "raw",
        }
    }

    pub fn parse(value: &str) -> VisionResult<Self> {
        match value {
            "rec709" => Ok(Self::Rec709),
            "linear" => Ok(Self::Linear),
            "acescg" => Ok(Self::AcesCg),
            "raw" => Ok(Self::Raw),
            _ => Err(VisionError::invalid("unknown colour space")),
        }
    }
}

/// Sample type of one EXR channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExrSampleType {
    Half,
    Float,
    Uint,
}

impl ExrSampleType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Half => "half",
            Self::Float => "float",
            Self::Uint => "uint",
        }
    }

    pub fn parse(value: &str) -> VisionResult<Self> {
        match value {
            "half" => Ok(Self::Half),
            "float" => Ok(Self::Float),
            "uint" => Ok(Self::Uint),
            _ => Err(VisionError::invalid("unknown EXR sample type")),
        }
    }
}

/// One OpenEXR channel descriptor. The SDK never opens an EXR file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExrChannel {
    name: String,
    sample: ExrSampleType,
}

impl ExrChannel {
    pub fn new(name: impl Into<String>, sample: ExrSampleType) -> VisionResult<Self> {
        let name = name.into();
        if name.is_empty() || name.len() > 64 {
            return Err(VisionError::invalid(
                "EXR channel name length is out of range",
            ));
        }
        Ok(Self { name, sample })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn sample(&self) -> ExrSampleType {
        self.sample
    }
}

/// Colour transform request. F4 never loads an OCIO config.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorTransform {
    source: ColorSpace,
    destination: ColorSpace,
}

impl ColorTransform {
    pub fn new(source: ColorSpace, destination: ColorSpace) -> Self {
        Self {
            source,
            destination,
        }
    }

    pub fn source(self) -> ColorSpace {
        self.source
    }

    pub fn destination(self) -> ColorSpace {
        self.destination
    }

    /// CPU reference: identity when source equals destination. Any other
    /// pair is unsupported until a worker supplies a measured OCIO path.
    pub fn apply_cpu_rgb8(&self, rgb: [u8; 3]) -> VisionResult<[u8; 3]> {
        if self.source == self.destination {
            return Ok(rgb);
        }
        Err(VisionError::unsupported(
            "non-identity colour transform needs an external OCIO worker",
        ))
    }
}
