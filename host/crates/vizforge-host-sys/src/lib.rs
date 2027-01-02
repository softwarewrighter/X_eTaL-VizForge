//! The functions of the `host` extension: the platform, this process's
//! use of the system, and replacing a file in one step, as handlers
//! for `xetal_extension!` (the `vizforge-ext-host` crate lists them).
//! Running programs, the environment and temporary directories are the
//! Process extension's (X_eTaL-extensions). A failure is written with
//! a short code and a colon, and the error carries that code.

mod errors;
mod files;
mod places;
mod usage;

pub use files::{replace, write};
pub use places::{own, platform};
pub use usage::usage;
