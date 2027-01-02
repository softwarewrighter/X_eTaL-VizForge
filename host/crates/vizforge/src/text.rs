//! The texts `vizforge` prints: help, version and usage errors.

/// The help text, for `--help` and for a run with no arguments.
pub fn help() -> String {
    "\
vizforge: a headless, code-first visual computing engine written mainly in X_eTaL

Usage: vizforge [OPTIONS]
       vizforge COMMAND [ARGS]...

Commands:
  run FILE [ARGS]...  Run an X_eTaL program with the VizForge libraries and host services
  inspect FILE        What a model, scene or film file is: its kind, parameters and settings
  export FILE         Write the scene a file gives (--out NAME.xtln; other formats later)
  check FILE          Geometry and scene checks (not built yet)
  render FILE         One picture of a scene (not built yet)
  film FILE           Every frame of a film, and the video (not built yet)
  sheet FILE          Several views or times on one picture (not built yet)
  verify FILE         Determinism, backends, flashes, size (not built yet)
  catalog WORDS       Search functions, recipes and examples (not built yet)
  doctor              Report what this machine has: platform, FFmpeg, fonts, GPU devices
  xetal [ARGS]...     X_eTaL's own command line in this host (type, lint, doc, eval, ...)

Options:
  -h, --help     Print this help
  -V, --version  Print the version, license, repository and build information

Environment:
  VIZFORGE_HOME  The directory that holds xtl/ and cli/ (default: where it was built)

Exit status:
  0  done
  1  the program or the command failed, and said why; doctor: something needed is missing
  2  the command line was not understood
  3  check, verify: the file ran, and something is wrong with what it made
  4  the command is not built yet
  n  run: the status a program gave to []E_XIT

`vizforge COMMAND --help` says what a command takes.
"
    .to_string()
}

/// The version block: name and version, copyright, license,
/// repository, then the build's host, commit and time.
pub fn version() -> String {
    format!(
        "\
vizforge {}
Copyright (c) 2026 Michael A Wright
License: MIT
Repository: {}

Build Information:
  Host: {}
  Commit: {}
  Timestamp: {}
",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY"),
        env!("BUILD_HOST"),
        env!("GIT_HASH"),
        env!("BUILD_TIMESTAMP"),
    )
}

/// The message for a command line that is not understood.
pub fn usage_error(why: &str) -> String {
    format!(
        "\
vizforge: error[usage]: {why}
  help: `vizforge --help` lists what there is
"
    )
}

#[cfg(test)]
mod tests {
    use super::{help, usage_error, version};

    #[test]
    fn every_text_ends_with_a_newline_and_is_ascii() {
        for text in [help(), version(), usage_error("unknown option `--x`")] {
            assert!(text.ends_with('\n'));
            assert!(text.is_ascii(), "{text}");
        }
    }

    #[test]
    fn a_usage_error_gives_the_reason_as_given() {
        let text = usage_error("unknown command `ren der`");
        assert!(text.contains("error[usage]: unknown command `ren der`"));
    }
}
