//! Where VizForge's X_eTaL lives: the directory that holds `xtl/` (the
//! libraries) and `cli/` (the commands). `VIZFORGE_HOME` names it;
//! without that it is the repository this binary was built in.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The repository this binary was built in.
const BUILT_IN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");

/// The home directory, or why there is none.
pub fn home() -> Result<PathBuf, String> {
    let (dir, from) = match std::env::var_os("VIZFORGE_HOME") {
        Some(dir) if !dir.is_empty() => (PathBuf::from(dir), "VIZFORGE_HOME"),
        _ => (
            PathBuf::from(BUILT_IN),
            "the directory vizforge was built in",
        ),
    };
    if dir.join("xtl").is_dir() && dir.join("cli").is_dir() {
        Ok(short(&dir))
    } else {
        Err(format!(
            "{} ({from}) does not hold xtl/ and cli/; set VIZFORGE_HOME to a directory that does",
            dir.display()
        ))
    }
}

/// The directory as messages should show it: without `..`, and from
/// the current directory when it is that directory or inside it.
fn short(dir: &Path) -> PathBuf {
    let Ok(full) = dir.canonicalize() else {
        return dir.to_path_buf();
    };
    let here = std::env::current_dir().and_then(|d| d.canonicalize());
    match here.as_ref().map(|here| full.strip_prefix(here)) {
        Ok(Ok(inside)) => inside.to_path_buf(),
        _ => full,
    }
}

/// The program file of a command written in X_eTaL: `cli/NAME.xtl`.
pub fn command(name: &str) -> Result<String, String> {
    let file = home()?.join("cli").join(format!("{name}.xtl"));
    if file.is_file() {
        Ok(file.display().to_string())
    } else {
        Err(format!("{} is missing", file.display()))
    }
}

/// `XETAL_PATH` with VizForge's directories after the user's own: the
/// libraries, the commands' libraries, the binding macro the facades
/// are written with, and the X_eTaL-libraries the commands use. None when the path already holds them.
pub fn library_path() -> Result<Option<OsString>, String> {
    let home = home()?;
    let before = std::env::var_os("XETAL_PATH");
    let mut dirs: Vec<PathBuf> = before
        .as_ref()
        .map(|p| std::env::split_paths(p).collect())
        .unwrap_or_default();
    let ours = [
        "xtl",
        "cli",
        "work/extensions/lib",
        "work/libraries/libs/Strings/src",
    ]
    .map(|d| home.join(d));
    for dir in ours {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    }
    let path = std::env::join_paths(dirs).map_err(|e| e.to_string())?;
    Ok(Some(path).filter(|p| before.as_ref() != Some(p)))
}
