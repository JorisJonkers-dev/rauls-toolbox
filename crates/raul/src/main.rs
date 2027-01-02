// SPDX-License-Identifier: GPL-3.0-only

//! The `raul` program. All behaviour lives in the library crates; this wires them: the run log, the signals that stop
//! a command, what the jobs need of the machine and, in a build with the feature `lab`, the jobs of the development lab.

#![forbid(unsafe_code)]

#[cfg(any(test, feature = "lab"))]
mod lab;
mod log;
mod seams;
mod stop;
mod typed;

use std::ffi::OsString;
use std::process::ExitCode;
use std::sync::Arc;

use raul_core::selfupdate::install::Startup;
use raul_core::selfupdate::{Running, swap};

/// Settles an update that was installed before this start, and gives what the person has to know. It never stops the
/// command.
fn settled(args: &[OsString]) -> Option<String> {
    // The commands of `raul update` judge the update themselves, and the new version must not confirm itself while the
    // old one still asks whether it works: they only undo an exchange that was cut off. For any other command with this
    // word, the next start does the rest.
    let running = Running::this_program(raul_core::build_info::VERSION);
    if args.iter().skip(1).any(|word| word == "update") {
        return told(running.recover());
    }
    told(running.settle())
}

fn told(settled: Result<Startup, swap::Error>) -> Option<String> {
    match settled {
        // Another program that holds the lock settles the same update.
        Ok(Startup::Nothing | Startup::Confirmed) | Err(swap::Error::Locked) => None,
        Ok(Startup::Recovered) => Some(
            "an update that was interrupted is undone, and the version before it is back. The next start of raul uses it"
                .to_owned(),
        ),
        Ok(Startup::RolledBack(why)) => Some(format!(
            "the update did not work, and the version before it is back. The next start of raul uses it. {why}"
        )),
        Err(error) => Some(format!(
            "an update that was installed could not be settled: {error}"
        )),
    }
}

/// Runs the command line `args` from its run log to its exit code.
fn run(args: &[OsString]) -> u8 {
    let update = settled(args);
    let mut env = seams::fill(raul_jobs::load_env());
    env.typing = Some(Arc::new(typed::Terminal));
    let registry = raul_jobs::registry(&env);
    #[cfg(feature = "lab")]
    let registry = registry.and_then(|player| lab::add(&player, args));
    let registry = match registry {
        Ok(registry) => registry,
        Err(error) => return raul_cli::no_registry(&error),
    };
    let session = log::start(args, &registry, &env);
    if let Some(update) = update {
        tracing::warn!("{update}");
    }
    if let Err(error) = stop::install() {
        tracing::warn!("Ctrl-C ends the program without a safe point: {error}");
    }
    let code = raul_cli::run_on(args, &registry);
    session.finish(code);
    code
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().collect();
    ExitCode::from(run(&args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_that_needs_nothing_is_silent_and_a_fault_is_only_told() {
        for quiet in [
            Ok(Startup::Nothing),
            Ok(Startup::Confirmed),
            Err(swap::Error::Locked),
        ] {
            assert_eq!(told(quiet), None);
        }
        let why = "A file is changed.".to_owned();
        assert!(told(Ok(Startup::RolledBack(why.clone()))).is_some_and(|text| text.contains(&why)));
        assert!(told(Ok(Startup::Recovered)).is_some());
        assert!(told(Err(swap::Error::Io(why))).is_some());
    }

    #[test]
    fn help_exits_cleanly() {
        assert_eq!(super::run(&["raul".into(), "--help".into()]), 0);
    }
}
