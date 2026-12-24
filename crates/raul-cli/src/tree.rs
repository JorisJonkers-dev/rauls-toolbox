// SPDX-License-Identifier: GPL-3.0-only

//! The command tree, built at run time from the specs of the registry with clap's builder, and the way back from
//! what clap parsed to the raw arguments of a job. Pure: nothing here reads or writes.

use std::collections::BTreeSet;
use std::sync::Arc;

use clap::builder::PossibleValuesParser;
use clap::{Arg, ArgAction, ArgMatches, Command};
use raul_job::{Face, Job, JobSpec, ParamKind, ParamSpec, RawArgs, Registry, ToolSet};

/// The words of commands that are not jobs.
pub const OWN_COMMANDS: [&str; 3] = ["mcp", "play", "schema"];

/// What a person sees after `--json` in the help.
const JSON_HELP: &str = "Print the outcome as JSON instead of text.";

/// The option of every command that says how much of the run log also goes to standard error. The command line only
/// checks the word: the program that starts the log reads it before anything else runs.
pub const LOG_LEVEL: &str = "log-level";

/// The levels of [`LOG_LEVEL`], from nothing to everything.
pub const LOG_LEVELS: [&str; 6] = ["off", "error", "warn", "info", "debug", "trace"];

/// What a person sees after `--dry-run` in the help of a job that changes things.
const DRY_RUN_HELP: &str = "Print what would change and change nothing.";

/// What a person sees after `--yes` in the help of a job that changes things.
const YES_HELP: &str = "Do it without asking first.";

fn value_name(kind: &ParamKind) -> &'static str {
    match kind {
        ParamKind::Text => "TEXT",
        ParamKind::Path => "PATH",
        ParamKind::Integer => "N",
        ParamKind::Number => "NUMBER",
        ParamKind::Choice(_) => "WORD",
        ParamKind::Switch => "",
    }
}

fn arg_of(param: &ParamSpec) -> Arg {
    let arg = Arg::new(param.name.clone()).help(param.help.clone());
    if param.kind == ParamKind::Switch {
        return arg.long(param.long.clone()).action(ArgAction::SetTrue);
    }
    let arg = match param.place {
        // A value that starts with a hyphen comes after `--`, so that a misspelt option is not taken for a value.
        Some(place) => arg
            .index(place)
            .value_name(param.long.to_uppercase())
            .allow_negative_numbers(matches!(param.kind, ParamKind::Integer | ParamKind::Number)),
        None => arg
            .long(param.long.clone())
            .value_name(value_name(&param.kind))
            .allow_hyphen_values(true),
    };
    let arg = if param.place.is_some() && param.repeated {
        arg.num_args(1..)
    } else {
        arg.num_args(1)
    };
    let arg = arg.required(param.required).action(if param.repeated {
        ArgAction::Append
    } else {
        ArgAction::Set
    });
    match &param.kind {
        ParamKind::Choice(words) => arg.value_parser(PossibleValuesParser::new(words.clone())),
        _ => arg,
    }
}

fn leaf(word: &str, job: &dyn Job) -> Command {
    let spec = job.spec();
    let mut command = Command::new(word.to_owned())
        .about(spec.summary.clone())
        .long_about(format!("{}\n\n{}", spec.summary, spec.help))
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help(JSON_HELP),
        );
    if job.plans() {
        command = command
            .arg(
                Arg::new("dry-run")
                    .long("dry-run")
                    .action(ArgAction::SetTrue)
                    .conflicts_with("yes")
                    .help(DRY_RUN_HELP),
            )
            .arg(
                Arg::new("yes")
                    .long("yes")
                    .action(ArgAction::SetTrue)
                    .help(YES_HELP),
            );
    }
    for param in spec.params_for(Face::Cli) {
        command = command.arg(arg_of(param));
    }
    command
}

/// The subcommands below `prefix`, sorted by word.
fn children(registry: &Registry, prefix: &[String]) -> Vec<Command> {
    let jobs: Vec<&Arc<dyn Job>> = registry
        .visible(Face::Cli, ToolSet::Player)
        .filter(|job| {
            let path = &job.spec().path;
            path.len() > prefix.len() && path.starts_with(prefix)
        })
        .collect();
    let words: BTreeSet<&String> = jobs
        .iter()
        .map(|job| &job.spec().path[prefix.len()])
        .collect();
    words
        .into_iter()
        .map(|word| {
            let mut path = prefix.to_vec();
            path.push(word.clone());
            let below = children(registry, &path);
            if let Some(job) = jobs.iter().find(|job| job.spec().path == path) {
                let command = leaf(word, job.as_ref());
                if below.is_empty() {
                    return command;
                }
                // A job that is also a group. Its options belong to it alone: before the word of a command below it
                // they are an error, or they would be lost without a word.
                return command
                    .subcommand_negates_reqs(true)
                    .args_conflicts_with_subcommands(true)
                    .subcommands(below);
            }
            let about = registry
                .groups()
                .iter()
                .find(|(group, _)| *group == path)
                .map(|(_, summary)| summary.clone())
                .or_else(|| {
                    // The group is a job that the command line does not show.
                    let job = registry.by_path(&path)?;
                    Some(job.spec().summary.clone())
                })
                .unwrap_or_default();
            Command::new(word.clone())
                .about(about)
                .subcommand_required(true)
                .arg_required_else_help(true)
                .subcommands(below)
        })
        .collect()
}

