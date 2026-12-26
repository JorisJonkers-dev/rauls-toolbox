// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist list`, `show`, `plan` and `masters`: what is known, and what would happen. They read only.

use std::path::PathBuf;
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome as Ended, ProgressSink};
use nvmod_api::uniform::failure_of;
use nvmod_api::{Outcome, plugins};
use raul_job::{Entry, Job, JobSpec, SpecError, Verdict};
use raul_modlist::library::Origin;
use raul_modlist::plan::{self as rules, Acquire, Counts, NoResolver, State};
use raul_modlist::stack::{LayerInfo, Stack};
use raul_modlist::{Game, ModEntry, Target, masters as waits};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    PAGE, done, fits_the_game, library, maybe_stack, mods_of, names_list, present, stack_for,
    stack_of, with_list,
};
use crate::env::Env;
use crate::instance::clean;
use crate::nvmod::carry;

/// What `modlist list` is asked: nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ListsRequest {}

/// What `modlist show` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ShowRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
}

/// What `modlist plan` and `modlist masters` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct ListOfProfileRequest {
    /// The name of the list, as `raul modlist list` shows it.
    pub list: Option<String>,
    /// A file with the list, in the place of its name.
    pub file: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

names_list!(ShowRequest, ListOfProfileRequest);

/// A list that this machine has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListLine {
    /// The name that the commands take.
    pub id: String,
    /// The name for a person.
    pub name: Option<String>,
    /// How many Mods it names.
    pub mods: usize,
    /// Whether Raul carries it. The others were saved on this machine.
    pub bundled: bool,
    /// The names of the lists that it is based on. Their Mods are in its number.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub based_on: Vec<String>,
    /// Why the list cannot be read, when it cannot.
    pub problem: Option<String>,
}

/// The lists that this machine has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Lists {
    /// The lists, those that Raul carries first.
    pub lists: Vec<ListLine>,
    /// The names of the saved lists that were deleted and that `raul modlist restore` brings back.
    pub deleted: Vec<String>,
}

/// `modlist list`.
pub(super) fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ListsRequest, Lists>(
        &["modlist", "list"],
        "List the Mod lists that can be installed.",
        "Lists the Mod lists that Raul carries, and those that `raul modlist nexus --save` saved on this machine. The \
         first word of a line is the name that the other commands take. A last line names the saved lists that were \
         deleted and can come back.",
        PAGE,
    )
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |_: ListsRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let library = library(&env);
            let lists = library.lists().into_iter().map(|shelf| ListLine {
                id: shelf.id,
                bundled: shelf.origin == Origin::Bundled,
                name: shelf
                    .list
                    .as_ref()
                    .ok()
                    .map(|stack| stack.list.name.clone()),
                mods: shelf.list.as_ref().map_or(0, |stack| stack.list.mods.len()),
                based_on: shelf.list.as_ref().map_or_default(based_on),
                problem: shelf.list.err(),
            });
            Ended::<_, Failure>::Completed(Lists {
                lists: lists.collect(),
                deleted: library.deleted(),
            })
        },
        |found: &Lists| {
            let line = |list: &ListLine| match (&list.name, &list.problem) {
                (Some(name), _) => {
                    let on = match &list.based_on[..] {
                        [] => String::new(),
                        lists => format!(", based on {}", lists.join(" and ")),
                    };
                    format!("{}: {name}, {} Mods{on}", list.id, list.mods)
                }
                (None, why) => format!(
                    "{}: cannot be read: {}",
                    list.id,
                    why.as_deref().unwrap_or("unknown")
                ),
            };
            let mut lines: Vec<String> = found.lists.iter().map(line).collect();
            if !found.deleted.is_empty() {
                lines.push(format!(
                    "deleted, and `raul modlist restore <name>` brings one back: {}",
                    found.deleted.join(", ")
                ));
            }
            lines.join("\n")
        },
        clean,
    )))
}

/// The names of the lists that the list on top of `stack` is based on.
fn based_on(stack: &Stack) -> Vec<String> {
    let top = stack.layers.last();
    top.map_or_default(|layer| layer.based_on.clone())
}

