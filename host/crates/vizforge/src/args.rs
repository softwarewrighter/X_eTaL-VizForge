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
    /// A first word that is not understood: its kind ("option" or
    /// "command") and the word.
    Unknown { kind: &'static str, word: String },
}

/// Reads the arguments after the program's name. The first word
/// decides: there are no commands yet, so anything but help and
/// version is unknown.
pub fn parse(words: &[String]) -> Request {
    let Some(first) = words.first() else {
        return Request::Nothing;
    };
    match first.as_str() {
        "--help" | "-h" => Request::Help,
        "--version" | "-V" => Request::Version,
        word if word.starts_with('-') => Request::Unknown {
            kind: "option",
            word: word.to_string(),
        },
        word => Request::Unknown {
            kind: "command",
            word: word.to_string(),
        },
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

    #[test]
    fn help_and_version_have_short_forms() {
        assert_eq!(request(&["--help"]), Request::Help);
        assert_eq!(request(&["-h"]), Request::Help);
        assert_eq!(request(&["--version"]), Request::Version);
        assert_eq!(request(&["-V"]), Request::Version);
    }

    #[test]
    fn nothing_is_its_own_request() {
        assert_eq!(request(&[]), Request::Nothing);
    }

    #[test]
    fn the_first_word_decides() {
        assert_eq!(
            request(&["-x", "--help"]),
            Request::Unknown {
                kind: "option",
                word: "-x".to_string()
            }
        );
        assert_eq!(
            request(&["film", "--version"]),
            Request::Unknown {
                kind: "command",
                word: "film".to_string()
            }
        );
    }

    #[test]
    fn an_empty_word_is_an_unknown_command() {
        assert_eq!(
            request(&[""]),
            Request::Unknown {
                kind: "command",
                word: String::new()
            }
        );
    }
}
