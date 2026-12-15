// SPDX-License-Identifier: GPL-3.0-only

//! `cargo xtask bench`: times the conflict view and the staging plan on a large synthetic mod set. The world is
//! written by code in `crates/nvdev-systest/examples/bench`, in the system temporary folder; no game file is
//! used. The medians are for comparing two runs on one machine. Nothing here tunes anything.

use std::process::Command;

use anyhow::{Context, Result, bail};
use clap::Args;

use crate::git;

/// Arguments of `cargo xtask bench`.
#[derive(Debug, Args)]
pub struct BenchArgs {
    /// A smaller world and fewer runs, to see that the benchmark works.
    #[arg(long)]
    quick: bool,
    /// How many mods the world holds.
    #[arg(long)]
    mods: Option<usize>,
    /// How many files each mod holds.
    #[arg(long)]
    files: Option<usize>,
    /// How many different paths the mods share between them.
    #[arg(long)]
    paths: Option<usize>,
    /// How many timed runs of each case; the median is printed.
    #[arg(long)]
    iterations: Option<usize>,
}

/// The words after `--` that the benchmark program takes, in a fixed order.
pub fn program_args(args: &BenchArgs) -> Vec<String> {
    let mut words = Vec::new();
    if args.quick {
        words.push("--quick".to_owned());
    }
    for (name, value) in [
        ("--mods", args.mods),
        ("--files", args.files),
        ("--paths", args.paths),
        ("--iterations", args.iterations),
    ] {
        if let Some(value) = value {
            words.push(name.to_owned());
            words.push(value.to_string());
        }
    }
    words
}

/// Runs the task.
pub fn run(args: &BenchArgs) -> Result<()> {
    if [args.mods, args.files, args.paths, args.iterations].contains(&Some(0)) {
        bail!("a size or a count of 0 measures nothing");
    }
    let root = git::root()?;
    let status = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
        .current_dir(&root)
        .args([
            "run",
            "--quiet",
            "--release",
            "-p",
            "nvdev-systest",
            "--example",
            "bench",
            "--",
        ])
        .args(program_args(args))
        .status()
        .context("cannot run cargo")?;
    if !status.success() {
        bail!("the benchmark failed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{BenchArgs, program_args};

    fn args() -> BenchArgs {
        BenchArgs {
            quick: false,
            mods: None,
            files: None,
            paths: None,
            iterations: None,
        }
    }

    #[test]
    fn no_option_gives_no_word() {
        assert_eq!(program_args(&args()), Vec::<String>::new());
    }

    #[test]
    fn every_option_is_passed_on_in_a_fixed_order() {
        let all = BenchArgs {
            quick: true,
            mods: Some(3),
            files: Some(4),
            paths: Some(5),
            iterations: Some(6),
        };
        assert_eq!(
            program_args(&all),
            [
                "--quick",
                "--mods",
                "3",
                "--files",
                "4",
                "--paths",
                "5",
                "--iterations",
                "6"
            ]
        );
    }

    #[test]
    fn a_size_of_zero_is_refused() {
        let zero = BenchArgs {
            mods: Some(0),
            ..args()
        };
        assert!(super::run(&zero).is_err());
    }
}
