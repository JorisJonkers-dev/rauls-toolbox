// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist enable`: the Mods of a list on or off together.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvmod_api::mods::{self, Change, ChangeRequest};
use nvmod_api::{CancelToken, Outcome, Progress};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{PAGE, done, list_for, mods_of, names_list, with_list};
use crate::env::Env;
use crate::instance::{Ran, UNDO, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;
use crate::packages::some_of;

/// What `modlist enable` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct EnableRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Disable the Mods.
    pub off: bool,
}

names_list!(EnableRequest);
names_instance!(EnableRequest);

/// The Mods of a list that were enabled or disabled.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ListSwitched {
    /// The name of the list.
    pub list: String,
    /// The Profile.
    pub profile: String,
    /// Whether the Mods are enabled now.
    pub on: bool,
    /// How many Mods of the list the Profile has.
    pub present: usize,
    /// The Mods that were changed.
    pub mods: Vec<String>,
    /// The Mods that stay disabled, because the list has them off.
    pub kept_off: Vec<String>,
}

impl ListSwitched {
    fn line(&self) -> String {
        format!(
            "{} {} of `{}` in the Profile `{}`: {}",
            if self.on { "enable" } else { "disable" },
            crate::instance::plural(self.mods.len(), "mod"),
            self.list,
            self.profile,
            some_of(&self.mods)
        )
    }
}

