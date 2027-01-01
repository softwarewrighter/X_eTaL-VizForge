//! What this process holds, for checking that long runs do not grow.

use std::process::Command;

use xetal_ext_sdk::{Array, ArrayData, OwnedError, Value};

/// Three whole numbers: resident memory in kibibytes (0 when it cannot
/// be read), open file descriptors, and started programs not yet
/// reaped.
pub fn usage(_: &[Value]) -> Result<Value, OwnedError> {
    let children = xetal_ext_process::live() as u64;
    let numbers = [memory_kib(), open_files(), children].map(u64::cast_signed);
    Array::vector(ArrayData::Int(numbers.to_vec()))
        .map(Value::Array)
        .map_err(|e| crate::errors::failure(format!("usage: {e}")))
}

/// Open descriptors: the entries of /dev/fd, less the one the listing
/// itself holds.
fn open_files() -> u64 {
    std::fs::read_dir("/dev/fd").map_or(0, |entries| (entries.count() as u64).saturating_sub(1))
}

/// Resident memory: from /proc where there is one (Linux), else from
/// `ps` (macOS).
fn memory_kib() -> u64 {
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        return status
            .lines()
            .find_map(|l| l.strip_prefix("VmRSS:"))
            .and_then(first_number)
            .unwrap_or(0);
    }
    let pid = std::process::id().to_string();
    Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()
        .ok()
        .and_then(|o| first_number(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or(0)
}

/// The first number in a text.
fn first_number(text: &str) -> Option<u64> {
    text.split_whitespace().find_map(|w| w.parse().ok())
}
