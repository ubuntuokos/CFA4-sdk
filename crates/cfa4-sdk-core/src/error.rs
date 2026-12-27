// SPDX-License-Identifier: MIT OR Apache-2.0
//! Error model of the SDK Core. Failures are values; nothing panics.

use std::fmt;

use cfa4_ai_protocol::ErrorCode;

/// A recoverable SDK failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SdkError {
    /// The worker or host broke the JSON-lines protocol.
    Protocol { message: String },
    /// A lifecycle method was called in the wrong state.
    Lifecycle {
        state: &'static str,
        action: &'static str,
    },
    /// The request names an implementation, device or feature the worker does not offer.
    Unsupported { message: String },
    /// Input that the SDK itself rejects (identifier, path, duplicate id).
    Invalid { message: String },
    /// Local registry load or lookup failed.
    Registry { message: String },
    /// The worker reported a protocol error code.
    Worker {
        code: ErrorCode,
        message: String,
        subcode: Option<String>,
    },
}

impl SdkError {
    pub fn protocol(message: impl Into<String>) -> Self {
        Self::Protocol {
            message: message.into(),
        }
    }

    pub fn unsupported(message: impl Into<String>) -> Self {
        Self::Unsupported {
            message: message.into(),
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid {
            message: message.into(),
        }
    }

    pub fn registry(message: impl Into<String>) -> Self {
        Self::Registry {
            message: message.into(),
        }
    }

    pub fn worker(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Worker {
            code,
            message: message.into(),
            subcode: None,
        }
    }

    /// Protocol error code a host would see for this failure.
    pub fn error_code(&self) -> ErrorCode {
        match self {
            Self::Protocol { .. } | Self::Lifecycle { .. } => ErrorCode::Protocol,
            Self::Unsupported { .. } => ErrorCode::Unsupported,
            Self::Invalid { .. } | Self::Registry { .. } => ErrorCode::InvalidInput,
            Self::Worker { code, .. } => *code,
        }
    }
}

impl fmt::Display for SdkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Protocol { message }
            | Self::Unsupported { message }
            | Self::Invalid { message }
            | Self::Registry { message } => write!(f, "{message}"),
            Self::Lifecycle { state, action } => {
                write!(f, "cannot {action} while the worker is {state}")
            }
            Self::Worker { code, message, .. } => write!(f, "{code:?}: {message}"),
        }
    }
}

impl std::error::Error for SdkError {}

/// Convenience alias used by the Core APIs.
pub type SdkResult<T> = Result<T, SdkError>;
