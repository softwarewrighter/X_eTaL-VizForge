//! The `host` extension: what X_eTaL programs ask of the operating
//! system that neither the language nor the Process extension of
//! X_eTaL-extensions gives them: what the platform is, this process's
//! use of the system, and replacing a file in one step. Mechanisms
//! only: `xtl/Host.xtl` is the typed X_eTaL face of these and of the
//! Process extension's functions.
//!
//! The functions are in `vizforge-host-sys`. This crate lists them for
//! the loader.

use vizforge_host_sys::{own, platform, replace, usage, write};

xetal_ext_sdk::xetal_extension! {
    name: "host",
    version: env!("CARGO_PKG_VERSION"),
    functions: {
        platform: 0, "Unit -> Char", "The operating system and the processor: macos aarch64.";
        own: 0, "Unit -> Char", "The path of the running vizforge.";
        usage: 0, "Unit -> Int", "This process's memory in KiB, open files and running programs.";
        write: 2, "Char -> Char -> Int", "Writes text to a file so that the file is the old one or the new one, never part.";
        replace: 2, "Char -> Char -> Int", "Moves a file over another in one step.";
    }
}
