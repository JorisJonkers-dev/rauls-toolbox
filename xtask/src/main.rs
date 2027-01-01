// SPDX-License-Identifier: GPL-3.0-only

//! The developer entry point: `cargo xtask <task>`.
//!
//! Players use `raul`; the test lab uses `lab`. Everything a developer, a git hook or CI runs
//! against the repository itself lives here, so each check has one implementation.

mod affected;
mod agent;
mod agents;
mod areas;
mod bench;
mod catalogue;
mod check;
mod claim;
mod claim_scope;
mod contracts;
mod deps;
mod dev;
mod features;
mod form_ids;
mod fuzz;
mod fuzz_replay;
mod game_data;
mod git;
mod guard;
mod hook;
mod job_texts;
mod lab;
mod ledger;
mod lint;
mod meta;
mod port_marks;
mod ported;
mod process_ban;
mod provenance_rows;
mod pull_request;
mod quarantine;
mod quoted_text;
mod release_pr;
mod roles;
mod site_data;
mod specs;
mod state_marks;
mod sync_workspace;
mod synth;
mod tally;
mod test_record;
mod test_rules;
mod ui_schema;
mod upstream;
mod workflows;

use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "cargo xtask", about, disable_version_flag = true)]
struct Cli {
    #[command(subcommand)]
    task: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Refuse game data, images off the allow-list, oversized files and unsigned commits.
    ///
    /// With no option, checks every tracked file.
    Guard(guard::GuardArgs),
    /// Format, lint and test the crates of one component; with no name, list the components.
    Check(check::CheckArgs),
    /// Check the file rules and the crate rules.
    Lint,
    /// Check the dependency rules between crate families, and that Bevy stays in the engine.
    Deps,
    /// Check that the two workspaces agree on their shared settings.
    SyncWorkspace(CheckOnly),
    /// Print the areas a change touches; with `--one`, refuse more than one.
    Areas(areas::AreasArgs),
    /// Write `.github/CODEOWNERS` from `areas.toml`; with `--check`, only compare.
    Codeowners(areas::CodeownersArgs),
    /// Refuse a committed schema or WIT file that needs a new version and has none.
    ///
    /// Compares the working tree with the merge base of `--base`. `xtask/contracts.toml` names the
    /// contracts, their open lists and their change lists; every committed schema is named there.
    /// Every difference needs a new line in the change list of its contract, with
    /// `<file name>#<place>` in backticks. Before 1.0 a change that needs a version may keep it
    /// when that line says `breaks readers`. Texts are no difference.
    ///
    /// Left to the review: a change of meaning; a unit that a description states is only seen when
    /// a known word for it (milliseconds, bytes, percent, …) is gone; whether a line of a change
    /// list is true; whether a reader in the code does what its schema says.
    Contracts(contracts::ContractsArgs),
    /// Print which crates a change can affect, as nextest filtersets and job flags.
    Affected(affected::AffectedArgs),
    /// Check that a pull request title is a conventional commit with a crate or area scope.
    Title(pull_request::TitleArgs),
    /// Check that lock files changed only in a dependency change.
    LockDiff(pull_request::LockDiffArgs),
    /// Claim a Task on GitHub, wait for the bot, and start its worktree.
    Claim(claim::ClaimArgs),
    /// Check that a pull request links a Task its author has claimed, or is a small fix
    ClaimScope(claim_scope::ClaimScopeArgs),
    /// Print `true` when a pull request is the release pull request of release-please.
    ReleasePullRequest(release_pr::ReleasePrArgs),
    /// Fetch a source into the cache outside the repository, scan it, or scan a change.
    Upstream(upstream::UpstreamArgs),
    /// Check, add to or report on the ledger of ported pieces.
    Ledger(ledger::LedgerArgs),
    /// Check behaviour specs, observation requests and the register of analysis requests.
    Specs(specs::SpecsArgs),
    /// Decide one agent tool event read from standard input; used by the hook shims.
    Hook(hook::HookArgs),
    /// Write or check the per-tool projections of `.agents/`.
    Agents(agents::AgentsArgs),
    /// Create, list or remove a worktree for an agent.
    Agent(agent::AgentArgs),
    /// Set up a fresh clone: tools, git hooks, projections.
    Dev(dev::DevArgs),
    /// Compile every fuzz target, or replay the committed seeds through them.
    Fuzz(fuzz::FuzzArgs),
    /// Run `tally check` on every feature catalogue.
    Catalogue(catalogue::CatalogueArgs),
    /// Run the game-data lane (test level T3) on this machine's own game files and write a summary.
    GameData(game_data::GameDataArgs),
    /// Write `docs/features/INDEX.md` from the feature pages; with `--check`, only compare.
    Features(features::FeaturesArgs),
    /// Write a synthetic world (fake installs, mod archives, an installer package) to try the programs on.
    Synth(synth::SynthArgs),
    /// Run a command of the development lab (`status`, `runs list`, `fixture generate`, `engine check`).
    Lab(lab::LabArgs),
    /// Write the roadmap and the releases that the site shows, from what GitHub answers.
    SiteData(site_data::SiteDataArgs),
    /// Run a command of the feature catalogue tool (`check`, `report`, `refs`, `ingest`, `ids`, `doc`).
    Tally(tally::TallyArgs),
    /// Write the job descriptions the front end is built with from `raul schema`; with `--check`, only compare.
    ///
    /// Also refuses a text that names a command which is not in that list, or an option that the command does not have.
    UiSchema(ui_schema::UiSchemaArgs),
    /// Time the conflict view and the staging plan on a large synthetic mod set.
    Bench(bench::BenchArgs),
}

