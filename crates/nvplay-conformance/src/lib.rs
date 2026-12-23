// SPDX-License-Identifier: GPL-3.0-only

//! The tests that every engine program has to pass, whoever wrote it.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event, parse_line};
use nvplay_contract::invoke::{Invocation, STOP_FILE};
use nvplay_contract::plan::LaunchPlan;
use nvplay_contract::protocol::{ExitCode, Verb};

/// How an engine program answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineAnswer {
    /// The exit code, `None` when a signal ended it.
    pub code: Option<i32>,
    /// What it wrote to standard output.
    pub stdout: String,
}

/// Checks an engine program against the contract. `run` starts it with these arguments and waits
/// for its end; `folder` is an empty folder for the plans.
///
/// A verb that the engine does not list only has to fail.
///
/// # Panics
///
/// Panics with the case that failed, as a test does.
pub fn assert_engine_conforms(folder: &Path, run: impl Fn(&[OsString]) -> EngineAnswer) {
    let words = |words: &[&str]| run(&words.iter().map(OsString::from).collect::<Vec<_>>());
    let ends = |answer: &EngineAnswer, want: ExitCode, case: &str| {
        assert_eq!(
            answer.code,
            Some(i32::from(want.code())),
            "{case}: {answer:?}"
        );
    };

    let answer = run(&Invocation::Describe.args());
    ends(&answer, ExitCode::Ok, "describe");
    let description = Description::from_json(&answer.stdout)
        .unwrap_or_else(|error| panic!("describe: {error}: {answer:?}"));
    assert_eq!(description.problems(), Vec::new(), "describe");

    ends(&words(&[]), ExitCode::Usage, "no verb");
    ends(
        &words(&["no-such-verb"]),
        ExitCode::Usage,
        "an unknown verb",
    );

    let Plans {
        there,
        gone,
        changed,
        broken,
    } = Plans::write(folder);

    for verb in [Verb::Check, Verb::Play] {
        if !description.verbs.contains(&verb) {
            continue;
        }
        let with = |file: &Path| {
            let plan = file.to_owned();
            let answer = run(&match verb {
                Verb::Check => Invocation::Check { plan },
                _ => Invocation::Play {
                    plan,
                    stop_file: None,
                },
            }
            .args());
            assert_stream(verb, &answer);
            answer
        };
        ends(&words(&[verb.as_str()]), ExitCode::Usage, "no plan");
        ends(&with(&broken), ExitCode::Usage, "a broken plan");
        ends(
            &with(&folder.join("none.json")),
            ExitCode::Usage,
            "no such plan",
        );
        ends(&with(&changed), ExitCode::StalePlan, "a changed plan");
        ends(
            &with(&gone),
            ExitCode::StalePlan,
            "a data folder that is gone",
        );
        ends(&with(&there), ExitCode::NotOwned, "a game without a record");
    }

    for verb in Verb::ALL {
        if description.verbs.contains(&verb) {
            continue;
        }
        let plan = there.clone();
        let answer = run(&match verb {
            Verb::Describe => Invocation::Describe,
            Verb::Check => Invocation::Check { plan },
            Verb::Play => Invocation::Play {
                plan,
                stop_file: None,
            },
            Verb::Scene => Invocation::Scene { args: Vec::new() },
        }
        .args());
        let good = Some(i32::from(ExitCode::Ok.code()));
        assert_ne!(answer.code, good, "{verb}, which the engine does not list");
    }

    // The argument is understood when the engine says so, and only then.
    let start = Invocation::Play {
        plan: changed,
        stop_file: Some(folder.join("stop")),
    };
    let takes_it = description.capabilities.contains(STOP_FILE);
    if description.verbs.contains(&Verb::Play) {
        let want = if takes_it {
            ExitCode::StalePlan
        } else {
            ExitCode::Usage
        };
        ends(&run(&start.args()), want, "a stop file");
    }
}

/// The files of the plans. There is no ownership record for any of them.
struct Plans {
    /// The data folder is there.
    there: PathBuf,
    /// The data folder is not there.
    gone: PathBuf,
    /// Changed after it was sealed.
    changed: PathBuf,
    /// Not a document.
    broken: PathBuf,
}