/// The tool sets `raul mcp --tools` may name: the player's, and every other set that has a job.
#[must_use]
pub fn tool_sets(registry: &Registry) -> Vec<ToolSet> {
    let mut sets = vec![ToolSet::Player];
    if registry.specs().any(|spec| spec.tool_set == ToolSet::Lab) {
        sets.push(ToolSet::Lab);
    }
    sets
}

/// The whole command tree of `raul`: the commands that are not jobs, then a command for each job the command line
/// shows, grouped by path.
///
/// # Errors
///
/// Fails when the first word of a job is also the word of a command that is not a job.
pub fn command_tree(registry: &Registry) -> Result<Command, String> {
    let jobs = children(registry, &[]);
    if let Some(clash) = jobs
        .iter()
        .find(|command| OWN_COMMANDS.contains(&command.get_name()))
    {
        return Err(format!(
            "`{}` is the word of a command and of a job",
            clash.get_name()
        ));
    }
    let sets: Vec<&'static str> = tool_sets(registry).into_iter().map(ToolSet::word).collect();
    let own = vec![
        Command::new("play").about("Start the game.").arg(
            Arg::new("profile")
                .long("profile")
                .num_args(1)
                .help("The profile to play. Without it, the profile played last."),
        ),
        Command::new("schema")
            .about("Print the JSON Schemas of every job's request and outcome, or of one job.")
            .arg(
                Arg::new("job")
                    .help("The name of one job, such as game_find. Without it, every job."),
            ),
        Command::new("mcp")
            .about("Run the tool server on standard input and output.")
            .arg(
                Arg::new("tools")
                    .long("tools")
                    .num_args(1)
                    .value_parser(PossibleValuesParser::new(sets))
                    .default_value("player")
                    .help("Which set of tools to serve. The player's set reads and plans only."),
            ),
    ];
    let mut all: Vec<Command> = own.into_iter().chain(jobs).collect();
    all.sort_by(|a, b| a.get_name().cmp(b.get_name()));
    Ok(Command::new("raul")
        .version(env!("CARGO_PKG_VERSION"))
        .about(
            "Raul: mod manager and launcher for Fallout: New Vegas. Unofficial and unaffiliated.",
        )
        .arg(
            Arg::new(LOG_LEVEL)
                .long(LOG_LEVEL)
                .global(true)
                .num_args(1)
                .value_name("LEVEL")
                .value_parser(PossibleValuesParser::new(LOG_LEVELS))
                .help("How much of the run log to show on standard error. The default is warn."),
        )
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommands(all))
}

/// The command path and the matches of the innermost subcommand.
#[must_use]
pub fn innermost(matches: &ArgMatches) -> (Vec<String>, &ArgMatches) {
    let mut path = Vec::new();
    let mut current = matches;
    while let Some((word, inner)) = current.subcommand() {
        path.push(word.to_owned());
        current = inner;
    }
    (path, current)
}

