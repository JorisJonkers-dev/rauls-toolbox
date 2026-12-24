// SPDX-License-Identifier: GPL-3.0-only

//! The command line of Raul.
//!
//! The command tree is built at run time from the job registry with clap's builder ([`tree`]). Parsing, printing and
//! the exit code are pure functions of `raul-job`; this crate puts clap and the standard streams around them.
//! `play` is not a job yet: it parses and answers that it is not available. A job that changes things has a plan and
//! an apply; the command line runs both, and with `--dry-run` prints the plan only.

#![forbid(unsafe_code)]

mod tree;

#[cfg(test)]
mod fixtures;

use std::ffi::OsString;
use std::io::Write;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Part, ProgressSink};
use raul_job::{ExitCode, Format, Phase, Registry, ToolSet, render, request_from_args, run_phase};

pub use tree::{OWN_COMMANDS, command_tree, tool_sets};

/// Writes `text` and ignores a closed stream: there is nobody left to tell.
fn put(stream: &mut dyn Write, text: &str) {
    let _ = stream.write_all(text.as_bytes());
}

fn usage(err: &mut dyn Write, text: &str) -> u8 {
    put(err, &format!("raul: {text}\n"));
    ExitCode::Usage.code()
}

/// `raul schema [job]`.
fn schema(registry: &Registry, job: Option<&str>, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let mut document = registry.schema_document();
    if let Some(name) = job {
        let found = document["jobs"]
            .as_array()
            .and_then(|jobs| jobs.iter().find(|entry| entry["name"] == name))
            .cloned();
        let Some(found) = found else {
            return usage(err, &format!("schema: no job named `{name}`"));
        };
        document = found;
    } else {
        document["run_event"] = raul_jobs::run_event_schema();
    }
    put(
        out,
        &format!(
            "{}\n",
            serde_json::to_string_pretty(&document).unwrap_or_default()
        ),
    );
    ExitCode::Ok.code()
}

/// Runs the tool server of the set `word` names. Returns the exit code when it ends.
fn mcp(registry: &Registry, word: &str, err: &mut dyn Write) -> u8 {
    let Some(set) = ToolSet::from_word(word) else {
        return usage(err, &format!("mcp: no tool set `{word}`"));
    };
    match raul_mcp::serve_stdio(Arc::new(registry.clone()), set) {
        Ok(()) => ExitCode::Ok.code(),
        Err(error) => {
            put(err, &format!("raul mcp: {error}\n"));
            ExitCode::Failed.code()
        }
    }
}

/// Prints the parts of a result as they come. Nobody reads on when the output is closed, so the job ends then.
struct Parts<'a> {
    out: &'a mut dyn Write,
    format: Format,
    token: CancelToken,
}

impl ProgressSink for Parts<'_> {
    fn report(&mut self, _event: &Event) {}

    fn part(&mut self, part: Part<'_>) {
        let line = match self.format {
            Format::Json => part.json,
            Format::Text => part.text,
        };
        if writeln!(self.out, "{line}")
            .and_then(|()| self.out.flush())
            .is_err()
        {
            self.token.cancel();
        }
    }
}

/// Runs the job at `path` with what clap parsed.
fn run_job(
    registry: &Registry,
    path: &[String],
    matches: &clap::ArgMatches,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let Some(job) = registry.by_path(path) else {
        return usage(err, &format!("{}: not a command", path.join(" ")));
    };
    let spec = job.spec();
    let args = tree::raw_args(spec, matches);
    let request = match request_from_args(spec, raul_job::Face::Cli, &args) {
        Ok(request) => request,
        Err(error) => return usage(err, &format!("{}: {error}", spec.command())),
    };
    let format = if matches.get_flag("json") {
        Format::Json
    } else {
        Format::Text
    };
    let token = CancelToken::new();
    let phase = if job.plans() && matches.get_flag("dry-run") {
        Phase::Plan
    } else {
        Phase::Run
    };
    let mut parts = Parts {
        out: &mut *out,
        format,
        token: token.clone(),
    };
    let outcome = run_phase(job.as_ref(), phase, request, &mut parts, &token);
    let rendered = render(spec, &outcome, format);
    put(out, &rendered.stdout);
    put(err, &rendered.stderr);
    rendered.code.code()
}