impl Plans {
    fn write(folder: &Path) -> Self {
        let plan = |name: &str, text: &str| {
            let file = folder.join(name);
            fs::write(&file, text).expect("the folder takes a file");
            file
        };
        let path = |name: &str| folder.join(name).to_str().expect("a UTF-8 path").to_owned();
        let gone = LaunchPlan {
            data_folders: vec![path("no-such-data")],
            saves_folder: path("saves"),
            overwrite_folder: path("overwrite"),
            ownership_record: path("no-such-record.json"),
            ..LaunchPlan::default()
        }
        .sealed();
        fs::create_dir_all(folder.join("data")).expect("the folder takes a folder");
        let mut there = gone.clone();
        there.data_folders = vec![path("data")];
        let there = there.sealed();
        let mut changed = there.clone();
        changed.plugins.push("AddedLater.esp".to_owned());
        let gone = plan("gone.json", &gone.to_json());
        let there = plan("there.json", &there.to_json());
        let changed = plan("changed.json", &changed.to_json());
        let broken = plan("broken.json", "{");
        Self {
            there,
            gone,
            changed,
            broken,
        }
    }
}

/// Checks the event stream of a verb that got as far as reading its plan.
fn assert_stream(verb: Verb, answer: &EngineAnswer) {
    let events: Vec<Event> = answer
        .stdout
        .lines()
        .filter_map(|line| {
            parse_line(line).unwrap_or_else(|error| panic!("{verb}: {error}: {line}"))
        })
        .collect();
    assert_eq!(events.first(), Some(&Event::started(verb)), "{answer:?}");
    let ends: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::Finished { exit_code } => Some(i32::from(*exit_code)),
            _ => None,
        })
        .collect();
    assert_eq!(
        ends,
        answer.code.as_slice(),
        "{verb}: one end, and the last"
    );
    assert!(
        matches!(events.last(), Some(Event::Finished { .. })),
        "{answer:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The smallest engine that follows the contract.
    fn small(args: &[OsString], fault: &str) -> EngineAnswer {
        let end = |code: ExitCode, stdout: String| EngineAnswer {
            code: Some(i32::from(code.code())),
            stdout,
        };
        let (verb, plan) = match Invocation::parse(args.iter().cloned()) {
            Ok(Invocation::Describe) => {
                let mut description = Description::new("small", "1");
                // It runs no scenes.
                description.verbs.retain(|verb| *verb != Verb::Scene);
                return end(ExitCode::Ok, description.to_json());
            }
            Ok(Invocation::Check { plan }) => (Verb::Check, plan),
            Ok(Invocation::Play {
                plan,
                stop_file: None,
            }) => (Verb::Play, plan),
            _ => return end(ExitCode::Usage, String::new()),
        };
        let code = match fs::read_to_string(plan).map(|text| LaunchPlan::from_json(&text)) {
            Ok(Ok(plan)) => {
                let sealed = fault == "digest" || plan.problems().is_empty();
                let there = plan
                    .data_folders
                    .iter()
                    .all(|path| Path::new(path).is_dir());
                if sealed && (there || fault == "disk") {
                    ExitCode::NotOwned
                } else {
                    ExitCode::StalePlan
                }
            }
            _ => ExitCode::Usage,
        };
        let said = if fault == "end" { 0 } else { code.code() };
        let events = [Event::started(verb), Event::Finished { exit_code: said }];
        end(code, events.map(|event| event.to_line()).join("\n"))
    }

    fn conforms(fault: &'static str) {
        let folder = nvdata_testkit::TempDir::new("engine-conforms");
        assert_engine_conforms(folder.path(), |args| small(args, fault));
    }

    #[test]
    fn an_engine_that_follows_the_contract_passes() {
        conforms("");
    }

    #[test]
    #[should_panic(expected = "a changed plan")]
    fn an_engine_that_takes_a_changed_plan_fails() {
        conforms("digest");
    }

    #[test]
    #[should_panic(expected = "a data folder that is gone")]
    fn an_engine_that_does_not_look_at_the_disk_fails() {
        conforms("disk");
    }

    #[test]
    #[should_panic(expected = "one end, and the last")]
    fn an_engine_that_says_another_end_than_its_exit_code_fails() {
        conforms("end");
    }
}
