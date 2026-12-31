//! The texts `vizforge` prints: help, version and usage errors.

/// The help text, for `--help` and for a run with no arguments.
pub fn help() -> String {
    "\
vizforge: a headless, code-first visual computing engine written mainly in X_eTaL

Usage: vizforge [OPTIONS]

Options:
  -h, --help     Print this help
  -V, --version  Print the version, license, repository and build information

There are no commands yet.

Exit status:
  0  done
  2  the command line was not understood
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

/// The message for a first word that is not understood.
pub fn usage_error(kind: &str, word: &str) -> String {
    format!(
        "\
vizforge: error[usage]: unknown {kind} `{word}`
  help: `vizforge --help` lists what there is
"
    )
}

#[cfg(test)]
mod tests {
    use super::{help, usage_error, version};

    #[test]
    fn every_text_ends_with_a_newline_and_is_ascii() {
        for text in [help(), version(), usage_error("option", "--x")] {
            assert!(text.ends_with('\n'));
            assert!(text.is_ascii(), "{text}");
        }
    }

    #[test]
    fn a_usage_error_quotes_the_word_as_given() {
        let text = usage_error("command", "ren der");
        assert!(text.contains("unknown command `ren der`"));
    }
}