/// A Mod of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListedMod {
    /// Its place in the list. 1 goes in first and loses every file conflict.
    pub position: usize,
    /// Its name in the list, which the commands take.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// The heading that it stands under.
    pub group: Option<String>,
    /// The list that brings it, when that is one that this list is based on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The lists that say something else of it than the one that brings it, the lowest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub changed_by: Vec<String>,
    /// Whether the list wants it. One that it does not want is listed with the reason.
    pub enabled: bool,
    /// Why the list does not want it.
    pub why_off: Option<String>,
    /// Its version.
    pub version: Option<String>,
    /// Where it comes from.
    pub get: Get,
    /// What a person does to get it, in the words of the list.
    pub how: Option<String>,
    /// Whether the list answers the questions of its installer.
    pub choices: bool,
}

impl ListedMod {
    fn of(stack: &Stack, position: usize, entry: &ModEntry) -> Self {
        let group = stack
            .list
            .groups
            .iter()
            .find(|group| Some(&group.id) == entry.group.as_ref());
        Self {
            position,
            id: entry.id.clone(),
            name: entry.name.clone(),
            group: group.map(|group| group.title.clone()),
            from: stack.from_below(&entry.id).map(str::to_owned),
            changed_by: stack
                .from
                .get(&entry.id)
                .map_or_default(|trail| trail.changed_by().to_owned()),
            enabled: entry.enabled,
            why_off: entry.why_off.clone(),
            version: entry.version.clone(),
            get: rules::acquire(&entry.source, &NoResolver).into(),
            how: entry.how.clone(),
            choices: entry.fomod.is_some(),
        }
    }
}

impl ListedMod {
    /// The list below that brings it, for a person. Empty when the list itself does.
    fn whence(&self) -> String {
        let from = self.from.as_ref();
        from.map_or_else(String::new, |list| format!(" (from `{list}`)"))
    }
}

/// Which way a Mod is got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum GetKind {
    /// From Nexus Mods.
    Nexus,
    /// From an address.
    Link,
    /// The person has to find it.
    Manual,
    /// A Component makes it from the game files of the person.
    Tool,
    /// A Component makes it when the other Mods are in.
    Generated,
    /// Raul makes it.
    Addon,
}

/// Where a Mod comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Get {
    /// Which way it is got.
    pub how: GetKind,
    /// The page or the address to open.
    pub page: Option<String>,
    /// The number of the file at Nexus Mods, as text.
    pub file_id: Option<String>,
    /// The name of the archive.
    pub file_name: Option<String>,
    /// Its size in bytes.
    pub size: Option<u64>,
    /// What to know before.
    pub note: Option<String>,
    /// The Component or the add-on that makes it.
    pub maker: Option<String>,
}

impl From<Acquire> for Get {
    fn from(from: Acquire) -> Self {
        let only = |how| Self {
            how,
            page: None,
            file_id: None,
            file_name: None,
            size: None,
            note: None,
            maker: None,
        };
        let made = |how, by| Self {
            maker: Some(by),
            ..only(how)
        };
        match from {
            Acquire::Nexus {
                page,
                file_id,
                file_name,
                size,
            } => Self {
                page: Some(page),
                file_id: file_id.map(|id| id.to_string()),
                file_name,
                size,
                ..only(GetKind::Nexus)
            },
            Acquire::Link {
                url,
                file_name,
                note,
            } => Self {
                page: Some(url),
                file_name,
                note,
                ..only(GetKind::Link)
            },
            Acquire::Manual { file_name, note } => Self {
                file_name,
                note,
                ..only(GetKind::Manual)
            },
            Acquire::Tool { tool } => made(GetKind::Tool, tool),
            Acquire::Generated { tool } => made(GetKind::Generated, tool),
            Acquire::Addon { id } => made(GetKind::Addon, id),
        }
    }
}

impl Get {
    /// The same for a person.
    fn text(&self) -> String {
        let by = self.maker.as_deref().unwrap_or_default();
        let from = match self.how {
            GetKind::Nexus | GetKind::Link | GetKind::Manual => self
                .page
                .as_deref()
                .unwrap_or("find it yourself; the list knows no page")
                .to_owned(),
            GetKind::Tool => format!("{by} makes it from your own game files"),
            GetKind::Generated => format!("{by} makes it when the other Mods are in"),
            GetKind::Addon => format!("Raul makes it (the add-on {by})"),
        };
        let file = self
            .file_name
            .iter()
            .map(|name| format!(", the file {name}"));
        let note = self.note.iter().map(|note| format!(" ({note})"));
        std::iter::once(from).chain(file).chain(note).collect()
    }
}

