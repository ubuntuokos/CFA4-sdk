// SPDX-License-Identifier: MIT OR Apache-2.0
//! CFA4 SDK Core: unified worker lifecycle, capability descriptors and a
//! local registry. Protocol v1–v5 and manifest v1–v8 stay unchanged; this
//! crate maps those contracts onto a stable worker API and never downloads
//! a model or enables an external runtime.

mod capability;
mod error;
mod registry;
mod worker;

pub use capability::{
    CapabilityDescriptor, ExecutionPath, MAX_FEATURES, MAX_PATHS, MAX_PORTS, PortDescriptor,
};
pub use error::{SdkError, SdkResult};
pub use registry::{
    AdapterRecord, ConnectionKind, DonorMetadata, DonorStatus, MAX_RECORDS, RegistryDocument,
    SdkRegistry,
};
pub use worker::{
    LifecycleState, ReferenceWorker, RunContext, Worker, WorkerContext, WorkerLifecycle,
};

/// Newest worker protocol this crate speaks (same as `cfa4-ai-protocol`).
pub const PROTOCOL_VERSION: u32 = cfa4_ai_protocol::PROTOCOL_VERSION;
/// Oldest worker protocol this crate still accepts.
pub const MIN_PROTOCOL_VERSION: u32 = cfa4_ai_protocol::MIN_PROTOCOL_VERSION;

/// Re-export of the protocol crate so workers can depend on Core alone.
pub use cfa4_ai_protocol as protocol;
