// SPDX-License-Identifier: GPL-3.0-only

//! The `lab` command line.
//!
//! Each subcommand is one request of `nvdev-lab`. This crate parses arguments and prints
//! results; it holds no lab logic.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::fmt::Write as _;
use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use nvdev_lab::policy::Destination;
use nvdev_lab::request::{FixtureGenerate, Reply, Request};
use nvdev_lab::{Lab, LabConfig};

/// The development lab: checks for developers and their agents.
#[derive(Debug, Parser)]
#[command(name = "lab", version, about, long_about = None)]
pub struct Cli {
    /// Print the result as JSON.
    #[arg(long, global = true)]
    pub json: bool,
    /// The folder of the lab store. It must be outside every git repository.
    /// Default: the variable `RAUL_LAB_STORE`, then `$XDG_STATE_HOME/raul-lab`.
    #[arg(long, global = true, value_name = "DIR")]
    pub store: Option<PathBuf>,
    /// The engine program to drive. Default: the variable `RAUL_LAB_ENGINE`.
    #[arg(long, global = true, value_name = "FILE")]
    pub engine: Option<PathBuf>,
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// The subcommands of `lab`.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Report the state of the lab.
    Status,
    /// Work with stored runs.
    Runs {
        /// What to do with runs.
        #[command(subcommand)]
        command: RunsCommand,
    },
    /// Work with synthetic fixtures.
    Fixture {
        /// What to do with fixtures.
        #[command(subcommand)]
        command: FixtureCommand,
    },
    /// Work with the engine program.
    Engine {
        /// What to do with the engine.
        #[command(subcommand)]
        command: EngineCommand,
    },
}

/// The subcommands of `lab runs`.
#[derive(Debug, Subcommand)]
pub enum RunsCommand {
    /// List the stored runs, oldest first.
    List,
}

/// The subcommands of `lab fixture`.
#[derive(Debug, Subcommand)]
pub enum FixtureCommand {
    /// Write a synthetic plugin file with made-up content into the lab store.
    Generate {
        /// The name of the fixture: lower-case letters, digits, `-` and `_`.
        name: String,
        /// A made-up master file name ending in `.esm` or `.esp`. May be given several times.
        #[arg(long = "master", value_name = "FILE")]
        masters: Vec<String>,
        /// Mark the plugin as a master file.
        #[arg(long)]
        master_flag: bool,
        /// The record count the header claims.
        #[arg(long = "records", value_name = "N", default_value_t = 0)]
        record_count: u32,
    },
}

/// The subcommands of `lab engine`.
#[derive(Debug, Subcommand)]
pub enum EngineCommand {
    /// Ask the engine program to describe itself and compare its verbs with the protocol.
    Check,
}

impl Command {
    /// The lab request this subcommand stands for.
    #[must_use]
    pub fn request(&self) -> Request {
        match self {
            Self::Status => Request::Status,
            Self::Runs {
                command: RunsCommand::List,
            } => Request::RunsList,
            Self::Fixture {
                command:
                    FixtureCommand::Generate {
                        name,
                        masters,
                        master_flag,
                        record_count,
                    },
            } => Request::FixtureGenerate(FixtureGenerate {
                name: name.clone(),
                masters: masters.clone(),
                master_flag: *master_flag,
                record_count: *record_count,
            }),
            Self::Engine {
                command: EngineCommand::Check,
            } => Request::EngineCheck,
        }
    }
}

/// Builds the lab configuration from the command line and the environment.
///
/// `env` looks up an environment variable.
///
/// # Errors
///
/// Returns an error when no store folder is named and the environment gives none.
pub fn config(cli: &Cli, env: impl Fn(&str) -> Option<OsString>) -> Result<LabConfig> {
    Ok(LabConfig::from_settings(
        cli.store.clone(),
        cli.engine.clone(),
        env,
    )?)
}

/// Runs the subcommand of `cli` on `lab` and returns what to print.
///
/// # Errors
///
/// Returns an error when the lab refuses the request.
pub fn run(cli: &Cli, lab: &Lab) -> Result<String> {
    let reply = lab
        .handle(&cli.command.request())?
        .release(Destination::LocalSession)?;
    if cli.json {
        Ok(serde_json::to_string_pretty(&reply)?)
    } else {
        Ok(plain(&reply))
    }
}

