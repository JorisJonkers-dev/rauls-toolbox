// SPDX-License-Identifier: GPL-3.0-only

//! A command line that a person can paste into a shell. Every text that offers one makes it here.

use crate::args::{ArgError, cli_arguments};
use crate::spec::JobSpec;

/// What reads the line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// The shells of Linux and macOS.
    Posix,
    /// `PowerShell` and `cmd.exe`. A line has to work in both, because nothing says which one is open.
    Windows,
}

impl Shell {
    /// The shell of the machine that this program was built for.
    #[must_use]
    pub const fn here() -> Self {
        if cfg!(windows) {
            Self::Windows
        } else {
            Self::Posix
        }
    }

    /// `word` as this shell reads it back unchanged. None when no way of writing it is safe: it holds a control
    /// character, or on Windows one that `PowerShell` and `cmd.exe` read differently.
    #[must_use]
    pub fn word(self, word: &str) -> Option<String> {
        if word.chars().any(char::is_control) {
            return None;
        }
        let plain = |also: &str| {
            let safe = |c: char| c.is_ascii_alphanumeric() || also.contains(c);
            !word.is_empty() && word.chars().all(safe)
        };
        match self {
            // `zsh` reads `=` at the start of a word as the path of a program.
            Self::Posix if plain("_@%+=:,./-") && !word.starts_with('=') => Some(word.to_owned()),
            Self::Posix => Some(format!("'{}'", word.replace('\'', "'\\''"))),
            Self::Windows if plain("_+=:./\\-") => Some(word.to_owned()),
            // `PowerShell` ends a string at a typographic quotation mark too.
            Self::Windows
                if word.contains(['"', '$', '`', '%', '\u{201c}', '\u{201d}', '\u{201e}']) =>
            {
                None
            }
            Self::Windows => {
                // Before the closing quote a backslash would take the quote into the word, so it stands twice.
                let ends = word.len() - word.trim_end_matches('\\').len();
                Some(format!("\"{word}{}\"", "\\".repeat(ends)))
            }
        }
    }
}

/// The line that gives `request` to the job of `spec`: `raul profile stage --profile Main`. None when a value cannot be
/// written for `shell`; the caller then says the command and leaves the value to the reader.
///
/// # Errors
///
/// As [`cli_arguments`].
pub fn command_line(
    spec: &JobSpec,
    request: &serde_json::Value,
    shell: Shell,
) -> Result<Option<String>, ArgError> {
    let words = cli_arguments(spec, request)?;
    let quoted: Option<Vec<String>> = words.iter().map(|word| shell.word(word)).collect();
    Ok(quoted.map(|mut words| {
        words.insert(0, format!("raul {}", spec.command()));
        words.join(" ")
    }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::spec::fixtures::demo_spec;

    fn both(word: &str) -> [Option<String>; 2] {
        [Shell::Posix, Shell::Windows].map(|shell| shell.word(word))
    }

    #[test]
    fn a_plain_word_stands_as_it_is() {
        for word in ["Main", "a-b_c.esm", "/home/me/x", "--profile", "3"] {
            assert_eq!(both(word), [Some(word.to_owned()), Some(word.to_owned())]);
        }
        assert_eq!(Shell::Windows.word("C:\\Mods").as_deref(), Some("C:\\Mods"));
        assert_eq!(Shell::Posix.word("C:\\Mods").as_deref(), Some("'C:\\Mods'"));
    }

    #[test]
    fn a_word_that_a_shell_would_read_otherwise_is_quoted() {
        for (word, posix, windows) in [
            ("My Profile", "'My Profile'", "\"My Profile\""),
            ("", "''", "\"\""),
            ("Raul's", "'Raul'\\''s'", "\"Raul's\""),
            ("a;b&c|d>e", "'a;b&c|d>e'", "\"a;b&c|d>e\""),
            ("~/x", "'~/x'", "\"~/x\""),
            ("=x", "'=x'", "=x"),
            ("Ünder", "'Ünder'", "\"Ünder\""),
            ("C:\\My Mods\\", "'C:\\My Mods\\'", "\"C:\\My Mods\\\\\""),
        ] {
            assert_eq!(
                both(word),
                [Some(posix.to_owned()), Some(windows.to_owned())],
                "{word}"
            );
        }
    }

    #[test]
    fn a_word_that_no_quotes_make_safe_is_not_written() {
        for word in ["a\nb", "a\u{1b}[2J", "\r"] {
            assert_eq!(both(word), [None, None], "{word:?}");
        }
        for word in ["$HOME", "a`b", "%PATH% x", "say \"hi\"", "“x”"] {
            assert_eq!(Shell::Windows.word(word), None, "{word}");
            assert_eq!(Shell::Posix.word(word), Some(format!("'{word}'")), "{word}");
        }
    }

    #[test]
    fn a_request_becomes_a_line_with_its_options_and_their_values() {
        let spec = demo_spec();
        let line = |request, shell| command_line(&spec, &request, shell).unwrap();
        assert_eq!(
            line(
                json!({"name": "My Name", "dry_run": true, "folders": ["a", "b c"]}),
                Shell::Posix
            )
            .as_deref(),
            Some("raul demo run --dry-run --folders a --folders 'b c' --name 'My Name'")
        );
        assert_eq!(
            line(json!({"name": "My Name"}), Shell::Windows).as_deref(),
            Some("raul demo run --name \"My Name\"")
        );
        assert_eq!(
            line(json!({}), Shell::here()).as_deref(),
            Some("raul demo run")
        );
        assert_eq!(line(json!({"name": "a\nb"}), Shell::Posix), None);
        assert!(command_line(&spec, &json!([]), Shell::Posix).is_err());
    }

    #[test]
    fn a_shell_reads_the_words_back_as_they_were() {
        let words = [
            "Raul's list",
            "$HOME",
            "a`b",
            "50%",
            "say \"hi\"",
            "x; echo no",
            "\\",
            "*",
        ];
        let line = words.map(|word| Shell::Posix.word(word).unwrap()).join(" ");
        assert_eq!(unquoted(&line), words);
    }

    /// The words of `line` by the rules of POSIX for single quotes and a backslash.
    fn unquoted(line: &str) -> Vec<String> {
        let mut words = vec![String::new()];
        let mut chars = line.chars();
        let mut quoted = false;
        while let Some(c) = chars.next() {
            let word = words.last_mut().unwrap();
            match c {
                '\'' => quoted = !quoted,
                '\\' if !quoted => word.extend(chars.next()),
                ' ' if !quoted => words.push(String::new()),
                other => word.push(other),
            }
        }
        words
    }
}
