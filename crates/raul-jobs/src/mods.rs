// SPDX-License-Identifier: GPL-3.0-only

//! The Mods of an Instance: `raul mods`. The packages add `install`, `downloads` and `overwrite` to the group.
//!
//! Each job is a job of `nvmod-api` with the name of an Instance in the place of its folder; the rules are there.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::CancelToken;
use nvmod_api::Progress;
use nvmod_api::mods::{self as api, CategoryRef, Change, Edit, EditReport, SeparatorOp};
use nvmod_instance::NvmodInstance;
use raul_core::versions::versions_holding;
use raul_job::{Job, JobSpec, SpecError};
use serde::Serialize;

use crate::env::Env;
use crate::family::Family;
use crate::instance::{Changed, Ran, Shown, changing, clean, reading};

mod conflicts;
mod requests;
#[cfg(test)]
mod tests;

use requests::{
    AdoptRequest, CategoryLine, CategorySetRequest, ModCloneRequest, ModCreateRequest,
    ModFileRequest, ModLine, ModNoteRequest, ModRemoveRequest, ModsListRequest, ModsListed,
    ModsNamedRequest, ModsUnlisted, OfProfileRequest, RenameRequest, ReorderRequest,
    SeparatorAddRequest, SeparatorMoveRequest, SeparatorRemoveRequest, SeparatorRenameRequest,
    TreeChange, TreeLine, TreeRequest, TreeShown, UnlistedLine, needed,
};

const PAGE: &str = "mod-list-and-priority";

