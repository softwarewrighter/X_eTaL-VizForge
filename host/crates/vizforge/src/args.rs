//! The command line, read into a request.

/// What a command line asks for.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    /// `--help` or `-h`.
    Help,
    /// `--version` or `-V`.
    Version,
    /// No arguments at all.
    Nothing,
    /// `run FILE ARGS...`: an X_eTaL program with the VizForge
    /// libraries and host services; the words from FILE on.
    Run(Vec<String>),
    /// `doctor`: what this machine has.
    Doctor,
    /// `xetal ARGS...`: X_eTaL's own command line in this host.
    Xetal(Vec<String>),
    /// A command line that is not understood, and why.
    Bad(String),
}

/// Reads the arguments after the program's name. The first word
/// decides.
pub fn parse(words: &[String]) -> Request {
    let Some(first) = words.first() else {
        return Request::Nothing;
    };
    let rest = &words[1..];
    match first.as_str() {
        "--help" | "-h" => Request::Help,
        "--version" | "-V" => Request::Version,
        "run" if rest.is_empty() => Request::Bad("`run` needs a FILE".to_string()),
        "run" => Request::Run(rest.to_vec()),
        "doctor" => match rest.first() {
            None => Request::Doctor,
            Some(extra) => Request::Bad(format!("`doctor` takes no arguments, got `{extra}`")),
        },
        "xetal" => Request::Xetal(rest.to_vec()),
        word if word.starts_with('-') => Request::Bad(format!("unknown option `{word}`")),
        word => Request::Bad(format!("unknown command `{word}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, parse};

    /// The request for these words.
    fn request(words: &[&str]) -> Request {
        let owned: Vec<String> = words.iter().map(ToString::to_string).collect();
        parse(&owned)
    }

    fn bad(why: &str) -> Request {
        Request::Bad(why.to_string())
    }

    #[test]
    fn help_version_and_nothing() {
        assert_eq!(request(&["--help"]), Request::Help);
        assert_eq!(request(&["-h"]), Request::Help);
        assert_eq!(request(&["--version"]), Request::Version);
        assert_eq!(request(&["-V"]), Request::Version);
        assert_eq!(request(&[]), Request::Nothing);
    }

    #[test]
    fn the_first_word_decides() {
        assert_eq!(request(&["-x", "--help"]), bad("unknown option `-x`"));
        assert_eq!(
            request(&["film", "--version"]),
            bad("unknown command `film`")
        );
        assert_eq!(request(&[""]), bad("unknown command ``"));
    }

    #[test]
    fn run_keeps_the_file_and_the_programs_own_words() {
        let words = ["a.xtl", "--help", ""].map(String::from).to_vec();
        assert_eq!(
            request(&["run", "a.xtl", "--help", ""]),
            Request::Run(words)
        );
        assert_eq!(request(&["run"]), bad("`run` needs a FILE"));
    }

    #[test]
    fn doctor_takes_no_arguments_and_xetal_takes_any() {
        assert_eq!(request(&["doctor"]), Request::Doctor);
        assert_eq!(
            request(&["doctor", "--fast"]),
            bad("`doctor` takes no arguments, got `--fast`")
        );
        assert_eq!(request(&["xetal"]), Request::Xetal(Vec::new()));
        assert_eq!(
            request(&["xetal", "type", "-e", "1"]),
            Request::Xetal(["type", "-e", "1"].map(String::from).to_vec())
        );
    }
}
