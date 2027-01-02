// SPDX-License-Identifier: GPL-3.0-only

//! Backups of the lists of a Profile: `raul backup`. Each job is a job of `nvmod-api` with the name of an Instance
//! in the place of its folder; the rules are there.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome, ProgressSink};
use nvmod_api::backup::{self as api, PruneOutput};
use raul_job::{Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{Changed, Shown, changing, clean, names_instance, reading};
use crate::nvmod::carry;
use crate::on_instance::on_instance;

const PAGE: &str = "backups";

/// What `backup list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BackupListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `backup create` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BackupCreateRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Copy the saves of the Profile into the backup too.
    pub with_saves: bool,
}

/// What `backup prune` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct BackupPruneRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// How many of the newest backups to keep. Without it, the number the Instance is set to.
    pub keep: Option<u64>,
    /// Also keep the newest backup of each of the last this many days, today included; the others of those days go.
    /// Without it, the number the Instance is set to.
    pub days: Option<u64>,
}

/// What `backup restore`, `backup pin` and `backup unpin` are asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SnapshotRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The backup, by the id that `backup list` shows.
    pub id: String,
}

names_instance!(
    BackupListRequest,
    BackupCreateRequest,
    BackupPruneRequest,
    SnapshotRequest,
);

/// One backup.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SnapshotLine {
    /// Its id: the time it was made, or `mo2-` and a time for a backup that Mod Organizer 2 made.
    pub id: String,
    /// `nvmod` for a backup of Raul, `mo2` for a backup that Mod Organizer 2 made.
    pub source: String,
    /// When it was made, in seconds since 1970.
    pub created_unix: i64,
    /// How many files it has.
    pub files: u64,
    /// How large it is, in bytes.
    pub bytes: u64,
    /// Whether it has the saves of the Profile.
    pub with_saves: bool,
    /// Whether it is pinned: `backup prune` keeps a pinned backup.
    pub pinned: bool,
    /// Why it cannot be read, when it cannot.
    pub problem: Option<String>,
}

/// The backups of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BackupsListed {
    /// The Profile.
    pub profile: String,
    /// The backups.
    pub snapshots: Vec<SnapshotLine>,
}

/// The backup that `backup create` made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SnapshotMade {
    /// The Profile.
    pub profile: String,
    /// The id of the backup.
    pub id: String,
    /// How many files it has.
    pub files: u64,
    /// Whether it has the saves of the Profile.
    pub with_saves: bool,
}

/// What `backup restore` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SnapshotRestored {
    /// The Profile.
    pub profile: String,
    /// The backup that was restored.
    pub restored: String,
    /// The backup of the state before. Restore it to undo.
    pub pre_restore: String,
    /// How many files were written.
    pub files: u64,
    /// The files of the Profile that the backup does not have, which were removed.
    pub removed: Vec<String>,
    /// How many files the mods of the Profile have, when they were prepared again.
    pub staged_files: Option<u64>,
}

/// What `backup pin` and `backup unpin` did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SnapshotPinned {
    /// The Profile.
    pub profile: String,
    /// The backup.
    pub id: String,
    /// Whether it is pinned now.
    pub pinned: bool,
}

fn listed(output: api::ListOutput) -> BackupsListed {
    BackupsListed {
        profile: output.profile,
        snapshots: output
            .snapshots
            .into_iter()
            .map(|found| SnapshotLine {
                id: found.id,
                source: found.source.to_owned(),
                created_unix: found.created_unix,
                files: found.files as u64,
                bytes: found.bytes,
                with_saves: found.with_saves,
                pinned: found.pinned,
                problem: found.problem,
            })
            .collect(),
    }
}

fn listed_text(list: &BackupsListed) -> String {
    if list.snapshots.is_empty() {
        return format!(
            "the Profile `{}` has no backup yet; create one with `raul backup create`",
            list.profile
        );
    }
    let mut lines = vec![format!(
        "{} of the Profile `{}`",
        crate::instance::plural(list.snapshots.len(), "backup"),
        list.profile
    )];
    lines.extend(list.snapshots.iter().map(|found| {
        format!(
            "  {}  {:<5} {}, {}{}{}{}",
            found.id,
            found.source,
            crate::instance::plural(found.files, "file"),
            crate::instance::plural(found.bytes, "byte"),
            if found.with_saves { ", with saves" } else { "" },
            if found.pinned { ", pinned" } else { "" },
            found
                .problem
                .as_ref()
                .map_or_else(String::new, |why| format!("  (cannot be read: {why})")),
        )
    }));
    lines.join("\n")
}

