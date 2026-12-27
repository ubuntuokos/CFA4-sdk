// SPDX-License-Identifier: MIT OR Apache-2.0
//! Capability descriptors and execution paths. These describe what a worker
//! can do; they do not change protocol v1–v5 or manifest v1–v8.

use serde::{Deserialize, Serialize};

use crate::error::{SdkError, SdkResult};

/// Maximum ports or paths on one descriptor. Input sizes are hostile.
pub const MAX_PORTS: usize = 64;
pub const MAX_PATHS: usize = 32;
pub const MAX_FEATURES: usize = 32;

/// Named input or output of a capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortDescriptor {
    pub name: String,
    pub kind: String,
}

/// One validated way to run a capability (CPU is the required fallback).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionPath {
    pub id: String,
    /// `cpu`, `cuda`, `rocm`, `openvino`, `migraphx`, `tensorrt` or `vulkan`.
    pub provider: String,
    pub precision: String,
    #[serde(default)]
    pub reference: bool,
    /// True when this path is the CPU fallback required by vendor neutrality.
    #[serde(default)]
    pub cpu_fallback: bool,
}

/// What a worker advertises for one capability.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDescriptor {
    pub id: String,
    pub family: String,
    pub name: String,
    #[serde(default)]
    pub inputs: Vec<PortDescriptor>,
    #[serde(default)]
    pub outputs: Vec<PortDescriptor>,
    #[serde(default)]
    pub paths: Vec<ExecutionPath>,
    #[serde(default)]
    pub features: Vec<String>,
}

const PROVIDERS: &[&str] = &[
    "cpu", "cuda", "rocm", "openvino", "migraphx", "tensorrt", "vulkan",
];
const PRECISIONS: &[&str] = &["fp32", "fp16", "bf16", "fp8", "int8", "int4"];

fn slug_ok(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit())
        && value.len() <= 64
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn capability_id_ok(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 6
        && bytes.first().is_some_and(u8::is_ascii_uppercase)
        && bytes.get(1).is_some_and(u8::is_ascii_uppercase)
        && bytes.get(2) == Some(&b'-')
        && bytes.get(3).is_some_and(u8::is_ascii_digit)
        && bytes.get(4).is_some_and(u8::is_ascii_digit)
        && bytes.get(5).is_some_and(u8::is_ascii_digit)
}

impl ExecutionPath {
    pub fn validate(&self) -> SdkResult<()> {
        if !slug_ok(&self.id) {
            return Err(SdkError::invalid("execution path id is not a slug"));
        }
        if !PROVIDERS.contains(&self.provider.as_str()) {
            return Err(SdkError::invalid("unknown execution path provider"));
        }
        if !PRECISIONS.contains(&self.precision.as_str()) {
            return Err(SdkError::invalid("unknown execution path precision"));
        }
        if self.cpu_fallback && self.provider != "cpu" {
            return Err(SdkError::invalid("cpu_fallback requires provider cpu"));
        }
        Ok(())
    }
}

impl CapabilityDescriptor {
    pub fn validate(&self) -> SdkResult<()> {
        if !capability_id_ok(&self.id) {
            return Err(SdkError::invalid("capability id must look like AI-010"));
        }
        if self.family.len() < 2
            || self.family.len() > 8
            || !self.family.chars().all(|c| c.is_ascii_alphanumeric())
        {
            return Err(SdkError::invalid("capability family is invalid"));
        }
        if self.name.is_empty() || self.name.chars().count() > 128 {
            return Err(SdkError::invalid("capability name is empty or too long"));
        }
        if self.inputs.len() > MAX_PORTS || self.outputs.len() > MAX_PORTS {
            return Err(SdkError::invalid("too many ports"));
        }
        if self.paths.len() > MAX_PATHS {
            return Err(SdkError::invalid("too many execution paths"));
        }
        if self.features.len() > MAX_FEATURES {
            return Err(SdkError::invalid("too many features"));
        }
        for port in self.inputs.iter().chain(self.outputs.iter()) {
            if !slug_ok(&port.name) {
                return Err(SdkError::invalid("port name is not a slug"));
            }
            if port.kind.is_empty() || port.kind.len() > 32 {
                return Err(SdkError::invalid("port kind is empty or too long"));
            }
        }
        let mut saw_cpu = false;
        let mut references = 0usize;
        for path in &self.paths {
            path.validate()?;
            if path.provider == "cpu" {
                saw_cpu = true;
            }
            if path.reference {
                references = references.saturating_add(1);
            }
        }
        if !self.paths.is_empty() && !saw_cpu {
            return Err(SdkError::invalid(
                "a capability with execution paths needs a CPU fallback",
            ));
        }
        if !self.paths.is_empty() && references != 1 {
            return Err(SdkError::invalid(
                "a capability with execution paths needs exactly one reference path",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu_ref() -> ExecutionPath {
        ExecutionPath {
            id: "cpu-fp32".into(),
            provider: "cpu".into(),
            precision: "fp32".into(),
            reference: true,
            cpu_fallback: true,
        }
    }

    #[test]
    fn valid_descriptor_is_accepted() {
        let descriptor = CapabilityDescriptor {
            id: "AI-010".into(),
            family: "M1".into(),
            name: "invert".into(),
            inputs: vec![PortDescriptor {
                name: "src".into(),
                kind: "frame".into(),
            }],
            outputs: vec![PortDescriptor {
                name: "out".into(),
                kind: "frame".into(),
            }],
            paths: vec![cpu_ref()],
            features: vec!["cancel".into()],
        };
        assert!(descriptor.validate().is_ok());
    }

    #[test]
    fn gpu_path_without_cpu_fallback_is_rejected() {
        let descriptor = CapabilityDescriptor {
            id: "AI-010".into(),
            family: "M1".into(),
            name: "invert".into(),
            inputs: Vec::new(),
            outputs: Vec::new(),
            paths: vec![ExecutionPath {
                id: "cuda-fp16".into(),
                provider: "cuda".into(),
                precision: "fp16".into(),
                reference: true,
                cpu_fallback: false,
            }],
            features: Vec::new(),
        };
        assert!(descriptor.validate().is_err());
    }
}
