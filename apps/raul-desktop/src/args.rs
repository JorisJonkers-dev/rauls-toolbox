// SPDX-License-Identifier: GPL-3.0-only

//! The arguments that `raul-desktop` answers before it looks for a screen, a lock or a log:
//! `--version` and `--help`. A smoke test on a machine without a screen asks the program what
//! it is; the window itself needs a screen and is not opened here.

use std::ffi::OsString;
use std::process::ExitCode;

/// Answers `--version` and `--help` and gives the exit code, or `None` when the window should
/// open. Only the first argument is looked at; the window takes no others.
///
/// On Windows a release build has no console (`windows_subsystem = "windows"` in `main.rs`),
/// but the standard handles are inherited from the parent process all the same: a shell that
/// redirects output, or `Start-Process -RedirectStandardOutput`, hands the program a pipe, and
/// `println!` writes into it. The subsystem only stops Windows from *allocating* a console; it
/// does not cut the handles the parent passed. Only a start from a program with no console and
/// no redirection would lose the text, and that is not how a person or a smoke test asks.
#[must_use]
pub fn early_exit(args: &[OsString]) -> Option<ExitCode> {
    let first = args.get(1).and_then(|arg| arg.to_str())?;
    match first {
        "--version" | "-V" => {
            // The label says when this is a development build, which the smoke test of a release looks for.
            println!("raul-desktop {}", raul_core::build_info::label());
            Some(ExitCode::SUCCESS)
        }
        "--help" | "-h" => {
            println!(
                "raul-desktop {}\n\
                 Usage: raul-desktop [--version | --help]\n\
                 \n\
                 Opens Raul's Toolbox in a window. Without arguments the window opens;\n\
                 in a terminal, `raul` does the same work.\n\
                 \n\
                 Options:\n\
                 \x20   --version  prints the version and exits\n\
                 \x20   --help     prints this text and exits",
                raul_jobs::VERSION
            );
            Some(ExitCode::SUCCESS)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(words: &[&str]) -> Vec<OsString> {
        std::iter::once("raul-desktop")
            .chain(words.iter().copied())
            .map(OsString::from)
            .collect()
    }

    #[test]
    fn version_and_help_are_answered() {
        for word in ["--version", "-V", "--help", "-h"] {
            assert!(early_exit(&args(&[word])).is_some(), "{word} is answered");
        }
    }

    #[test]
    fn no_argument_or_an_unknown_one_opens_the_window() {
        assert!(
            early_exit(&args(&[])).is_none(),
            "no argument opens the window"
        );
        assert!(
            early_exit(&args(&["something-else"])).is_none(),
            "an unknown argument opens the window"
        );
    }

    #[test]
    fn only_the_first_argument_is_looked_at() {
        assert!(
            early_exit(&args(&["--version", "--help"])).is_some(),
            "the first argument decides"
        );
        assert!(
            early_exit(&args(&["file.txt", "--version"])).is_none(),
            "a later --version does not answer"
        );
    }
}
