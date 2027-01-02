// SPDX-License-Identifier: GPL-3.0-only

//! `raul profile apply` and `raul profile finish`: by hand what a start of the game does before and after it. The rules
//! are in `nvmod_api::profile`.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::profile::{Action, CollectRequest, PlaceRequest, PrefixReport, collect, place};
use raul_core::versions::ProfileVersions;
use raul_job::{Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::KnownInstance;
use crate::env::Env;
use crate::instance::{clean, json, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

/// The page of these two commands.
const PAGE: &str = "profile-launch";

/// What `profile apply` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ProfileApplyRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `profile finish` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ProfileFinishRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
}

names_instance!(ProfileApplyRequest, ProfileFinishRequest);

/// What `profile apply` or `profile finish` did.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct PrefixChanged {
    /// The Profile that is in the Wine prefix. None when none is.
    pub profile: Option<String>,
    /// What was changed, one line each. Empty when there was nothing to change.
    pub changes: Vec<String>,
    /// What was left alone, and why.
    pub notes: Vec<String>,
    /// The whole report.
    pub report: Value,
}

/// What a plan holds: the report of the dry run, and a digest of the files of the Profile. The report names the files and
/// not what is in them.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Found {
    report: Value,
    state: Option<String>,
}

fn change(instance: &Path, action: &Action) -> String {
    let word = match action.action {
        "rmdir" => "remove the folder",
        other => other,
    };
    let path = Path::new(&action.path);
    let path = path.strip_prefix(instance).unwrap_or(path);
    format!("{word} {} ({})", path.display(), action.note)
}

/// What the report says, one line each, under the line `first`. Nothing without a change.
fn lines(instance: &Path, first: String, report: &PrefixReport) -> Vec<String> {
    if report.actions.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![first];
    // The folders that a run makes on the way are in no plan.
    let named = report.actions.iter().filter(|a| a.action != "mkdir");
    lines.extend(named.map(|action| change(instance, action)));
    if let Some(files) = report.staged_files {
        lines.push(format!(
            "the mods of the Profile were prepared again: {}",
            crate::instance::plural(files, "file")
        ));
    }
    lines
}

fn apply_lines(instance: &Path, report: &PrefixReport) -> Vec<String> {
    let profile = report.profile.as_deref().unwrap_or_default();
    let mut first = format!("place the Profile `{profile}` in the Wine prefix of the Instance");
    if let Some(previous) = report.previous.as_deref().filter(|name| *name != profile) {
        first =
            format!("{first}, in place of `{previous}`, which first gets what the game changed");
    }
    lines(instance, first, report)
}

fn finish_lines(instance: &Path, report: &PrefixReport) -> Vec<String> {
    let profile = report.profile.as_deref().unwrap_or_default();
    let first =
        format!("collect what the game changed in the Wine prefix into the Profile `{profile}`");
    lines(instance, first, report)
}

fn text(done: &PrefixChanged) -> String {
    let mut lines: Vec<String> = match (&done.profile, done.changes.as_slice()) {
        (None, _) => {
            vec!["no Profile is in the Wine prefix, so there is nothing to collect".to_owned()]
        }
        (Some(profile), []) => vec![format!(
            "nothing to change: the Profile `{profile}` and the Wine prefix agree"
        )],
        (_, [first, rest @ ..]) => std::iter::once(format!("done: {first}"))
            .chain(rest.iter().map(|line| format!("  {line}")))
            .collect(),
    };
    lines.extend(done.notes.iter().map(|note| format!("note: {note}")));
    lines.join("\n")
}

/// A digest of the files of `profile`, so that a plan is refused when one of them changed since.
fn state(folder: &Path, profile: Option<&str>) -> Option<String> {
    let versions = ProfileVersions::open(folder, Some(profile?), false).ok()?;
    versions.state().ok()
}

type Runs<R> =
    fn(&Path, &R, bool, &mut dyn ProgressSink, &CancelToken) -> Outcome<PrefixReport, Failure>;

/// The two phases of a job: `run` with and without the dry run, and `lines` for a person.
fn job<R>(
    env: &Env,
    spec: JobSpec,
    run: Runs<R>,
    lines: fn(&Path, &PrefixReport) -> Vec<String>,
) -> Result<Arc<dyn Job>, SpecError>
where
    R: crate::on_instance::NamesInstance + serde::de::DeserializeOwned + 'static,
{
    on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &R, progress, cancel| {
            run(&instance.folder, request, true, progress, cancel).map(|report| {
                let mut changes = lines(&instance.folder, &report);
                if !changes.is_empty() {
                    changes.extend(report.notes.iter().map(|note| format!("note: {note}")));
                }
                Planned {
                    changes,
                    data: Found {
                        state: state(&instance.folder, report.profile.as_deref()),
                        report: json(&report),
                    },
                }
            })
        },
        move |instance: &KnownInstance, request: R, _found: Found, progress, cancel| {
            run(&instance.folder, &request, false, progress, cancel).map(|report| PrefixChanged {
                profile: report.profile.clone(),
                changes: lines(&instance.folder, &report),
                notes: report.notes.clone(),
                report: json(&report),
            })
        },
        text,
        clean,
    )
}