/// The reply as a few plain lines.
fn plain(reply: &Reply) -> String {
    let mut out = String::new();
    // Writing to a `String` cannot fail.
    let _ = match reply {
        Reply::Status(status) => write!(
            out,
            "lab {}\nengine protocol: {}\nruns: {}\nengine configured: {}\ngame data configured: {}\nrequests: {}",
            status.lab_version,
            status.engine_protocol,
            status.runs,
            yes_no(status.engine_configured),
            yes_no(status.game_data_configured),
            status.requests.join(", ")
        ),
        Reply::RunsList(list) if list.runs.is_empty() => write!(out, "no runs"),
        Reply::RunsList(list) => {
            let lines: Vec<String> = list
                .runs
                .iter()
                .map(|run| format!("{}  {:<11}  {}", run.run_id, verdict(run.verdict), run.kind))
                .collect();
            write!(out, "{}", lines.join("\n"))
        }
        Reply::Fixture(fixture) => write!(
            out,
            "{}: {}\nrun: {}\n{} bytes, {} records, master file: {}\nmasters: {}",
            verdict(fixture.verdict),
            fixture.handle,
            fixture.run_id,
            fixture.bytes,
            fixture.record_count,
            yes_no(fixture.is_master),
            if fixture.masters.is_empty() {
                "none".to_owned()
            } else {
                fixture.masters.join(", ")
            }
        ),
        Reply::EngineCheck(check) => write!(
            out,
            "{}\nrun: {}\nverbs: {}\nmissing verbs: {}\nother lines: {}\nexit code: {}",
            verdict(check.verdict),
            check.run_id,
            list_or_none(&check.verbs),
            list_or_none(&check.missing_verbs),
            check.unknown_lines,
            check
                .exit_code
                .map_or_else(|| "none".to_owned(), |code| code.to_string())
        ),
    };
    out
}

fn list_or_none(words: &[String]) -> String {
    if words.is_empty() {
        "none".to_owned()
    } else {
        words.join(", ")
    }
}

const fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

