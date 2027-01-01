//! Problems — why the assistant couldn't do something, sorted by what the
//! person can do about it. The interface words each one.

use anthropic::error::{ErrorCode, StreamError};
use anthropic::{ApiErrorKind, CallError};
use serde::Serialize;
use shelf_core::assistant::TooLong;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize)]
#[serde(tag = "kind", content = "detail", rename_all = "camelCase")]
pub enum Problem {
    #[error("there's no key for this provider")]
    NoKey,
    #[error("the provider didn't accept the key")]
    KeyRefused,
    #[error("the account has no credit left, or reached its spending limit")]
    NoCredit,
    #[error("the provider couldn't be reached")]
    Offline,
    #[error("the provider is too busy")]
    Busy,
    #[error("there's too much text for one request")]
    TooLong,
    #[error("the provider declined to write this")]
    Declined,
    #[error("the keychain refused: {0}")]
    Keychain(String),
    /// Something inside Shelf, such as the database.
    #[error("{0}")]
    Shelf(String),
    /// Whatever else the provider said.
    #[error("{0}")]
    Other(String),
}

impl From<shelf_core::Error> for Problem {
    fn from(error: shelf_core::Error) -> Self {
        Self::Shelf(error.to_string())
    }
}

impl From<TooLong> for Problem {
    fn from(_: TooLong) -> Self {
        Self::TooLong
    }
}

impl From<CallError> for Problem {
    fn from(error: CallError) -> Self {
        match error {
            CallError::Api(error) => {
                Self::from_reply(error.kind(), error.error_code(), error.message())
            }
            CallError::Timeout(_) | CallError::Connection(_) => Self::Offline,
            other => Self::Other(other.to_string()),
        }
    }
}

/// A reply can also fail after it has started.
impl From<StreamError> for Problem {
    fn from(error: StreamError) -> Self {
        match error {
            StreamError::Event(error) => {
                Self::from_reply(error.kind(), error.error_code(), error.message())
            }
            StreamError::Timeout(_) | StreamError::Connection(_) => Self::Offline,
            other => Self::Other(other.to_string()),
        }
    }
}

impl Problem {
    fn from_reply(kind: ApiErrorKind, code: Option<&ErrorCode>, message: Option<&str>) -> Self {
        let message = message.unwrap_or_default();
        // The kind alone isn't enough: Claude has reported both of these as a bad request.
        if kind == ApiErrorKind::PaymentRequired
            || message.contains("credit balance")
            || matches!(
                code,
                Some(ErrorCode::EnforcedSpendLimitReached | ErrorCode::ContractSpendLimitReached)
            )
        {
            return Self::NoCredit;
        }
        if kind == ApiErrorKind::ContentTooLarge || message.contains("prompt is too long") {
            return Self::TooLong;
        }
        match kind {
            ApiErrorKind::Authentication | ApiErrorKind::PermissionDenied => Self::KeyRefused,
            ApiErrorKind::RateLimit
            | ApiErrorKind::RequestTimeout
            | ApiErrorKind::InternalServerError
            | ApiErrorKind::ServiceUnavailable
            | ApiErrorKind::GatewayTimeout
            | ApiErrorKind::Overloaded => Self::Busy,
            _ if message.is_empty() => Self::Other("It gave no reason.".into()),
            _ => Self::Other(message.into()),
        }
    }
}