fn quoted(names: &[String]) -> String {
    names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn staged_again(lines: &mut Vec<String>, files: Option<usize>) {
    if let Some(files) = files {
        lines.push(format!(
            "the mods of the Profile were prepared again: {}",
            crate::instance::plural(files, "file")
        ));
    }
}

/// What a report of enable, disable or reorder says.
fn state_shown(report: &api::Report) -> Shown {
    let mut lines = Vec::new();
    if !report.changed.is_empty() {
        let names = quoted(&report.changed);
        lines.push(match report.action {
            "enable" => format!("enable {names} in the Profile `{}`", report.profile),
            "disable" => format!("disable {names} in the Profile `{}`", report.profile),
            _ => format!(
                "change the place of {names} in the mod list of the Profile `{}`",
                report.profile
            ),
        });
        if !report.plugins_deactivated.is_empty() {
            lines.push(format!(
                "no longer active, because no enabled mod has them: {}",
                report.plugins_deactivated.join(", ")
            ));
        }
        if !report.plugins_reactivated.is_empty() {
            lines.push(format!(
                "active again, where they were: {}",
                report.plugins_reactivated.join(", ")
            ));
        }
        staged_again(&mut lines, report.staged_files);
    }
    Shown {
        profile: Some(report.profile.clone()),
        lines,
        undo: report.journal.is_some(),
    }
}

/// What a report of a change to one Mod or one group says.
fn edit_shown(report: &EditReport) -> Shown {
    let mut lines = Vec::new();
    if report.status != "unchanged" {
        // A group is a folder whose name ends in `_separator`; a person knows it by its label.
        let label = |name: &str| name.strip_suffix("_separator").unwrap_or(name).to_owned();
        let name = &label(&report.name);
        let new = &label(report.new_name.as_deref().unwrap_or_default());
        let detail = report.detail.as_deref().unwrap_or_default();
        lines.push(match report.action {
            "remove" => format!("uninstall the mod `{name}` (it goes to the trash)"),
            "rename" => format!("rename the mod `{name}` to `{new}`"),
            "create" => format!("make the empty mod `{name}`"),
            "clone" => match detail.strip_prefix("copy of ") {
                Some(source) => format!("copy the mod `{source}` to `{name}`"),
                None => format!("make the mod `{name}` as a copy"),
            },
            "hide" => format!("hide the file `{detail}` of the mod `{name}`"),
            "unhide" => format!("show the file `{detail}` of the mod `{name}` again"),
            "note" if detail.is_empty() => format!("clear the note of the mod `{name}`"),
            "note" => format!("write the note of the mod `{name}`"),
            "separator-add" => format!("create the group `{name}`"),
            "separator-rename" => format!("rename the group `{name}` to `{new}`"),
            "separator-remove" => format!("delete the group `{name}`"),
            "separator-move" => format!("move the group `{name}` with its mods"),
            "adopt" => format!("list the mod `{name}` in the Profile `{}`", report.profile),
            other => format!("{other}: `{name}`"),
        });
        if report.action == "clone" && !report.listed {
            lines.push("its name makes it a backup, so it is not in the mod list".to_owned());
        }
        if !report.plugins_dropped.is_empty() {
            lines.push(format!(
                "its plugins leave the Load order: {}",
                report.plugins_dropped.join(", ")
            ));
        }
        if !report.dependants.is_empty() {
            lines.push(format!(
                "active plugins of other mods need it: {}",
                report.dependants.join(", ")
            ));
        }
        if !report.moved.is_empty() {
            lines.push(format!("moved with the group: {}", quoted(&report.moved)));
        }
        if !report.passed.is_empty() {
            lines.push(format!(
                "these change their place because of it: {}",
                quoted(&report.passed)
            ));
        }
        if report.action == "separator-remove" && !detail.is_empty() {
            lines.push(detail.to_owned());
        }
        if !report.other_profiles.is_empty() {
            lines.push(format!(
                "also in the Profiles: {}",
                quoted(&report.other_profiles)
            ));
        }
        for other in &report.other_profile_moves {
            lines.push(format!(
                "in the Profile `{}`: moves {}; these change their place: {}",
                other.profile,
                quoted(&other.moved),
                quoted(&other.passed)
            ));
        }
        if !report.other_profiles_unaffected.is_empty() {
            lines.push(format!(
                "Profiles that do not list it, left alone: {}",
                quoted(&report.other_profiles_unaffected)
            ));
        }
        staged_again(&mut lines, report.staged_files);
    }
    Shown {
        profile: Some(report.profile.clone()),
        lines,
        undo: report.journal.is_some(),
    }
}

/// Runs a change of the state or the place of Mods.
fn state(
    folder: &Path,
    profile: Option<&String>,
    change: Change,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<api::Report> {
    let request = api::ChangeRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
        change,
        dry_run,
    };
    api::change(&request, progress, cancel)
}

/// Runs a change to one Mod.
fn edit(
    folder: &Path,
    profile: Option<&String>,
    name: &str,
    edit: Edit,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<EditReport> {
    let request = api::EditRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
        name: name.to_owned(),
        edit,
        dry_run,
    };
    api::edit(&request, progress, cancel)
}

/// Runs a change to one separator.
fn separator(
    folder: &Path,
    profile: Option<&String>,
    op: SeparatorOp,
    all_profiles: bool,
    dry_run: bool,
    progress: &mut dyn Progress,
    cancel: &CancelToken,
) -> Ran<EditReport> {
    let request = api::SeparatorRequest {
        instance: folder.to_owned(),
        profile: profile.cloned(),
        op,
        all_profiles,
        dry_run,
    };
    api::separator(&request, progress, cancel)
}

/// A job of `nvmod-api` with a dry run, as [`changing`] takes it.
type Run<R, T> = fn(&Path, &R, bool, &mut dyn Progress, &CancelToken) -> Ran<T>;

const ASKS: &str = "The command shows what it would change and asks first; --yes does not ask and --dry-run only \
shows. One undo undoes the change.";

fn help(what: &str) -> String {
    format!("{what} {ASKS}")
}

fn listed(output: api::ListOutput) -> ModsListed {
    ModsListed {
        profile: output.profile,
        mods: output
            .mods
            .into_iter()
            .map(|found| ModLine {
                position: found.row.position as u64,
                name: found.row.name,
                state: found.row.state.to_owned(),
                kind: found.row.kind.to_owned(),
                installed: found.row.installed,
                group: found.row.group,
                categories: found
                    .categories
                    .into_iter()
                    .map(|category| CategoryLine {
                        id: category.id,
                        name: category.name,
                    })
                    .collect(),
                version: found.version,
                note: found.note,
                generated: found.generated,
            })
            .collect(),
    }
}

fn listed_text(list: &ModsListed) -> String {
    let mut lines = vec![format!(
        "the mod list of the Profile `{}`: {}, the highest priority first",
        list.profile,
        crate::instance::plural(list.mods.len(), "entry")
    )];
    lines.extend(list.mods.iter().map(|entry| {
        let mark = match entry.state.as_str() {
            "enabled" => '+',
            "disabled" => '-',
            _ => '*',
        };
        let note = match (entry.kind.as_str(), entry.installed) {
            ("separator", _) => " (group)",
            (_, false) => " (folder missing)",
            _ => "",
        };
        let categories = match entry.categories.as_slice() {
            [] => String::new(),
            some => {
                let names = some.iter().map(|category| match &category.name {
                    Some(name) => name.clone(),
                    None => category.id.to_string(),
                });
                format!("  [{}]", names.collect::<Vec<_>>().join(", "))
            }
        };
        let or_empty = |text: &Option<String>, before: &str| {
            text.as_ref()
                .map_or_default(|text| format!("{before}{text}"))
        };
        format!(
            "{:>4} {mark} {}{}{note}{categories}{}",
            entry.position,
            entry.name,
            or_empty(&entry.version, " "),
            or_empty(&entry.note, "  note: "),
        )
    }));
    lines.join("\n")
}

/// `mods list`.
fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ModsListRequest, ModsListed>(
        &["mods", "list"],
        "List the mods of a Profile in the order of their priority.",
        "Lists the mod list of a Profile, the highest priority first: the mod at the top wins a file that several \
         mods have. Each line has the position, the name, the version, the categories (the main one first) and the note of the mod. `+` marks an enabled mod, `-` a disabled one and `*` an entry that is not a mod of this Instance. \
         With --category, only the mods of that category. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &ModsListRequest, progress, cancel| {
            let list = api::ListRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                category: request.category,
            };
            api::list(&list, progress, cancel)
        },
        |_, output| listed(output),
        listed_text,
        clean,
    ))
}

