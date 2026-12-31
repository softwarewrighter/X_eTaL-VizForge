//! Emits `BUILD_HOST`, `GIT_HASH` and `BUILD_TIMESTAMP` for the
//! `--version` block, as `xetal --version` has them. `VIZFORGE_BUILD_HOST`,
//! `VIZFORGE_BUILD_SHA` and `VIZFORGE_BUILD_TIMESTAMP` override each one,
//! for a build from a copy that is not a clone.

use std::process::Command;

/// The variable's value when it is set and not empty.
fn given(name: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={name}");
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// What a command prints, trimmed, or "unknown" when it cannot run.
fn said(program: &str, args: &[&str]) -> String {
    Command::new(program)
        .args(args)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn main() {
    let host = given("VIZFORGE_BUILD_HOST").unwrap_or_else(|| said("hostname", &["-s"]));
    println!("cargo:rustc-env=BUILD_HOST={host}");

    let hash = given("VIZFORGE_BUILD_SHA")
        .unwrap_or_else(|| said("git", &["rev-parse", "--short=8", "HEAD"]));
    println!("cargo:rustc-env=GIT_HASH={hash}");

    let timestamp = given("VIZFORGE_BUILD_TIMESTAMP")
        .unwrap_or_else(|| said("date", &["+%Y-%m-%dT%H:%M:%S%z"]));
    println!("cargo:rustc-env=BUILD_TIMESTAMP={timestamp}");

    println!("cargo:rerun-if-changed=../../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../../.git/refs/heads");
    println!("cargo:rerun-if-changed=build.rs");
}
