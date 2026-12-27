// SPDX-License-Identifier: MIT OR Apache-2.0
//! Local SDK registry: adapters, capabilities and donor metadata.
//! Loading is local-only. This module never opens a network connection and
//! never downloads a model or an external runtime.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::capability::CapabilityDescriptor;
use crate::error::{SdkError, SdkResult};

/// Maximum records of one kind. Hostile files cannot allocate without bound.
pub const MAX_RECORDS: usize = 1024;

/// How a donor is attached. Donor binaries and sources never enter this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionKind {
    Adapter,
    ExternalProcess,
    OptionalRuntime,
}

/// Whether a donor record has been verified in its implementation phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DonorStatus {
    Planned,
    Verified,
}

/// Licence and provenance metadata for one external donor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DonorMetadata {
    pub id: String,
    pub name: String,
    pub category: String,
    pub phase: String,
    pub status: DonorStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spdx: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    pub connection: ConnectionKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// A locally registered adapter. Registration does not load a runtime.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdapterRecord {
    pub id: String,
    pub capability_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub donor_id: Option<String>,
}

/// On-disk registry document (`docs/donors/registry.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryDocument {
    pub registry_version: u32,
    #[serde(default)]
    pub adapters: Vec<AdapterRecord>,
    #[serde(default)]
    pub capabilities: Vec<CapabilityDescriptor>,
    #[serde(default)]
    pub donors: Vec<DonorMetadata>,
}

/// In-memory local registry.
#[derive(Debug, Clone, Default)]
pub struct SdkRegistry {
    adapters: BTreeMap<String, AdapterRecord>,
    capabilities: BTreeMap<String, CapabilityDescriptor>,
    donors: BTreeMap<String, DonorMetadata>,
}

fn slug_ok(value: &str) -> bool {
    let mut chars = value.chars();
    matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c.is_ascii_digit())
        && value.len() <= 64
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn looks_like_network(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower.contains("://") || lower.starts_with("http:") || lower.starts_with("https:")
}

impl DonorMetadata {
    pub fn validate(&self) -> SdkResult<()> {
        if !slug_ok(&self.id) {
            return Err(SdkError::invalid("donor id is not a slug"));
        }
        if self.name.is_empty() || self.name.chars().count() > 128 {
            return Err(SdkError::invalid("donor name is empty or too long"));
        }
        if looks_like_network(&self.name) {
            return Err(SdkError::invalid("donor name must not be a URL"));
        }
        match self.status {
            DonorStatus::Planned => {
                if self.version.is_some() || self.commit.is_some() || self.spdx.is_some() {
                    return Err(SdkError::invalid(
                        "planned donor records must not invent version, commit or SPDX",
                    ));
                }
            }
            DonorStatus::Verified => {
                let version = self.version.as_deref().unwrap_or("");
                let commit = self.commit.as_deref().unwrap_or("");
                let spdx = self.spdx.as_deref().unwrap_or("");
                if version.is_empty() || commit.is_empty() || spdx.is_empty() {
                    return Err(SdkError::invalid(
                        "verified donor records need version, commit and SPDX",
                    ));
                }
                if spdx.chars().count() > 128 {
                    return Err(SdkError::invalid("donor SPDX is too long"));
                }
            }
        }
        if self.dependencies.len() > 64 {
            return Err(SdkError::invalid("too many donor dependencies"));
        }
        Ok(())
    }
}

impl AdapterRecord {
    pub fn validate(&self) -> SdkResult<()> {
        if !slug_ok(&self.id) {
            return Err(SdkError::invalid("adapter id is not a slug"));
        }
        if self.capability_id.is_empty() {
            return Err(SdkError::invalid("adapter capability_id is empty"));
        }
        Ok(())
    }
}