/// `mods enable` and `mods disable`.
fn switch(env: &Env, on: bool) -> Result<Arc<dyn Job>, SpecError> {
    let (word, summary, what) = if on {
        (
            "enable",
            "Enable mods of a Profile.",
            "Enables mods of a Profile, so that their files are in the prepared mods. The plugins that were active \
             before the mod was disabled are active again, where they were. When the mods of the Profile have been \
             prepared, they are prepared again.",
        )
    } else {
        (
            "disable",
            "Disable mods of a Profile.",
            "Disables mods of a Profile: they stay installed and leave the prepared mods. A plugin that no enabled \
             mod has any more is no longer active. When the mods of the Profile have been prepared, they are prepared \
             again.",
        )
    };
    let spec =
        JobSpec::of::<ModsNamedRequest, Changed>(&["mods", word], summary, &help(what), PAGE)
            .positional("mods")
            .changes(true)
            .finish()?;
    let run: Run<ModsNamedRequest, api::Report> = if on {
        |folder: &Path,
         request: &ModsNamedRequest,
         dry_run,
         progress: &mut dyn Progress,
         cancel: &CancelToken| {
            let change = Change::Enable {
                mods: request.mods.clone(),
            };
            state(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        }
    } else {
        |folder: &Path,
         request: &ModsNamedRequest,
         dry_run,
         progress: &mut dyn Progress,
         cancel: &CancelToken| {
            let change = Change::Disable {
                mods: request.mods.clone(),
            };
            state(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        }
    };
    changing(env, spec, run, state_shown)
}

/// `mods reorder`.
fn reorder(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ReorderRequest, Changed>(
        &["mods", "reorder"],
        "Move a mod to another place of the mod list.",
        &help(
            "Moves one entry of the mod list to another place, and so changes its priority. Give one of --top, \
             --bottom, --before <name>, --after <name> or --position <n>. When the mods of the Profile have been \
             prepared, they are prepared again.",
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ReorderRequest, dry_run, progress, cancel| {
            let change = Change::Move {
                name: request.name.clone(),
                to: needed(request.place()?)?,
            };
            state(
                folder,
                request.profile.as_ref(),
                change,
                dry_run,
                progress,
                cancel,
            )
        },
        state_shown,
    )
}

/// A report of a removal with the saved versions that still list the Mod.
#[derive(Debug, Serialize)]
struct Removed {
    #[serde(flatten)]
    report: EditReport,
    /// Each Profile with saved versions that list the Mod, and how many.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    in_versions: Vec<(String, usize)>,
}

impl Removed {
    fn of(folder: &Path, report: EditReport) -> Self {
        let in_versions = NvmodInstance::open_read_only(folder)
            .ok()
            .and_then(|instance| {
                let profiles = instance.profile_names().ok()?;
                Some(
                    profiles
                        .into_iter()
                        .map(|profile| {
                            let versions = versions_holding(&instance, &profile, &report.name);
                            (profile, versions)
                        })
                        .filter(|(_, versions)| *versions > 0)
                        .collect(),
                )
            })
            .unwrap_or_default();
        Self {
            report,
            in_versions,
        }
    }

    fn shown(&self) -> Shown {
        let mut shown = edit_shown(&self.report);
        if !shown.lines.is_empty() {
            shown
                .lines
                .extend(self.in_versions.iter().map(|(profile, versions)| {
                    format!("saved versions of the Profile `{profile}` that need it: {versions}")
                }));
        }
        shown
    }
}

/// `mods remove`.
fn remove(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ModRemoveRequest, Changed>(
        &["mods", "remove"],
        "Uninstall a mod (it goes to the trash).",
        &help(
            "Uninstalls a mod: its folder goes to the trash of the Instance, its line leaves the mod list and its \
             plugins leave the Load order. It is refused when active plugins of other mods need its plugins, unless \
             --force is given. The plan says how many saved versions of a Profile still list it.",
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ModRemoveRequest, dry_run, progress, cancel| {
            let remove = api::RemoveRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                name: request.name.clone(),
                force: request.force,
                dry_run,
            };
            Ok(match api::remove(&remove, progress, cancel)? {
                nvmod_api::Outcome::Done(report) => {
                    nvmod_api::Outcome::Done(Removed::of(folder, report))
                }
                nvmod_api::Outcome::Cancelled => nvmod_api::Outcome::Cancelled,
            })
        },
        Removed::shown,
    )
}

/// `mods rename`.
fn rename(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<RenameRequest, Changed>(
        &["mods", "rename"],
        "Give a mod a new name.",
        &help("Gives the folder of a mod and its line in the mod list a new name."),
        PAGE,
    )
    .positional("name")
    .positional("to")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &RenameRequest, dry_run, progress, cancel| {
            let rename = Edit::Rename {
                to: request.to.clone(),
            };
            edit(
                folder,
                request.profile.as_ref(),
                &request.name,
                rename,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `mods create`.
fn create(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ModCreateRequest, Changed>(
        &["mods", "create"],
        "Make an empty mod.",
        &help(
            "Makes an empty mod, to put files into by hand. Its line goes to the top of the mod list unless a place \
             is given: --top, --bottom, --before <name>, --after <name> or --position <n>.",
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ModCreateRequest, dry_run, progress, cancel| {
            let create = Edit::Create {
                to: request.place()?,
            };
            edit(
                folder,
                request.profile.as_ref(),
                &request.name,
                create,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `mods clone`.
fn clone(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ModCloneRequest, Changed>(
        &["mods", "clone"],
        "Copy a mod.",
        &help(
            "Copies the folder of a mod. Without --to the copy is called `<name> backup`; a copy with such a name \
             is a backup and is not listed in the mod list. --hardlink makes hard links where the disk allows it.",
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ModCloneRequest, dry_run, progress, cancel| {
            let clone = Edit::Clone {
                name: request.to.clone(),
                hardlink: request.hardlink,
            };
            edit(
                folder,
                request.profile.as_ref(),
                &request.name,
                clone,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `mods hide` and `mods unhide`.
fn hide(env: &Env, hide: bool) -> Result<Arc<dyn Job>, SpecError> {
    let (word, summary, what) = if hide {
        (
            "hide",
            "Hide a file of a mod.",
            "Hides one file of a mod: the file gets the ending `.mohidden` and is no longer in the prepared mods, so \
             the same file of another mod, or of the game, is used.",
        )
    } else {
        (
            "unhide",
            "Show a hidden file of a mod again.",
            "Takes the ending `.mohidden` off a file of a mod again, so that it is in the prepared mods again.",
        )
    };
    let spec = JobSpec::of::<ModFileRequest, Changed>(&["mods", word], summary, &help(what), PAGE)
        .positional("name")
        .positional("file")
        .changes(true)
        .finish()?;
    let run: Run<ModFileRequest, EditReport> = if hide {
        |folder: &Path,
         request: &ModFileRequest,
         dry_run,
         progress: &mut dyn Progress,
         cancel: &CancelToken| {
            let hide = Edit::Hide {
                path: request.file.clone(),
            };
            edit(
                folder,
                request.profile.as_ref(),
                &request.name,
                hide,
                dry_run,
                progress,
                cancel,
            )
        }
    } else {
        |folder: &Path,
         request: &ModFileRequest,
         dry_run,
         progress: &mut dyn Progress,
         cancel: &CancelToken| {
            let unhide = Edit::Unhide {
                path: request.file.clone(),
            };
            edit(
                folder,
                request.profile.as_ref(),
                &request.name,
                unhide,
                dry_run,
                progress,
                cancel,
            )
        }
    };
    changing(env, spec, run, edit_shown)
}

/// `mods note`.
fn note(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ModNoteRequest, Changed>(
        &["mods", "note"],
        "Write the note of a mod.",
        &help("Writes the note of a mod, or clears it when no text is given."),
        PAGE,
    )
    .positional("name")
    .positional("text")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &ModNoteRequest, dry_run, progress, cancel| {
            let note = Edit::Note {
                text: request.text.clone().unwrap_or_default(),
            };
            edit(
                folder,
                request.profile.as_ref(),
                &request.name,
                note,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// What a change of the categories did, or would do.
#[derive(Debug, Serialize)]
struct CategoriesSet {
    #[serde(flatten)]
    report: EditReport,
    /// The categories of the Mod afterwards, the main one first.
    categories: Vec<CategoryRef>,
}

/// `mods category set`.
fn category_set(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<CategorySetRequest, Changed>(
        &["mods", "category", "set"],
        "Set the categories of a mod.",
        &help(
            "Sets the categories of a mod to the ones given, by name or by number, the main one first. The categories that \
             it had are replaced; without any it has none. The Instance knows its categories from the `categories.dat` of \
             Mod Organizer 2, and another category is refused. Nothing but the category of the mod changes.",
        ),
        PAGE,
    )
    .positional("name")
    .positional("categories")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &CategorySetRequest, dry_run, progress, cancel| {
            let wanted = api::CategoriesRequest {
                instance: folder.to_owned(),
                wanted: request.categories.clone(),
            };
            let categories = match api::find_categories(&wanted, progress, cancel)? {
                nvmod_api::Outcome::Done(found) => found,
                nvmod_api::Outcome::Cancelled => return Ok(nvmod_api::Outcome::Cancelled),
            };
            let set = Edit::Categories {
                ids: categories.iter().map(|category| category.id).collect(),
            };
            let profile = request.profile.as_ref();
            let done = edit(
                folder,
                profile,
                &request.name,
                set,
                dry_run,
                progress,
                cancel,
            )?;
            Ok(match done {
                nvmod_api::Outcome::Done(report) => {
                    nvmod_api::Outcome::Done(CategoriesSet { report, categories })
                }
                nvmod_api::Outcome::Cancelled => nvmod_api::Outcome::Cancelled,
            })
        },
        |set| {
            let mut shown = edit_shown(&set.report);
            if let Some(first) = shown.lines.first_mut() {
                let name = &set.report.name;
                let names: Vec<String> = set
                    .categories
                    .iter()
                    .map(|category| match &category.name {
                        Some(known) => format!("{known} ({})", category.id),
                        None => category.id.to_string(),
                    })
                    .collect();
                *first = if names.is_empty() {
                    format!("clear the categories of the mod `{name}`")
                } else {
                    format!(
                        "set the categories of the mod `{name}` to {}",
                        names.join(", ")
                    )
                };
            }
            shown
        },
    )
}

fn unlisted_text(found: &ModsUnlisted) -> String {
    if found.mods.is_empty() {
        return format!("the Profile `{}` lists every installed mod", found.profile);
    }
    let mut lines = vec![format!(
        "{} that the Profile `{}` does not list; `raul mods adopt` lists one",
        crate::instance::plural(found.mods.len(), "installed mod"),
        found.profile
    )];
    lines.extend(found.mods.iter().map(|entry| {
        if entry.listed_in.is_empty() {
            format!("  {}", entry.name)
        } else {
            format!(
                "  {} (listed in {})",
                entry.name,
                entry.listed_in.join(", ")
            )
        }
    }));
    lines.join("\n")
}

/// `mods unlisted`.
fn unlisted(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<OfProfileRequest, ModsUnlisted>(
        &["mods", "unlisted"],
        "List the installed mods that a Profile does not list.",
        "Lists the folders under `mods/` that the mod list of a Profile does not name, with the other Profiles that \
         do list them. `raul mods adopt` lists one. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &OfProfileRequest, progress, cancel| {
            let unlisted = api::UnlistedRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
            };
            api::unlisted(&unlisted, progress, cancel)
        },
        |_, output: api::UnlistedOutput| ModsUnlisted {
            profile: output.profile,
            mods: output
                .mods
                .into_iter()
                .map(|found| UnlistedLine {
                    name: found.name,
                    plugins: found.plugins,
                    listed_in: found.listed_in,
                })
                .collect(),
        },
        unlisted_text,
        clean,
    ))
}

/// `mods adopt`.
fn adopt(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<AdoptRequest, Changed>(
        &["mods", "adopt"],
        "List an installed mod in a Profile.",
        &help(
            "Adds a line to the mod list of a Profile for a mod that is installed and not listed there. The mod is \
             listed disabled unless --enabled is given, at the bottom unless a place is given. Nothing else changes.",
        ),
        PAGE,
    )
    .positional("name")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &AdoptRequest, dry_run, progress, cancel| {
            let adopt = api::AdoptRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                name: request.name.clone(),
                enabled: request.enabled,
                to: request.place()?,
                dry_run,
            };
            api::adopt(&adopt, progress, cancel)
        },
        edit_shown,
    )
}

fn tree_text(shown: &TreeShown) -> String {
    let scope = shown
        .under
        .as_ref()
        .map_or_else(String::new, |folder| format!(" under `{folder}`"));
    if !shown.without.is_empty() {
        let mut lines = vec![format!(
            "without {} the game would see {}{scope} for the Profile `{}`; {}:",
            quoted(&shown.without),
            crate::instance::plural(shown.files.len(), "file"),
            shown.profile,
            crate::instance::plural(shown.changes.len(), "change")
        )];
        lines.extend(shown.changes.iter().map(|change| match &change.to {
            Some(to) => format!("  {}  ({to} instead of {})", change.path, change.from),
            None => format!("  {}  (gone, from {})", change.path, change.from),
        }));
        return lines.join("\n");
    }
    let mut lines = vec![format!(
        "{} the game will see{scope} for the Profile `{}`",
        crate::instance::plural(shown.files.len(), "file"),
        shown.profile
    )];
    lines.extend(
        shown
            .files
            .iter()
            .map(|file| format!("  {}  ({})", file.path, file.provider)),
    );
    lines.join("\n")
}

/// `mods tree`.
fn tree(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<TreeRequest, TreeShown>(
        &["mods", "tree"],
        "Show the files the game will see, and where each comes from.",
        "Shows the files the game will see for a Profile, each with the mod it comes from, or the game. It is what \
         `raul profile stage` would prepare, and prepares nothing. --under shows one folder only. --without shows what \
         changes when an enabled mod is left out: the files that another mod or the game gives then, and the ones that \
         are gone. It reads only.",
        PAGE,
    )
    .finish()?;
    Ok(reading(
        env,
        spec,
        |folder, request: &TreeRequest, progress, cancel| {
            let tree = nvmod_api::tree::TreeRequest {
                instance: folder.to_owned(),
                profile: request.profile.clone(),
                path: request.under.clone(),
            };
            nvmod_api::tree::without(&tree, &request.without, progress, cancel)
        },
        |request, output: nvmod_api::tree::Without| TreeShown {
            profile: output.tree.profile,
            under: request.under.clone(),
            without: output.left_out,
            changes: output
                .changes
                .into_iter()
                .map(|change| TreeChange {
                    path: change.path,
                    from: change.from,
                    to: change.to,
                })
                .collect(),
            files: output
                .tree
                .entries
                .into_iter()
                .map(|entry| TreeLine {
                    path: entry.path,
                    provider: entry.provider,
                    source_path: entry.source_path,
                })
                .collect(),
        },
        tree_text,
        clean,
    ))
}

/// `mods separator add`.
fn separator_add(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SeparatorAddRequest, Changed>(
        &["mods", "separator", "add"],
        "Create a group in the mod list.",
        &help(
            "Creates a group: a line of the mod list that ends it. The entries above it, back to the group \
             before, are its mods. Say where it goes: --top, --bottom, --before <name>, --after <name> or \
             --position <n>.",
        ),
        PAGE,
    )
    .positional("label")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &SeparatorAddRequest, dry_run, progress, cancel| {
            let add = SeparatorOp::Add {
                label: request.label.clone(),
                to: needed(request.place()?)?,
            };
            separator(
                folder,
                request.profile.as_ref(),
                add,
                false,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `mods separator rename`.
fn separator_rename(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SeparatorRenameRequest, Changed>(
        &["mods", "separator", "rename"],
        "Give a group a new label.",
        &help("Gives a group a new label. --all-profiles renames it in the other Profiles that have it too."),
        PAGE,
    )
    .positional("label")
    .positional("to")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &SeparatorRenameRequest, dry_run, progress, cancel| {
            let rename = SeparatorOp::Rename {
                label: request.label.clone(),
                to: request.to.clone(),
            };
            separator(
                folder,
                request.profile.as_ref(),
                rename,
                request.all_profiles,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `mods separator remove`.
fn separator_remove(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SeparatorRemoveRequest, Changed>(
        &["mods", "separator", "remove"],
        "Delete a group from the mod list.",
        &help(
            "Deletes a group. The mods of it stay where they are and join the group below. \
             --all-profiles deletes it from the other Profiles that have it too.",
        ),
        PAGE,
    )
    .positional("label")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &SeparatorRemoveRequest, dry_run, progress, cancel| {
            let remove = SeparatorOp::Remove {
                label: request.label.clone(),
            };
            separator(
                folder,
                request.profile.as_ref(),
                remove,
                request.all_profiles,
                dry_run,
                progress,
                cancel,
            )
        },
        edit_shown,
    )
}

/// `mods separator move`.
fn separator_move(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<SeparatorMoveRequest, Changed>(
        &["mods", "separator", "move"],
        "Move a group with its mods.",
        &help(
            "Moves a group with every entry of it: --top, --bottom, or --before <label> or --after \
             <label> of another group. A position is refused. --all-profiles moves the group in the other \
             Profiles that have it too.",
        ),
        PAGE,
    )
    .positional("label")
    .changes(true)
    .finish()?;
    changing(
        env,
        spec,
        |folder, request: &SeparatorMoveRequest, dry_run, progress, cancel| {
            let to_place = SeparatorOp::Move {
                label: request.label.clone(),
                to: needed(request.place()?)?,
            };
            separator(
                folder,
                request.profile.as_ref(),
                to_place,
                request.all_profiles,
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
        .group(&["mods"], "Manage the mods of an Instance and their order.")
        .group(&["mods", "separator"], "Group the mod list.")
        .group(&["mods", "category"], "Say what kind of mod a mod is.")
        .job(list(env)?)
        .job(switch(env, true)?)
        .job(switch(env, false)?)
        .job(reorder(env)?)
        .job(remove(env)?)
        .job(rename(env)?)
        .job(create(env)?)
        .job(clone(env)?)
        .job(hide(env, true)?)
        .job(hide(env, false)?)
        .job(note(env)?)
        .job(category_set(env)?)
        .job(unlisted(env)?)
        .job(adopt(env)?)
        .job(conflicts::job(env)?)
        .job(tree(env)?)
        .job(separator_add(env)?)
        .job(separator_rename(env)?)
        .job(separator_remove(env)?)
        .job(separator_move(env)?))
}
