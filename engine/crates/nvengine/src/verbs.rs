// SPDX-License-Identifier: GPL-3.0-only

//! What the program does for each verb of `nvplay-contract`.

use std::fmt::Display;
use std::io::{self, Write};
use std::path::Path;

use nvengine_loop::{PluginFiles, PluginFilesError};
use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event, Level};
use nvplay_contract::invoke::{Invocation, UsageError};
use nvplay_contract::plan::{LaunchPlan, PlanProblem};
use nvplay_contract::protocol::{ExitCode, Verb};
use nvplay_ownership::Refused;
use nvsim_core::Grants;

use crate::{ownership, screen};

/// The verbs that a launcher can use. `play` is not one of them, because it starts no game yet.
const VERBS: [Verb; 2] = [Verb::Describe, Verb::Check];

/// The version of the engine, from `version.txt` and not from `Cargo.toml` (docs/features/releases.md).
const VERSION: &str = include_str!("../version.txt").trim_ascii();

/// Runs one command line, or says why it is none. The answer for a launcher goes to `out`, words
/// for a person to `err`.
///
/// # Errors
///
/// Returns the error of `out` or `err` when one of them cannot be written.
pub fn run(
    invocation: Result<Invocation, UsageError>,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> io::Result<ExitCode> {
    let code = match invocation {
        Ok(Invocation::Describe) => {
            writeln!(out, "{}", description().to_json())?;
            ExitCode::Ok
        }
        Ok(Invocation::Check { plan }) => with_events(Verb::Check, out, &plan)?,
        Ok(Invocation::Play {
            plan,
            stop_file: None,
        }) => with_events(Verb::Play, out, &plan)?,
        // There is no game to stop yet, so the description does not list the capability.
        Ok(Invocation::Play { .. }) => {
            writeln!(err, "play: `--stop-file` is not an argument of this engine")?;
            ExitCode::Usage
        }
        Ok(Invocation::Scene { .. }) => {
            writeln!(err, "scene: not available yet")?;
            ExitCode::Failed
        }
        Err(error) => {
            let verbs = Verb::ALL.map(Verb::as_str).join("|");
            writeln!(err, "{error}\nusage: nvengine <{verbs}>")?;
            ExitCode::Usage
        }
    };
    out.flush()?;
    Ok(code)
}

fn description() -> Description {
    Description {
        verbs: VERBS.to_vec(),
        ..Description::new("nvengine", VERSION)
    }
}

/// Why a game gets no further.
struct End {
    code: ExitCode,
    /// Everything that is wrong, each a sentence for a person.
    reasons: Vec<String>,
    /// Why nobody can say that the player owns the game, with the plan that says which game it is.
    refused: Option<Box<(LaunchPlan, Refused)>>,
}

impl End {
    const fn new(code: ExitCode, reasons: Vec<String>) -> Self {
        Self {
            code,
            reasons,
            refused: None,
        }
    }

    /// The plan is no plan.
    fn no_plan(why: &dyn Display) -> Self {
        Self::new(ExitCode::Usage, vec![format!("the launch plan: {why}")])
    }
}

/// Checks the plan and tells it as the event stream of `verb`. A player who cannot play for want of a check gets a window
/// that says so, after the reason is told and before the stream ends.
fn with_events(verb: Verb, out: &mut dyn Write, plan: &Path) -> io::Result<ExitCode> {
    writeln!(out, "{}", Event::started(verb).to_line())?;
    let mut warnings = Vec::new();
    let end = check(plan, verb, &mut warnings);
    let end = end.err().unwrap_or(End::new(ExitCode::Ok, Vec::new()));
    for message in warnings {
        tracing::warn!(problem = message, "something is wrong and stops nothing");
        let level = Level::Warning;
        writeln!(out, "{}", Event::Log { level, message }.to_line())?;
    }
    for message in end.reasons {
        tracing::error!(reason = message, "the game cannot start");
        let level = Level::Error;
        writeln!(out, "{}", Event::Log { level, message }.to_line())?;
    }
    // Whoever reads the events hears the reason now, and not when the player leaves the window.
    out.flush()?;
    if let Some(asked) = end.refused.filter(|_| verb == Verb::Play) {
        let (plan, refused) = *asked;
        screen::show(&plan, &refused);
    }
    let exit_code = end.code.code();
    writeln!(out, "{}", Event::Finished { exit_code }.to_line())?;
    Ok(end.code)
}

/// The plan in this file, when it is one and nothing in it was changed.
fn plan_in(file: &Path) -> Result<LaunchPlan, End> {
    let text = std::fs::read_to_string(file).map_err(|why| End::no_plan(&why))?;
    let plan = LaunchPlan::from_json(&text).map_err(|why| End::no_plan(&why))?;
    let problems = plan.problems();
    if problems.is_empty() {
        return Ok(plan);
    }
    let changed = |problem: &PlanProblem| matches!(problem, PlanProblem::DigestMismatch { .. });
    let code = if problems.iter().any(changed) {
        ExitCode::StalePlan
    } else {
        ExitCode::Usage
    };
    let reasons = problems.iter().map(ToString::to_string).collect();
    Err(End::new(code, reasons))
}

/// Finds the files of the plugins, and says which of them are gone.
fn plugins_of(plan: &LaunchPlan) -> Result<PluginFiles, End> {
    PluginFiles::find(plan).map_err(|error| match error {
        PluginFilesError::Missing(plugins) => {
            let gone = plugins.iter();
            let gone = gone.map(|plugin| format!("{plugin} is not there any more"));
            End::new(ExitCode::StalePlan, gone.collect())
        }
        error => End::no_plan(&error),
    })
}

/// Whether a game can start with the plan in this file. What is wrong and stops nothing goes to `warnings`.
///
/// A plan that is stale is told before the question of who owns the game, so that a launcher makes a new one before it asks
/// the player anything (`ExitCode` in `nvplay-contract`). Until that question has its yes, files of the game are only looked
/// for and not opened, except the start of the main file, which says which copy it is.
fn check(file: &Path, verb: Verb, warnings: &mut Vec<String>) -> Result<(), End> {
    let mut plan = plan_in(file)?;
    let missing: Vec<String> = [&plan.data_folders, &plan.archives, &plan.inis]
        .into_iter()
        .flatten()
        .filter(|path| !Path::new(path).exists())
        .map(|path| format!("{path} is not there any more"))
        .collect();
    if !missing.is_empty() {
        return Err(End::new(ExitCode::StalePlan, missing));
    }
    let now = ownership::now();
    let owned = ownership::ask(&plan, now);
    if verb == Verb::Play {
        ownership::remember(&plan, now);
    }
    let allowed = match owned {
        Ok(allowed) => allowed,
        Err(refused) => {
            // A plugin is a file in a folder, so nobody has to open an archive to know that one is gone.
            plan.archives.clear();
            plugins_of(&plan)?;
            let reasons = vec![refused.line()];
            return Err(End {
                refused: Some(Box::new((plan, refused))),
                ..End::new(ExitCode::NotOwned, reasons)
            });
        }
    };
    let plugins = plugins_of(&plan)?;
    warnings.extend(allowed.notice());
    if verb == Verb::Play {
        let why = "this engine cannot start a game yet. You own this one, and nothing is wrong with the launch plan";
        return Err(End::new(ExitCode::Failed, vec![why.to_owned()]));
    }
    // Nobody sends a command to a game that is only checked.
    let started = plugins.start(Vec::new(), Grants::new());
    let (_, problems) = started
        .map_err(|why| End::new(ExitCode::Failed, vec![format!("the simulation: {why}")]))?;
    warnings.extend(problems.iter().map(ToString::to_string));
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use super::*;

    /// The exit code, the answer and the words for a person.
    fn ran(args: &[OsString]) -> (ExitCode, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(Invocation::parse(args.to_vec()), &mut out, &mut err).unwrap();
        let text = |bytes| String::from_utf8(bytes).unwrap();
        (code, text(out), text(err))
    }

    #[test]
    fn describe_names_only_the_verbs_that_do_something() {
        let (code, out, _) = ran(&Invocation::Describe.args());
        assert_eq!(code, ExitCode::Ok);
        let read = Description::from_json(&out).unwrap();
        assert_eq!(read.verbs, VERBS);
        assert_eq!(read.engine_version, include_str!("../version.txt").trim());
    }

    #[test]
    fn a_stop_file_is_refused_while_the_engine_does_not_look_at_it() {
        let play = Invocation::Play {
            plan: "plan.json".into(),
            stop_file: Some("stop".into()),
        };
        let (code, _, err) = ran(&play.args());
        assert_eq!(code, ExitCode::Usage);
        assert!(err.contains("--stop-file"), "{err}");
    }

    #[test]
    fn a_wrong_command_line_tells_the_person_and_not_the_launcher() {
        let (code, out, err) = ran(&["launch".into()]);
        assert_eq!((code, out.as_str()), (ExitCode::Usage, ""));
        assert!(err.contains("usage: nvengine <describe|"), "{err}");
    }
}
