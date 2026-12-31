//! The `host` extension: what X_eTaL programs ask of the operating
//! system and the language does not give them. Running a program,
//! environment variables, temporary directories, replacing a file in
//! one step, and what the platform is. Mechanisms only: `xtl/Host.xtl`
//! is the typed X_eTaL face of these functions, and what to run and
//! why is decided there and in the commands.
//!
//! The functions are in two crates: `vizforge-host-proc` (programs)
//! and `vizforge-host-sys` (environment, platform, files). This one
//! lists them for the loader.

use vizforge_host_proc::{
    any, args, bound, cut, dir, done, drop, err, input, lengths, out, seconds, set, spec, start,
    status, stop, timeout, unset, wait, why,
};
use vizforge_host_sys::{clear, env, has, platform, replace, temp, usage, which, write};

xetal_ext_sdk::xetal_extension! {
    name: "host",
    version: env!("CARGO_PKG_VERSION"),
    functions: {
        spec: 1, "Char -> Int", "A new spec for the program named: its handle.";
        args: 2, "Int -> Char -> Int", "Sets a spec's arguments, joined into one text; `lengths` cuts it.";
        lengths: 2, "Int -> Float -> Int", "The length in characters of each argument in the joined text.";
        dir: 2, "Int -> Char -> Int", "Sets a spec's working directory.";
        set: 2, "Int -> Char -> Int", "Sets an environment variable for a spec's program: NAME=value.";
        unset: 2, "Int -> Char -> Int", "Removes an environment variable for a spec's program.";
        input: 2, "Int -> Char -> Int", "Sets the text of a spec's standard input.";
        timeout: 2, "Int -> Float -> Int", "Sets how many seconds a spec's program may run.";
        bound: 2, "Int -> Float -> Int", "Sets how many bytes of each output stream are kept.";
        start: 1, "Int -> Int", "Starts a spec's program and frees the spec: the handle of the run.";
        done: 1, "Int -> Int", "1 when a run has finished, without waiting.";
        any: 1, "Float -> Int", "Waits until one of these runs has finished: its handle.";
        wait: 1, "Int -> Int", "Waits until a run has finished: its status.";
        stop: 1, "Int -> Int", "Asks a run to end.";
        why: 1, "Int -> Char", "Why a finished run stopped: exit, signal, timeout or stopped.";
        status: 1, "Int -> Int", "A finished run's exit status, or its signal's number negated.";
        out: 1, "Int -> Char", "What a finished run wrote to standard output, up to the bound.";
        err: 1, "Int -> Char", "What a finished run wrote to standard error, up to the bound.";
        cut: 1, "Int -> Int", "How many bytes of a finished run's output, both streams, were not kept.";
        seconds: 1, "Int -> Float", "How long a finished run took.";
        drop: 1, "Int -> Int", "Frees a finished run.";
        env: 1, "Char -> Char", "An environment variable's value; empty when it is not set.";
        has: 1, "Char -> Int", "1 when an environment variable is set.";
        which: 1, "Char -> Char", "The path of a program found on PATH; empty when there is none.";
        platform: 0, "Unit -> Char", "The operating system and the processor: macos aarch64.";
        usage: 0, "Unit -> Int", "This process's memory in KiB, open files and running programs.";
        temp: 1, "Char -> Char", "Makes a new, empty temporary directory whose name starts with the prefix: its path.";
        clear: 1, "Char -> Int", "Removes a temporary directory this process made, with what it holds.";
        write: 2, "Char -> Char -> Int", "Writes text to a file so that the file is the old one or the new one, never part.";
        replace: 2, "Char -> Char -> Int", "Moves a file over another in one step.";
    }
}
