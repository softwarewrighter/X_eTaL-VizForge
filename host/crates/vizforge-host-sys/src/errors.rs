//! Errors shared by the handlers: each carries a code of its own.

use xetal_ext_sdk::abi::valid_error_code;
use xetal_ext_sdk::{ErrorCode, OwnedError};

/// `"CODE: message"` as an error of this kind under that code, which
/// the program traps by name; a text with no code keeps the kind's.
fn under(kind: ErrorCode, text: String) -> OwnedError {
    match text.split_once(": ") {
        Some((code, message)) if valid_error_code(code) => {
            OwnedError::new(kind, message).coded(code)
        }
        _ => OwnedError::new(kind, text),
    }
}

/// An argument that cannot be used.
pub fn bad(m: impl Into<String>) -> OwnedError {
    under(ErrorCode::InvalidArgument, m.into())
}

/// Something that went wrong while doing what was asked.
pub fn failure(m: impl Into<String>) -> OwnedError {
    under(ErrorCode::ExtensionFailure, m.into())
}