/// `profile apply`.
fn apply(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileApplyRequest, PrefixChanged>(
        &["profile", "apply"],
        "Place a Profile in the Wine prefix of the Instance.",
        "Places the settings files, the plugin lists and the saves of a Profile where the game reads them in the Wine \
         prefix of the Instance, as each start of the game does. It is for a program that you start in that prefix \
         yourself; `raul profile finish` collects afterwards what it changed. What the game changed since the last time is \
         collected first, and files of your own are kept beside the Instance. The command shows each file and asks first; \
         --yes does not ask and --dry-run only shows. Exit code 2 when the Instance has no Wine prefix yet, as before the \
         first start and on Windows, or while the game runs.",
        PAGE,
    )
    .changes(true)
    .finish()?;
    job(
        env,
        spec,
        |folder, request: &ProfileApplyRequest, dry_run, progress, cancel| {
            let request = PlaceRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                dry_run,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| place(&request, progress, cancel),
                |report| report,
            )
        },
        apply_lines,
    )
}

/// `profile finish`.
fn finish(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProfileFinishRequest, PrefixChanged>(
        &["profile", "finish"],
        "Collect what the game changed in the Wine prefix into its Profile.",
        "Copies back what the game or another program changed in the settings files and the plugin lists in the Wine \
         prefix, into the Profile that `raul profile apply` or the last start of the game placed there. Saves need no copy: \
         the game writes them where they belong. The command shows each file and asks first; --yes does not ask and \
         --dry-run only shows. Exit code 2 when the Instance has no Wine prefix yet, or while the game runs.",
        PAGE,
    )
    .changes(true)
    .finish()?;
    job(
        env,
        spec,
        |folder, _request: &ProfileFinishRequest, dry_run, progress, cancel| {
            let request = CollectRequest {
                instance: folder.to_owned(),
                dry_run,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| collect(&request, progress, cancel),
                |report| report,
            )
        },
        finish_lines,
    )
}

pub(super) fn jobs(env: &Env) -> Result<Vec<Arc<dyn Job>>, SpecError> {
    Ok(vec![apply(env)?, finish(env)?])
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::Outcome;
    use serde_json::json;

    use crate::instance::tests::World;

    const APPLY: [&str; 2] = ["profile", "apply"];
    const FINISH: [&str; 2] = ["profile", "finish"];
    const PLACED: &str =
        "compatdata/pfx/drive_c/users/steamuser/AppData/Local/FalloutNV/plugins.txt";

    /// A world whose Instance has a Wine prefix that the game never ran in.
    fn with_prefix() -> World {
        let world = World::new();
        let user = "compatdata/pfx/drive_c/users/steamuser";
        std::fs::create_dir_all(world.folder().join(user)).unwrap();
        world
    }

    #[test]
    fn an_instance_without_a_prefix_is_refused() {
        let world = World::new();
        for path in [APPLY, FINISH] {
            let why = world.refused(&path, json!({}));
            assert!(why.contains("no Wine prefix"), "{why}");
        }
    }

    #[test]
    fn apply_shows_each_file_places_it_and_then_has_nothing_to_do() {
        let world = with_prefix();
        let plan = world.plan(&APPLY, json!({}));
        assert_eq!(
            plan.changes[0],
            "place the Profile `Default` in the Wine prefix of the Instance"
        );
        assert!(
            plan.changes
                .iter()
                .any(|line| line.contains("plugins.txt (")),
            "{:?}",
            plan.changes
        );
        assert!(
            plan.changes
                .last()
                .unwrap()
                .starts_with("note: no fallout.ini in the prefix"),
            "{:?}",
            plan.changes
        );
        let planned = plan.changes.clone();
        let Outcome::Completed(done) = world.apply(&APPLY, plan) else {
            panic!("not applied");
        };
        assert!(done.text.starts_with("done: place the Profile `Default`"));
        assert_eq!(
            done.value["changes"].as_array().unwrap().len() + 1,
            planned.len()
        );
        assert!(world.text(PLACED).contains("Alpha.esp"));
        let again = world.ok(&APPLY, json!({}));
        assert!(
            again.text.starts_with(
                "nothing to change: the Profile `Default` and the Wine prefix agree\nnote: "
            ),
            "{}",
            again.text
        );
    }

    #[test]
    fn finish_collects_what_the_game_wrote_into_the_profile_that_is_placed() {
        let world = with_prefix();
        assert_eq!(
            world.ok(&FINISH, json!({})).text,
            "no Profile is in the Wine prefix, so there is nothing to collect"
        );
        world.ok(&APPLY, json!({}));
        world.write(PLACED, b"FalloutNV.esm\r\nBeta.esp\r\n");
        let plan = world.plan(&FINISH, json!({}));
        assert_eq!(
            plan.changes[0],
            "collect what the game changed in the Wine prefix into the Profile `Default`"
        );
        let Outcome::Completed(done) = world.apply(&FINISH, plan) else {
            panic!("not applied");
        };
        assert_eq!(done.value["profile"], "Default");
        assert_eq!(
            world.text("profiles/Default/plugins.txt"),
            "FalloutNV.esm\nBeta.esp\n"
        );
    }

    #[test]
    fn a_plan_to_apply_is_out_of_date_when_the_profile_changed_since() {
        let world = with_prefix();
        let plan = world.plan(&APPLY, json!({}));
        world.ok(&["plugins", "disable"], json!({"plugins": ["Alpha.esp"]}));
        assert!(world.out_of_date(&APPLY, plan));
    }

    #[test]
    fn a_profile_that_takes_the_place_of_another_says_so() {
        let world = with_prefix();
        world.ok(&["profile", "create"], json!({"name": "Other"}));
        world.ok(&APPLY, json!({"profile": "Default"}));
        let plan = world.plan(&APPLY, json!({"profile": "Other"}));
        assert!(
            plan.changes[0]
                .ends_with("in place of `Default`, which first gets what the game changed"),
            "{:?}",
            plan.changes
        );
    }
}
