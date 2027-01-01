//! The platform.

use xetal_ext_sdk::{OwnedError, Value};

pub fn platform(_: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Text(format!(
        "{} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )))
}
