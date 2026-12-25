// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask lab <command> …`: the commands of the development lab. They are `raul lab …` of a build of `raul` with
//! the feature `lab`, which this task builds from the checkout and starts.
//!
//! The words after `lab` go to that program unchanged, so the commands, the options, the output and the exit codes are
//! its own.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, ExitCode};

use anyhow::{Context, Result};
use clap::Args;

use crate::git;

/// What cargo builds and starts: the program with the lab in it. `.agents/mcp.toml` starts the tool server the same way.
const PROGRAM: [&str; 7] = [
    "run",
    "--quiet",
    "--locked",
    "--package",
    "raul",
    "--features",
    "lab",
];

/// The words for the lab: `status`, `runs list`, `fixture generate`, `engine check`, `--help`.
#[derive(Debug, Args)]
#[command(disable_help_flag = true)]
pub struct LabArgs {
    /// A command of the lab and its options; `cargo xtask lab --help` lists them.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    words: Vec<OsString>,
}

/// The arguments of cargo that run `raul lab <words>` of the checkout at `root`.
fn cargo_words(root: &Path, words: &[OsString]) -> Vec<OsString> {
    let manifest = root.join("Cargo.toml").into_os_string();
    let before = PROGRAM.map(OsString::from).into_iter();
    before
        .chain([
            "--manifest-path".into(),
            manifest,
            "--".into(),
            "lab".into(),
        ])
        .chain(words.iter().cloned())
        .collect()
}

/// Runs the lab in the folder this task was started in, and returns its exit code.
///
/// # Errors
///
/// Fails when cargo cannot be started.
pub fn run(args: &LabArgs) -> Result<ExitCode> {
    let cargo = std::env::var_os("CARGO");
    let status = Command::new(cargo.as_deref().unwrap_or(OsStr::new("cargo")))
        .args(cargo_words(&git::root()?, &args.words))
        .status()
        .context("cannot run cargo")?;
    // Without a code a signal ended it.
    let code = status.code().and_then(|code| u8::try_from(code).ok());
    Ok(code.map_or(ExitCode::FAILURE, ExitCode::from))
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Debug, Parser)]
    struct Wrapper {
        #[command(flatten)]
        lab: LabArgs,
    }

    #[test]
    fn every_word_after_lab_reaches_the_program_unchanged() {
        for words in [
            &["fixture", "generate", "a", "--master", "A.esm", "--json"][..],
            &["--help"],
            &["status", "-h"],
            &[],
        ] {
            let line = ["x"].iter().chain(words);
            let given = Wrapper::try_parse_from(line).unwrap().lab.words;
            let made = cargo_words(Path::new("root"), &given);
            let at = made.iter().position(|word| word == "--").unwrap();
            assert_eq!(made[at + 1], "lab");
            assert_eq!(made[at + 2..], *words);
        }
    }

    #[test]
    fn the_tool_server_of_a_session_is_the_same_program() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../.agents/mcp.toml");
        let servers: toml::Value = toml::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        let lab = &servers["servers"]["lab"];
        assert_eq!(lab["command"].as_str(), Some("cargo"));
        let args: Vec<&str> = lab["args"]
            .as_array()
            .unwrap()
            .iter()
            .map(|word| word.as_str().unwrap())
            .collect();
        assert_eq!(args[..PROGRAM.len()], PROGRAM);
        assert_eq!(args[PROGRAM.len()..], ["--", "mcp", "--tools", "lab"]);
    }
}