/// A Mod that a list takes out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListTakesOut {
    /// Its name in the list below.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// Why it is out.
    pub why: String,
}

/// What one of the lists does that a list is made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListLayer {
    /// The name that the commands take.
    pub id: String,
    /// The name for a person.
    pub name: String,
    /// The lists that it is based on.
    pub based_on: Vec<String>,
    /// How many Mods it adds.
    pub adds: usize,
    /// The Mods of the lists below that it says something else of, by their ids.
    pub changes: Vec<String>,
    /// How many Mods of the lists below it only gives another place.
    pub moves: usize,
    /// The Mods of the lists below that it takes out.
    pub removes: Vec<ListTakesOut>,
}

impl From<LayerInfo> for ListLayer {
    fn from(layer: LayerInfo) -> Self {
        let removes = layer.removes.into_iter().map(|out| ListTakesOut {
            id: out.id,
            name: out.name,
            why: out.why,
        });
        Self {
            removes: removes.collect(),
            id: layer.id,
            name: layer.name,
            based_on: layer.based_on,
            adds: layer.adds,
            changes: layer.changes,
            moves: layer.moves,
        }
    }
}

impl ListLayer {
    /// What it does, for a person.
    fn lines(&self) -> Vec<String> {
        let mut does = vec![format!("adds {} Mods", self.adds)];
        if !self.changes.is_empty() {
            does.push(format!("changes {}", self.changes.join(", ")));
        }
        if self.moves > 0 {
            does.push(format!("puts {} in another place", self.moves));
        }
        let head = format!("  {} ({}): {}", self.name, self.id, does.join(", "));
        let out = self.removes.iter();
        std::iter::once(head)
            .chain(out.map(|out| format!("    without {}: {}", out.name, out.why)))
            .collect()
    }
}

/// A list of Mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListShown {
    /// The name that the commands take.
    pub id: String,
    /// The name for a person.
    pub name: String,
    /// What the list is.
    pub description: Option<String>,
    /// Whether the list needs Tale of Two Wastelands.
    pub ttw: bool,
    /// The games that a person must own: `fnv` and `fo3`.
    pub requires: Vec<String>,
    /// The lists that it is made of, the lowest first and the list itself last. Only the list itself when it is based on no
    /// other one.
    pub layers: Vec<ListLayer>,
    /// What the list says of Mods that the lists below it do not have any more, and where two of those differ.
    pub notes: Vec<String>,
    /// The Mods, in the order in which they go in.
    pub mods: Vec<ListedMod>,
}

fn list_text(list: &ListShown) -> String {
    let off = list.mods.iter().filter(|entry| !entry.enabled).count();
    let mut lines = vec![format!(
        "{} ({}): {} Mods, {off} of them switched off by the list",
        list.name,
        list.id,
        list.mods.len()
    )];
    lines.extend(list.description.clone());
    let games = list.requires.iter().map(|word| {
        let game = Game::ALL.into_iter().find(|game| game.word() == word);
        game.map_or(word.as_str(), |game| game.values().name)
    });
    let games = games.collect::<Vec<_>>().join(" and ");
    if !games.is_empty() {
        let ttw = if list.ttw {
            ", with Tale of Two Wastelands installed (`raul ttw install`)"
        } else {
            ""
        };
        lines.push(format!("needs {games}{ttw}"));
    }
    if let [.., _, _] = &list.layers[..] {
        lines.push("the lists that it is made of, the lowest first:".to_owned());
        lines.extend(list.layers.iter().flat_map(ListLayer::lines));
    }
    lines.extend(list.notes.iter().cloned());
    for entry in &list.mods {
        let version = entry
            .version
            .as_ref()
            .map_or_else(String::new, |version| format!(" {version}"));
        let off = match &entry.why_off {
            Some(why) if !entry.enabled => format!(" (switched off: {why})"),
            _ => String::new(),
        };
        lines.push(format!(
            "{:>4}. {}{version}{}{off}",
            entry.position,
            entry.name,
            entry.whence()
        ));
    }
    lines.join("\n")
}

