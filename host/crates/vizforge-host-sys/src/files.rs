//! Temporary directories, and replacing a file in one step.

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use xetal_ext_sdk::{OwnedError, Value, text};

/// The temporary directories this process made and has not removed.
static MADE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());
static COUNT: AtomicU64 = AtomicU64::new(0);

fn failure(code: &str, path: &str, e: &std::io::Error) -> OwnedError {
    crate::errors::failure(format!("{code}: {path}: {e}"))
}

/// A name no other call or process has: the process, a count, the clock.
fn unique() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let count = COUNT.fetch_add(1, Ordering::SeqCst);
    format!("{}-{count}-{nanos:09}", std::process::id())
}

pub fn temp(a: &[Value]) -> Result<Value, OwnedError> {
    let prefix = text(&a[0])?;
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if prefix.is_empty() || !prefix.chars().all(plain) {
        return Err(crate::errors::bad(format!(
            "bad-prefix: {prefix:?}: a prefix is letters, digits, - and _"
        )));
    }
    let root = std::env::temp_dir();
    for _ in 0..16 {
        let dir = root.join(format!("{prefix}-{}", unique()));
        match std::fs::create_dir(&dir) {
            Ok(()) => {
                let shown = dir.display().to_string();
                MADE.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(dir);
                return Ok(Value::Text(shown));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(failure("temp", &root.display().to_string(), &e)),
        }
    }
    Err(crate::errors::failure(
        "temp: no free name for a temporary directory",
    ))
}

pub fn clear(a: &[Value]) -> Result<Value, OwnedError> {
    let path = text(&a[0])?;
    let dir = PathBuf::from(&path);
    if !MADE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&dir)
    {
        return Err(crate::errors::bad(format!(
            "not-temp: {path} is not a temporary directory this process made"
        )));
    }
    std::fs::remove_dir_all(&dir).map_err(|e| failure("clear", &path, &e))?;
    Ok(Value::Int(1))
}

/// Writes beside the file, syncs, then renames over it.
pub fn write(a: &[Value]) -> Result<Value, OwnedError> {
    let (content, path) = (text(&a[0])?, text(&a[1])?);
    let target = Path::new(&path);
    let name = target
        .file_name()
        .ok_or_else(|| crate::errors::bad(format!("bad-path: {path:?} does not name a file")))?;
    let beside = target.with_file_name(format!(".{}.{}.part", name.to_string_lossy(), unique()));
    let written = std::fs::File::create(&beside).and_then(|mut f| {
        f.write_all(content.as_bytes())?;
        f.sync_all()
    });
    let moved = written.and_then(|()| std::fs::rename(&beside, target));
    if let Err(e) = moved {
        let _ = std::fs::remove_file(&beside);
        return Err(failure("write", &path, &e));
    }
    Ok(Value::Int(content.len() as i64))
}

pub fn replace(a: &[Value]) -> Result<Value, OwnedError> {
    let (from, to) = (text(&a[0])?, text(&a[1])?);
    if !Path::new(&from).is_file() {
        return Err(crate::errors::failure(format!(
            "replace: {from}: not a file"
        )));
    }
    std::fs::rename(&from, &to).map_err(|e| failure("replace", &format!("{from} -> {to}"), &e))?;
    Ok(Value::Int(1))
}
