//! The functions of the `host` extension that run programs, as
//! handlers for `xetal_extension!` (the `vizforge-ext-host` crate
//! lists them).
//!
//! A function takes at most two arguments, so a program to run is
//! built in steps: `spec` gives a handle, the setters fill it, `start`
//! runs it and gives the handle of the run, and the readers (`why`,
//! `status`, `out`, ...) say how it ended. Handles are whole numbers.
//! A failure's message starts with a short code and a colon
//! (`no-program: ...`), which the X_eTaL face turns into the error's
//! code.

mod args;
mod changes;
mod results;
mod runs;
mod specs;
mod state;

pub use changes::{set, unset};
pub use results::{cut, err, out, seconds, status, why};
pub use runs::{any, done, drop, start, stop, wait};
pub use specs::{args, bound, dir, input, lengths, spec, timeout};
