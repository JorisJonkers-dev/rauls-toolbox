// SPDX-License-Identifier: GPL-3.0-only

//! The backup that a job on an Instance makes by itself before it changes the lists of a Profile. Which jobs, and when
//! one is due, is decided in [`nvmod_api::backup::automatic`]. Here it becomes the first line of the plan, and that line
//! is what the apply goes by: a plan without it makes no backup, and a plan with it is applied after the backup or not at
//! all.

use nvbase_jobs::{Failure, Outcome};
use nvmod_api::backup::automatic::{Automatic, Made, changes_lists};
use nvmod_api::uniform::failure_of;
use raul_job::{Done, JobSpec, Plan};
use serde_json::Value;

use crate::env::{Env, KnownInstance};

/// The line of a plan that says that a backup comes first.
fn line(profile: &str) -> String {
    format!(
        "first make a backup of the lists of the Profile `{profile}` (`raul config set backup.automatic off` turns this off)"
    )
}

fn of(instance: &KnownInstance, request: &Value) -> Option<Automatic> {
    let profile = request.get("profile").and_then(Value::as_str);
    Automatic::of(&instance.folder, profile)
}

/// `plan` with the line of the backup, when one is due before a change of the job of `spec`.
pub(super) fn said(
    env: &Env,
    spec: &JobSpec,
    instance: &KnownInstance,
    plan: Plan,
) -> Result<Plan, Failure> {
    let words: Vec<&str> = spec.path.iter().map(String::as_str).collect();
    if !env.automatic_backup || plan.changes.is_empty() || !changes_lists(&words) {
        return Ok(plan);
    }
    let Some(backup) = of(instance, &plan.request) else {
        return Ok(plan);
    };
    if !backup.due().map_err(|error| failure_of(&error))? {
        return Ok(plan);
    }
    let mut changes = vec![line(backup.profile())];
    changes.extend(plan.changes);
    Ok(Plan::new(&plan.job, plan.request, changes, plan.data))
}

/// `plan` as the job made it, and the backup that it says comes first.
pub(super) fn split(instance: &KnownInstance, plan: Plan) -> (Plan, Option<Automatic>) {
    let said = of(instance, &plan.request)
        .filter(|backup| plan.changes.first() == Some(&line(backup.profile())));
    if said.is_none() {
        return (plan, None);
    }
    let changes = plan.changes[1..].to_vec();
    (Plan::new(&plan.job, plan.request, changes, plan.data), said)
}

/// Makes the backup.
pub(super) fn make(backup: Automatic) -> Result<Made, Failure> {
    let profile = backup.profile().to_owned();
    backup.make().map_err(|error| {
        let mut failure = failure_of(&error);
        failure.summary = format!(
            "there is no backup of the lists of the Profile `{profile}`, so nothing was changed: {}. With `raul config set \
             backup.automatic off` Raul makes changes without one",
            failure.summary
        );
        failure
    })
}

