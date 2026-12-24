// SPDX-License-Identifier: GPL-3.0-only

//! The plugins of a Profile: `raul plugins`. Each job is a job of `nvmod-api` with the name of an Instance in the
//! place of its folder; the rules are there.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::CancelToken;
use nvmod_api::plugins::{self as api, Change, EditReport, ListReport, Place};
use nvmod_api::{ErrorKind, JobError, Progress};
use raul_job::{Job, JobSpec, SpecError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::env::Env;
use crate::family::Family;
use crate::instance::{Changed, Ran, Shown, changing, clean, names_instance, reading};

// The page on the Load order shows these commands when the change that holds that page has landed.
const PAGE: &str = "mod-list-and-priority";

/// What `plugins list` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct PluginsListRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `plugins enable` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginsEnableRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The plugins, by the names of their files.
    pub plugins: Vec<String>,
    /// Enable the plugins that these need too.
    #[serde(default)]
    pub with_masters: bool,
}

/// What `plugins disable` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginsDisableRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The plugins, by the names of their files.
    pub plugins: Vec<String>,
}

/// What `plugins move` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginMoveRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The plugin, by the name of its file.
    pub name: String,
    /// Put it first, after the plugins that are always first.
    #[serde(default)]
    pub top: bool,
    /// Load it last.
    #[serde(default)]
    pub bottom: bool,
    /// Load it just before this plugin.
    #[serde(default)]
    pub before: Option<String>,
    /// Load it just after this plugin.
    #[serde(default)]
    pub after: Option<String>,
}

/// What `plugins lock` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginLockRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The plugin, by the name of its file.
    pub name: String,
    /// The position in the Load order to keep it at, counted from 1.
    pub position: u64,
}

/// What `plugins unlock` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PluginNameRequest {
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The plugin, by the name of its file.
    pub name: String,
}

names_instance!(
    PluginsListRequest,
    PluginsEnableRequest,
    PluginsDisableRequest,
    PluginMoveRequest,
    PluginLockRequest,
    PluginNameRequest,
);

fn list_text(report: &ListReport) -> String {
    let mut lines = vec![format!(
        "the Load order of the Profile `{}`: {} plugin(s), `*` marks an active one",
        report.profile,
        report.plugins.len()
    )];
    for plugin in &report.plugins {
        let mut notes = Vec::new();
        if plugin.forced {
            notes.push("always first".to_owned());
        }
        if let Some(at) = plugin.locked {
            notes.push(format!("locked at {at}"));
        }
        if !plugin.installed {
            notes.push("its file is missing".to_owned());
        }
        if plugin.masters_missing > 0 {
            let missing: Vec<&str> = plugin
                .masters
                .iter()
                .filter(|master| !master.present)
                .map(|master| master.name.as_str())
                .collect();
            notes.push(format!("needs {}, which is missing", missing.join(", ")));
        }
        if let Some(why) = &plugin.header_error {
            notes.push(format!("cannot be read: {why}"));
        }
        if let Some(provider) = &plugin.provider {
            notes.push(format!("from {provider}"));
        }
        lines.push(format!(
            "{:>4} {} {}{}",
            plugin.position,
            if plugin.active { '*' } else { ' ' },
            plugin.name,
            if notes.is_empty() {
                String::new()
            } else {
                format!("  ({})", notes.join("; "))
            }
        ));
    }
    lines.extend(report.locks.iter().filter(|lock| !lock.listed).map(|lock| {
        format!(
            "     a lock is kept for {}, which is not there (position {})",
            lock.name, lock.position
        )
    }));
    lines.join("\n")
}

