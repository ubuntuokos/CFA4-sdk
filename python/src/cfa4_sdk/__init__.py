# SPDX-License-Identifier: MIT OR Apache-2.0
"""CFA4 SDK Core for Python: worker lifecycle, capabilities and a local registry.

The public ``cfa4_ai`` API is unchanged. This package has no third-party
dependencies and never downloads a model or enables an external runtime.
"""

from cfa4_ai.protocol import MIN_PROTOCOL_VERSION, PROTOCOL_VERSION

from .capability import CapabilityDescriptor, ExecutionPath, PortDescriptor
from .registry import AdapterRecord, DonorMetadata, SdkRegistry
from .worker import (
    LifecycleState,
    ReferenceWorker,
    RunContext,
    SdkError,
    Worker,
    WorkerContext,
    WorkerLifecycle,
)

__all__ = [
    "MIN_PROTOCOL_VERSION",
    "PROTOCOL_VERSION",
    "AdapterRecord",
    "CapabilityDescriptor",
    "DonorMetadata",
    "ExecutionPath",
    "LifecycleState",
    "PortDescriptor",
    "ReferenceWorker",
    "RunContext",
    "SdkError",
    "SdkRegistry",
    "Worker",
    "WorkerContext",
    "WorkerLifecycle",
]