/// Reads the backups of the Profile of a request.
fn read(
    folder: &Path,
    profile: Option<&String>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<BackupsListed, Failure> {
    let request = api::ListRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
    };
    carry(
        progress,
        cancel,
        |progress, cancel| api::list(&request, progress, cancel),
        listed,
    )
}

/// `backup list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<BackupListRequest, BackupsListed>(
        &["backup", "list"],
        "List the backups of a Profile.",
        "Lists the backups of the lists of a Profile: those that Raul made, and the backups that Mod Organizer 2 \
         made of the same files. Each has the id that `raul backup restore` takes. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &BackupListRequest, progress, cancel| {
            let list = api::ListRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
            };
            api::list(&list, progress, cancel)
        },
        |_, output| listed(output),
        listed_text,
        clean,
    ))
}

/// `backup create`.
fn create(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<BackupCreateRequest, SnapshotMade>(
        &["backup", "create"],
        "Create a backup of the lists of a Profile.",
        "Creates a backup of a Profile: its mod list, its plugin lists and its settings files, and with --with-saves \
         its saves. The mods themselves are not copied. The command shows what it would do and asks first; --yes \
         does not ask and --dry-run only shows. `raul backup restore` restores a backup.",
        PAGE,
    )
    .changes(true)
    .finish()?;
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &BackupCreateRequest, progress, cancel| {
            read(&instance.folder, request.profile.as_ref(), progress, cancel).map(|found| {
                Planned {
                    changes: vec![format!(
                        "create a backup of the lists of the Profile `{}`{}",
                        found.profile,
                        if request.with_saves {
                            ", with its saves"
                        } else {
                            ""
                        }
                    )],
                    data: found.profile,
                }
            })
        },
        |instance: &KnownInstance,
         request: BackupCreateRequest,
         profile: String,
         progress,
         cancel| {
            let create = api::CreateRequest {
                instance: instance.folder.clone(),
                // The Profile of the plan, also when another one became the active one since.
                profile: Some(profile),
                with_saves: request.with_saves,
                now: None,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| api::create(&create, progress, cancel),
                |made| SnapshotMade {
                    profile: made.profile,
                    id: made.snapshot.id,
                    files: made.snapshot.files.len() as u64,
                    with_saves: made.snapshot.with_saves,
                },
            )
        },
        |made| {
            format!(
                "created the backup `{}` of the Profile `{}`: {}{}",
                made.id,
                made.profile,
                crate::instance::plural(made.files, "file"),
                if made.with_saves { ", with saves" } else { "" }
            )
        },
        clean,
    )
}

fn prune_shown(output: &PruneOutput) -> Shown {
    let mut lines = Vec::new();
    if !output.removed.is_empty() {
        lines.push(format!(
            "delete {} of the Profile `{}` for good: {}",
            crate::instance::plural(output.removed.len(), "backup"),
            output.profile,
            output.removed.join(", ")
        ));
        let verb = if output.kept.len() == 1 { "is" } else { "are" };
        lines.push(format!(
            "{} {verb} kept",
            crate::instance::plural(output.kept.len(), "backup")
        ));
    }
    Shown {
        profile: Some(output.profile.clone()),
        lines,
        undo: false,
    }
}

const PRUNE_HELP: &str = "Deletes old backups of a Profile. What stays is the newest --keep backups, the newest \
backup of each of the last --days days (today is the first of them), and every pinned one. The other backups of \
those days go too: with --keep 1 --days 14, a day with five backups keeps one. Without the two options the Instance \
says how many. A deleted backup is gone: there is no undo. The command shows which backups it would delete and asks \
first; --yes does not ask and --dry-run only shows.";

/// `backup prune`.
fn prune(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<BackupPruneRequest, Changed>(
        &["backup", "prune"],
        "Delete old backups of a Profile.",
        PRUNE_HELP,
        PAGE,
    )
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &BackupPruneRequest, dry_run, progress, cancel| {
            let size =
                |number: Option<u64>| number.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
            let prune = api::PruneRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                keep: size(request.keep),
                days: size(request.days),
                dry_run,
                now: None,
            };
            api::prune(&prune, progress, cancel)
        },
        prune_shown,
    )
}

