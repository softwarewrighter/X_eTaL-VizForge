//! `vizforge`: the host of the VizForge commands. It reads the command
//! line, prints help and version text, and reports a usage error with
//! a documented exit status. The commands themselves are X_eTaL.

mod args;
mod text;

use std::process::ExitCode;

use args::Request;

/// The exit status of a run that did what was asked.
const OK: u8 = 0;
/// The exit status of a command line that could not be understood.
const USAGE: u8 = 2;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    ExitCode::from(run(&args::parse(&words)))
}

/// Carries out a request and gives its exit status.
fn run(request: &Request) -> u8 {
    match request {
        Request::Help => {
            print!("{}", text::help());
            OK
        }
        Request::Version => {
            print!("{}", text::version());
            OK
        }
        Request::Nothing => {
            eprint!("{}", text::help());
            USAGE
        }
        Request::Unknown { kind, word } => {
            eprint!("{}", text::usage_error(kind, word));
            USAGE
        }
    }
}
