//! The functions of the `host` extension that run programs, as
//! handlers for `xetal_extension!` (the `vizforge-ext-host` crate
//! lists them).
//!
//! A function takes at most two arguments, so a program to run is
//! built in steps: `spec` gives a handle, the setters fill it, `start`
//! runs it and gives the handle of the run, and the readers (`why`,
//! `status`, `out`, ...) say how it ended. Handles are whole numbers.
//! A failure is written with a short code and a colon
//! (`no-program: ...`); the code becomes the error's own, which a
//! program traps by name.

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
