// SPDX-License-Identifier: GPL-3.0-only

//! The command line of Raul.
//!
//! The command tree is built at run time from the job registry with clap's builder ([`tree`]). Parsing, printing and
//! the exit code are pure functions of `raul-job`; this crate puts clap and the standard streams around them.
//! A job that changes things has a plan and an apply; the command line shows the plan, asks, and applies it. `--dry-run`
//! stops at the plan and `--yes` does not ask. While a job runs, a terminal shows its progress, and the token of the
//! [`Console`] stops it.

#![forbid(unsafe_code)]

mod console;
mod progress;
mod tree;

#[cfg(test)]
mod fixtures;

use std::ffi::OsString;
use std::io::Write;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome};
use raul_job::{
    Done, ExitCode, Format, Job, Person, Phase, Plan, Registry, ToolSet, apply_guarded,
    ask_guarded, plan_guarded, preview_guarded, request_from_args, run_phase,
};
use serde_json::Value;

pub use console::Console;
pub use tree::{LOG_LEVEL, LOG_LEVELS, OWN_COMMANDS, command_tree, tool_sets};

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

/// Runs the tool server of the set `word` names until its input ends or `stop` is cancelled. Returns the exit code.
fn mcp(registry: &Registry, word: &str, stop: &CancelToken, err: &mut dyn Write) -> u8 {
    let Some(set) = ToolSet::from_word(word) else {
        return usage(err, &format!("mcp: no tool set `{word}`"));
    };
    match raul_mcp::serve_stdio(Arc::new(registry.clone()), set, stop) {
        Ok(()) => ExitCode::Ok.code(),
        Err(error) => {
            put(err, &format!("raul mcp: {error}\n"));
            ExitCode::Failed.code()
        }
    }
}

/// The plan of a changing job for the person at the terminal. What the job asks before it has a plan, that person answers
/// ([`Job::ask`]); without one the job says what is open and refuses. With `preview` nobody means to apply the plan.
fn plan_with_person(
    job: &dyn Job,
    mut request: Value,
    preview: bool,
    format: Format,
    console: &mut Console<'_>,
) -> Outcome<Plan, Failure> {
    let stop = console.stop.clone();
    let mut refused: Option<Failure> = None;
    let mut asked_again = false;
    loop {
        // `--json` is for a program, and a program has said everything on its command line.
        let person = console.person().filter(|_| format == Format::Text);
        let answered = match person {
            Some(mut person) => {
                match ask_guarded(job, &request, refused.as_ref(), &mut person, &stop) {
                    Outcome::Completed(answered) => answered,
                    Outcome::Cancelled => return Outcome::Cancelled,
                    Outcome::Failed(failure) => return Outcome::Failed(failure),
                }
            }
            None => None,
        };
        match (answered, refused.take()) {
            (Some(answered), why) => {
                asked_again = why.is_some();
                request = answered;
            }
            (None, Some(why)) => return Outcome::Failed(why),
            (None, None) => {}
        }
        let mut screen = console.screen(format);
        let plan = if preview {
            preview_guarded(job, request.clone(), &mut screen, &stop)
        } else {
            plan_guarded(job, request.clone(), &mut screen, &stop)
        };
        screen.clear();
        match plan {
            Outcome::Failed(why) if !asked_again => refused = Some(why),
            ended => return ended,
        }
    }
}