/// The end of a job after its backup: the outcome names the backup, and so does a failure that left something changed.
pub(super) fn ended(outcome: Outcome<Done, Failure>, made: &Made) -> Outcome<Done, Failure> {
    let back = || format!("`raul backup restore {}` puts the lists back", made.id());
    match outcome {
        Outcome::Completed(mut done) => {
            done.text = format!("{}\n{}", done.text, back());
            Outcome::Completed(done)
        }
        Outcome::Cancelled => {
            let _ = made.after_a_failure();
            Outcome::Cancelled
        }
        Outcome::Failed(mut failure) => {
            if made.after_a_failure() {
                failure.summary = format!("{}. {}", failure.summary, back());
            }
            Outcome::Failed(failure)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use nvbase_jobs::FailureKind;
    use nvmod_testkit::{covers, ids};
    use raul_job::{Job, Planned, Verdict};
    use schemars::JsonSchema;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::instance::tests::World;
    use crate::on_instance::{NamesInstance, on_instance};

    const DISABLE: &[&str] = &["mods", "disable"];

    /// The Instance `main` of a machine that makes backups by itself.
    fn world() -> World {
        let mut world = World::new();
        world.env.automatic_backup = true;
        world
    }

    fn backups(world: &World) -> Vec<String> {
        let folder = world.folder().join(".nvmod").join("backups");
        let Ok(found) = std::fs::read_dir(folder.join("Default")) else {
            return Vec::new();
        };
        found
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }

    fn interval(world: &World, seconds: u64) {
        world.write(
            ".nvmod/backups.json",
            format!("{{\"interval_secs\": {seconds}}}").as_bytes(),
        );
    }

    fn off(world: &World, name: &str) -> bool {
        world
            .text("profiles/Default/modlist.txt")
            .contains(&format!("-{name}"))
    }

    #[test]
    fn a_change_of_the_lists_makes_a_backup_first_when_the_last_one_is_too_old() {
        covers(&[ids::safety::backup::AUTOMATIC_SNAPSHOT]);
        let world = world();
        interval(&world, u64::MAX);
        let plan = world.plan(DISABLE, json!({"mods": ["Alpha"]}));
        assert!(plan.changes.len() > 1, "{:?}", plan.changes);
        assert_eq!(plan.changes[0], line("Default"));
        assert!(backups(&world).is_empty(), "a preview makes none");

        let Outcome::Completed(done) = world.apply(DISABLE, plan) else {
            panic!("not applied");
        };
        let made = backups(&world);
        assert_eq!(made.len(), 1);
        let restore = format!("`raul backup restore {}` puts the lists back", made[0]);
        assert!(done.text.ends_with(&restore), "{}", done.text);
        assert!(off(&world, "Alpha"));
        world.ok(&["backup", "restore"], json!({"id": made[0]}));
        assert!(!off(&world, "Alpha"), "it holds the lists from before");

        // The last one is new enough now, and a change that is none needs no backup either.
        let plan = world.plan(DISABLE, json!({"mods": ["Alpha"]}));
        assert_ne!(plan.changes[0], line("Default"));
        interval(&world, 0);
        let plan = world.plan(DISABLE, json!({"mods": ["Gamma"]}));
        assert_eq!(plan.changes, Vec::<String>::new());
    }

    #[test]
    fn the_player_can_turn_it_off() {
        let mut world = world();
        world.env.automatic_backup = false;
        world.ok(DISABLE, json!({"mods": ["Alpha"]}));
        assert!(off(&world, "Alpha"));
        assert_eq!(backups(&world), Vec::<String>::new());
    }

    #[test]
    fn a_plan_stays_good_when_another_program_makes_a_backup_meanwhile() {
        let world = world();
        let plan = world.plan(DISABLE, json!({"mods": ["Alpha"]}));
        world.ok(&["backup", "create"], json!({}));
        assert!(matches!(world.apply(DISABLE, plan), Outcome::Completed(_)));
        assert!(off(&world, "Alpha"));
        assert_eq!(backups(&world).len(), 2, "the plan said that one is made");
    }

    #[test]
    fn without_the_backup_nothing_is_changed() {
        let world = world();
        // A backup holds files only, and this name is one of those it takes.
        world.write("profiles/Default/made-up.ini/file", b"made up");
        let before = world.text("profiles/Default/modlist.txt");
        let why = match world.run(DISABLE, json!({"mods": ["Alpha"]})) {
            Outcome::Failed(failure) => failure.summary,
            other => panic!("not failed: {other:?}"),
        };
        assert!(
            why.starts_with(
                "there is no backup of the lists of the Profile `Default`, so nothing was changed: "
            ),
            "{why}"
        );
        assert!(
            why.contains("raul config set backup.automatic off"),
            "{why}"
        );
        assert_eq!(world.text("profiles/Default/modlist.txt"), before);
    }

    #[derive(Debug, Default, Serialize, Deserialize, JsonSchema)]
    #[serde(default, deny_unknown_fields)]
    struct Break {
        /// The Instance.
        instance: Option<String>,
        /// Whether it changes the list before it stops.
        half: bool,
    }

    impl NamesInstance for Break {
        fn instance(&self) -> Option<&str> {
            self.instance.as_deref()
        }
    }

    /// A made-up job with the name of one that changes the lists, which always fails.
    fn breaks(env: &Env) -> Arc<dyn Job> {
        let spec = JobSpec::of::<Break, Break>(DISABLE, "Fails.", "Always fails.", "page")
            .changes(true)
            .finish()
            .unwrap();
        on_instance(
            env,
            spec,
            |_instance, _request: &Break, _progress, _cancel| {
                Outcome::Completed(Planned {
                    changes: vec!["fail".to_owned()],
                    data: (),
                })
            },
            |instance, request: Break, (), _progress, _cancel| {
                if request.half {
                    let list = instance.folder.join("profiles").join("Default");
                    std::fs::write(list.join("modlist.txt"), "+Alpha\r\n").unwrap();
                }
                Outcome::<Break, _>::Failed(Failure::failed("made up"))
            },
            |_| String::new(),
            |_| Verdict::Clean,
        )
        .unwrap()
    }

    #[test]
    fn a_change_that_fails_keeps_its_backup_only_when_the_lists_changed() {
        let world = world();
        let job = breaks(&world.env);
        let run = |half: bool| {
            let request = json!({"half": half});
            match job.run(
                request,
                &mut nvbase_jobs::NoProgress,
                &nvbase_jobs::CancelToken::new(),
            ) {
                Outcome::Failed(failure) => failure,
                other => panic!("not failed: {other:?}"),
            }
        };
        let failure = run(false);
        assert_eq!(
            (failure.kind, failure.summary.as_str()),
            (FailureKind::Failed, "made up")
        );
        assert_eq!(backups(&world), Vec::<String>::new());
        let failure = run(true);
        let made = backups(&world);
        assert_eq!(made.len(), 1);
        let whole = format!(
            "made up. `raul backup restore {}` puts the lists back",
            made[0]
        );
        assert_eq!(failure.summary, whole);
    }
}
