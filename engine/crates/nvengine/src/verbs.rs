// SPDX-License-Identifier: GPL-3.0-only

//! What the program does for each verb of `nvplay-contract`.

use std::io::{self, Write};
use std::path::Path;

use nvengine_loop::{PluginFiles, PluginFilesError};
use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event, Level};
use nvplay_contract::invoke::{Invocation, UsageError};
use nvplay_contract::plan::{LaunchPlan, PlanProblem};
use nvplay_contract::protocol::{ExitCode, Verb};
use nvsim_core::Grants;

/// The verbs that do something. `play` is not one of them: it always refuses.
const VERBS: [Verb; 2] = [Verb::Describe, Verb::Check];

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
        ..Description::new("nvengine", env!("CARGO_PKG_VERSION"))
    }
}

/// Checks the plan and tells it as the event stream of `verb`.
fn with_events(verb: Verb, out: &mut dyn Write, plan: &Path) -> io::Result<ExitCode> {
    writeln!(out, "{}", Event::started(verb).to_line())?;
    let mut warnings = Vec::new();
    let (code, reasons) = check(plan, verb, &mut warnings);
    for message in warnings {
        tracing::warn!(problem = message, "something is wrong with a plugin");
        let level = Level::Warning;
        writeln!(out, "{}", Event::Log { level, message }.to_line())?;
    }
    for message in reasons {
        tracing::error!(reason = message, "the game cannot start");
        let level = Level::Error;
        writeln!(out, "{}", Event::Log { level, message }.to_line())?;
    }
    let exit_code = code.code();
    writeln!(out, "{}", Event::Finished { exit_code }.to_line())?;
    Ok(code)
}

/// How far a game gets with the plan in this file, and why no further. What is wrong with a plugin
/// and stops nothing goes to `warnings`.
fn check(file: &Path, verb: Verb, warnings: &mut Vec<String>) -> (ExitCode, Vec<String>) {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => return (ExitCode::Usage, vec![format!("the launch plan: {error}")]),
    };
    let plan = match LaunchPlan::from_json(&text) {
        Ok(plan) => plan,
        Err(error) => return (ExitCode::Usage, vec![format!("the launch plan: {error}")]),
    };
    let problems = plan.problems();
    if !problems.is_empty() {
        let changed = |problem: &PlanProblem| matches!(problem, PlanProblem::DigestMismatch { .. });
        let code = if problems.iter().any(changed) {
            ExitCode::StalePlan
        } else {
            ExitCode::Usage
        };
        return (code, problems.iter().map(ToString::to_string).collect());
    }
    let missing: Vec<String> = [&plan.data_folders, &plan.archives, &plan.inis]
        .into_iter()
        .flatten()
        .filter(|path| !Path::new(path).exists())
        .map(|path| format!("{path} is not there any more"))
        .collect();
    if !missing.is_empty() {
        return (ExitCode::StalePlan, missing);
    }
    let plugins = match PluginFiles::find(&plan) {
        Ok(plugins) => plugins,
        Err(PluginFilesError::Missing(plugins)) => {
            let gone = plugins.iter();
            let gone = gone.map(|plugin| format!("{plugin} is not there any more"));
            return (ExitCode::StalePlan, gone.collect());
        }
        Err(error) => return (ExitCode::Usage, vec![format!("the launch plan: {error}")]),
    };
    // `play` reads them when it starts the game, which it does not do yet.
    if verb == Verb::Check {
        // Nobody sends a command to a game that is only checked.
        match plugins.start(Vec::new(), Grants::new()) {
            Ok((_, problems)) => warnings.extend(problems.iter().map(ToString::to_string)),
            Err(error) => return (ExitCode::Failed, vec![format!("the simulation: {error}")]),
        }
    }
    let reason = "the engine cannot check ownership of the game yet, so it does not start";
    (ExitCode::NotOwned, vec![reason.to_owned()])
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
        assert_eq!(read.engine_version, env!("CARGO_PKG_VERSION"));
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
