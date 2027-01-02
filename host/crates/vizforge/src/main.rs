//! `vizforge`: the host of the VizForge commands. It reads the command
//! line, prints help and version text, reports a usage error with a
//! documented exit status, and runs X_eTaL: a program (`run`), a
//! command written in X_eTaL (`doctor`, `inspect`, ..., in `cli/`), or X_eTaL's own
//! command line (`xetal`), each with the `host` extension behind
//! `ext:` paths. The commands themselves are X_eTaL.

mod args;
mod home;
mod text;
mod xetal;

use std::process::ExitCode;

use args::Request;

/// The exit status of a run that did what was asked.
const OK: u8 = 0;
/// The exit status of a program or command that failed.
const FAILED: u8 = 1;
/// The exit status of a command line that could not be understood.
const USAGE: u8 = 2;

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    ExitCode::from(run(args::parse(&words)))
}

/// Carries out a request and gives its exit status.
fn run(request: Request) -> u8 {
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
        Request::Bad(why) => {
            eprint!("{}", text::usage_error(&why));
            USAGE
        }
        Request::Run(words) => xetal::run(prefixed("run", words)),
        Request::Xetal(words) => xetal::run(words),
        Request::Doctor => command("doctor", Vec::new()),
        Request::Command(name, words) => command(&name, words),
    }
}

/// Runs the command `cli/NAME.xtl` with its words.
fn command(name: &str, words: Vec<String>) -> u8 {
    match home::command(name) {
        Ok(file) => xetal::run(prefixed("run", prefixed(&file, words))),
        Err(why) => {
            eprintln!("vizforge: error[home]: {why}");
            FAILED
        }
    }
}

/// The words with one put first.
fn prefixed(first: &str, mut words: Vec<String>) -> Vec<String> {
    words.insert(0, first.to_string());
    words
}
