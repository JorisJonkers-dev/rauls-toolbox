// SPDX-License-Identifier: GPL-3.0-only

//! The jobs of the development lab in the registry, for a build with the feature `lab`. The player's build has none of
//! this (docs/adr/0056-one-interface-raul.md, point 4).

use std::ffi::OsString;

use nvdev_lab::jobs::{Places, groups, jobs};
use nvdev_lab::policy::Destination;
use nvdev_lab::{Lab, LabConfig, LabError};
use raul_job::Registry;
use raul_jobs::BuildError;

/// Where the results of the command line `args` go. What the tool server answers goes to a model, so only what may
/// leave the machine is given to it. The word cannot be missed: the command that starts the server has no other name.
/// Where it is a value of another command, the answer is only the stricter one.
fn destination(args: &[OsString]) -> Destination {
    if args.iter().skip(1).any(|word| word == "mcp") {
        Destination::Remote
    } else {
        Destination::LocalSession
    }
}

fn open(places: Places) -> Result<Lab, LabError> {
    Lab::open(LabConfig::from_settings(
        places.store,
        places.engine,
        |key| std::env::var_os(key),
    )?)
}

/// The jobs of `player` and those of the lab, for the command line `args`.
pub fn add(player: &Registry, args: &[OsString]) -> Result<Registry, BuildError> {
    let lab = jobs(destination(args), open).map_err(BuildError::Spec)?;
    let all = player.jobs().iter().cloned().chain(lab).collect();
    let summaries = player.groups().iter().cloned().chain(groups()).collect();
    Registry::new(all, summaries).map_err(BuildError::Registry)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use raul_cli::Console;
    use raul_job::{Face, ToolSet};
    use raul_jobs::Env;

    use super::*;

    fn line(words: &[&str]) -> Vec<OsString> {
        std::iter::once("raul")
            .chain(words.iter().copied())
            .map(OsString::from)
            .collect()
    }

    fn player() -> Registry {
        raul_jobs::registry(&Env::default()).unwrap()
    }

    /// The exit code and the two streams of a command line of a build with the lab.
    fn raul(words: &[&str]) -> (u8, String, String) {
        let args = line(words);
        let registry = add(&player(), &args).unwrap();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = raul_cli::run_to(args, &registry, Console::new(&mut out, &mut err));
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    fn text(path: &Path) -> &str {
        path.to_str().unwrap()
    }

    #[test]
    fn what_the_tool_server_answers_leaves_the_machine_and_a_command_does_not() {
        for words in [
            &["mcp"][..],
            &["mcp", "--tools", "lab"],
            &["--log-level", "info", "mcp"],
        ] {
            assert_eq!(destination(&line(words)), Destination::Remote, "{words:?}");
        }
        for words in [&["lab", "status"][..], &["lab", "engine", "check"], &[]] {
            let to = destination(&line(words));
            assert_eq!(to, Destination::LocalSession, "{words:?}");
        }
    }

    #[test]
    fn a_fixture_is_made_and_listed_without_a_question_and_never_made_twice() {
        let temp = tempfile::tempdir().unwrap();
        let store = temp.path().join("store");
        let make = [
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
            "--store",
            text(&store),
        ];
        let (code, out, err) = raul(&make);
        assert_eq!((code, err.as_str()), (0, ""));
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(lines[0], "pass: fixtures/made-up.esp");
        assert!(lines[1].starts_with("run: "), "{out}");
        assert!(lines[2].ends_with(" bytes, 3 records, master file: yes"));
        assert_eq!(lines[3], "masters: A.esm, B.esp");
        assert!(store.join("fixtures").join("made-up.esp").is_file());

        let (code, out, err) = raul(&make);
        assert_eq!((code, out.as_str()), (2, ""));
        assert_eq!(
            err,
            "raul lab fixture generate: refused: a fixture with that name exists already\n"
        );
        let (code, out, _) = raul(&["lab", "runs", "list", "--json", "--store", text(&store)]);
        assert_eq!(code, 0);
        let listed: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(listed["runs"].as_array().unwrap().len(), 1);
        assert!(!out.contains(text(temp.path())), "{out}");
    }

    #[test]
    fn a_store_inside_a_git_repository_is_refused_and_not_made() {
        let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("store-that-must-not-be-made");
        let (code, out, err) = raul(&["lab", "status", "--store", text(&inside)]);
        assert_eq!((code, out.as_str()), (2, ""));
        assert_eq!(
            err,
            "raul lab status: refused: the lab store must be outside every git repository\n"
        );
        assert!(!inside.exists());
    }

    #[test]
    fn the_commands_have_help_and_unknown_words_are_usage_errors() {
        let (code, out, _) = raul(&["lab", "--help"]);
        assert_eq!(code, 0);
        for word in ["engine", "fixture", "runs", "status"] {
            assert!(out.contains(word), "{word} in:\n{out}");
        }
        for words in [
            &["lab"][..],
            &["lab", "launch"],
            &["lab", "fixture", "generate"],
            &["lab", "runs"],
            &["lab", "status", "--records", "1"],
        ] {
            assert_eq!(raul(words).0, 5, "{words:?}");
        }
    }

    #[test]
    fn the_tool_server_offers_the_four_jobs_in_their_own_set_and_no_window_shows_them() {
        let registry = add(&player(), &line(&["mcp", "--tools", "lab"])).unwrap();
        let names = |set| -> Vec<String> {
            let tools = raul_mcp::tools(&registry, set);
            tools.into_iter().map(|tool| tool.name.into()).collect()
        };
        let four = [
            "lab_engine_check",
            "lab_fixture_generate",
            "lab_runs_list",
            "lab_status",
        ];
        assert_eq!(names(ToolSet::Lab), four);
        let others: Vec<String> = raul_mcp::tools(&player(), ToolSet::Player)
            .into_iter()
            .map(|tool| tool.name.into())
            .collect();
        assert_eq!(names(ToolSet::Player), others);
        for set in [ToolSet::Lab, ToolSet::Player] {
            let mut shown = registry.visible(Face::Window, set);
            assert!(shown.all(|job| !job.spec().name.starts_with("lab")));
        }
    }
}