/// The raw arguments of a job that clap parsed: every parameter the command line shows and was given.
#[must_use]
pub fn raw_args(spec: &JobSpec, matches: &ArgMatches) -> RawArgs {
    let mut raw = RawArgs::new();
    for param in spec.params_for(Face::Cli) {
        if param.kind == ParamKind::Switch {
            if matches.get_flag(&param.name) {
                raw.insert(param.name.clone(), vec!["true".to_owned()]);
            }
        } else if let Some(values) = matches.get_many::<String>(&param.name) {
            raw.insert(param.name.clone(), values.cloned().collect());
        }
    }
    raw
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use raul_job::{Entry, Job, Verdict};

    use super::*;
    use crate::fixtures::{Out, Req, job, registry};

    fn help_of(command: &mut Command) -> String {
        command.render_help().to_string()
    }

    #[test]
    fn the_tree_has_the_own_commands_and_the_jobs_sorted_with_their_groups() {
        let tree = command_tree(&registry()).unwrap();
        let top: Vec<&str> = tree.get_subcommands().map(Command::get_name).collect();
        assert_eq!(top, ["mcp", "play", "schema", "tool", "top"]);
        let tool = tree.find_subcommand("tool").unwrap();
        assert_eq!(tool.get_about().unwrap().to_string(), "The tools.");
        let inner: Vec<&str> = tool.get_subcommands().map(Command::get_name).collect();
        assert_eq!(inner, ["list", "run"]);
        let run = tool.find_subcommand("run").unwrap();
        assert_eq!(run.get_about().unwrap().to_string(), "Does it.");
    }

    #[test]
    fn a_leaf_has_an_option_per_parameter_and_json() {
        let tree = command_tree(&registry()).unwrap();
        let mut run = tree.find_subcommand("top").unwrap().clone();
        let help = help_of(&mut run);
        for text in [
            "--name <TEXT>",
            "--count <N>",
            "--dry-run",
            "--folders <PATH>",
            "--mode <WORD>",
            "--json",
            "The name.",
            "How many.",
        ] {
            assert!(help.contains(text), "{text} in:\n{help}");
        }
        assert!(run.get_arguments().any(|arg| arg.get_id() == "json"));
        let mode = run
            .get_arguments()
            .find(|arg| arg.get_id() == "mode")
            .unwrap();
        let words: Vec<String> = mode
            .get_possible_values()
            .iter()
            .map(|value| value.get_name().to_owned())
            .collect();
        assert_eq!(words, ["fast", "slow"]);
    }

    #[test]
    fn the_long_help_has_the_summary_and_the_help_of_the_spec() {
        let tree = command_tree(&registry()).unwrap();
        let top = tree.find_subcommand("top").unwrap();
        assert_eq!(
            top.get_long_about().unwrap().to_string(),
            "Does it.\n\nDoes it for real."
        );
    }

    #[test]
    fn the_command_line_shows_player_jobs_that_have_the_cli_face_only() {
        let hidden = JobSpec::of::<Req, Out>(&["hidden"], "S.", "H.", "p")
            .faces(raul_job::Faces::only(Face::Mcp))
            .finish()
            .unwrap();
        let lab = JobSpec::of::<Req, Out>(&["lab"], "S.", "H.", "p")
            .tool_set(ToolSet::Lab)
            .finish()
            .unwrap();
        let make = |spec: JobSpec| -> Arc<dyn Job> {
            Arc::new(Entry::new(
                spec,
                |_r: Req, _p, _c| {
                    nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { n: 0 })
                },
                |_| String::new(),
                |_| Verdict::Clean,
            ))
        };
        let registry = Registry::new(
            vec![make(hidden), make(lab), job(&["shown"], false)],
            vec![],
        )
        .unwrap();
        let tree = command_tree(&registry).unwrap();
        let top: Vec<&str> = tree.get_subcommands().map(Command::get_name).collect();
        assert_eq!(top, ["mcp", "play", "schema", "shown"]);
        assert_eq!(tool_sets(&registry), [ToolSet::Player, ToolSet::Lab]);
        assert_eq!(tool_sets(&self::registry()), [ToolSet::Player]);
    }

    #[test]
    fn the_tools_option_offers_only_the_sets_that_exist() {
        let tree = command_tree(&registry()).unwrap();
        let mcp = tree.find_subcommand("mcp").unwrap();
        let tools = mcp
            .get_arguments()
            .find(|arg| arg.get_id() == "tools")
            .unwrap();
        let words: Vec<String> = tools
            .get_possible_values()
            .iter()
            .map(|value| value.get_name().to_owned())
            .collect();
        assert_eq!(words, ["player"]);
    }

    #[test]
    fn a_job_whose_word_is_a_commands_word_is_refused() {
        let registry = Registry::new(vec![job(&["play"], false)], vec![]).unwrap();
        let error = command_tree(&registry).unwrap_err();
        assert_eq!(error, "`play` is the word of a command and of a job");
    }

    #[test]
    fn a_job_that_is_also_a_group_runs_by_itself_and_by_the_commands_below_it() {
        let registry = Registry::new(
            vec![job(&["sort"], false), job(&["sort", "check"], false)],
            vec![],
        )
        .unwrap();
        let tree = command_tree(&registry).unwrap();
        tree.clone().debug_assert();
        let sort = tree.find_subcommand("sort").unwrap();
        assert_eq!(sort.get_about().unwrap().to_string(), "Does it.");
        let path = |line: &[&str]| {
            let matches = tree.clone().try_get_matches_from(line).unwrap();
            let (path, inner) = innermost(&matches);
            (path, inner.get_flag("json"))
        };
        let words = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
        assert_eq!(path(&["raul", "sort", "--json"]), (words(&["sort"]), true));
        assert_eq!(
            path(&["raul", "sort", "check", "--json"]),
            (words(&["sort", "check"]), true)
        );
        // The option of the job is not lost on the way to the command below it.
        assert!(
            tree.clone()
                .try_get_matches_from(["raul", "sort", "--json", "check"])
                .is_err()
        );
        assert!(tree.try_get_matches_from(["raul", "sort", "nope"]).is_err());
    }

    #[test]
    fn a_group_that_is_a_job_of_another_face_only_has_the_summary_of_the_job() {
        let hidden = JobSpec::of::<Req, Out>(&["sort"], "Sorts it.", "H.", "p")
            .faces(raul_job::Faces::only(Face::Window))
            .finish()
            .unwrap();
        let hidden: Arc<dyn Job> = Arc::new(Entry::new(
            hidden,
            |_r: Req, _p, _c| {
                nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { n: 0 })
            },
            |_| String::new(),
            |_| Verdict::Clean,
        ));
        let registry = Registry::new(vec![hidden, job(&["sort", "check"], false)], vec![]).unwrap();
        let tree = command_tree(&registry).unwrap();
        let sort = tree.find_subcommand("sort").unwrap();
        assert_eq!(sort.get_about().unwrap().to_string(), "Sorts it.");
        assert!(sort.is_subcommand_required_set());
    }

    #[test]
    fn a_parameter_with_a_place_is_read_by_its_place_and_shown_by_its_name() {
        let registry = Registry::new(vec![crate::fixtures::placed()], vec![]).unwrap();
        let tree = command_tree(&registry).unwrap();
        tree.clone().debug_assert();
        let mut order = tree.find_subcommand("order").unwrap().clone();
        let usage = order.render_usage().to_string();
        assert!(usage.contains("<TO> [MODS]..."), "{usage}");
        let spec = registry.by_path(&["order"]).unwrap().spec();
        let read = |line: &[&str]| {
            let matches = tree.clone().try_get_matches_from(line)?;
            let (_, inner) = innermost(&matches);
            Ok::<RawArgs, clap::Error>(raw_args(spec, inner))
        };
        let raw = read(&["raul", "order", "-3", "A Mod", "b", "--json"]).unwrap();
        assert_eq!(raw["to"], ["-3"]);
        assert_eq!(raw["mods"], ["A Mod", "b"]);
        let raw = read(&["raul", "order", "3", "--", "--odd", "-x"]).unwrap();
        assert_eq!(raw["mods"], ["--odd", "-x"]);
        assert!(!read(&["raul", "order", "3"]).unwrap().contains_key("mods"));
        assert!(read(&["raul", "order"]).is_err(), "a place that is needed");
        assert!(
            read(&["raul", "order", "3", "--jsno"]).is_err(),
            "a misspelt option is not a mod"
        );
    }

    #[test]
    fn the_log_level_goes_before_or_after_the_command_and_is_one_of_the_words() {
        let tree = command_tree(&registry()).unwrap();
        let level = |line: &[&str]| {
            let matches = tree.clone().try_get_matches_from(line).ok()?;
            innermost(&matches).1.get_one::<String>(LOG_LEVEL).cloned()
        };
        assert_eq!(
            level(&["raul", "--log-level", "info", "schema"]).as_deref(),
            Some("info")
        );
        assert_eq!(
            level(&["raul", "schema", "--log-level=off"]).as_deref(),
            Some("off")
        );
        assert_eq!(level(&["raul", "schema"]), None);
        assert_eq!(level(&["raul", "schema", "--log-level", "loud"]), None);
    }

    #[test]
    fn the_tree_is_consistent() {
        command_tree(&registry()).unwrap().debug_assert();
    }

    #[test]
    fn the_matches_become_raw_arguments_and_the_innermost_command() {
        let tree = command_tree(&registry()).unwrap();
        let matches = tree
            .try_get_matches_from([
                "raul",
                "tool",
                "run",
                "--name",
                "x",
                "--count",
                "3",
                "--dry-run",
                "--folders",
                "a",
                "--folders",
                "-b",
                "--json",
            ])
            .unwrap();
        let (path, inner) = innermost(&matches);
        assert_eq!(path, ["tool", "run"]);
        let registry = registry();
        let spec = registry.by_path(&path).unwrap().spec();
        let raw = raw_args(spec, inner);
        assert_eq!(raw["name"], ["x"]);
        assert_eq!(raw["count"], ["3"]);
        assert_eq!(raw["dry_run"], ["true"]);
        assert_eq!(raw["folders"], ["a", "-b"]);
        assert!(!raw.contains_key("mode"));
        assert!(inner.get_flag("json"));
    }
}