/// A task that only checks.
#[derive(Debug, Args)]
struct CheckOnly {
    /// Compare and report; this task never writes.
    #[arg(long)]
    check: bool,
}

fn run(task: &Task) -> Result<()> {
    match task {
        Task::Guard(args) => guard::run(args),
        Task::Check(args) => check::run(args),
        // Both run, so that one call shows every problem.
        Task::Lint => lint::run().and(state_marks::run()),
        Task::Deps => deps::run(),
        Task::SyncWorkspace(args) => {
            if !args.check {
                bail!("only `sync-workspace --check` exists: the settings are edited by hand");
            }
            sync_workspace::run()
        }
        Task::Areas(args) => areas::run(args),
        Task::Contracts(args) => contracts::run(args),
        Task::Codeowners(args) => areas::run_codeowners(args),
        Task::Affected(args) => affected::run(args),
        Task::Title(args) => pull_request::run_title(args),
        Task::LockDiff(args) => pull_request::run_lock_diff(args),
        Task::Claim(args) => claim::run(args),
        Task::ClaimScope(args) => claim_scope::run(args),
        Task::ReleasePullRequest(args) => release_pr::run(args),
        Task::Upstream(args) => upstream::run(args),
        Task::Ledger(args) => ledger::run(args),
        Task::Specs(args) => specs::run(args),
        Task::Hook(args) => hook::run(args),
        Task::Agents(args) => agents::run(args),
        Task::Agent(args) => agent::run(args),
        Task::Dev(args) => dev::run(args),
        Task::Fuzz(args) => fuzz::run(args),
        Task::Catalogue(args) => catalogue::run(args),
        Task::GameData(args) => game_data::run(args),
        Task::Features(args) => features::run(args),
        Task::Synth(args) => synth::run(args),
        Task::Lab(_) | Task::Tally(_) => {
            unreachable!("main runs the lab and tally and returns their exit codes")
        }
        Task::SiteData(args) => site_data::run(args),
        Task::UiSchema(args) => ui_schema::run(args),
        Task::Bench(args) => bench::run(args),
    }
}

fn main() -> ExitCode {
    let task = Cli::parse().task;
    let done = match &task {
        Task::Tally(args) => Ok(tally::run(args)),
        Task::Lab(args) => lab::run(args),
        other => run(other).map(|()| ExitCode::SUCCESS),
    };
    match done {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