/// What a report of a change to the Load order says.
fn edit_shown(report: &EditReport) -> Shown {
    let mut lines = Vec::new();
    if !report.changed.is_empty() {
        let names = report.changed.join(", ");
        lines.push(match report.action {
            "enable" => format!("make active in the Profile `{}`: {names}", report.profile),
            "disable" => format!("make inactive in the Profile `{}`: {names}", report.profile),
            "move" => format!(
                "change the place in the Load order of the Profile `{}` of: {names}",
                report.profile
            ),
            "lock" => {
                let at = |name: &String| {
                    report
                        .order
                        .iter()
                        .find(|row| row.name.eq_ignore_ascii_case(name))
                        .map_or_else(
                            || name.clone(),
                            |row| format!("{name} at position {}", row.position),
                        )
                };
                let kept: Vec<String> = report.changed.iter().map(at).collect();
                format!(
                    "keep in the Load order of the Profile `{}`: {}",
                    report.profile,
                    kept.join(", ")
                )
            }
            _ => format!(
                "no longer keep at its position in the Load order of the Profile `{}`: {names}",
                report.profile
            ),
        });
        if report.stamped > 0 && !report.dry_run {
            lines.push(format!(
                "the time of {} plugin file(s) was set, to match the Load order",
                report.stamped
            ));
        }
    }
    Shown {
        profile: Some(report.profile.clone()),
        lines,
        undo: report.journal.is_some(),
    }
}

/// Runs a change to the Load order.
fn change(
    folder: &Path,
    profile: Option<&String>,
    change: Change,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<EditReport> {
    let request = api::ChangeRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
        change,
        dry_run,
    };
    api::change(&request, progress, cancel)
}

const ASKS: &str = "The change writes the plugin lists of the Profile and sets the times of the plugin files to match \
the Load order. The command shows what it would change and asks first; --yes does not ask and --dry-run only shows. \
One undo takes the change back.";

fn help(what: &str) -> String {
    format!("{what} {ASKS}")
}

/// `plugins list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PluginsListRequest, ListReport>(
        &["plugins", "list"],
        "List the plugins of a Profile in the Load order.",
        "Lists the plugins of a Profile in the order the game loads them, with the Mod each comes from, the plugins \
         it needs that are missing, and the positions that are locked. `*` marks an active plugin. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &PluginsListRequest, progress, cancel| {
            let list = api::ListRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
            };
            api::list(&list, progress, cancel)
        },
        |_, report: ListReport| report,
        list_text,
        clean,
    ))
}

