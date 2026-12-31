//! Running other programs: an executable and a list of arguments
//! (never a shell's command line), a working directory, changes to
//! the environment, text for standard input, a timeout. Back come how
//! the run ended, its exit status or signal, what it wrote to standard
//! output and error, and how long it took.
//!
//! Both streams are read while the program runs, so neither can fill
//! and stall it; each is kept up to a bound and counted beyond it. A
//! program runs in a process group of its own, so that a timeout, a
//! stop or an interrupt of this process ends it and what it started.
//! Unix only (macOS and Linux).

mod drain;
mod groups;
mod outcome;
mod running;
mod spec;
mod watch;

pub use groups::{live, stop_all};
pub use outcome::{Capture, Outcome, Why};
pub use running::{Running, StartError, start};
pub use spec::Spec;