/// Parses a command line and runs it against `registry`, writing to `out` and `err`. Returns the exit code.
pub fn run_to<I, T>(args: I, registry: &Registry, out: &mut dyn Write, err: &mut dyn Write) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let command = match command_tree(registry) {
        Ok(command) => command,
        Err(problem) => return usage(err, &problem),
    };
    let matches = match command.try_get_matches_from(args) {
        Ok(matches) => matches,
        Err(error) => {
            let shown = error.render().to_string();
            return if error.use_stderr() {
                put(err, &shown);
                ExitCode::Usage.code()
            } else {
                put(out, &shown);
                ExitCode::Ok.code()
            };
        }
    };
    let (path, inner) = tree::innermost(&matches);
    match path.first().map(String::as_str) {
        Some("play") => {
            put(err, "raul play: not available yet\n");
            ExitCode::Problem.code()
        }
        Some("schema") => schema(
            registry,
            inner.get_one::<String>("job").map(String::as_str),
            out,
            err,
        ),
        Some("mcp") => mcp(
            registry,
            inner
                .get_one::<String>("tools")
                .map_or("player", String::as_str),
            err,
        ),
        _ => run_job(registry, &path, inner, out, err),
    }
}

/// Runs a command line of the real program against the registry of this build, built for `env`. Returns the
/// process exit code.
pub fn run_with<I, T>(args: I, env: &raul_jobs::Env) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let registry = match raul_jobs::registry(env) {
        Ok(registry) => registry,
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "raul: {error}");
            return ExitCode::Failed.code();
        }
    };
    run_to(
        args,
        &registry,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    )
}

