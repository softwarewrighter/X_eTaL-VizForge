//! The environment and the platform.

use xetal_ext_sdk::{OwnedError, Value, text};

fn bad(m: impl Into<String>) -> OwnedError {
    OwnedError::invalid_argument(m)
}

/// A variable's name: not empty, no `=`, no NUL.
fn name(v: &Value) -> Result<String, OwnedError> {
    let name = text(v)?;
    if name.is_empty() || name.contains(['=', '\0']) {
        return Err(bad(format!(
            "bad-name: {name:?} is not the name of an environment variable"
        )));
    }
    Ok(name)
}

pub fn env(a: &[Value]) -> Result<Value, OwnedError> {
    let name = name(&a[0])?;
    match std::env::var(&name) {
        Ok(value) => Ok(Value::Text(value)),
        Err(std::env::VarError::NotPresent) => Ok(Value::Text(String::new())),
        Err(std::env::VarError::NotUnicode(_)) => Err(OwnedError::failure(format!(
            "not-text: the value of {name} is not UTF-8"
        ))),
    }
}

pub fn has(a: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Int(i64::from(
        std::env::var_os(name(&a[0])?).is_some(),
    )))
}

/// A program's path: the name itself when it has a `/`, else the
/// first directory of PATH that holds it as a file that may be run.
pub fn which(a: &[Value]) -> Result<Value, OwnedError> {
    use std::os::unix::fs::PermissionsExt;
    let program = text(&a[0])?;
    let runs = |p: &std::path::Path| {
        std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
    };
    let found = if program.contains('/') {
        Some(std::path::PathBuf::from(&program)).filter(|p| runs(p))
    } else {
        std::env::var_os("PATH").and_then(|path| {
            std::env::split_paths(&path)
                .map(|d| d.join(&program))
                .find(|p| !program.is_empty() && runs(p))
        })
    };
    Ok(Value::Text(
        found.map_or_else(String::new, |p| p.display().to_string()),
    ))
}

pub fn platform(_: &[Value]) -> Result<Value, OwnedError> {
    Ok(Value::Text(format!(
        "{} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )))
}