fn switch(
    folder: &Path,
    found: &ListSwitched,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<()> {
    if found.mods.is_empty() {
        return Ok(Outcome::Done(()));
    }
    let mods = found.mods.clone();
    let request = ChangeRequest {
        instance: folder.to_owned(),
        profile: Some(found.profile.clone()),
        change: if found.on {
            Change::Enable { mods }
        } else {
            Change::Disable { mods }
        },
        dry_run,
    };
    done!(mods::change(&request, progress, cancel)?);
    Ok(Outcome::Done(()))
}

fn plan(
    env: &Env,
    folder: &Path,
    request: &EnableRequest,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<ListSwitched> {
    let list = list_for(env, request, folder)?;
    let rows = done!(mods_of(
        folder,
        request.profile.as_deref(),
        progress,
        cancel
    )?);
    let mut found = ListSwitched {
        list: list.id,
        profile: rows.profile,
        on: !request.off,
        present: 0,
        mods: Vec::new(),
        kept_off: Vec::new(),
    };
    for row in rows.mods.iter().map(|row| &row.row) {
        let mut entries = list.mods.iter();
        let entry = entries.find(|entry| entry.name.eq_ignore_ascii_case(&row.name));
        let Some(entry) = entry.filter(|_| row.kind == "mod" && row.installed) else {
            continue;
        };
        found.present += 1;
        if (row.state == "enabled") == found.on {
            continue;
        }
        if found.on && !entry.enabled {
            found.kept_off.push(row.name.clone());
        } else {
            found.mods.push(row.name.clone());
        }
    }
    done!(switch(folder, &found, true, progress, cancel)?);
    Ok(Outcome::Done(found))
}

fn text(done: &ListSwitched) -> String {
    let state = if done.on { "on" } else { "off" };
    let mut lines = vec![if done.present == 0 {
        format!(
            "the Profile `{}` has no Mod of `{}`, so there is nothing to change",
            done.profile, done.list
        )
    } else if done.mods.is_empty() {
        format!(
            "nothing to change: the Mods of `{}` in the Profile `{}` are {state} already",
            done.list, done.profile
        )
    } else {
        format!("done: {}", done.line())
    }];
    if !done.kept_off.is_empty() {
        let verb = if done.kept_off.len() == 1 {
            "stays"
        } else {
            "stay"
        };
        let them = if done.kept_off.len() == 1 {
            "it"
        } else {
            "them"
        };
        lines.push(format!(
            "{} {verb} off, because the list has {them} off; `raul mods enable` enables one: {}",
            crate::instance::plural(done.kept_off.len(), "mod"),
            some_of(&done.kept_off)
        ));
    }
    if !done.mods.is_empty() {
        lines.push(format!("undo with `{UNDO}`"));
    }
    lines.join("\n")
}

/// `modlist enable`.
pub(super) fn enable(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<EnableRequest, ListSwitched>(
        &["modlist", "enable"],
        "Enable or disable the Mods of a Mod list together.",
        "Enables the Mods of a list that the Profile has, as one change; with --off it disables them. A Mod that the \
         list itself has disabled stays off. The Mods keep their place and their groups. It shows which Mods it would \
         change and asks first; --yes does not ask and --dry-run only shows. `raul instance undo` undoes the change.",
        PAGE,
    ))
    .changes(true)
    .finish()?;
    let planning = env.clone();
    on_instance(
        env,
        spec,
        move |instance, request: &EnableRequest, progress, cancel| {
            let folder = &instance.folder;
            carry(
                progress,
                cancel,
                |progress, cancel| plan(&planning, folder, request, progress, cancel),
                |found| Planned {
                    changes: if found.mods.is_empty() {
                        Vec::new()
                    } else {
                        vec![found.line()]
                    },
                    data: found,
                },
            )
        },
        |instance, _: EnableRequest, found: ListSwitched, progress, cancel| {
            let folder = &instance.folder;
            carry(
                progress,
                cancel,
                |progress, cancel| switch(folder, &found, false, progress, cancel),
                |()| found.clone(),
            )
        },
        text,
        |_| Verdict::Clean,
    )
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::instance::tests::World;

    const ENABLE: [&str; 2] = ["modlist", "enable"];

    /// `Alpha`, which the Profile has on, `Gamma`, which it has off, and one that it lacks. `Beta` is the person's.
    fn list(gamma_on: bool) -> String {
        format!(
            r#"
schema = "raul-modlist/1"
id = "made-up"
name = "Made up"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "a"
name = "alpha"
source = {{ type = "manual", file_name = "Alpha.zip" }}

[[mods]]
id = "c"
name = "Gamma"
enabled = {gamma_on}
{why}
source = {{ type = "manual", file_name = "Gamma.zip" }}

[[mods]]
id = "d"
name = "Delta"
source = {{ type = "manual", file_name = "Delta.zip" }}
"#,
            why = if gamma_on {
                ""
            } else {
                "why_off = \"does not fit\""
            }
        )
    }

    fn asked(world: &World, off: bool) -> Value {
        json!({"file": world.root().join("list.toml"), "off": off})
    }

    fn states(world: &World) -> Vec<String> {
        let list = world.text("profiles/Default/modlist.txt");
        let lines = list.lines().filter(|line| !line.starts_with('#'));
        lines.map(str::to_owned).collect()
    }

    #[test]
    fn the_mods_of_a_list_go_off_and_on_together_and_those_of_the_person_stay() {
        let world = World::new();
        std::fs::write(world.root().join("list.toml"), list(true)).unwrap();
        let plan = world.plan(&ENABLE, asked(&world, true));
        assert_eq!(
            plan.changes,
            ["disable 1 mod of `made-up` in the Profile `Default`: Alpha"]
        );
        assert_eq!(
            states(&world),
            ["+Alpha", "+Beta", "-Gamma"],
            "a plan writes nothing"
        );
        world.ok(&ENABLE, asked(&world, true));
        assert_eq!(states(&world), ["-Alpha", "+Beta", "-Gamma"]);
        assert_eq!(world.plan(&ENABLE, asked(&world, true)).changes, [""; 0]);

        let plan = world.plan(&ENABLE, asked(&world, false));
        world.ok(&ENABLE, asked(&world, false));
        assert_eq!(states(&world), ["+Alpha", "+Beta", "+Gamma"]);
        assert!(world.out_of_date(&ENABLE, plan));
        world.ok(&["instance", "undo"], json!({}));
        assert_eq!(
            states(&world),
            ["-Alpha", "+Beta", "-Gamma"],
            "one undo takes all of it back"
        );
    }

    #[test]
    fn a_mod_that_the_list_has_off_stays_off_and_is_named() {
        let world = World::new();
        std::fs::write(world.root().join("list.toml"), list(false)).unwrap();
        let done = world.ok(&ENABLE, asked(&world, false));
        assert_eq!(done.value["mods"], json!([]));
        assert_eq!(
            done.text,
            "nothing to change: the Mods of `made-up` in the Profile `Default` are on already\n\
             1 mod stays off, because the list has it off; `raul mods enable` enables one: Gamma"
        );
        world.ok(&["profile", "create"], json!({"name": "Empty"}));
        let mut request = asked(&world, false);
        request["profile"] = "Empty".into();
        let done = world.ok(&ENABLE, request);
        assert!(
            done.text.contains("has no Mod of `made-up`"),
            "{}",
            done.text
        );
    }
}