impl SdkRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads a local TOML registry. The path must already exist on disk.
    pub fn load_toml(path: &Path) -> SdkResult<Self> {
        let text = fs::read_to_string(path)
            .map_err(|e| SdkError::registry(format!("cannot read registry: {e}")))?;
        Self::from_toml_str(&text)
    }

    pub fn from_toml_str(text: &str) -> SdkResult<Self> {
        if text.len() > 1_048_576 {
            return Err(SdkError::registry("registry file is larger than 1 MiB"));
        }
        let document: RegistryDocument = toml::from_str(text)
            .map_err(|e| SdkError::registry(format!("registry TOML is invalid: {e}")))?;
        Self::from_document(document)
    }

    pub fn from_document(document: RegistryDocument) -> SdkResult<Self> {
        if document.registry_version != 1 {
            return Err(SdkError::registry("unsupported registry_version"));
        }
        if document.adapters.len() > MAX_RECORDS
            || document.capabilities.len() > MAX_RECORDS
            || document.donors.len() > MAX_RECORDS
        {
            return Err(SdkError::registry("registry has too many records"));
        }
        let mut registry = Self::new();
        for donor in document.donors {
            registry.register_donor(donor)?;
        }
        for capability in document.capabilities {
            registry.register_capability(capability)?;
        }
        for adapter in document.adapters {
            registry.register_adapter(adapter)?;
        }
        Ok(registry)
    }

    pub fn register_donor(&mut self, donor: DonorMetadata) -> SdkResult<()> {
        donor.validate()?;
        if self.donors.contains_key(&donor.id) {
            return Err(SdkError::registry("duplicate donor id"));
        }
        if self.donors.len() >= MAX_RECORDS {
            return Err(SdkError::registry("too many donors"));
        }
        self.donors.insert(donor.id.clone(), donor);
        Ok(())
    }

    pub fn register_capability(&mut self, capability: CapabilityDescriptor) -> SdkResult<()> {
        capability.validate()?;
        if self.capabilities.contains_key(&capability.id) {
            return Err(SdkError::registry("duplicate capability id"));
        }
        if self.capabilities.len() >= MAX_RECORDS {
            return Err(SdkError::registry("too many capabilities"));
        }
        self.capabilities.insert(capability.id.clone(), capability);
        Ok(())
    }

    pub fn register_adapter(&mut self, adapter: AdapterRecord) -> SdkResult<()> {
        adapter.validate()?;
        if let Some(donor_id) = adapter.donor_id.as_deref() {
            if !self.donors.contains_key(donor_id) {
                return Err(SdkError::registry("adapter names an unknown donor"));
            }
        }
        if !self.capabilities.is_empty() && !self.capabilities.contains_key(&adapter.capability_id)
        {
            return Err(SdkError::registry("adapter names an unknown capability"));
        }
        if self.adapters.contains_key(&adapter.id) {
            return Err(SdkError::registry("duplicate adapter id"));
        }
        if self.adapters.len() >= MAX_RECORDS {
            return Err(SdkError::registry("too many adapters"));
        }
        self.adapters.insert(adapter.id.clone(), adapter);
        Ok(())
    }

    pub fn donor(&self, id: &str) -> Option<&DonorMetadata> {
        self.donors.get(id)
    }

    pub fn capability(&self, id: &str) -> Option<&CapabilityDescriptor> {
        self.capabilities.get(id)
    }

    pub fn adapter(&self, id: &str) -> Option<&AdapterRecord> {
        self.adapters.get(id)
    }

    pub fn donors(&self) -> impl Iterator<Item = &DonorMetadata> {
        self.donors.values()
    }

    pub fn capabilities(&self) -> impl Iterator<Item = &CapabilityDescriptor> {
        self.capabilities.values()
    }

    pub fn adapters(&self) -> impl Iterator<Item = &AdapterRecord> {
        self.adapters.values()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capability::{CapabilityDescriptor, ExecutionPath, PortDescriptor};

    #[test]
    fn empty_registry_document_loads() {
        let registry = SdkRegistry::from_toml_str("registry_version = 1\n").unwrap();
        assert_eq!(registry.donors().count(), 0);
    }

    #[test]
    fn planned_donor_cannot_invent_a_licence() {
        let mut registry = SdkRegistry::new();
        let err = registry
            .register_donor(DonorMetadata {
                id: "example".into(),
                name: "Example".into(),
                category: "media".into(),
                phase: "F2".into(),
                status: DonorStatus::Planned,
                version: Some("1.0".into()),
                commit: None,
                spdx: None,
                dependencies: Vec::new(),
                connection: ConnectionKind::Adapter,
                notes: None,
            })
            .unwrap_err();
        assert!(matches!(err, SdkError::Invalid { .. }));
    }

    #[test]
    fn local_capability_round_trip() {
        let mut registry = SdkRegistry::new();
        registry
            .register_capability(CapabilityDescriptor {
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
                paths: vec![ExecutionPath {
                    id: "cpu-fp32".into(),
                    provider: "cpu".into(),
                    precision: "fp32".into(),
                    reference: true,
                    cpu_fallback: true,
                }],
                features: Vec::new(),
            })
            .unwrap();
        assert!(registry.capability("AI-010").is_some());
    }
}
