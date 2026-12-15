// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The install the setup Mods step runs for a Mod list: the Mods the list names, put in order into the profile.
//!
//! It is `raul modlist fill`: the files the list wants and the Profile lacks are fetched first (a Premium account
//! downloads them, a Free account is given the page of each file), then the list is installed in order. The
//! Profile is always named, so a run never lands in whichever profile the Instance happens to hold.

use raul_ui_model::pages::settings::Command;

/// The command that fetches what `profile` of `instance` lacks of `list`, then installs the list into it.
pub fn install_missing(list: &str, instance: &str, profile: &str) -> Command {
    Command::write(
        "modlist-fill",
        2,
        &[
            "modlist",
            "fill",
            list,
            "--instance",
            instance,
            "--profile",
            profile,
        ],
    )
}

/// The command that fetches what `profile` of `instance` lacks of `list` and stops there: the files are kept in the
/// downloads folder, ready to install, and nothing is put into the Instance.
pub fn download_missing(list: &str, instance: &str, profile: &str) -> Command {
    Command::write(
        "modlist-fill",
        2,
        &[
            "modlist",
            "fill",
            list,
            "--instance",
            instance,
            "--profile",
            profile,
            "--no-install",
        ],
    )
}

/// [`download_missing`] for the one Mod `mod_id` of the list (the row's own Download): the same fill, so the same
/// stream of events, for that Mod's file only.
pub fn download_one(list: &str, instance: &str, profile: &str, mod_id: &str) -> Command {
    Command::write(
        "modlist-fill",
        2,
        &[
            "modlist",
            "fill",
            list,
            "--instance",
            instance,
            "--profile",
            profile,
            "--no-install",
            "--only",
            mod_id,
        ],
    )
}

/// The command that installs the one Mod `mod_id` of `list` from the downloads folder into `profile` (the row's own
/// Install): `raul modlist install` for that Mod only, with no plugin sort, which the page offers after.
pub fn install_one(list: &str, instance: &str, profile: &str, mod_id: &str) -> Command {
    Command::write(
        "modlist-install",
        2,
        &[
            "modlist",
            "install",
            list,
            "--instance",
            instance,
            "--profile",
            profile,
            "--no-sort",
            "--only",
            mod_id,
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exec::CancelHandle;
    use crate::fake::ScriptedExec;
    use crate::jobs::{JobSpec, cancel_job};
    use crate::registry::Action;
    use crate::service::CliService;
    use raul_ui_model::job::{JobEvent, JobId, JobState, JobTable};

    /// Runs `command` as a job, presses Cancel at its first progress, and says what the Cancel and the run came to.
    fn cancelled(command: &Command) {
        const START: &str = r#"{"stream":"modlist-fill","seq":1,"event":"start","to_fetch":2}"#;
        const DONE: &str = r#"{"stream":"modlist-fill","seq":9,"event":"done"}"#;
        let exec = ScriptedExec::new();
        exec.on_run(&[START, DONE], 0, "").on_cancel(&[], None, "");
        let service = CliService::new(exec);
        let id = JobId(1);
        let args = command.words[1..].to_vec();
        let spec = JobSpec::new(id, Action::Modlist, args).writing();
        let handle = CancelHandle::new();
        let mut table = JobTable::default();
        let mut asked = None;
        let out = service
            .run_job_cancellable(
                &spec,
                &mut |event| {
                    let progress = matches!(event, JobEvent::Progress { .. });
                    table.apply(event);
                    if progress {
                        asked = Some(cancel_job(&mut table, id, &handle));
                    }
                },
                &handle,
            )
            .unwrap();
        assert_eq!(asked, Some(Ok(())), "Cancel is taken");
        assert_eq!(out.code, None, "the run was cut off");
        assert!(!out.stdout.contains("done"), "{}", out.stdout);
        assert!(matches!(
            table.get(id).map(|j| j.state),
            Some(JobState::Finished(_))
        ));
    }

    #[test]
    fn cancelling_a_running_download_ends_it() {
        cancelled(&download_missing("tiny", "/inst", "Default"));
    }

    /// `raul modlist install` (and `fill` with its install) ends between two Mods when asked: it is offered Cancel,
    /// and the Cancel is taken and told to the run.
    #[test]
    fn a_running_collection_install_is_offered_cancel_and_told_to_stop() {
        for command in [
            install_missing("tiny", "/inst", "Default"),
            Command::write("modlist-install", 2, &["modlist", "install", "tiny"]),
        ] {
            let args = command.words[1..].to_vec();
            let spec = JobSpec::new(JobId(1), Action::Modlist, args).writing();
            assert!(spec.cancellable, "{:?}", command.words);
            let mut table = JobTable::default();
            table.apply(JobEvent::Started {
                id: JobId(1),
                op: "modlist".into(),
                writes: true,
                cancellable: spec.cancellable,
            });
            let handle = CancelHandle::new();
            assert_eq!(cancel_job(&mut table, JobId(1), &handle), Ok(()));
            assert!(handle.is_requested(), "the run is told to stop");
        }
    }

    #[test]
    fn the_download_fills_the_named_profile_and_stops_before_the_install() {
        let c = download_missing("tiny", "/inst", "Default");
        assert_eq!(c.id, "modlist-fill");
        assert!(c.writes);
        assert_eq!(c.words.last().map(String::as_str), Some("--no-install"));
        assert!(c.shown().contains("--no-install"));
    }

    #[test]
    fn a_single_download_names_its_mod_and_stops_before_the_install() {
        let c = download_one("tiny", "/inst", "Default", "alpha");
        assert_eq!(c.id, "modlist-fill");
        assert!(c.writes);
        assert!(c.words.iter().any(|w| w == "--no-install"));
        assert_eq!(
            c.words[c.words.len() - 2..],
            ["--only".to_owned(), "alpha".to_owned()]
        );
    }

    #[test]
    fn a_single_install_names_its_mod_and_skips_the_sort() {
        let c = install_one("tiny", "/inst", "Default", "alpha");
        assert!(c.writes);
        assert!(c.words.iter().any(|w| w == "--no-sort"));
        assert_eq!(
            c.words[c.words.len() - 2..],
            ["--only".to_owned(), "alpha".to_owned()]
        );
    }

    #[test]
    fn the_install_fills_the_named_profile_and_writes() {
        let c = install_missing("tiny", "/inst", "Default");
        assert_eq!(c.id, "modlist-fill");
        assert!(c.writes);
        assert_eq!(c.head, 2);
        assert_eq!(
            c.words,
            [
                "modlist",
                "fill",
                "tiny",
                "--instance",
                "/inst",
                "--profile",
                "Default"
            ]
        );
    }
}