/// The plan of a changing job, then a question, then the change. The three are one command: nothing is changed without
/// a yes, and a plan that lists nothing needs none.
fn plan_ask_apply(
    job: &dyn Job,
    request: Value,
    format: Format,
    console: &mut Console<'_>,
) -> Outcome<Done, Failure> {
    if console.answer.is_none() {
        return Outcome::Failed(Failure::refused(
            "this changes things and nobody is here to agree to it: add --yes to do it, or --dry-run to see the plan",
        ));
    }
    let stop = console.stop.clone();
    let plan = match plan_with_person(job, request, false, format, console) {
        Outcome::Completed(plan) => plan,
        Outcome::Cancelled => return Outcome::Cancelled,
        Outcome::Failed(failure) => return Outcome::Failed(failure),
    };
    if !plan.changes.is_empty() {
        let question = format!("{}\nGo on? [y/N] ", plan.text());
        let line = console
            .person()
            .and_then(|mut person| person.answer(&question));
        if !line.is_some_and(|line| console::is_yes(&line)) {
            return Outcome::Cancelled;
        }
    }
    let mut screen = console.screen(format);
    let outcome = apply_guarded(job, plan, &mut screen, &stop);
    screen.clear();
    outcome
}

/// Runs the job at `path` with what clap parsed.
fn run_job(
    registry: &Registry,
    path: &[String],
    matches: &clap::ArgMatches,
    console: &mut Console<'_>,
) -> u8 {
    let Some(job) = registry.by_path(path) else {
        return usage(console.err, &format!("{}: not a command", path.join(" ")));
    };
    let spec = job.spec();
    let args = tree::raw_args(spec, matches);
    let request = match request_from_args(spec, raul_job::Face::Cli, &args) {
        Ok(request) => request,
        Err(error) => return usage(console.err, &format!("{}: {error}", spec.command())),
    };
    let format = if matches.get_flag("json") {
        Format::Json
    } else {
        Format::Text
    };
    let planned = job.plans() && matches.get_flag("dry-run");
    let outcome = if job.plans() && !planned && !matches.get_flag("yes") {
        plan_ask_apply(job.as_ref(), request, format, console)
    } else if planned && console.answer.is_some() {
        plan_with_person(job.as_ref(), request, true, format, console)
            .map(|plan| Done::of_plan(&plan))
    } else {
        let phase = if planned { Phase::Plan } else { Phase::Run };
        let stop = console.stop.clone();
        let mut screen = console.screen(format);
        let outcome = run_phase(job.as_ref(), phase, request, &mut screen, &stop);
        screen.clear();
        outcome
    };
    let rendered = registry.render(spec, &outcome, format);
    for (stream, text) in [
        (&mut *console.out, &rendered.stdout),
        (&mut *console.err, &rendered.stderr),
    ] {
        match format {
            // A program reads it, and has to get every name as it is.
            Format::Json => put(stream, text),
            Format::Text => put(stream, &console::on_screen(text)),
        }
    }
    rendered.code.code()
}

/// Parses a command line and runs it against `registry` in the surroundings `console`. Returns the exit code.
pub fn run_to<I, T>(args: I, registry: &Registry, mut console: Console<'_>) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let command = match command_tree(registry) {
        Ok(command) => command,
        Err(problem) => return usage(console.err, &problem),
    };
    let matches = match command.try_get_matches_from(args) {
        Ok(matches) => matches,
        Err(error) => {
            let shown = error.render().to_string();
            return if error.use_stderr() {
                put(console.err, &shown);
                ExitCode::Usage.code()
            } else {
                put(console.out, &shown);
                ExitCode::Ok.code()
            };
        }
    };
    let (path, inner) = tree::innermost(&matches);
    if let Some("info" | "debug" | "trace") = inner.get_one::<String>(LOG_LEVEL).map(String::as_str)
    {
        // The log then says what happens, on the same stream. A line that is written over would cut through it.
        console.terminal = false;
    }
    match path.first().map(String::as_str) {
        Some("schema") => schema(
            registry,
            inner.get_one::<String>("job").map(String::as_str),
            console.out,
            console.err,
        ),
        Some("mcp") => mcp(
            registry,
            inner
                .get_one::<String>("tools")
                .map_or("player", String::as_str),
            &console.stop,
            console.err,
        ),
        _ => run_job(registry, &path, inner, &mut console),
    }
}

