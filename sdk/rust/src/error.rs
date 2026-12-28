use std::fmt;

use serde_json::Value;

use crate::ErrorCode;

/// Why there is no result.
///
/// Returned from `main` it reads as a sentence: the message, and the server's name for the request when there is one.
/// `{:#?}` shows everything it holds.
#[non_exhaustive]
pub enum Error {
    /// The server or the computer refused, or the call failed there. Decide by its code, never by its message.
    Refused(Box<Refusal>),
    /// The door could not be reached or its answer not read. Whether the call ran is not known.
    Carrier(Box<CarrierError>),
    /// An upload stopped; its transfer id goes on with it.
    Upload(Box<crate::UploadError>),
    /// The result is not what this version of the crate expects.
    Decode(serde_json::Error),
    /// The client was set up wrongly: no token, no address.
    Config(String),
}

impl Error {
    /// The code of a refusal.
    pub fn code(&self) -> Option<&ErrorCode> {
        match self {
            Self::Refused(r) => Some(&r.code),
            _ => None,
        }
    }

    pub(crate) fn refused(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::Refused(Box::new(Refusal {
            code,
            message: message.into(),
            details: None,
            diagnostic: None,
        }))
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if f.alternate() {
            return match self {
                Self::Refused(e) => f.debug_tuple("Refused").field(e).finish(),
                Self::Carrier(e) => f.debug_tuple("Carrier").field(e).finish(),
                Self::Upload(e) => f.debug_tuple("Upload").field(e).finish(),
                Self::Decode(e) => f.debug_tuple("Decode").field(e).finish(),
                Self::Config(e) => f.debug_tuple("Config").field(e).finish(),
            };
        }
        let diagnostic = match self {
            Self::Refused(e) => e.diagnostic.as_ref(),
            Self::Carrier(e) => e.diagnostic.as_ref(),
            _ => None,
        };
        write!(f, "{self}")?;
        match diagnostic.and_then(|d| d.request_id.as_ref()) {
            Some(id) => write!(f, " (request {id})"),
            None => Ok(()),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Refused(r) => write!(f, "{}: {}", r.code, r.message),
            Self::Carrier(e) => e.fmt(f),
            Self::Upload(e) => e.fmt(f),
            Self::Decode(e) => write!(
                f,
                "the result is not what this version of cmdop expects: {e}"
            ),
            Self::Config(m) => f.write_str(m),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Carrier(e) => e.source.as_deref().map(|e| e as _),
            Self::Upload(e) => Some(&**e),
            Self::Decode(e) => Some(e),
            _ => None,
        }
    }
}

impl From<CarrierError> for Error {
    fn from(e: CarrierError) -> Self {
        Self::Carrier(Box::new(e))
    }
}

/// A refusal, as the contract gives it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Refusal {
    pub code: ErrorCode,
    pub message: String,
    /// Machine-readable facts that come with some codes. `permission_missing` carries `permission`, `state`,
    /// `requires_human`, `machine`, `human_action` and `retry`: a person must act there before a retry can help.
    pub details: Option<Value>,
    pub diagnostic: Option<Diagnostic>,
}

/// A channel that broke.
#[derive(Debug)]
#[non_exhaustive]
pub struct CarrierError {
    /// `http` or `memory`.
    pub carrier: &'static str,
    pub message: String,
    pub diagnostic: Option<Diagnostic>,
    pub(crate) source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl CarrierError {
    /// For a carrier of your own.
    pub fn new(carrier: &'static str, message: impl Into<String>) -> Self {
        Self {
            carrier,
            message: message.into(),
            diagnostic: None,
            source: None,
        }
    }
}

impl fmt::Display for CarrierError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.carrier, self.message)
    }
}

impl std::error::Error for CarrierError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.as_deref().map(|e| e as _)
    }
}

/// What one attempt showed of itself: safe for a report, and no evidence that the call ran or did not.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Diagnostic {
    /// `call`, `stream` or `machines`.
    pub operation: &'static str,
    /// `transport_failed`, `response_invalid`, `stream_invalid`, `stream_incomplete`, `contract_answer` or `contract_error`.
    pub reason: &'static str,
    /// The server's name for the request.
    pub request_id: Option<String>,
    pub http_status: Option<u16>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_out_of_main_is_a_sentence() {
        let mut error = Error::refused(ErrorCode::Denied, "this token may not read there");
        assert_eq!(
            format!("{error:?}"),
            "denied: this token may not read there"
        );
        if let Error::Refused(refusal) = &mut error {
            refusal.diagnostic = Some(Diagnostic {
                operation: "call",
                reason: "contract_error",
                request_id: Some("r1".into()),
                http_status: Some(403),
            });
        }
        assert_eq!(
            format!("{error:?}"),
            "denied: this token may not read there (request r1)"
        );
        assert!(format!("{error:#?}").contains("http_status"));
    }
}