fn restored_text(done: &SnapshotRestored) -> String {
    let mut lines = vec![
        format!(
            "restored the backup `{}` into the Profile `{}`: {}",
            done.restored,
            done.profile,
            crate::instance::plural(done.files, "file")
        ),
        format!(
            "the state before is the backup `{}`; restore it to undo",
            done.pre_restore
        ),
    ];
    if !done.removed.is_empty() {
        lines.push(format!(
            "removed, because the backup does not have them: {}",
            done.removed.join(", ")
        ));
    }
    if let Some(files) = done.staged_files {
        lines.push(format!(
            "the mods of the Profile were prepared again: {}",
            crate::instance::plural(files, "file")
        ));
    }
    lines.join("\n")
}

/// The backup that `id` names: its own id, or `latest` for the newest one that Raul made.
fn named<'a>(found: &'a BackupsListed, id: &str) -> Result<&'a SnapshotLine, Failure> {
    if id == "latest" {
        return found
            .snapshots
            .iter()
            .find(|snapshot| snapshot.source == "nvmod")
            .ok_or_else(|| Failure::refused("the profile has no backup yet"));
    }
    found
        .snapshots
        .iter()
        .find(|snapshot| snapshot.id == id)
        .ok_or_else(|| {
            Failure::refused(format!(
                "the profile has no backup `{id}` (see `raul backup list`)"
            ))
        })
}

/// `backup restore`.
fn restore(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SnapshotRequest, SnapshotRestored>(
        &["backup", "restore"],
        "Restore the lists of a Profile from a backup.",
        "Restores the lists of a Profile to how a backup has them. The id is one that `raul backup list` shows, or \
         `latest`. The state before is kept as a new backup first, so restoring that one undoes the restore. The \
         command shows what it would do and asks first; --yes does not ask and --dry-run only shows. A backup \
         made since the plan makes the plan out of date.",
        PAGE,
    )
    .positional("id")
    .changes(true)
    .finish()?;
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &SnapshotRequest, progress, cancel| {
            let found = match read(&instance.folder, request.profile.as_ref(), progress, cancel) {
                Outcome::Completed(found) => found,
                Outcome::Cancelled => return Outcome::Cancelled,
                Outcome::Failed(failure) => return Outcome::Failed(failure),
            };
            let snapshot = match named(&found, &request.id) {
                Ok(snapshot) => snapshot,
                Err(failure) => return Outcome::Failed(failure),
            };
            let mut changes = vec![format!(
                "restore the lists of the Profile `{}` from the backup `{}`",
                found.profile, snapshot.id
            )];
            if snapshot.with_saves {
                changes.push(
                    "restore its saves too: a save of the same name is replaced, and any other one stays"
                        .to_owned(),
                );
            }
            changes.push("the state of now is kept as a new backup first".to_owned());
            Outcome::Completed(Planned {
                changes,
                data: found,
            })
        },
        |instance: &KnownInstance,
         request: SnapshotRequest,
         found: BackupsListed,
         progress,
         cancel| {
            // The snapshot that the plan names, also when `latest` was asked for.
            let id = match named(&found, &request.id) {
                Ok(snapshot) => snapshot.id.clone(),
                Err(failure) => return Outcome::Failed(failure),
            };
            let restore = api::RestoreRequest {
                instance: instance.folder.clone(),
                profile: Some(found.profile),
                id,
                now: None,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| api::restore(&restore, progress, cancel),
                |done| SnapshotRestored {
                    profile: done.profile,
                    restored: done.restored,
                    pre_restore: done.pre_restore,
                    files: done.files as u64,
                    removed: done.removed,
                    staged_files: done.staged_files.map(|files| files as u64),
                },
            )
        },
        restored_text,
        clean,
    )
}

