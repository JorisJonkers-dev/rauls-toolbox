// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask tally <command> …`: the commands of the feature catalogue tool, run in this
//! process through the `tally` library. `tally` is no program of its own any more.
//!
//! The words after `tally` go to `tally::cli::run` unchanged, so the commands, options, output
//! and exit codes (0 ok, 1 findings, 2 error or usage) are those of the old program.

use std::process::ExitCode;

use clap::Args;

/// The words for tally: `check`, `report`, `refs`, `ingest`, `ids`, `doc`, `help`.
#[derive(Debug, Args)]
#[command(disable_help_flag = true)]
pub struct TallyArgs {
    /// A tally command and its options; `cargo xtask tally help` lists them.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    words: Vec<String>,
}

/// Runs tally and returns its own exit code.
pub fn run(args: &TallyArgs) -> ExitCode {
    let code = tally::cli::run(&args.words, &mut std::io::stdout(), &mut std::io::stderr());
    ExitCode::from(u8::try_from(code).unwrap_or(2))
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Debug, Parser)]
    struct Wrapper {
        #[command(flatten)]
        tally: TallyArgs,
    }

    #[test]
    fn every_word_after_tally_reaches_the_library_unchanged() {
        let parsed =
            Wrapper::try_parse_from(["x", "report", "--depth", "1", "--format", "md", "-h"])
                .unwrap();
        assert_eq!(
            parsed.tally.words,
            ["report", "--depth", "1", "--format", "md", "-h"]
        );
    }

    #[test]
    fn a_leading_option_is_a_word_too() {
        let parsed = Wrapper::try_parse_from(["x", "--version"]).unwrap();
        assert_eq!(parsed.tally.words, ["--version"]);
    }

    #[test]
    fn the_library_answers_help_with_exit_0() {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(tally::cli::run(&["help".into()], &mut out, &mut err), 0);
        assert!(String::from_utf8_lossy(&out).contains("check"));
    }
}
