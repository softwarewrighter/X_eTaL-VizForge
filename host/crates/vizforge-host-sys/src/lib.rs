//! The functions of the `host` extension for the environment, the
//! platform and files, as handlers for `xetal_extension!` (the
//! `vizforge-ext-host` crate lists them). A failure's message starts
//! with a short code and a colon, as in `vizforge-host-proc`, and the
//! error carries that code.

mod errors;
mod files;
mod places;
mod usage;

pub use files::{clear, replace, temp, write};
pub use places::{env, has, platform, which};
pub use usage::usage;