/// `backup pin` and `backup unpin`.
fn pin(env: &Env, pin: bool) -> Result<Arc<dyn Job>, SpecError> {
    let (word, summary, help) = if pin {
        (
            "pin",
            "Keep a backup when old ones are deleted.",
            "Pins a backup: `raul backup prune` never deletes a pinned backup. The command shows what it would \
             do and asks first; --yes does not ask and --dry-run only shows.",
        )
    } else {
        (
            "unpin",
            "Let a backup be deleted with the old ones again.",
            "Takes the pin off a backup, so that `raul backup prune` treats it like any other. The command shows \
             what it would do and asks first; --yes does not ask and --dry-run only shows.",
        )
    };
    let spec =
        JobSpec::of::<SnapshotRequest, SnapshotPinned>(&["backup", word], summary, help, PAGE)
            .positional("id")
            .changes(true)
            .finish()?;
    on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &SnapshotRequest, progress, cancel| {
            let found = match read(&instance.folder, request.profile.as_ref(), progress, cancel) {
                Outcome::Completed(found) => found,
                Outcome::Cancelled => return Outcome::Cancelled,
                Outcome::Failed(failure) => return Outcome::Failed(failure),
            };
            // Only a backup of Raul that can be read takes a pin, and any that is there lets go of one.
            let Some(snapshot) = found.snapshots.iter().find(|snapshot| {
                snapshot.id == request.id
                    && (!pin || (snapshot.source == "nvmod" && snapshot.problem.is_none()))
            }) else {
                return Outcome::Failed(Failure::refused(format!(
                    "`{}` is not a backup of profile `{}`",
                    request.id, found.profile
                )));
            };
            let changes = if snapshot.pinned == pin {
                Vec::new()
            } else if pin {
                vec![format!(
                    "pin the backup `{}` of the Profile `{}`, so that it is kept when old ones are deleted",
                    request.id, found.profile
                )]
            } else {
                vec![format!(
                    "take the pin off the backup `{}` of the Profile `{}`",
                    request.id, found.profile
                )]
            };
            Outcome::Completed(Planned {
                changes,
                data: found,
            })
        },
        move |instance: &KnownInstance,
              request: SnapshotRequest,
              found: BackupsListed,
              progress,
              cancel| {
            let change = api::PinRequest {
                instance: instance.folder.clone(),
                profile: Some(found.profile),
                id: request.id,
            };
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    if pin {
                        api::pin(&change, progress, cancel)
                    } else {
                        api::unpin(&change, progress, cancel)
                    }
                },
                |done| SnapshotPinned {
                    profile: done.profile,
                    id: done.id,
                    pinned: done.pinned,
                },
            )
        },
        |done| {
            if done.pinned {
                format!(
                    "pinned the backup `{}` of the Profile `{}`",
                    done.id, done.profile
                )
            } else {
                format!(
                    "took the pin off the backup `{}` of the Profile `{}`",
                    done.id, done.profile
                )
            }
        },
        clean,
    )
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(
            &["backup"],
            "Create and restore backups of the lists of a Profile.",
        )
        .job(list(env)?)
        .job(create(env)?)
        .job(prune(env)?)
        .job(restore(env)?)
        .job(pin(env, true)?)
        .job(pin(env, false)?))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::Outcome;
    use nvmod_instance::Game;
    use raul_job::Face;
    use serde_json::json;

    use crate::instance::tests::World;

    fn ids(world: &World) -> Vec<String> {
        let done = world.ok(&["backup", "list"], json!({}));
        done.value["snapshots"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap().to_owned())
            .collect()
    }

    fn create(world: &World) -> String {
        let made = world.ok(&["backup", "create"], json!({}));
        made.value["id"].as_str().unwrap().to_owned()
    }

    fn mods(world: &World) -> Vec<String> {
        let done = world.ok(&["mods", "list"], json!({}));
        done.value["mods"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                format!(
                    "{} {}",
                    row["name"].as_str().unwrap(),
                    row["state"].as_str().unwrap()
                )
            })
            .collect()
    }

    #[test]
    fn create_makes_a_backup_of_the_lists_and_list_shows_it() {
        let world = World::new();
        let none = world.ok(&["backup", "list"], json!({}));
        assert_eq!(
            none.text,
            "the Profile `Default` has no backup yet; create one with `raul backup create`"
        );
        let plan = world.plan(&["backup", "create"], json!({}));
        assert_eq!(
            plan.changes,
            ["create a backup of the lists of the Profile `Default`"]
        );
        assert!(ids(&world).is_empty(), "a plan makes nothing");
        let Outcome::Completed(made) = world.apply(&["backup", "create"], plan) else {
            panic!("not applied");
        };
        let id = made.value["id"].as_str().unwrap();
        assert_eq!(
            made.text,
            format!("created the backup `{id}` of the Profile `Default`: 4 files")
        );
        let listed = world.ok(&["backup", "list"], json!({}));
        assert_eq!(listed.value["snapshots"][0]["id"], id);
        assert_eq!(listed.value["snapshots"][0]["source"], "nvmod");
        assert_eq!(listed.value["snapshots"][0]["pinned"], false);
        assert!(
            listed.text.starts_with(&format!(
                "1 backup of the Profile `Default`\n  {id}  nvmod 4 files, "
            )),
            "{}",
            listed.text
        );
        let with_saves = world.plan(&["backup", "create"], json!({"with_saves": true}));
        assert!(with_saves.changes[0].ends_with(", with its saves"));
        let made = world.ok(&["backup", "create"], json!({"with_saves": true}));
        let back = world.plan(&["backup", "restore"], json!({"id": made.value["id"]}));
        assert_eq!(back.changes.len(), 3, "{:?}", back.changes);
        assert!(back.changes[1].contains("saves too"));
        let why = world.refused(&["backup", "create"], json!({"profile": "Nope"}));
        assert_eq!(why, "the Instance has no profile `Nope`");
    }

    #[test]
    fn restore_puts_the_lists_back_and_keeps_the_state_before_as_a_backup() {
        let world = World::new();
        let id = create(&world);
        world.ok(&["mods", "disable"], json!({"mods": ["Beta"]}));
        let plan = world.plan(&["backup", "restore"], json!({"id": "latest"}));
        assert_eq!(
            plan.changes,
            [
                format!("restore the lists of the Profile `Default` from the backup `{id}`"),
                "the state of now is kept as a new backup first".to_owned()
            ]
        );
        let Outcome::Completed(done) = world.apply(&["backup", "restore"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.value["restored"], id.as_str());
        assert_eq!(mods(&world)[1], "Beta enabled");
        let before = done.value["pre_restore"].as_str().unwrap().to_owned();
        assert!(
            done.text.contains(&format!(
                "the state before is the backup `{before}`; restore it to undo"
            )),
            "{}",
            done.text
        );
        world.ok(&["backup", "restore"], json!({"id": before}));
        assert_eq!(mods(&world)[1], "Beta disabled");
        let why = world.no_plan(&["backup", "restore"], json!({"id": "nope"}));
        assert!(why.starts_with("the profile has no backup `nope`"), "{why}");
    }

    #[test]
    fn a_plan_to_restore_the_latest_backup_is_out_of_date_when_one_was_made_since() {
        let world = World::new();
        let why = world.no_plan(&["backup", "restore"], json!({"id": "latest"}));
        assert_eq!(why, "the profile has no backup yet");
        create(&world);
        let newest = create(&world);
        let plan = world.plan(&["backup", "restore"], json!({"id": "latest"}));
        assert!(
            plan.changes[0].contains(&format!("`{newest}`")),
            "{:?}",
            plan.changes
        );
        create(&world);
        assert!(world.out_of_date(&["backup", "restore"], plan));
        assert_eq!(
            ids(&world).len(),
            3,
            "no backup of the state before was made"
        );
    }

    #[test]
    fn prune_deletes_old_backups_for_good_and_keeps_a_pinned_one() {
        let world = World::new();
        let old = create(&world);
        let new = create(&world);
        let pin = world.plan(&["backup", "pin"], json!({"id": old}));
        assert_eq!(
            pin.changes,
            [format!(
                "pin the backup `{old}` of the Profile `Default`, so that it is kept when old ones are deleted"
            )]
        );
        let Outcome::Completed(pinned) = world.apply(&["backup", "pin"], pin) else {
            panic!("not applied");
        };
        assert_eq!(
            pinned.text,
            format!("pinned the backup `{old}` of the Profile `Default`")
        );
        let again = world.plan(&["backup", "pin"], json!({"id": old}));
        assert!(again.changes.is_empty(), "nothing to ask");
        let request = json!({"keep": 1, "days": 0});
        let kept = world.ok(&["backup", "prune"], request.clone());
        assert_eq!(kept.text, "nothing to change");
        assert_eq!(ids(&world).len(), 2);
        let unpinned = world.ok(&["backup", "unpin"], json!({"id": old}));
        assert_eq!(unpinned.value["pinned"], false);
        let plan = world.plan(&["backup", "prune"], request);
        assert_eq!(
            plan.changes,
            [
                format!("delete 1 backup of the Profile `Default` for good: {old}"),
                "1 backup is kept".to_owned()
            ]
        );
        assert_eq!(ids(&world).len(), 2, "a plan deletes nothing");
        let Outcome::Completed(done) = world.apply(&["backup", "prune"], plan) else {
            panic!("not applied");
        };
        assert_eq!(done.value["undo"], false);
        assert!(!done.text.contains("undo"), "{}", done.text);
        assert_eq!(ids(&world), [new]);
        for word in ["pin", "unpin"] {
            let why = world.no_plan(&["backup", word], json!({"id": "nope"}));
            assert_eq!(why, "`nope` is not a backup of profile `Default`");
        }
    }

    #[test]
    fn prune_keeps_the_newest_backup_of_a_day_and_not_every_one_and_its_help_says_so() {
        let world = World::new();
        // Three backups of one day and one of the day after, at made-up times.
        let day = 1_700_006_400;
        let made: Vec<String> = [day, day + 60, day + 120, day + 86_400]
            .into_iter()
            .map(|now| {
                let request = nvmod_api::backup::CreateRequest {
                    instance: world.folder(),
                    profile: None,
                    with_saves: false,
                    now: Some(now),
                };
                let made = nvmod_api::backup::create(
                    &request,
                    &mut nvmod_api::NoProgress,
                    &nvbase_jobs::CancelToken::new(),
                );
                match made.unwrap() {
                    nvmod_api::Outcome::Done(done) => done.snapshot.id,
                    nvmod_api::Outcome::Cancelled => panic!("cancelled"),
                }
            })
            .collect();
        // Enough days for any clock.
        world.ok(&["backup", "prune"], json!({"keep": 0, "days": 100_000}));
        assert_eq!(ids(&world), [made[3].clone(), made[2].clone()]);
        let job = world.job(&["backup", "prune"]);
        let days = &job.spec().param("days").unwrap().help;
        for text in [days, &job.spec().help] {
            assert!(text.contains("newest backup of each of the last"), "{text}");
        }
    }

    #[test]
    fn a_plan_to_prune_is_out_of_date_when_a_backup_was_made_since() {
        let world = World::new();
        create(&world);
        create(&world);
        let plan = world.plan(&["backup", "prune"], json!({"keep": 1, "days": 0}));
        create(&world);
        assert!(world.out_of_date(&["backup", "prune"], plan));
        assert_eq!(ids(&world).len(), 3);
    }

    #[test]
    fn every_job_that_changes_a_backup_has_a_plan_and_is_offered_to_an_assistant() {
        let world = World::empty();
        for verb in ["create", "prune", "restore", "pin", "unpin"] {
            let job = world.job(&["backup", verb]);
            assert!(job.plans() && job.spec().changes, "{verb}");
            assert!(job.spec().faces.contains(Face::Mcp), "{verb}");
        }
        let list = world.job(&["backup", "list"]);
        assert!(!list.plans() && !list.spec().changes);
    }

    /// One life of an Instance through the jobs: made, filled with two Mods that have the same file, the conflict
    /// sorted out, staged, backed up, changed, and restored. The same steps for each game.
    #[test]
    fn an_instance_is_made_filled_sorted_out_staged_backed_up_and_restored() {
        for game in Game::ALL {
            a_life(&World::empty_of(game));
        }
    }

    fn a_life(world: &World) {
        world.ok(&["instance", "init"], json!({"game": world.game()}));
        world.ok(&["profile", "create"], json!({}));
        for (name, bytes) in [("Roads", &b"from roads"[..]), ("Rocks", &b"from rocks"[..])] {
            world.write(&format!("mods/{name}/textures/ground.txt"), bytes);
            world.write(
                &format!("mods/{name}/textures/{}.txt", name.to_lowercase()),
                b"own",
            );
        }
        let stray = world.ok(&["mods", "unlisted"], json!({}));
        assert_eq!(stray.value["mods"].as_array().unwrap().len(), 2);
        for name in ["Roads", "Rocks"] {
            world.ok(&["mods", "adopt"], json!({"name": name, "enabled": true}));
        }
        assert_eq!(mods(world), ["Roads enabled", "Rocks enabled"]);
        let found = world.ok(&["mods", "conflicts"], json!({}));
        assert_eq!(found.value["contested"], 1);
        assert!(
            found
                .text
                .ends_with("  textures/ground.txt: Roads over Rocks"),
            "{}",
            found.text
        );
        world.ok(&["mods", "reorder"], json!({"name": "Rocks", "top": true}));
        let staged = world.ok(&["profile", "stage"], json!({}));
        assert_eq!(staged.value["overridden"], 1);
        assert_eq!(
            world.text("staging/Default/data/textures/ground.txt"),
            "from rocks"
        );
        let backup = create(world);
        world.ok(&["mods", "disable"], json!({"mods": ["Rocks"]}));
        assert_eq!(
            world.text("staging/Default/data/textures/ground.txt"),
            "from roads",
            "a change builds the tree again"
        );
        let back = world.ok(&["backup", "restore"], json!({"id": backup}));
        assert_eq!(mods(world), ["Rocks enabled", "Roads enabled"]);
        assert!(back.value["staged_files"].is_number(), "{}", back.value);
        assert_eq!(
            world.text("staging/Default/data/textures/ground.txt"),
            "from rocks"
        );
    }
}