/// `plugins enable`.
fn enable(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PluginsEnableRequest, Changed>(
        &["plugins", "enable"],
        "Make plugins of a Profile active.",
        &help(
            "Makes plugins active, so that the game loads them. A plugin that needs another one that is not active \
             is refused, unless --with-masters makes those active too.",
        ),
        PAGE,
    )
    .positional("plugins")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &PluginsEnableRequest, dry_run, progress, cancel| {
            let enable = Change::Enable {
                names: request.plugins.clone(),
                with_masters: request.with_masters,
            };
            change(
                folder,
                request.profile.as_ref(),
                enable,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `plugins disable`.
fn disable(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PluginsDisableRequest, Changed>(
        &["plugins", "disable"],
        "Make plugins of a Profile inactive.",
        &help(
            "Makes plugins inactive: they stay in the Load order and the game does not load them.",
        ),
        PAGE,
    )
    .positional("plugins")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &PluginsDisableRequest, dry_run, progress, cancel| {
            let disable = Change::Disable {
                names: request.plugins.clone(),
            };
            change(
                folder,
                request.profile.as_ref(),
                disable,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// The one place of a request to move a plugin.
fn place(request: &PluginMoveRequest) -> Result<Place, JobError> {
    let mut places = Vec::new();
    if request.top {
        places.push(Place::Top);
    }
    if request.bottom {
        places.push(Place::Bottom);
    }
    if let Some(name) = &request.before {
        places.push(Place::Before(name.clone()));
    }
    if let Some(name) = &request.after {
        places.push(Place::After(name.clone()));
    }
    match (places.pop(), places.is_empty()) {
        (Some(place), true) => Ok(place),
        _ => Err(JobError::new(
            ErrorKind::Refused,
            "plugins.place",
            "say where it goes, once: top, bottom, before or after",
        )),
    }
}

/// `plugins move`.
fn move_one(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PluginMoveRequest, Changed>(
        &["plugins", "move"],
        "Move a plugin to another place of the Load order.",
        &help(
            "Moves one plugin in the Load order: --top, --bottom, --before <plugin> or --after <plugin>. A place \
             that the rules of the Load order do not allow is refused, with the reason.",
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &PluginMoveRequest, dry_run, progress, cancel| {
            let to_place = Change::Move {
                name: request.name.clone(),
                to: place(request)?,
            };
            change(
                folder,
                request.profile.as_ref(),
                to_place,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `plugins lock`.
fn lock(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PluginLockRequest, Changed>(
        &["plugins", "lock"],
        "Keep a plugin at one position of the Load order.",
        &help(
            "Locks a plugin to a position of the Load order, counted from 1: sorting and moving other plugins leave \
             it there.",
        ),
        PAGE,
    )
    .positional("name")
    .positional("position")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &PluginLockRequest, dry_run, progress, cancel| {
            let lock = Change::Lock {
                name: request.name.clone(),
                position: usize::try_from(request.position).unwrap_or(usize::MAX),
            };
            change(
                folder,
                request.profile.as_ref(),
                lock,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `plugins unlock`.
fn unlock(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PluginNameRequest, Changed>(
        &["plugins", "unlock"],
        "Let a plugin move in the Load order again.",
        &help("Takes the lock off a plugin, so that sorting may move it again."),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &PluginNameRequest, dry_run, progress, cancel| {
            let unlock = Change::Unlock {
                name: request.name.clone(),
            };
            change(
                folder,
                request.profile.as_ref(),
                unlock,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// The jobs and the groups of this family.
pub(crate) fn family(env: &Env) -> Result<Family, SpecError> {
    Ok(Family::new()
        .group(
            &["plugins"],
            "Manage the plugins of a Profile and their order.",
        )
        .job(list(env)?)
        .job(enable(env)?)
        .job(disable(env)?)
        .job(move_one(env)?)
        .job(lock(env)?)
        .job(unlock(env)?))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::Outcome;
    use raul_job::Face;
    use serde_json::json;

    use crate::instance::UNDO;
    use crate::instance::tests::World;

    fn order(world: &World) -> Vec<(String, bool)> {
        let done = world.ok(&["plugins", "list"], json!({}));
        done.value["plugins"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| {
                (
                    row["name"].as_str().unwrap().to_owned(),
                    row["active"].as_bool().unwrap(),
                )
            })
            .collect()
    }

    fn names(world: &World) -> Vec<String> {
        order(world).into_iter().map(|(name, _)| name).collect()
    }

    #[test]
    fn list_shows_the_load_order_with_the_mod_each_plugin_comes_from() {
        let world = World::new();
        let done = world.ok(&["plugins", "list"], json!({}));
        assert_eq!(done.value["profile"], "Default");
        assert_eq!(names(&world), ["FalloutNV.esm", "Beta.esp", "Alpha.esp"]);
        assert_eq!(done.value["plugins"][1]["provider"], "Beta");
        let lines: Vec<&str> = done.text.lines().collect();
        assert_eq!(
            lines[0],
            "the Load order of the Profile `Default`: 3 plugin(s), `*` marks an active one"
        );
        assert!(lines[1].starts_with("   1 * FalloutNV.esm  (always first; "));
        assert!(lines[2].starts_with("   2 * Beta.esp  (") && lines[2].ends_with("from Beta)"));
        let why = world.refused(&["plugins", "list"], json!({"profile": "Nope"}));
        assert_eq!(why, "the Instance has no profile `Nope`");
    }

    #[test]
    fn disable_and_enable_change_what_the_game_loads_and_say_how_to_undo() {
        let world = World::new();
        let request = json!({"plugins": ["Alpha.esp"]});
        let plan = world.plan(&["plugins", "disable"], request.clone());
        assert_eq!(
            plan.changes,
            ["make inactive in the Profile `Default`: Alpha.esp"]
        );
        let Outcome::Completed(done) = world.apply(&["plugins", "disable"], plan) else {
            panic!("not applied");
        };
        assert_eq!(
            done.text,
            format!("done: make inactive in the Profile `Default`: Alpha.esp\nundo with `{UNDO}`")
        );
        assert_eq!(order(&world)[2], ("Alpha.esp".to_owned(), false));
        let again = world.ok(&["plugins", "disable"], request.clone());
        assert_eq!(again.text, "nothing to change");
        let done = world.ok(&["plugins", "enable"], request);
        assert_eq!(
            done.value["changes"][0],
            "make active in the Profile `Default`: Alpha.esp"
        );
        assert_eq!(order(&world)[2], ("Alpha.esp".to_owned(), true));
        let why = world.refused(&["plugins", "enable"], json!({"plugins": ["Nope.esp"]}));
        assert!(why.contains("Nope.esp"), "{why}");
    }

    #[test]
    fn move_puts_a_plugin_at_one_place_and_refuses_none_two_and_an_unknown_plugin() {
        let world = World::new();
        let done = world.ok(
            &["plugins", "move"],
            json!({"name": "Alpha.esp", "before": "Beta.esp"}),
        );
        assert_eq!(done.value["undo"], true);
        assert_eq!(names(&world), ["FalloutNV.esm", "Alpha.esp", "Beta.esp"]);
        world.ok(
            &["plugins", "move"],
            json!({"name": "Alpha.esp", "bottom": true}),
        );
        assert_eq!(names(&world), ["FalloutNV.esm", "Beta.esp", "Alpha.esp"]);
        let once = "say where it goes, once: top, bottom, before or after";
        for request in [
            json!({"name": "Alpha.esp"}),
            json!({"name": "Alpha.esp", "top": true, "after": "Beta.esp"}),
        ] {
            assert_eq!(world.refused(&["plugins", "move"], request), once);
        }
        let why = world.refused(
            &["plugins", "move"],
            json!({"name": "Nope.esp", "top": true}),
        );
        assert_eq!(why, "`Nope.esp` is not in the Load order of this profile");
    }

    #[test]
    fn lock_keeps_a_plugin_at_its_position_and_unlock_lets_it_go() {
        let world = World::new();
        let done = world.ok(
            &["plugins", "lock"],
            json!({"name": "Beta.esp", "position": 2}),
        );
        assert_eq!(
            done.value["changes"][0],
            "keep in the Load order of the Profile `Default`: Beta.esp at position 2"
        );
        let listed = world.ok(&["plugins", "list"], json!({}));
        assert_eq!(listed.value["plugins"][1]["locked"], 2);
        assert!(listed.text.contains("locked at 2"), "{}", listed.text);
        world.ok(&["plugins", "unlock"], json!({"name": "Beta.esp"}));
        let listed = world.ok(&["plugins", "list"], json!({}));
        assert_eq!(listed.value["plugins"][1]["locked"], json!(null));
        let why = world.refused(
            &["plugins", "lock"],
            json!({"name": "Nope.esp", "position": 2}),
        );
        assert!(why.contains("Nope.esp"), "{why}");
    }

    #[test]
    fn a_plan_to_move_is_out_of_date_when_the_load_order_changed_since() {
        let world = World::new();
        let plan = world.plan(
            &["plugins", "move"],
            json!({"name": "Alpha.esp", "top": true}),
        );
        world.ok(&["plugins", "disable"], json!({"plugins": ["Beta.esp"]}));
        assert!(world.out_of_date(&["plugins", "move"], plan));
        assert_eq!(names(&world), ["FalloutNV.esm", "Beta.esp", "Alpha.esp"]);
    }

    #[test]
    fn every_job_that_changes_the_load_order_has_a_plan_and_is_offered_to_an_assistant() {
        let world = World::empty();
        for verb in ["enable", "disable", "move", "lock", "unlock"] {
            let job = world.job(&["plugins", verb]);
            assert!(job.plans() && job.spec().changes, "{verb}");
            assert!(job.spec().faces.contains(Face::Mcp), "{verb}");
        }
        let list = world.job(&["plugins", "list"]);
        assert!(!list.plans() && !list.spec().changes);
    }
}