const fn verdict(verdict: nvdev_lab::request::Verdict) -> &'static str {
    use nvdev_lab::request::Verdict;
    match verdict {
        Verdict::Running => "running",
        Verdict::Pass => "pass",
        Verdict::Fail => "fail",
        Verdict::Unavailable => "unavailable",
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    use nvdev_lab::request::RequestKind;

    use super::*;

    /// A fixed time: 2026-12-13 00:00:00 UTC.
    const NOW: u64 = 1_797_120_000;

    /// One command line per request of the lab.
    const TWINS: [(&[&str], RequestKind); 4] = [
        (&["lab", "status"], RequestKind::Status),
        (&["lab", "runs", "list"], RequestKind::RunsList),
        (
            &["lab", "fixture", "generate", "made-up"],
            RequestKind::FixtureGenerate,
        ),
        (&["lab", "engine", "check"], RequestKind::EngineCheck),
    ];

    fn lab() -> (tempfile::TempDir, Lab) {
        let dir = tempfile::tempdir().unwrap();
        let mut config = LabConfig::new(dir.path().join("store"));
        config.clock = || NOW;
        (dir, Lab::open(config).unwrap())
    }

    fn output(lab: &Lab, args: &[&str]) -> String {
        run(&Cli::try_parse_from(args).unwrap(), lab).unwrap()
    }

    #[test]
    fn the_command_definition_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn every_request_of_the_lab_has_a_subcommand() {
        let kinds: Vec<_> = TWINS
            .iter()
            .map(|(args, _)| Cli::try_parse_from(*args).unwrap().command.request().kind())
            .collect();
        assert_eq!(kinds, TWINS.map(|(_, kind)| kind));
        assert_eq!(kinds, RequestKind::ALL);
    }

    #[test]
    fn fixture_arguments_reach_the_request() {
        let cli = Cli::try_parse_from([
            "lab",
            "fixture",
            "generate",
            "made-up",
            "--master",
            "A.esm",
            "--master",
            "B.esp",
            "--master-flag",
            "--records",
            "3",
            "--json",
        ])
        .unwrap();
        assert!(cli.json);
        assert_eq!(
            cli.command.request(),
            Request::FixtureGenerate(FixtureGenerate {
                name: "made-up".to_owned(),
                masters: vec!["A.esm".to_owned(), "B.esp".to_owned()],
                master_flag: true,
                record_count: 3,
            })
        );
    }

    #[test]
    fn unknown_words_and_missing_names_are_usage_errors() {
        for args in [
            &["lab"][..],
            &["lab", "launch"],
            &["lab", "fixture", "generate"],
            &["lab", "runs"],
            &["lab", "status", "--records", "1"],
        ] {
            assert!(Cli::try_parse_from(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn the_store_comes_from_the_flag_then_the_environment() {
        let dir = tempfile::tempdir().unwrap();
        let from_env = dir.path().join("env");
        let env = |key: &str| (key == "RAUL_LAB_STORE").then(|| from_env.clone().into_os_string());
        let cli = Cli::try_parse_from(["lab", "status"]).unwrap();
        assert_eq!(config(&cli, env).unwrap().store_root, from_env);

        let flag = dir.path().join("flag");
        let cli =
            Cli::try_parse_from(["lab", "--store", flag.to_str().unwrap(), "status"]).unwrap();
        assert_eq!(config(&cli, env).unwrap().store_root, flag);

        let cli = Cli::try_parse_from(["lab", "status"]).unwrap();
        assert!(config(&cli, |_| None).is_err());
    }

    #[test]
    fn the_data_folder_is_reported_only_as_configured_or_not() {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("store").into_os_string();
        let env = |key: &str| match key {
            "RAUL_LAB_STORE" => Some(store.clone()),
            "NVENGINE_GAME_DATA" => Some(OsString::from("/made/up/game")),
            _ => None,
        };
        let cli = Cli::try_parse_from(["lab", "status", "--json"]).unwrap();
        let lab = Lab::open(config(&cli, env).unwrap()).unwrap();
        let text = run(&cli, &lab).unwrap();
        assert!(text.contains(r#""game_data_configured": true"#), "{text}");
        assert!(!text.contains("/made/up"), "{text}");
    }

    #[test]
    fn help_text() {
        let mut command = Cli::command();
        insta::assert_snapshot!("help", command.render_long_help().to_string());
        let fixture = command
            .find_subcommand_mut("fixture")
            .and_then(|fixture| fixture.find_subcommand_mut("generate"))
            .unwrap();
        insta::assert_snapshot!(
            "help_fixture_generate",
            fixture.render_long_help().to_string()
        );
    }

    #[test]
    fn json_output() {
        let (_dir, lab) = lab();
        insta::assert_snapshot!("status_json", output(&lab, &["lab", "status", "--json"]));
        insta::assert_snapshot!(
            "fixture_json",
            output(
                &lab,
                &[
                    "lab",
                    "fixture",
                    "generate",
                    "made-up",
                    "--master",
                    "Made Up.esm",
                    "--json"
                ]
            )
        );
        insta::assert_snapshot!(
            "engine_check_json",
            output(&lab, &["lab", "engine", "check", "--json"])
        );
        insta::assert_snapshot!(
            "runs_json",
            output(&lab, &["lab", "runs", "list", "--json"])
        );
    }

    #[test]
    fn plain_output() {
        let (_dir, lab) = lab();
        insta::assert_snapshot!("runs_plain_empty", output(&lab, &["lab", "runs", "list"]));
        insta::assert_snapshot!(
            "fixture_plain",
            output(&lab, &["lab", "fixture", "generate", "made-up"])
        );
        insta::assert_snapshot!(
            "engine_check_plain",
            output(&lab, &["lab", "engine", "check"])
        );
        insta::assert_snapshot!("runs_plain", output(&lab, &["lab", "runs", "list"]));
        insta::assert_snapshot!("status_plain", output(&lab, &["lab", "status"]));
    }
}
