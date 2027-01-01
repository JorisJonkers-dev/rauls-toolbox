// SPDX-License-Identifier: GPL-3.0-only

//! `raul saves backups`: which backups of the saves there are.

use std::sync::Arc;

use nvmod_api::saves as api;
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::PAGE;
use crate::env::Env;
use crate::instance::{clean, reading};

/// What `saves backups` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SavesBackupsRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// One backup of the saves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesBackupLine {
    /// Its id, which `saves restore` takes.
    pub id: String,
    /// When it was made, in seconds since 1970. None when it cannot be read.
    pub created_unix: Option<i64>,
    /// How many saves it has, without their co-saves.
    pub saves: u64,
    /// How many files it has.
    pub files: u64,
    /// How large it is, in bytes.
    pub bytes: u64,
    /// Why it cannot be read, when it cannot.
    pub problem: Option<String>,
}

/// The backups of the saves of a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SavesBackupsListed {
    /// The Profile.
    pub profile: String,
    /// The backups, the newest first.
    pub backups: Vec<SavesBackupLine>,
}

fn text(found: &SavesBackupsListed) -> String {
    let mut lines = vec![format!(
        "{} of the saves of the Profile `{}`",
        crate::instance::plural(found.backups.len(), "backup"),
        found.profile
    )];
    lines.extend(found.backups.iter().map(|one| match &one.problem {
        Some(why) => format!("  {}  cannot be read: {why}", one.id),
        None => format!(
            "  {}  {}, {}",
            one.id,
            crate::instance::plural(one.saves, "save"),
            crate::instance::plural(one.bytes, "byte")
        ),
    }));
    lines.join("\n")
}

/// `saves backups`.
pub(super) fn backups(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SavesBackupsRequest, SavesBackupsListed>(
        &["saves", "backups"],
        "List the backups of the saves of a Profile.",
        "Lists the backups that `raul saves backup`, `raul saves restore` and `raul play` made of the saves of a Profile, \
         the newest first. Each has the id that `raul saves restore` takes. It reads only, and it does not compare the \
         files with their checksums; a restore does.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &SavesBackupsRequest, progress, cancel| {
            let list = api::BackupsRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
            };
            api::backups(&list, progress, cancel)
        },
        |_, found: api::BackupsOutput| SavesBackupsListed {
            profile: found.profile,
            backups: found
                .backups
                .into_iter()
                .map(|one| SavesBackupLine {
                    id: one.id,
                    created_unix: one.created_unix,
                    saves: one.saves as u64,
                    files: one.files as u64,
                    bytes: one.bytes,
                    problem: one.problem,
                })
                .collect(),
        },
        text,
        clean,
    ))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::saves::tests::with_saves;

    #[test]
    fn the_backups_are_listed_and_each_can_be_restored() {
        let world = with_saves();
        let backups = &["saves", "backups"];
        let none = world.ok(backups, json!({}));
        assert_eq!(none.text, "0 backups of the saves of the Profile `Default`");
        let made = world.ok(&["saves", "backup"], json!({}));
        let id = made.value["id"].as_str().unwrap();
        world.write("profiles/Default/saves/Save 1.fos", b"played on");
        world.ok(&["saves", "backup"], json!({}));
        let found = world.ok(backups, json!({}));
        assert_eq!(found.value["backups"].as_array().unwrap().len(), 2);
        let first = &found.value["backups"][1];
        assert_eq!(first["id"], id, "the newest one is above it");
        assert_eq!((&first["saves"], &first["files"]), (&json!(2), &json!(3)));
        assert_eq!(first["bytes"], made.value["bytes"]);
        assert!(
            found.text.ends_with(&format!("{id}  2 saves, 25 bytes")),
            "{}",
            found.text
        );
        world.ok(&["saves", "restore"], json!({"id": id}));
        assert_eq!(world.text("profiles/Default/saves/Save 1.fos"), "made up");
    }
}
