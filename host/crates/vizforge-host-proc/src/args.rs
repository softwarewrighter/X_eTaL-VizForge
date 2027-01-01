//! Arguments and errors shared by the handlers.

use xetal_ext_sdk::abi::valid_error_code;
use xetal_ext_sdk::{ErrorCode, OwnedError, Value, number};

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

/// A handle from an argument.
pub fn handle(v: &Value) -> Result<i64, OwnedError> {
    let n = number(v)?;
    if n.fract() != 0.0 || !(1.0..9.0e15).contains(&n) {
        return Err(bad(format!("no-handle: {n} is not a handle")));
    }
    Ok(n as i64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_s_code_is_the_error_s_and_leaves_the_message() {
        let e = bad("no-handle: 7 is not a handle");
        assert_eq!(e.chosen_code(), Some("no-handle"));
        assert_eq!(e.message(), "7 is not a handle");
        assert_eq!(failure("Not a code: x").chosen_code(), None);
    }
}
