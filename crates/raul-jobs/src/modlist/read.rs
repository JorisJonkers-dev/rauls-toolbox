// SPDX-License-Identifier: GPL-3.0-only

//! `raul modlist list`, `show`, `plan` and `masters`: what is known, and what would happen. They read only.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Failure, Outcome as Ended, ProgressSink};
use nvmod_api::uniform::failure_of;
use nvmod_api::{Outcome, plugins};
use raul_job::{Entry, Job, JobSpec, SpecError, Verdict};
use raul_modlist::graphics::Graphics;
use raul_modlist::library::Origin;
use raul_modlist::plan::{self as rules, Counts, NoResolver, State};
use raul_modlist::stack::Stack;
use raul_modlist::{Game, ModEntry, Target, masters as waits};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod parts;

use self::parts::{Get, ListLayer};
use super::engine::{self, Known, ListWithOurEngine, WithOurEngine};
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
    /// The name of the Instance that the list is for. When it is played with the engine of this project, each mod says how
    /// it stands with that one. Without it, the current Instance, when there is one.
    pub instance: Option<String>,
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
    /// How many mods it names.
    pub mods: usize,
    /// Whether Raul carries it. The others were saved on this machine.
    pub bundled: bool,
    /// The names of the lists that it is based on. Their mods are in its number.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub based_on: Vec<String>,
    /// Why the list cannot be read, when it cannot.
    pub problem: Option<String>,
}

/// The lists that this machine has.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Lists {
    /// The lists, those that Raul carries first.
    pub lists: Vec<ListLine>,
    /// The names of the saved lists that were deleted and that `raul modlist restore` restores.
    pub deleted: Vec<String>,
}

/// `modlist list`.
pub(super) fn list(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ListsRequest, Lists>(
        &["modlist", "list"],
        "List the mod lists that can be installed.",
        "Lists the mod lists that Raul carries, and those that `raul modlist nexus --save` saved on this machine. The \
         first word of a line is the name that the other commands take. A last line names the saved lists that were \
         deleted and can be restored.",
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
                    let mods = crate::instance::plural(list.mods, "mod");
                    format!("{}: {name}, {mods}{on}", list.id)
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
                    "deleted, and `raul modlist restore <name>` restores one: {}",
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

/// A mod of a list.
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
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
    /// How it stands with the engine of this project, for an Instance that is played with it. None for a mod that Raul knows
    /// nothing about.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<WithOurEngine>,
}

impl ListedMod {
    fn of(stack: &Stack, known: Option<&Known>, position: usize, entry: &ModEntry) -> Self {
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
            engine: known.and_then(|known| known.standing(entry)),
        }
    }
}

impl ListedMod {
    /// The list below that brings it, for a person. Empty when the list itself does.
    fn whence(&self) -> String {
        let from = self.from.as_ref();
        from.map_or_else(String::new, |list| format!(" (from `{list}`)"))
    }

    /// The verdict with the engine of this project, for a person. Empty when there is none.
    fn stands(&self) -> String {
        let stand = self.engine.as_ref();
        stand.map_or_else(String::new, |stand| format!(" [{}]", stand.words))
    }
}

/// A list of mods.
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
    #[serde(default)]
    pub layers: Vec<ListLayer>,
    /// What the list says of mods that the lists below it do not have any more, and where two of those differ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The settings of the engine of this project that the list is made for. The player sets them in the engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphics: Option<Graphics>,
    /// How its mods stand with that engine, when the Instance is played with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<ListWithOurEngine>,
    /// The mods, in the order in which they go in.
    pub mods: Vec<ListedMod>,
}

fn list_text(list: &ListShown) -> String {
    let off = list.mods.iter().filter(|entry| !entry.enabled).count();
    let mut lines = vec![format!(
        "{} ({}): {}, {off} of them switched off by the list",
        list.name,
        list.id,
        crate::instance::plural(list.mods.len(), "mod")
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
    lines.extend(list.graphics.and_then(engine::to_set));
    lines.extend(list.engine.iter().map(ListWithOurEngine::line));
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
            "{:>4}. {}{version}{}{off}{}",
            entry.position,
            entry.name,
            entry.whence(),
            entry.stands()
        ));
    }
    lines.join("\n")
}