/// Runs a command line of the real program against `registry`, which the program built. A stop of the whole process
/// ([`nvbase_jobs::cancel::request`]) stops the command. Returns the process exit code.
pub fn run_on<I, T>(args: I, registry: &Registry) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    run_to(args, registry, Console::of_process(&mut out, &mut err))
}

/// Says why the registry of the program cannot be built, and returns the process exit code. A test of `raul-jobs`
/// shows that it can.
#[must_use]
pub fn no_registry(error: &raul_jobs::BuildError) -> u8 {
    put(&mut std::io::stderr(), &format!("raul: {error}\n"));
    ExitCode::Failed.code()
}

/// Runs a command line against the jobs of the player's build: the environment of this machine (its settings and its
/// usual places for the game) is read once, here. Returns the process exit code.
pub fn run<I, T>(args: I) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    match raul_jobs::registry(&raul_jobs::load_env()) {
        Ok(registry) => run_on(args, &registry),
        Err(error) => no_registry(&error),
    }
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::{Part, ProgressSink};
    use proptest::prelude::*;
    use raul_job::{Entry, JobSpec, Verdict, cli_arguments};
    use raul_testkit::{covers, ids};
    use serde_json::json;

    use super::*;
    use crate::fixtures::{Out, Req, registry as fixture_registry};

    fn real() -> Registry {
        raul_jobs::registry(&raul_jobs::Env::default()).unwrap()
    }

    fn go(args: &[&str], registry: &Registry) -> (u8, String, String) {
        go_with(args, registry, |_| {})
    }

    /// Runs a command line in a console that `change` prepared.
    fn go_with(
        args: &[&str],
        registry: &Registry,
        change: impl FnOnce(&mut Console<'_>),
    ) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let mut line = vec!["raul"];
        line.extend_from_slice(args);
        let mut console = Console::new(&mut out, &mut err);
        change(&mut console);
        let code = run_to(line, registry, console);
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
            out.starts_with("Raul: mod manager and launcher for Fallout: New Vegas and Fallout 3."),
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

    /// The lines of `game find` for made-up copies in `roots`, without the names of the DLC that they all lack.
    fn copies(out: &str, roots: &[&std::path::Path]) {
        assert_eq!(out.lines().count(), roots.len(), "{out}");
        for (line, root) in out.lines().zip(roots) {
            let start = format!(
                "{}\tnew-vegas\t1.0.0.1\tlacks DeadMoney.esm, ",
                root.display()
            );
            assert!(line.starts_with(&start), "{line}");
        }
    }

    #[test]
    fn game_find_prints_the_install_with_its_game_and_version() {
        let temp = tempfile::tempdir().unwrap();
        let game = nvplay_testkit::InstallTree::new(temp.path().join("game")).write();
        let root = game.root.to_str().unwrap();
        let (code, out, err) = go(&["game", "find", "--path", root], &real());
        assert_eq!((code, err.as_str()), (0, ""));
        copies(&out, &[&game.root]);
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
        copies(&out, &[&known.root, &usual.root]);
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
        copies(&out, &[&named.root]);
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
    fn mcp_starts_the_tool_server_which_a_stop_ends() {
        let (code, out, err) = go_with(&["mcp"], &real(), |console| console.stop.cancel());
        // The stop may come after the server has found that nothing is on its input, which it then says.
        assert!(code == 0 || err.starts_with("raul mcp: "), "{code} {err}");
        assert_eq!(out, "");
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

    const MOVE: [&str; 6] = ["files", "move", "--from", "a", "--to", "b"];

    #[test]
    fn a_job_that_changes_things_shows_its_plan_and_applies_it_after_a_yes() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let (code, out, err) = go_with(&MOVE, &registry, |console| {
            console.answer = Some(|| Some("y\n".to_owned()));
        });
        assert_eq!((code, out.as_str()), (0, "moved 1\n"));
        assert_eq!(
            err,
            "files move would change:\n  move a to b\nGo on? [y/N] "
        );
        assert_eq!(*disk.lock().unwrap(), ["b"]);
    }

    #[test]
    fn without_a_yes_nothing_is_changed_and_the_exit_code_says_so() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let (code, out, err) = go_with(&MOVE, &registry, |console| {
            console.answer = Some(|| Some("\n".to_owned()));
        });
        assert_eq!((code, out.as_str()), (4, ""));
        assert!(
            err.ends_with("Go on? [y/N] raul files move: cancelled\n"),
            "{err}"
        );
        assert_eq!(*disk.lock().unwrap(), ["a"]);
    }

    #[test]
    fn a_job_that_changes_things_needs_someone_to_ask_or_a_yes_on_the_command_line() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let (code, out, err) = go(&MOVE, &registry);
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(err.contains("add --yes to do it, or --dry-run"), "{err}");
        assert_eq!(*disk.lock().unwrap(), ["a"]);
        let mut line = MOVE.to_vec();
        line.push("--yes");
        let (code, out, err) = go(&line, &registry);
        assert_eq!((code, out.as_str(), err.as_str()), (0, "moved 1\n", ""));
        assert_eq!(*disk.lock().unwrap(), ["b"]);
        line.push("--dry-run");
        assert_eq!(go(&line, &registry).0, 5, "do it, and do not do it");
    }

    #[test]
    fn a_plan_that_lists_nothing_is_applied_without_a_question() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let line = ["files", "move", "--from", "a", "--to", "a"];
        let (code, out, err) = go_with(&line, &registry, |console| {
            console.answer = Some(|| panic!("asked"));
        });
        assert_eq!((code, out.as_str(), err.as_str()), (0, "moved 1\n", ""));
    }

    #[test]
    fn the_stop_of_the_console_reaches_the_question_and_the_job() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        // The question: a person presses Ctrl-C and never answers.
        let (code, _, err) = go_with(&MOVE, &registry, |console| {
            let stop = console.stop.clone();
            stop.cancel();
            console.answer = Some(|| {
                loop {
                    std::thread::park();
                }
            });
        });
        assert_eq!(code, 4);
        assert!(
            err.ends_with("[y/N] \nraul files move: cancelled\n"),
            "{err}"
        );
        // The job itself.
        let mut line = MOVE.to_vec();
        line.push("--yes");
        let (code, out, err) = go_with(&line, &registry, |console| console.stop.cancel());
        assert_eq!((code, out.as_str()), (4, ""));
        assert_eq!(err, "raul files move: cancelled\n");
        assert_eq!(*disk.lock().unwrap(), ["a"]);
    }

    #[test]
    fn a_terminal_shows_the_progress_of_both_phases_and_it_is_gone_at_the_end() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let mut line = MOVE.to_vec();
        line.extend(["--yes", "--json"]);
        let (code, out, err) = go_with(&line, &registry, |console| console.terminal = true);
        assert_eq!(code, 0);
        assert_eq!(serde_json::from_str::<Value>(&out).unwrap()["moved"], 1);
        assert_eq!(
            err,
            format!("\rplanning\rmoving 1/2 (50%)\r{}\r", " ".repeat(16))
        );
    }

    #[test]
    fn a_log_on_the_terminal_replaces_the_progress() {
        let disk = made_up_disk(&["a"]);
        let registry = crate::fixtures::changing_registry(&disk);
        let shown = |level: &str| {
            let mut line = MOVE.to_vec();
            line.extend(["--yes", "--log-level", level]);
            go_with(&line, &registry, |console| console.terminal = true).2
        };
        assert_eq!(shown("info"), "");
        assert!(shown("warn").contains("planning"));
    }

    #[test]
    fn a_value_is_read_by_its_place() {
        let registry = Registry::new(vec![crate::fixtures::placed()], vec![]).unwrap();
        let (code, out, _) = go(&["order", "2", "a", "b", "c"], &registry);
        assert_eq!((code, out.as_str()), (0, "3\n"));
        let (code, _, err) = go(&["order", "x"], &registry);
        assert_eq!(
            (code, err.as_str()),
            (5, "raul: order: `to` must be a whole number\n")
        );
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
        for extra in [&["--dry-run"][..], &["--yes"]] {
            let mut line = vec!["files", "move", "--from", "zz", "--to", "b"];
            line.extend_from_slice(extra);
            let (code, out, err) = go(&line, &registry);
            assert_eq!((code, out.as_str()), (2, ""), "{extra:?}");
            assert_eq!(err, "raul files move: refused: no file zz\n");
        }
        assert_eq!(*disk.lock().unwrap(), ["a"]);
    }

    /// What a job asks is answered by a person at a terminal, and by nobody else.
    #[test]
    fn a_job_that_asks_first_is_answered_at_a_terminal_and_refuses_without_one() {
        let line = ["files", "move", "--from", "a"];
        let run = |more: &[&str], answer: Option<fn() -> Option<String>>| {
            let disk = made_up_disk(&["a"]);
            let registry = crate::fixtures::asking_registry(&disk);
            let shown = go_with(&[&line[..], more].concat(), &registry, |console| {
                console.answer = answer;
            });
            let files = disk.lock().unwrap().clone();
            (shown, files)
        };
        // The same word answers where to, and whether to go on.
        let yes: fn() -> Option<String> = || Some("y\n".to_owned());
        let ((code, out, err), files) = run(&[], Some(yes));
        assert_eq!((code, out.as_str()), (0, "moved 1\n"), "{err}");
        assert_eq!(files, ["y"]);
        assert_eq!(
            err,
            "the file needs a new place\nwhere to? files move would change:\n  move a to y\nGo on? [y/N] "
        );
        let ((code, out, err), files) = run(&["--dry-run"], Some(yes));
        assert_eq!((code, files), (0, vec!["a".to_owned()]), "{err}");
        assert_eq!(out, "files move would change:\n  move a to y\n");
        let ((code, _, err), files) = run(&[], Some(|| None));
        assert_eq!((code, files), (4, vec!["a".to_owned()]));
        assert!(
            err.ends_with("where to? \nraul files move: cancelled\n"),
            "{err}"
        );

        // Nobody is asked with `--yes` or `--json`, or where nobody can answer.
        let never: fn() -> Option<String> = || panic!("asked");
        for (more, answer) in [
            (&["--yes"][..], Some(never)),
            (&["--json"], Some(never)),
            (&["--json", "--dry-run"], Some(never)),
            (&["--dry-run"], None),
        ] {
            let ((code, _, err), files) = run(more, answer);
            assert_eq!((code, files), (2, vec!["a".to_owned()]), "{more:?}");
            assert!(err.contains("say where to"), "{more:?}: {err}");
        }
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
    fn play_is_a_job_like_every_other() {
        let (code, out, _) = go(&["play", "--help"], &real());
        assert_eq!(code, 0);
        assert!(
            out.starts_with("Start the game, or end one that runs."),
            "{out}"
        );
        assert!(out.contains("--engine <WORD>"), "{out}");
        // This test has no Instance to play.
        let (code, out, err) = go(&["play", "--dry-run"], &real());
        assert_eq!((code, out.as_str()), (2, ""));
        assert!(
            err.starts_with("raul play: refused: no Instance is set up"),
            "{err}"
        );
    }

    #[test]
    fn schema_prints_every_job_and_the_run_events_or_one_job() {
        covers(&[
            ids::cli::schema::EVERY_COMMAND,
            ids::cli::schema::ONE_COMMAND,
        ]);
        let registry = real();
        let (code, out, err) = go(&["schema"], &registry);
        assert_eq!((code, err.as_str()), (0, ""));
        let document: Value = serde_json::from_str(&out).unwrap();
        let printed = document["jobs"].as_array().unwrap();
        let names: Vec<&str> = printed
            .iter()
            .map(|job| job["name"].as_str().unwrap())
            .collect();
        let held: Vec<&str> = registry.specs().map(|spec| spec.name.as_str()).collect();
        assert_eq!(names, held);
        for job in printed {
            assert_eq!(job["outcome_schema"]["type"], "object", "{}", job["name"]);
        }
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
            let mut err = Vec::new();
            let code = run_to(args, &endless(), Console::new(&mut out, &mut err));
            assert_eq!((code, out.text.as_str()), (4, printed));
        }
    }

    /// The name of a Mod or a list is a stranger's text, and it is in most of what a job says.
    #[test]
    fn no_text_of_a_job_controls_the_terminal() {
        const NAME: &str = "Ro\u{1b}[2Jads\r\u{7}\u{9b}1A\tA\nB";
        const SHOWN: &str = "Ro[2Jads1A\tA\n";
        let spec = |word| {
            let spec = JobSpec::of::<Req, Out>(&[word], "S.", "H.", "p");
            spec.finish().unwrap()
        };
        let ends: Arc<dyn Job> = Arc::new(Entry::new(
            spec("end"),
            |_request: Req, progress, _cancel| {
                progress.part(Part {
                    text: NAME,
                    json: "{}",
                });
                nvbase_jobs::Outcome::<Out, nvbase_jobs::Failure>::Completed(Out { n: 0 })
            },
            |_| NAME.to_owned(),
            |_| Verdict::Clean,
        ));
        let fails: Arc<dyn Job> = Arc::new(Entry::new(
            spec("fail"),
            |_request: Req, _progress, _cancel| {
                nvbase_jobs::Outcome::<Out, _>::Failed(nvbase_jobs::Failure::refused(NAME))
            },
            |_| String::new(),
            |_| Verdict::Clean,
        ));
        let registry = Registry::new(vec![ends, fails], vec![]).unwrap();
        for (word, code, printed) in [("end", 0, 2), ("fail", 2, 1)] {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let console = Console::new(&mut out, &mut err);
            assert_eq!(run_to(["raul", word], &registry, console), code);
            let said = String::from_utf8([out, err].concat()).unwrap();
            assert_eq!(said.matches(SHOWN).count(), printed, "{said:?}");
            let controls = |c: char| c.is_control() && !matches!(c, '\n' | '\t');
            assert!(!said.contains(controls), "{said:?}");
        }
        // A program that reads the JSON gets the name as it is.
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let console = Console::new(&mut out, &mut err);
        assert_eq!(run_to(["raul", "fail", "--json"], &registry, console), 2);
        let said: Value = serde_json::from_slice(&err).unwrap();
        let name = serde_json::to_string(NAME).unwrap();
        assert!(said.to_string().contains(name.trim_matches('"')), "{said}");
    }

    #[test]
    fn a_job_that_clashes_with_a_command_word_is_a_usage_error() {
        let spec = JobSpec::of::<Req, Out>(&["schema"], "S.", "H.", "p")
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
        let (code, _, err) = go(&["schema"], &registry);
        assert_eq!(code, 5);
        assert_eq!(
            err,
            "raul: `schema` is the word of a command and of a job\n"
        );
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
        /// Values that have a place come back through clap, whatever they look like.
        #[test]
        fn arguments_with_a_place_parse_back_to_the_request(to in any::<i64>(), mods in proptest::collection::vec(any::<String>(), 1..4)) {
            let registry = Registry::new(vec![crate::fixtures::placed()], vec![]).unwrap();
            let spec = registry.by_name("order").unwrap().spec();
            let request = json!({"to": to, "mods": mods});
            let mut line = vec!["raul".to_owned(), "order".to_owned()];
            line.extend(cli_arguments(spec, &request).unwrap());
            let matches = command_tree(&registry).unwrap().try_get_matches_from(line).unwrap();
            let (_, inner) = tree::innermost(&matches);
            let back = request_from_args(spec, raul_job::Face::Cli, &tree::raw_args(spec, inner)).unwrap();
            prop_assert_eq!(back, request);
        }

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
