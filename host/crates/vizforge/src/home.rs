//! Where VizForge's X_eTaL lives: the directory that holds `xtl/` (the
//! libraries) and `cli/` (the commands). `VIZFORGE_HOME` names it;
//! without that it is the repository this binary was built in.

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

/// VizForge's library directories, which X_eTaL searches after the
/// user's own (`XETAL_PATH`): the libraries, the commands' libraries,
/// the binding macro the facades are written with, the Process
/// library, and every library of X_eTaL-libraries at its pin.
pub fn libraries() -> Result<Vec<PathBuf>, String> {
    let home = home()?;
    let ours = [
        "xtl",
        "cli",
        "work/extensions/lib",
        "work/extensions/extensions/process/lib",
    ];
    let mut dirs: Vec<PathBuf> = ours.iter().map(|d| home.join(d)).collect();
    dirs.extend(pinned(&home.join("work/libraries/libs")));
    Ok(dirs)
}

/// The `src` directory of each library under `libs`, in name order;
/// none when the clone is not there.
fn pinned(libs: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(libs) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path().join("src"))
        .filter(|src| src.is_dir())
        .collect();
    dirs.sort();
    dirs
}
