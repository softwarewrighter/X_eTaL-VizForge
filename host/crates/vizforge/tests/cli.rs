//! The command line of the empty `vizforge`: what it prints and the
//! exit status of each outcome.

use std::process::{Command, Output};

/// Runs the built binary with these arguments.
fn vizforge(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vizforge"))
        .args(args)
        .output()
        .expect("the vizforge binary runs")
}

/// What a run wrote to standard output.
fn stdout(run: &Output) -> String {
    String::from_utf8_lossy(&run.stdout).into_owned()
}

/// What a run wrote to standard error.
fn stderr(run: &Output) -> String {
    String::from_utf8_lossy(&run.stderr).into_owned()
}

#[test]
fn version_names_the_program_and_its_build() {
    let run = vizforge(&["--version"]);
    assert_eq!(run.status.code(), Some(0));
    let text = stdout(&run);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines[0], concat!("vizforge ", env!("CARGO_PKG_VERSION")));
    assert_eq!(lines[1], "Copyright (c) 2026 Michael A Wright");
    assert_eq!(lines[2], "License: MIT");
    assert_eq!(
        lines[3],
        "Repository: https://github.com/softwarewrighter/X_eTaL-VizForge"
    );
    assert_eq!(lines[4], "");
    assert_eq!(lines[5], "Build Information:");
    for (line, label) in lines[6..9].iter().zip(["Host", "Commit", "Timestamp"]) {
        let (name, value) = line.trim().split_once(": ").expect("a label and a value");
        assert_eq!(name, label);
        assert!(!value.is_empty(), "{label} has a value");
    }
    assert_eq!(lines.len(), 9);
}

#[test]
fn short_version_is_the_same() {
    assert_eq!(
        stdout(&vizforge(&["-V"])),
        stdout(&vizforge(&["--version"]))
    );
}

#[test]
fn help_says_what_it_is_and_lists_the_options() {
    for flag in ["--help", "-h"] {
        let run = vizforge(&[flag]);
        assert_eq!(run.status.code(), Some(0));
        let text = stdout(&run);
        assert!(text.starts_with("vizforge: "), "{text}");
        for part in ["Usage: vizforge", "--help", "--version", "Exit status:"] {
            assert!(text.contains(part), "help lacks {part}: {text}");
        }
        assert!(stderr(&run).is_empty());
    }
}

#[test]
fn no_arguments_prints_the_help_and_fails_as_usage() {
    let run = vizforge(&[]);
    assert_eq!(run.status.code(), Some(2));
    assert!(stdout(&run).is_empty());
    assert!(stderr(&run).contains("Usage: vizforge"));
}

#[test]
fn an_unknown_option_is_named_and_fails_as_usage() {
    let run = vizforge(&["--frobnicate"]);
    assert_eq!(run.status.code(), Some(2));
    assert!(stdout(&run).is_empty());
    let text = stderr(&run);
    assert!(
        text.starts_with("vizforge: error[usage]: unknown option `--frobnicate`"),
        "{text}"
    );
    assert!(text.contains("vizforge --help"));
}

#[test]
fn an_unknown_command_is_named_and_fails_as_usage() {
    let run = vizforge(&["render", "scene.xtl"]);
    assert_eq!(run.status.code(), Some(2));
    let text = stderr(&run);
    assert!(
        text.starts_with("vizforge: error[usage]: unknown command `render`"),
        "{text}"
    );
}