/// `modlist show`.
pub(super) fn show(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = with_list(JobSpec::of::<ShowRequest, ListShown>(
        &["modlist", "show"],
        "Show what a mod list holds.",
        "Shows the mods of a list in the order in which they go in, and what the list needs. For an Instance that is \
         played with `nvengine` it says of each mod what is known about it with that engine. With --json it also says where \
         each one comes from. It reads only.",
        PAGE,
    ))
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |request: ShowRequest, _: &mut dyn ProgressSink, _: &CancelToken| {
            let instance = env.resolve_instance(request.instance.as_deref());
            if let (Some(_), Err(failure)) = (&request.instance, &instance) {
                return Ended::Failed(failure.clone());
            }
            let folder = instance.ok().map(|instance| instance.folder.as_path());
            let shown = stack_of(&env, &request).map(|stack| shown(stack, folder));
            Ended::from_result(shown.map_err(|error| failure_of(&error)))
        },
        list_text,
        clean,
    )))
}

/// `stack` for a reply, for the Instance in `folder` when there is one.
fn shown(stack: Stack, folder: Option<&Path>) -> ListShown {
    let known = folder.and_then(|folder| known_in(&stack, folder));
    let mods = mods_in(&stack, known.as_ref());
    let engine = known.map(|known| known.counted(&stack.list));
    let Stack {
        list,
        graphics,
        layers,
        notes,
        ..
    } = stack;
    ListShown {
        mods,
        engine,
        graphics: said(graphics),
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
    }
}

/// `graphics`, when it says anything.
fn said(graphics: Graphics) -> Option<Graphics> {
    (!graphics.is_empty()).then_some(graphics)
}

/// What is known of the Mods of `stack` with the engine of this project, when the Instance in `folder` is played with it.
fn known_in(stack: &Stack, folder: &Path) -> Option<Known> {
    engine::is_ours(folder).then(|| Known::of(stack.list.game))
}

fn mods_in(stack: &Stack, known: Option<&Known>) -> Vec<ListedMod> {
    let entries = stack.list.mods.iter().enumerate();
    entries
        .map(|(at, entry)| ListedMod::of(stack, known, at + 1, entry))
        .collect()
}

/// A mod of a list, and whether the Profile has it.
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
    /// How many mods are in each state.
    pub counts: Counts,
    /// What the list says of mods that the lists below it do not have any more, and where two of those differ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The settings of the engine of this project that the list is made for. The player sets them in the engine.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graphics: Option<Graphics>,
    /// How its mods stand with that engine, when the Instance is played with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub engine: Option<ListWithOurEngine>,
    /// The mods, in the order in which they go in.
    pub mods: Vec<PlannedMod>,
}

fn plan_text(plan: &ListPlan) -> String {
    let Counts {
        present,
        missing,
        skipped,
    } = plan.counts;
    let mut lines = vec![format!(
        "the Profile `{}` has {present} of the mods of `{}` and lacks {missing}; the list switches {skipped} off",
        plan.profile, plan.list
    )];
    lines.extend(plan.notes.iter().cloned());
    lines.extend(plan.graphics.and_then(engine::to_set));
    if let Some(engine) = &plan.engine {
        lines.extend(engine.lines(plan.mods.iter().map(|row| &row.entry)));
    }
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
        "Show which mods of a list a Profile has, and where to get the others.",
        "Compares a mod list with a Profile: which of its mods are there, which are not, and the page or the address of \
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
                    let known = known_in(&stack, folder);
                    let states = plan.items.iter().map(|item| item.state);
                    Ok(Outcome::Done(ListPlan {
                        counts: plan.counts(),
                        mods: states
                            .zip(mods_in(&stack, known.as_ref()))
                            .map(|(state, entry)| PlannedMod { state, entry })
                            .collect(),
                        notes: stack.notes,
                        graphics: said(stack.graphics),
                        engine: known.map(|known| known.counted(&stack.list)),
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
    /// The mod that it is from.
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
    /// The mod of the list that brings it.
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
        "{} that others need {} not there or not active in the Profile `{}`:",
        crate::instance::plural(found.missing.len(), "plugin"),
        if found.missing.len() == 1 {
            "is"
        } else {
            "are"
        },
        found.profile
    )];
    lines.extend(found.missing.iter().map(|missing| {
        let brings = match &missing.brought_by {
            Some(name) => format!("; the mod `{name}` of the list brings it"),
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
         also says which mod of the list brings it. The exit code is 1 when one is missing. It reads only.",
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