/// Runs a command line of the real program: the environment of this machine (its settings and its usual places for
/// the game) is read once, here. Returns the process exit code.
pub fn run<I, T>(args: I) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    run_with(args, &raul_jobs::load_env())
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use raul_job::{Entry, Job, JobSpec, Verdict, cli_arguments};
    use serde_json::{Value, json};

    use super::*;
    use crate::fixtures::{Out, Req, registry as fixture_registry};

    fn real() -> Registry {
        raul_jobs::registry(&raul_jobs::Env::default()).unwrap()
    }

    fn go(args: &[&str], registry: &Registry) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut line = vec!["raul"];
        line.extend_from_slice(args);
        let code = run_to(line, registry, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn the_top_level_help_lists_every_command_and_exits_0() {
        let (code, out, err) = go(&["--help"], &real());
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(
            out.starts_with("Raul: mod manager and launcher for Fallout: New Vegas."),
            "{out}"
        );
        for word in [
            "game",
            "mcp",
            "play",
            "schema",
            "Find and check the game's files.",
        ] {
            assert!(out.contains(word), "{word} in:\n{out}");
        }
        assert_eq!(go(&["-h"], &real()), (0, out, String::new()));
    }

    #[test]
    fn no_command_is_a_usage_error_with_the_help_on_stderr() {
        let (code, out, err) = go(&[], &real());
        assert_eq!((code, out.as_str()), (5, ""));
        assert!(err.contains("Usage: raul"), "{err}");
    }

    #[test]
    fn the_version_is_one_line() {
        let (code, out, err) = go(&["--version"], &real());
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out, format!("raul {}\n", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn game_find_help_is_generated_from_the_spec() {
        let (code, out, err) = go(&["game", "find", "--help"], &real());
        assert_eq!((code, err.as_str()), (0, ""));
        for text in [
            "Find installs of the game in the folders given.",
            "--path <PATH>",
            "A folder to look at. Repeat it for more folders.",
            "--json",
            "FalloutNV.exe",
        ] {
            assert!(out.contains(text), "{text} in:\n{out}");
        }
        let (code, group, _) = go(&["game", "--help"], &real());
        assert_eq!(code, 0);
        assert!(
            group.contains("find") && group.contains("Find and check the game's files."),
            "{group}"
        );
    }

    #[test]
    fn game_find_prints_the_install_with_its_game_and_version() {
        let temp = tempfile::tempdir().unwrap();
        let game = nvplay_testkit::InstallTree::new(temp.path().join("game")).write();
        let root = game.root.to_str().unwrap();
        let (code, out, err) = go(&["game", "find", "--path", root], &real());
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out, format!("{root}\tnew-vegas\t1.0.0.1\n"));
    }

    #[test]
    fn game_find_json_is_the_outcome() {
        let temp = tempfile::tempdir().unwrap();
        let game = nvplay_testkit::InstallTree::new(temp.path().join("game")).write();
        let root = game.root.to_str().unwrap();
        let (code, out, err) = go(
            &["game", "find", "--json", "--path", root, "--path", root],
            &real(),
        );
        assert_eq!((code, err.as_str()), (0, ""));
        let value: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["looked_at"], 2);
        assert_eq!(value["installs"].as_array().unwrap().len(), 1);
        assert_eq!(value["installs"][0]["game"], "new-vegas");
        assert_eq!(value["installs"][0]["root"], root);
    }

    #[test]
    fn a_folder_with_data_and_no_executable_exits_1_and_says_so_on_stderr() {
        let temp = tempfile::tempdir().unwrap();
        let data_only = nvplay_testkit::InstallTree::new(temp.path().join("d"))
            .without_executable()
            .write();
        let (code, out, err) = go(
            &["game", "find", "--path", data_only.root.to_str().unwrap()],
            &real(),
        );
        assert_eq!((code, out.as_str()), (1, ""));
        assert_eq!(
            err,
            "raul game find: no install found in the folders given\n"
        );
        let (code, out, err) = go(
            &[
                "game",
                "find",
                "--json",
                "--path",
                data_only.root.to_str().unwrap(),
            ],
            &real(),
        );
        assert_eq!((code, err.as_str()), (1, ""));
        assert_eq!(
            serde_json::from_str::<Value>(&out).unwrap()["installs"],
            json!([])
        );
    }

    #[test]
    fn game_find_without_a_path_looks_at_the_known_folders_and_the_usual_places() {
        use raul_jobs::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let known = nvplay_testkit::InstallTree::new(temp.path().join("known")).write();
        let home = temp.path().join("home");
        // The places build each folder as `parent.join(name)`; the test builds it the same way, so the
        // separators match on every platform.
        let usual =
            nvplay_testkit::InstallTree::new(home.join("GOG Games").join("Fallout New Vegas"))
                .write();
        let env = raul_jobs::Env {
            known_game_folders: vec![known.root.clone()],
            places: Some(Places::new(Platform::Linux, &home)),
            ..raul_jobs::Env::default()
        };
        let registry = raul_jobs::registry(&env).unwrap();
        let (code, out, err) = go(&["game", "find"], &registry);
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(
            out,
            format!(
                "{}\tnew-vegas\t1.0.0.1\n{}\tnew-vegas\t1.0.0.1\n",
                known.root.display(),
                usual.root.display()
            )
        );
        let (code, out, _) = go(&["game", "find", "--json"], &registry);
        assert_eq!(code, 0);
        let value: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["installs"][1]["store"], "gog");
        assert_eq!(value["looked_at"], 2);
    }

    #[test]
    fn a_path_given_leaves_the_known_folders_and_the_places_out() {
        use raul_jobs::{Places, Platform};
        let temp = tempfile::tempdir().unwrap();
        let known = nvplay_testkit::InstallTree::new(temp.path().join("known")).write();
        let named = nvplay_testkit::InstallTree::new(temp.path().join("named")).write();
        let env = raul_jobs::Env {
            known_game_folders: vec![known.root.clone()],
            places: Some(Places::new(Platform::Linux, temp.path())),
            ..raul_jobs::Env::default()
        };
        let registry = raul_jobs::registry(&env).unwrap();
        let (code, out, _) = go(
            &["game", "find", "--path", named.root.to_str().unwrap()],
            &registry,
        );
        assert_eq!(code, 0);
        assert_eq!(
            out,
            format!("{}\tnew-vegas\t1.0.0.1\n", named.root.display())
        );
    }

    #[test]
    fn game_find_without_a_folder_is_a_refusal_with_exit_2() {
        let (code, out, err) = go(&["game", "find"], &real());
        assert_eq!((code, out.as_str()), (2, ""));
        assert_eq!(
            err,
            "raul game find: refused: no folder to look in: give at least one path\n"
        );
        let (code, out, err) = go(&["game", "find", "--json"], &real());
        assert_eq!((code, out.as_str()), (2, ""));
        assert_eq!(
            err,
            "{\"error\":{\"kind\":\"refused\",\"summary\":\"no folder to look in: give at least one path\"}}\n"
        );
    }

    #[test]
    fn what_clap_refuses_is_a_usage_error_with_exit_5() {
        for args in [
            &["frobnicate"][..],
            &["game"],
            &["game", "find", "--nope"],
            &["game", "find", "--path"],
            &["game", "find", "--json=yes"],
            &["mcp", "--tools", "lab"],
            &["schema", "a", "b"],
        ] {
            let (code, out, err) = go(args, &real());
            assert_eq!((code, out.as_str()), (5, ""), "{args:?}");
            assert!(!err.is_empty(), "{args:?}");
        }
    }

    fn made_up_disk(names: &[&str]) -> Arc<std::sync::Mutex<Vec<String>>> {
        Arc::new(std::sync::Mutex::new(
            names.iter().map(|name| (*name).to_owned()).collect(),
        ))
    }

    #[test]
    fn a_job_that_changes_things_runs_both_phases_without_dry_run() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let (code, out, err) = go(&["files", "move", "--from", "a", "--to", "b"], &registry);
        assert_eq!((code, out.as_str(), err.as_str()), (0, "moved 1\n", ""));
        assert_eq!(*disk.lock().unwrap(), ["b"]);
    }

    #[test]
    fn dry_run_prints_the_plan_and_changes_nothing() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let line = ["files", "move", "--from", "a", "--to", "b", "--dry-run"];
        let (code, out, err) = go(&line, &registry);
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out, "files move would change:\n  move a to b\n");
        assert_eq!(*disk.lock().unwrap(), ["a"]);
        let mut json_line = line.to_vec();
        json_line.push("--json");
        let (code, out, _) = go(&json_line, &registry);
        assert_eq!(code, 0);
        let plan: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(plan["job"], "files_move");
        assert_eq!(plan["changes"], json!(["move a to b"]));
        assert_eq!(plan["token"].as_str().unwrap().len(), 64);
        assert_eq!(*disk.lock().unwrap(), ["a"]);
    }

    #[test]
    fn a_plan_that_refuses_is_a_refusal_with_dry_run_and_without() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        for extra in [&["--dry-run"][..], &[]] {
            let mut line = vec!["files", "move", "--from", "zz", "--to", "b"];
            line.extend_from_slice(extra);
            let (code, out, err) = go(&line, &registry);
            assert_eq!((code, out.as_str()), (2, ""), "{extra:?}");
            assert_eq!(err, "raul files move: refused: no file zz\n");
        }
        assert_eq!(*disk.lock().unwrap(), ["a"]);
    }

    #[test]
    fn only_a_job_with_a_plan_has_the_dry_run_of_the_command_line() {
        let disk = made_up_disk(&[]);
        let registry = crate::fixtures::changing_registry(&disk);
        let (_, help, _) = go(&["files", "move", "--help"], &registry);
        assert!(help.contains("--dry-run"), "{help}");
        assert!(
            help.contains("Print what would change and change nothing."),
            "{help}"
        );
        // `top` has a parameter of its own that is called `dry_run`: it is not the plan's.
        let (_, help, _) = go(&["top", "--help"], &registry);
        assert!(
            !help.contains("Print what would change and change nothing."),
            "{help}"
        );
        let (code, out, _) = go(&["top", "--dry-run"], &registry);
        assert_eq!((code, out.as_str()), (0, "1\n"));
    }

    #[test]
    fn play_still_says_it_is_not_available() {
        let (code, out, err) = go(&["play"], &real());
        assert_eq!((code, out.as_str()), (1, ""));
        assert_eq!(err, "raul play: not available yet\n");
        assert_eq!(go(&["play", "--profile", "Made Up"], &real()).0, 1);
    }

    #[test]
    fn schema_prints_every_job_and_the_run_events_or_one_job() {
        let (code, out, err) = go(&["schema"], &real());
        assert_eq!((code, err.as_str()), (0, ""));
        let document: Value = serde_json::from_str(&out).unwrap();
        let names: Vec<&str> = document["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|job| job["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, ["doctor", "game_find", "logs", "verify"]);
        assert_eq!(document["jobs"][1]["outcome_schema"]["type"], "object");
        assert!(document["run_event"].to_string().contains("finished"));
        let (code, out, _) = go(&["schema", "game_find"], &real());
        assert_eq!(code, 0);
        let one: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(one["path"], json!(["game", "find"]));
        assert_eq!(one["request_schema"]["type"], "object");
        let (code, out, err) = go(&["schema", "nope"], &real());
        assert_eq!((code, out.as_str()), (5, ""));
        assert_eq!(err, "raul: schema: no job named `nope`\n");
    }

    #[test]
    fn arguments_the_spec_cannot_read_are_a_usage_error_from_the_one_parser() {
        let (code, out, err) = go(&["tool", "run", "--count", "many"], &fixture_registry());
        assert_eq!((code, out.as_str()), (5, ""));
        assert_eq!(err, "raul: tool run: `count` must be a whole number\n");
        let (code, out, err) = go(
            &[
                "tool",
                "run",
                "--name",
                "x",
                "--count",
                "2",
                "--mode",
                "slow",
                "--folders",
                "-a",
            ],
            &fixture_registry(),
        );
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out, "1\n");
        assert_eq!(
            go(&["tool", "run", "--mode", "medium"], &fixture_registry()).0,
            5
        );
    }

    #[test]
    fn a_job_that_panics_exits_4_and_the_program_goes_on() {
        let spec = JobSpec::of::<Req, Out>(&["boom"], "Panics.", "Panics under test.", "p")
            .finish()
            .unwrap();
        let boom: Arc<dyn Job> = Arc::new(Entry::new(
            spec,
            |_request: Req,
             _progress,
             _cancel|
             -> nvbase_jobs::Outcome<Out, nvbase_jobs::Failure> { panic!("made up") },
            |_| String::new(),
            |_| Verdict::Clean,
        ));
        let registry = Registry::new(vec![boom], vec![]).unwrap();
        let (code, out, err) = go(&["boom"], &registry);
        assert_eq!((code, out.as_str()), (4, ""));
        assert_eq!(
            err,
            "raul boom: internal: the job stopped with an internal error\n"
        );
    }

    /// A job that goes on until it is cancelled, and gives a part each time.
    fn endless() -> Registry {
        let spec =
            JobSpec::of::<Req, Out>(&["follow"], "Goes on.", "Goes on until cancelled.", "p")
                .finish()
                .unwrap();
        let job: Arc<dyn Job> = Arc::new(Entry::new(
            spec,
            |_request: Req, progress: &mut dyn ProgressSink, cancel: &CancelToken| {
                let mut n = 0;
                while !cancel.is_cancelled() {
                    n += 1;
                    let (text, json) = (format!("part {n}"), format!("{{\"n\":{n}}}"));
                    progress.part(Part {
                        text: &text,
                        json: &json,
                    });
                }
                nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Cancelled
            },
            |_| String::new(),
            |_| Verdict::Clean,
        ));
        Registry::new(vec![job], vec![]).unwrap()
    }

    /// An output that is closed after some lines, like a pipe into `head`.
    struct Closes {
        text: String,
        lines: usize,
    }

    impl Write for Closes {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            if self.text.matches('\n').count() >= self.lines {
                return Err(std::io::ErrorKind::BrokenPipe.into());
            }
            self.text.push_str(std::str::from_utf8(bytes).unwrap());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn parts_are_printed_as_they_come_and_a_closed_output_ends_the_job() {
        for (args, printed) in [
            (&["raul", "follow"][..], "part 1\npart 2\n"),
            (&["raul", "follow", "--json"][..], "{\"n\":1}\n{\"n\":2}\n"),
        ] {
            let mut out = Closes {
                text: String::new(),
                lines: 2,
            };
            let code = run_to(args, &endless(), &mut out, &mut Vec::new());
            assert_eq!((code, out.text.as_str()), (4, printed));
        }
    }

    #[test]
    fn a_job_that_clashes_with_a_command_word_is_a_usage_error() {
        let spec = JobSpec::of::<Req, Out>(&["play"], "S.", "H.", "p")
            .finish()
            .unwrap();
        let clash: Arc<dyn Job> = Arc::new(Entry::new(
            spec,
            |_request: Req, _progress, _cancel| {
                nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { n: 0 })
            },
            |_| String::new(),
            |_| Verdict::Clean,
        ));
        let registry = Registry::new(vec![clash], vec![]).unwrap();
        let (code, _, err) = go(&["play"], &registry);
        assert_eq!(code, 5);
        assert_eq!(err, "raul: `play` is the word of a command and of a job\n");
    }

    #[test]
    fn every_job_of_the_real_registry_builds_a_consistent_command() {
        command_tree(&real()).unwrap().debug_assert();
        for spec in real().specs() {
            assert!(
                spec.params
                    .iter()
                    .all(|param| !OWN_COMMANDS.contains(&param.name.as_str()))
            );
        }
    }

    #[test]
    fn a_leading_hyphen_in_a_value_is_a_value() {
        let registry = real();
        let spec = registry.by_name("game_find").unwrap().spec();
        let words = cli_arguments(spec, &json!({"path": ["-odd", "--odd", "--"]})).unwrap();
        let mut line = vec!["raul", "game", "find"];
        line.extend(words.iter().map(String::as_str));
        let matches = command_tree(&registry)
            .unwrap()
            .try_get_matches_from(line)
            .unwrap();
        let (_, inner) = tree::innermost(&matches);
        let raw = tree::raw_args(spec, inner);
        assert_eq!(raw["path"], ["-odd", "--odd", "--"]);
    }

    proptest! {
        /// For any request value of `game find`, the arguments rendered from it parse back to it through clap.
        #[test]
        fn game_find_arguments_rendered_from_any_request_parse_back_to_it(paths in proptest::collection::vec(any::<String>(), 0..5)) {
            let registry = real();
            let spec = registry.by_name("game_find").unwrap().spec();
            let request = json!({"path": paths});
            let words = cli_arguments(spec, &request).unwrap();
            let mut line = vec!["raul".to_owned(), "game".to_owned(), "find".to_owned()];
            line.extend(words);
            let matches = command_tree(&registry).unwrap().try_get_matches_from(line).unwrap();
            let (_, inner) = tree::innermost(&matches);
            let back = request_from_args(spec, raul_job::Face::Cli, &tree::raw_args(spec, inner)).unwrap();
            if paths.is_empty() {
                prop_assert_eq!(back, json!({}));
            } else {
                prop_assert_eq!(back, request);
            }
        }
    }
}
