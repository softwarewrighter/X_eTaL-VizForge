//! X_eTaL's own command line (`xetal-command`, from X_eTaL's clone)
//! run in this process, with one difference: its store sends paths
//! starting `ext:` to the `host` extension, linked into this binary,
//! and everything else where `xetal` sends it. Every subcommand, flag
//! and message is X_eTaL's.

use std::process::Command as Process;
use std::sync::Arc;

use xetal_base::Diagnostic;
use xetal_command::{Command, Host, Local};

use crate::{FAILED, OK};

/// Runs X_eTaL's command line with these words and gives the exit
/// status.
pub fn run(words: Vec<String>) -> u8 {
    sigpipe::reset();
    match crate::home::library_path() {
        Ok(Some(path)) => return again(&path),
        Ok(None) => {}
        Err(why) => return failed("home", &why),
    }
    // An interrupt ends the programs this one started, then this one.
    let interrupted = ctrlc::set_handler(|| {
        vizforge_proc::stop_all();
        std::process::exit(130);
    });
    if let Err(e) = interrupted {
        return failed("signal", &e.to_string());
    }
    let mut registry = xetal_ext_loader::Registry::new();
    if let Err(e) = registry.load_static(vizforge_ext_host::__xetal_extension::descriptor) {
        return failed("ext", &e.to_string());
    }
    xetal_tty::install(Arc::new(xetal_line::Terminal));
    let argv = std::iter::once("vizforge xetal".to_string()).chain(words);
    let cli = xetal_command::parse(argv).unwrap_or_else(|e| e.exit());
    xetal_grid::set_ascii(cli.ascii);
    xetal_grid::set_boxed(cli.boxed);
    xetal_system::set_flags(cli.cfg.clone());
    let command = match (cli.command, cli.script) {
        (Some(command), None) => command,
        (None, Some(file)) => Command::script(file, cli.script_args),
        _ => {
            return failed(
                "usage",
                "give `vizforge xetal` a subcommand or a script FILE",
            );
        }
    };
    install_store(cli.draw, &command, registry);
    finish(&command)
}

/// Runs the command against this process and prints what it gives.
fn finish(command: &Command) -> u8 {
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let mut host = Host {
        files: &Local,
        out: &mut out,
        err: &mut err,
        seed: None,
    };
    match xetal_command::run(command, &mut host) {
        Ok(text) => {
            if !text.is_empty() {
                println!("{text}");
            }
            OK
        }
        // An exit ([]E_XIT n) prints nothing: the status is n.
        Err(diag) if let Some(status) = xetal_base::exit_status(&diag) => status,
        Err(diag) => {
            eprintln!("{}", placed(diag, command, &host));
            FAILED
        }
    }
}

/// `d` with its file, line and column, if it has a span not yet placed.
fn placed(d: Diagnostic, command: &Command, host: &Host) -> Diagnostic {
    match (d.place(), d.span, command.source(host)) {
        (None, Some(_), Some(Ok(text))) => d.placed_in(&command.origin(), &text),
        _ => d,
    }
}

/// X_eTaL's drawing store (pictures as numbered SVG files), wrapped so
/// `ext:` paths reach the extension, and again so files of bytes reach
/// the disk (`store.rs`).
fn install_store(draw: Option<String>, command: &Command, registry: xetal_ext_loader::Registry) {
    let dir = draw
        .or_else(|| std::env::var("XETAL_DRAW").ok())
        .unwrap_or_else(|| ".".into());
    let stem = match command {
        Command::Run { file, .. } => std::path::Path::new(file)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned()),
        _ => None,
    }
    .unwrap_or_else(|| command.stage().to_string());
    let notify = |path: &std::path::Path| eprintln!("drawn {}", path.display());
    let inner = xetal_store::Drawing::new(dir, &stem, notify, None);
    let store = crate::store::DiskBytes(xetal_ext_bridge::ExtStore::new(inner, registry));
    xetal_store::install(Arc::new(store));
}

/// Runs this program again with `XETAL_PATH` set: X_eTaL reads it from
/// the environment, and a process may not change its own once threads
/// may exist.
fn again(path: &std::ffi::OsStr) -> u8 {
    use std::os::unix::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else {
        return failed("home", "cannot find this executable to run it again");
    };
    let e = Process::new(exe)
        .args(std::env::args_os().skip(1))
        .env("XETAL_PATH", path)
        .exec();
    failed("home", &format!("cannot run this executable again: {e}"))
}

/// Prints an error of the host's own and gives the failure status.
fn failed(code: &str, why: &str) -> u8 {
    eprintln!("vizforge: error[{code}]: {why}");
    FAILED
}