/// `modlist show`.
pub(super) fn show(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<ShowRequest, ListShown>(
        &["modlist", "show"],
        "Show what a Mod list holds.",
        "Shows the Mods of a list in the order in which they go in, and what the list needs. With --json it also says \
         where each one comes from. It reads only.",
        PAGE,
    ))
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: ShowRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let shown = stack_of(&env, &request).map(|stack| (mods_in(&stack), stack));
            let shown = shown.map(
                |(
                    mods,
                    Stack {
                        list,
                        layers,
                        notes,
                        ..
                    },
                )| ListShown {
                    mods,
                    layers: layers.into_iter().map(ListLayer::from).collect(),
                    notes,
                    ttw: list.target == Target::Ttw,
                    id: list.id,
                    name: list.name,
                    description: list.description,
                    requires: match list.game {
                        Game::Fo3 if list.requires.is_empty() => vec![list.game.word().to_owned()],
                        _ => list.requires,
                    },
                },
            );
            Ended::from_result(shown.map_err(|error| failure_of(&error)))
        },
        list_text,
        clean,
    )))
}

fn mods_in(stack: &Stack) -> Vec<ListedMod> {
    let entries = stack.list.mods.iter().enumerate();
    entries
        .map(|(at, entry)| ListedMod::of(stack, at + 1, entry))
        .collect()
}

/// A Mod of a list, and whether the Profile has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlannedMod {
    /// Whether the Profile has it.
    pub state: State,
    /// What the list says of it.
    #[serde(flatten)]
    pub entry: ListedMod,
}

/// What a Profile has and lacks of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListPlan {
    /// The name of the list.
    pub list: String,
    /// The Profile.
    pub profile: String,
    /// How many Mods are in each state.
    pub counts: Counts,
    /// What the list says of Mods that the lists below it do not have any more, and where two of those differ.
    pub notes: Vec<String>,
    /// The Mods, in the order in which they go in.
    pub mods: Vec<PlannedMod>,
}

fn plan_text(plan: &ListPlan) -> String {
    let Counts {
        present,
        missing,
        skipped,
    } = plan.counts;
    let mut lines = vec![format!(
        "the Profile `{}` has {present} of the Mods of `{}` and lacks {missing}; the list switches {skipped} off",
        plan.profile, plan.list
    )];
    lines.extend(plan.notes.iter().cloned());
    let missing = plan.mods.iter().filter(|row| row.state == State::Missing);
    for row in missing {
        let ListedMod {
            position,
            name,
            get,
            how,
            ..
        } = &row.entry;
        let whence = row.entry.whence();
        lines.push(format!("{position:>4}. {name}{whence}: {}", get.text()));
        lines.extend(how.iter().map(|how| format!("      {how}")));
    }
    lines.join("\n")
}

/// `modlist plan`.
pub(super) fn plan(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<ListOfProfileRequest, ListPlan>(
        &["modlist", "plan"],
        "Show which Mods of a list a Profile has, and where to get the others.",
        "Compares a Mod list with a Profile: which of its Mods are there, which are not, and the page or the address of \
         each one that is not. It reads only and asks no server.",
        PAGE,
    ))
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: ListOfProfileRequest,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken| {
            let folder = match env.resolve_instance(request.instance.as_deref()) {
                Ok(instance) => &instance.folder,
                Err(failure) => return Ended::Failed(failure),
            };
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    let stack = stack_for(&env, &request, folder)?;
                    let rows = done!(mods_of(
                        folder,
                        request.profile.as_deref(),
                        progress,
                        cancel
                    )?);
                    let plan = rules::plan(&stack.list, &present(&rows.mods), &NoResolver);
                    let states = plan.items.iter().map(|item| item.state);
                    Ok(Outcome::Done(ListPlan {
                        counts: plan.counts(),
                        mods: states
                            .zip(mods_in(&stack))
                            .map(|(state, entry)| PlannedMod { state, entry })
                            .collect(),
                        notes: stack.notes,
                        list: stack.list.id,
                        profile: rows.profile,
                    }))
                },
                |plan| plan,
            )
        },
        plan_text,
        clean,
    )))
}

