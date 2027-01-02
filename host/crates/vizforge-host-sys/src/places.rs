//! The platform, and this program.

use xetal_ext_sdk::{OwnedError, Value};

pub fn platform(_: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Text(format!(
        "{} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )))
}

/// The path of the running `vizforge`, for a command that runs it
/// again on a program it wrote.
pub fn own(_: &[Value]) -> Result<Value, OwnedError> {
    std::env::current_exe()
        .map(|p| Value::Text(p.display().to_string()))
        .map_err(|e| crate::errors::failure(format!("self: {e}")))
}
