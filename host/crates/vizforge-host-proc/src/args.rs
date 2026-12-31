//! Arguments and errors shared by the handlers.

use xetal_ext_sdk::{OwnedError, Value, number};

/// An argument that cannot be used.
pub fn bad(m: impl Into<String>) -> OwnedError {
    OwnedError::invalid_argument(m)
}

/// Something that went wrong while doing what was asked.
pub fn failure(m: impl Into<String>) -> OwnedError {
    OwnedError::failure(m)
}

/// A handle from an argument.
pub fn handle(v: &Value) -> Result<i64, OwnedError> {
    let n = number(v)?;
    if n.fract() != 0.0 || !(1.0..9.0e15).contains(&n) {
        return Err(bad(format!("no-handle: {n} is not a handle")));
    }
    Ok(n as i64)
}