/// A plugin and what it needs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PluginNeeds {
    /// The plugin.
    pub plugin: String,
    /// The Mod that it is from.
    pub from: Option<String>,
    /// The plugins that must load before it.
    pub masters: Vec<String>,
}

/// A master that is not there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct MissingMaster {
    /// The plugin that is not there, or is not active.
    pub master: String,
    /// The active plugins that need it.
    pub plugins: Vec<String>,
    /// The Mod of the list that brings it.
    pub brought_by: Option<String>,
}

/// What the plugins of a Profile need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Masters {
    /// The Profile.
    pub profile: String,
    /// The plugins that need others, in the Load order.
    pub plugins: Vec<PluginNeeds>,
    /// What is not there.
    pub missing: Vec<MissingMaster>,
}

fn masters_text(found: &Masters) -> String {
    if found.missing.is_empty() {
        return format!(
            "every active plugin of the Profile `{}` has the plugins that it needs",
            found.profile
        );
    }
    let mut lines = vec![format!(
        "{} plugin(s) that others need are not there or not active in the Profile `{}`:",
        found.missing.len(),
        found.profile
    )];
    lines.extend(found.missing.iter().map(|missing| {
        let brings = match &missing.brought_by {
            Some(name) => format!("; the Mod `{name}` of the list brings it"),
            None => String::new(),
        };
        format!(
            "  {}: needed by {}{brings}",
            missing.master,
            missing.plugins.join(", ")
        )
    }));
    lines.join("\n")
}

/// `modlist masters`.
pub(super) fn masters(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<ListOfProfileRequest, Masters>(
        &["modlist", "masters"],
        "Show which plugins wait for another one that is not there.",
        "Names each plugin that an active plugin of the Profile needs and that is not there or not active. With a list it \
         also says which Mod of the list brings it. The exit code is 1 when one is missing. It reads only.",
        PAGE,
    ))
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: ListOfProfileRequest,
              progress: &mut dyn ProgressSink,
              cancel: &CancelToken| {
            let folder = match env.resolve_instance(request.instance.as_deref()) {
                Ok(instance) => &instance.folder,
                Err(failure) => return Ended::Failed(failure),
            };
            carry(
                progress,
                cancel,
                |progress, cancel| {
                    let list = maybe_stack(&env, &request)?.map(|stack| stack.list);
                    if let Some(list) = &list {
                        fits_the_game(list, folder)?;
                    }
                    let plugins = plugins::ListRequest {
                        instance: folder.clone(),
                        profile: request.profile.clone(),
                    };
                    let found = done!(plugins::list(&plugins, progress, cancel)?);
                    let active = found.plugins.iter().filter(|plugin| plugin.active);
                    let missing: Vec<(String, String)> = active
                        .flat_map(|plugin| {
                            let gone = plugin.masters.iter().filter(|m| !m.present || !m.active);
                            gone.map(|master| (plugin.name.clone(), master.name.clone()))
                        })
                        .collect();
                    let missing = waits::waiting(list.as_ref(), &missing);
                    Ok(Outcome::Done(Masters {
                        profile: found.profile,
                        missing: missing
                            .into_iter()
                            .map(|waits| MissingMaster {
                                master: waits.master,
                                plugins: waits.plugins,
                                brought_by: waits.brought_by,
                            })
                            .collect(),
                        plugins: found
                            .plugins
                            .into_iter()
                            .filter(|plugin| !plugin.masters.is_empty())
                            .map(|plugin| PluginNeeds {
                                plugin: plugin.name,
                                from: plugin.provider,
                                masters: plugin.masters.into_iter().map(|m| m.name).collect(),
                            })
                            .collect(),
                    }))
                },
                |found| found,
            )
        },
        masters_text,
        |found| {
            if found.missing.is_empty() {
                Verdict::Clean
            } else {
                Verdict::Problem
            }
        },
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_comes_from_a_link_keeps_its_name() {
        let get = Get::from(Acquire::Link {
            url: "https://example.invalid/roads".to_owned(),
            file_name: Some("Roads.zip".to_owned()),
            note: None,
        });
        assert_eq!(get.file_name.as_deref(), Some("Roads.zip"));
    }
}
