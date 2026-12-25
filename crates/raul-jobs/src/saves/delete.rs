// SPDX-License-Identifier: GPL-3.0-only

//! `raul saves delete`: saves into the trash of the Instance.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::Outcome;
use nvmod_api::saves as api;
use raul_job::{Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{ASKS, PAGE, SavesListed, read, saves_spec};
use crate::env::{Env, KnownInstance};
use crate::instance::clean;
use crate::nvmod::carry;
use crate::on_instance::on_instance;

/// What `saves delete` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SavesDeleteRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The Wine prefix that holds the saves of a Profile without saves of its own. Without it, the prefix of the
    /// Instance.
    #[serde(default)]
    pub prefix: Option<PathBuf>,
    /// The saves, by the names of their files that `saves list` shows.
    pub saves: Vec<String>,
}

/// The saves that are in the trash now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesDeleted {
    /// The Profile.
    pub profile: String,
    /// The folder of the saves.
    pub folder: PathBuf,
    /// The files that were moved: each save, and its co-save after it.
    pub files: Vec<String>,
    /// The folder in the trash that holds them.
    pub trashed_to: PathBuf,
}

/// What a plan to delete saves holds: the files that go, and all the saves there now.
#[derive(Debug, Serialize, Deserialize)]
struct Chosen {
    files: Vec<String>,
    now: SavesListed,
}

fn deleted_text(done: &SavesDeleted) -> String {
    format!(
        "moved to the trash of the Instance: {}\nto have them back, move them from {} to {}",
        done.files.join(", "),
        done.trashed_to.display(),
        done.folder.display()
    )
}

/// `saves delete`.
pub(super) fn delete(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = saves_spec(
        JobSpec::of::<SavesDeleteRequest, SavesDeleted>(
            &["saves", "delete"],
            "Move saves of a Profile to the trash.",
            &format!(
                "Moves saves, by the names that `raul saves list` shows, to the trash of the Instance, each with its \
                 co-save of the script extender. They stay there 14 days unless the Instance says otherwise. `raul \
                 instance undo` does not bring them back: move the files out of the trash yourself; the answer names \
                 the folder. Backups of the saves are left alone. It refuses while the game runs. {ASKS}"
            ),
            PAGE,
        )
        .positional("saves")
        .changes(true),
    )?;
    let of =
        |instance: &KnownInstance, profile: String, prefix, saves, dry_run| api::DeleteRequest {
            instance: instance.folder.clone(),
            profile: Some(profile),
            prefix,
            saves,
            dry_run,
        };
    on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &SavesDeleteRequest, progress, cancel| {
            let now = match read(
                &instance.folder,
                request.profile.as_ref(),
                request.prefix.as_ref(),
                progress,
                cancel,
            ) {
                Outcome::Completed(now) => now,
                Outcome::Cancelled => return Outcome::Cancelled,
                Outcome::Failed(failure) => return Outcome::Failed(failure),
            };
            let (profile, prefix) = (now.profile.clone(), request.prefix.clone());
            let which = of(instance, profile, prefix, request.saves.clone(), true);
            carry(
                progress,
                cancel,
                |progress, cancel| api::delete(&which, progress, cancel),
                |would| Planned {
                    changes: would
                        .files
                        .iter()
                        .map(|file| {
                            format!(
                                "move `{file}` of the Profile `{}` to the trash of the Instance",
                                would.profile
                            )
                        })
                        .collect(),
                    data: Chosen {
                        files: would.files,
                        now,
                    },
                },
            )
        },
        move |instance: &KnownInstance,
              request: SavesDeleteRequest,
              chosen: Chosen,
              progress,
              cancel| {
            let which = of(
                instance,
                chosen.now.profile,
                request.prefix,
                request.saves,
                false,
            );
            carry(
                progress,
                cancel,
                |progress, cancel| api::delete(&which, progress, cancel),
                |done| SavesDeleted {
                    profile: done.profile,
                    folder: done.dir,
                    files: done.files,
                    trashed_to: done.trashed_to.unwrap_or_default(),
                },
            )
        },
        deleted_text,
        clean,
    )
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::Outcome;
    use nvmod_testkit::{covers, ids};
    use serde_json::json;

    use crate::saves::tests::with_saves;

    const DELETE: &[&str] = &["saves", "delete"];

    #[test]
    fn a_save_goes_to_the_trash_with_its_cosave_and_a_backup_still_brings_it_back() {
        covers(&[ids::safety::saves::BACKUP_RESTORE]);
        let world = with_saves();
        world.ok(&["saves", "backup"], json!({}));
        let saves = world
            .folder()
            .join("profiles")
            .join("Default")
            .join("saves");
        let plan = world.plan(DELETE, json!({"saves": ["Save 1.fos"]}));
        assert_eq!(
            plan.changes,
            [
                "move `Save 1.fos` of the Profile `Default` to the trash of the Instance",
                "move `Save 1.nvse` of the Profile `Default` to the trash of the Instance",
            ]
        );
        let Outcome::Completed(done) = world.apply(DELETE, plan) else {
            panic!("not applied");
        };
        assert_eq!(done.value["files"], json!(["Save 1.fos", "Save 1.nvse"]));
        assert!(!saves.join("Save 1.fos").exists() && !saves.join("Save 1.nvse").exists());
        assert!(saves.join("Save 2.fos").is_file());
        let kept = std::path::PathBuf::from(done.value["trashed_to"].as_str().unwrap());
        assert_eq!(std::fs::read(kept.join("Save 1.fos")).unwrap(), b"made up");
        let trash = world.folder().join(".nvmod").join("trash").join("saves");
        assert_eq!(kept.parent().unwrap(), trash);
        // The trash counts them, and does not take them for something that is no longer known.
        let shown = world.ok(&["instance", "trash"], json!({}));
        assert_eq!(
            (&shown.value["files"], &shown.value["due"]),
            (&json!(2), &json!([]))
        );

        world.ok(&["saves", "restore"], json!({"id": "latest"}));
        assert_eq!(std::fs::read(saves.join("Save 1.fos")).unwrap(), b"made up");
        assert!(saves.join("Save 1.nvse").is_file());
    }

    #[test]
    fn a_name_that_is_no_save_is_refused_and_a_save_made_since_the_plan_makes_it_out_of_date() {
        let world = with_saves();
        let why = world.no_plan(DELETE, json!({"saves": ["Save 1.fos", "Gone.fos"]}));
        assert!(why.starts_with("there is no save `Gone.fos` in "), "{why}");
        let plan = world.plan(DELETE, json!({"saves": ["Save 1.fos"]}));
        world.write("profiles/Default/saves/Save 3.fos", b"made up");
        assert!(world.out_of_date(DELETE, plan));
    }
}
