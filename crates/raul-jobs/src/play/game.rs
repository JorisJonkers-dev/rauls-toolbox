// SPDX-License-Identifier: GPL-3.0-only

//! `raul play`: starts the game with the engine of the Instance and waits until it has ended. `--stop` is in
//! [`super::stop`].

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use nvmod_api::run::{self, LaunchParts, PartsRequest, PrepareRequest, Staging};
use nvplay_contract::describe::Description;
use nvplay_contract::events::{Event as EngineEvent, Level};
use nvplay_contract::game::{self, Game};
use nvplay_contract::plan::{AssetPick, LaunchPlan};
use nvplay_contract::protocol::Verb;
use nvplay_install::executable_of;
use raul_engine::{Ended, EngineAdapter, EngineError, too_many_plugins};
use raul_job::{Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::needs::{self, Seen, Settings};
use super::original::Original;
use super::session::{Around, around, lists, profile_of, program, staging, then, words};
use super::stop::{StoppedGame, listening, stopped_text, stopped_verdict, with_stop};
use crate::account::{Beside, before_start};
use crate::engine::{self, EngineName};
use crate::env::{Env, KnownInstance};
use crate::instance::{WITH_PATHS, names_instance};
use crate::nvmod::carry;
use crate::on_instance::on_instance;
use crate::seams::Program;

/// How many messages of the engine the outcome keeps.
const KEPT: usize = 20;

/// What `play` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct PlayRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// The engine for this time only. Without it, the engine of the Instance (`raul engine use`).
    pub engine: Option<EngineName>,
    /// The program of the engine, for a build of your own. Without it, the installed one.
    pub engine_program: Option<PathBuf>,
    /// The Proton program that starts the original engine. Without it, `proton` on the search path.
    pub proton: Option<PathBuf>,
    /// Prepare the mods of the Profile again even when they are current.
    pub restage: bool,
    /// Make no backup of the saves before the start.
    pub no_backup: bool,
    /// Start nothing, and end the game that runs: that of --instance, or every one that Raul started.
    pub stop: bool,
}

names_instance!(PlayRequest);

/// How a game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum GameEnd {
    /// The player quit.
    Quit,
    /// It was asked to stop.
    Stopped,
    /// It failed or crashed.
    Failed,
}

/// What came of `play`: of the game that was started, or with `stop` of those that ran.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct PlayAnswer {
    /// The game that was started.
    #[serde(flatten)]
    pub played: Option<Played>,
    /// With `stop`: the games that ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stopped: Option<Vec<StoppedGame>>,
}

/// What came of a game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Played {
    /// The Profile.
    pub profile: String,
    /// The engine.
    pub engine: EngineName,
    /// How the game ended.
    pub ended: GameEnd,
    /// Why it failed.
    pub why: Option<String>,
    /// The warnings and errors that the engine gave, the first 20.
    pub engine_says: Vec<String>,
    /// What the Profile needed before the start: the add-ons that were made or turned off, and the game settings that
    /// were changed for Tale of Two Wastelands.
    pub changed: Vec<String>,
    /// What happened around it.
    #[serde(flatten)]
    pub around: Around,
}

/// What `play` starts, as far as a plan has to know it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct PlayPlan {
    engine: EngineName,
    profile: String,
    /// The digest of the launch plan, or the words of the command for the original engine.
    starts: String,
    /// The digest of the Mod list and the Load order.
    lists: String,
}

/// An engine that can start the game, with what it gets.
struct Ready {
    engine: Box<dyn EngineAdapter>,
    launch: LaunchPlan,
    plan: PlayPlan,
    /// What the start of the program is, in words.
    start: Vec<String>,
    /// What happens to the prepared mods, and in words when something does.
    staging: (Staging, Option<String>),
    /// Whether the Profile goes into the Wine prefix.
    place: bool,
    /// Whether the Profile has Tale of Two Wastelands.
    ttw: bool,
}

impl Ready {
    /// What decides about the game settings.
    fn settings(&self) -> Settings {
        Settings {
            profile: self.plan.profile.clone(),
            ttw: self.ttw,
            place: self.place,
        }
    }
}

/// Passes the events of an engine on as progress, and keeps what it warns of.
struct Passing<'a> {
    to: &'a mut dyn ProgressSink,
    said: Vec<String>,
}

impl ProgressSink<EngineEvent> for Passing<'_> {
    fn report(&mut self, event: &EngineEvent) {
        match event {
            EngineEvent::Progress { phase, done, total } => {
                self.to
                    .report(&Event::new(phase.clone(), *done, total.unwrap_or(0)));
            }
            EngineEvent::Log { level, message } if *level != Level::Debug => {
                self.to.report(&Event::new(message.clone(), 0, 0));
                if *level != Level::Info && self.said.len() < KEPT {
                    self.said.push(message.clone());
                }
            }
            _ => {}
        }
    }
}

/// What works when the engine `name` does not.
fn other_way(name: EngineName) -> &'static str {
    match name {
        EngineName::Original => "`raul engine status` shows the other engines",
        _ => {
            "what works: `raul play --engine original` for this time, or `raul engine use original` for every time"
        }
    }
}

fn not_started(name: EngineName, why: &str) -> Failure {
    let (engine, other) = (name.word(), other_way(name));
    Failure::refused(format!(
        "the engine `{engine}` cannot start the game: {why}. Nothing was started and nothing was changed; {other}"
    ))
}

/// Refuses a load order that `engine` cannot take.
fn fits(name: EngineName, engine: &Description, plugins: usize) -> Result<(), Failure> {
    too_many_plugins(engine, plugins).map_or(Ok(()), |why| {
        Err(not_started(
            name,
            &format!("{why}. Deactivate some, or choose an engine without this limit"),
        ))
    })
}

/// What is played: the program in the copy of the game says which game that is, and the active `plugins` whether it is
/// both in one. Nothing is guessed for a copy without a program, or with the program of the other game than such a
/// plugin needs, because the engine would read the plugins as another game.
fn games(parts: &LaunchParts, plugins: &[String]) -> Result<Vec<Game>, String> {
    let copy = parts.data_folders.first().and_then(|data| data.parent());
    let (game, _) = copy.and_then(executable_of).ok_or_else(|| {
        let programs = Game::ALL.map(Game::executable_name).join(" and no ");
        format!("the copy of the game has no {programs}, so Raul cannot tell which game it is")
    })?;
    let is_active = |name: &str| plugins.iter().any(|file| file.eq_ignore_ascii_case(name));
    for row in game::PLAYED.iter().filter(|row| row.runs() != game) {
        if let Some(plugin) = row.known_by.filter(|name| is_active(name)) {
            let (needs, has) = (row.runs().executable_name(), game.executable_name());
            return Err(format!(
                "{plugin} is active and needs {needs}, but the copy of the game has only {has}"
            ));
        }
    }
    Ok(game::Played::with(game, plugins).games.to_vec())
}

/// The launch plan of the contract for `parts`.
fn launch_plan(parts: &LaunchParts, data: &Path) -> Result<LaunchPlan, String> {
    let text = |path: &Path| {
        path.to_str().map(str::to_owned).ok_or_else(|| {
            format!(
                "the path {} has letters that a launch plan cannot hold",
                path.display()
            )
        })
    };
    let texts = |paths: &[PathBuf]| -> Result<Vec<String>, String> {
        paths.iter().map(|path| text(path)).collect()
    };
    let missing = |name: &&String| !parts.missing_plugins.contains(name);
    let plugins: Vec<String> = parts.plugins.iter().filter(missing).cloned().collect();
    Ok(LaunchPlan {
        data_folders: texts(&parts.data_folders)?,
        archives: texts(&parts.archives)?,
        games: games(parts, &plugins)?,
        plugins,
        inis: texts(&parts.inis)?,
        saves_folder: text(&parts.saves_folder)?,
        overwrite_folder: text(&parts.overwrite_folder)?,
        ownership_record: text(&data.join("ownership.json"))?,
        asset_picks: parts
            .picks
            .iter()
            .map(|(group, folder)| {
                Ok(AssetPick {
                    group: group.clone(),
                    mod_folder: text(folder)?,
                })
            })
            .collect::<Result<_, String>>()?,
        ..LaunchPlan::default()
    }
    .sealed())
}

/// Why `engine` starts no game, with what it says itself about `launch` when it can check a plan.
fn reasons(
    why: String,
    engine: &dyn EngineAdapter,
    can: &Description,
    launch: &LaunchPlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> String {
    if !can.verbs.contains(&Verb::Check) {
        return why;
    }
    let mut passing = Passing {
        to: progress,
        said: Vec::new(),
    };
    match engine.check(launch, &mut passing, cancel) {
        Err(
            EngineError::NotOwned(said) | EngineError::StalePlan(said) | EngineError::Failed(said),
        ) if !said.is_empty() => {
            format!("{why} (the engine says: {})", said.join("; "))
        }
        _ => why,
    }
}

/// An engine that is a program of its own.
fn own_engine(
    env: &Env,
    instance: &KnownInstance,
    request: &PlayRequest,
    name: EngineName,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Ready, Failure> {
    if let Err(why) = engine::plays(instance, name) {
        return Outcome::Failed(Failure::refused(why));
    }
    // An engine that was named for this time only is not that of the Instance, so there is nothing to change back.
    let no = |failure: Failure| {
        Outcome::Failed(match request.engine {
            Some(_) => failure,
            None => failure.with_first(
                "engine_use",
                json!({"instance": instance.name, "engine": EngineName::Original}),
            ),
        })
    };
    let asked = request
        .engine_program
        .clone()
        .map_or_else(|| engine::program_of(env, name), Ok)
        .and_then(|program| engine::ask(env, &program));
    let (adapter, can) = match asked {
        Ok(asked) => asked,
        Err(why) => return no(not_started(name, &why)),
    };
    let parts = PartsRequest {
        instance: instance.folder.clone(),
        profile: request.profile.clone(),
        prefix: None,
    };
    let parts = carry(
        progress,
        cancel,
        |progress, cancel| run::parts(&parts, progress, cancel),
        |parts| parts,
    );
    let parts = match parts {
        Outcome::Completed(parts) => parts,
        Outcome::Cancelled => return Outcome::Cancelled,
        Outcome::Failed(failure) => return Outcome::Failed(failure),
    };
    let data = env.data.clone().unwrap_or_default();
    let launch = match launch_plan(&parts, &data) {
        Ok(launch) => launch,
        Err(why) => return no(not_started(name, &why)),
    };
    if let Err(failure) = fits(name, &can, launch.plugins.len()) {
        return no(failure);
    }
    if let Some(why) = engine::cannot_play(name, &can) {
        let why = reasons(why, &*adapter, &can, &launch, progress, cancel);
        return no(not_started(name, &why));
    }
    let mut start = vec![format!(
        "start the game with `{}` {} and the Profile `{}`: {}, {}, {}",
        name.word(),
        can.engine_version,
        parts.profile,
        crate::instance::plural(launch.data_folders.len(), "folder"),
        crate::instance::plural(launch.archives.len(), "archive"),
        crate::instance::plural(launch.plugins.len(), "plugin")
    )];
    start.extend(parts.missing_plugins.iter().map(|plugin| {
        format!("note: `{plugin}` is active, but no enabled Mod has it, so it is left out")
    }));
    let lists = lists(instance, &parts.profile, progress, cancel);
    then(lists, |lists| {
        Outcome::Completed(Ready {
            plan: PlayPlan {
                engine: name,
                profile: parts.profile,
                starts: launch.digest.clone(),
                lists: lists.digest,
            },
            engine: adapter,
            launch,
            start,
            staging: (Staging::Leave, None),
            place: false,
            ttw: lists.ttw,
        })
    })
}

/// The original engine, started from the run folder of the Profile.
fn original_engine(
    env: &Env,
    instance: &KnownInstance,
    request: &PlayRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Ready, Failure> {
    let name = EngineName::Original;
    if let Err(failure) = env.programs() {
        return Outcome::Failed(failure);
    }
    let programs = env.programs.clone();
    let asked = run::PlanRequest {
        restage: request.restage,
        steam_client: env.steam_client.clone(),
        ..engine::original_request(instance, request.profile.clone(), request.proton.clone())
    };
    let planned = carry(
        progress,
        cancel,
        |progress, cancel| run::plan(&asked, progress, cancel),
        |plan| plan,
    );
    then(planned, |plan| {
        let profile = profile_of(&plan);
        let lists = lists(instance, &profile, progress, cancel);
        then(lists, |lists| {
            if let Err(failure) = fits(name, &raul_engine::original(""), lists.active) {
                return Outcome::Failed(failure);
            }
            let through = if plan.via_proton {
                " through Proton"
            } else {
                ""
            };
            let command = words(&plan);
            let mut start = vec![format!(
                "start the game with `original`{through} and the Profile `{profile}`: {}",
                command.join(" ")
            )];
            start.extend(plan.notes.first().map(|note| format!("note: {note}")));
            start.push(format!("note: {}", engine::ORIGINAL_READS_ITS_OWN));
            Outcome::Completed(Ready {
                plan: PlayPlan {
                    engine: name,
                    profile,
                    starts: command.join("\n"),
                    lists: lists.digest,
                },
                engine: Box::new(Original {
                    programs: programs.expect("asked for above"),
                    // Nobody sees what it prints, so the log has it.
                    program: Program {
                        logged: true,
                        ..program("the game", &plan)
                    },
                }),
                launch: LaunchPlan::default(),
                start,
                staging: staging(&plan, request.restage),
                place: true,
                ttw: lists.ttw,
            })
        })
    })
}

/// The engine that `request` means, ready to start the game.
fn ready(
    env: &Env,
    instance: &KnownInstance,
    request: &PlayRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Ready, Failure> {
    let name = match request.engine {
        Some(name) => Outcome::Completed(name),
        None => engine::chosen(instance, progress, cancel),
    };
    then(name, |name| match name {
        EngineName::Original if request.engine_program.is_some() => {
            Outcome::Failed(Failure::refused(
                "the original engine is the program of the game itself: --engine-program is for `nvengine` and `nv-rs`",
            ))
        }
        EngineName::Original => original_engine(env, instance, request, progress, cancel),
        _ => own_engine(env, instance, request, name, progress, cancel),
    })
}

/// What `raul play` would start on `instance`, in words, with nothing written and nothing started. None for an engine that
/// is a program of its own: it would have to be started to say what it can do.
pub(crate) fn can_play(
    env: &Env,
    instance: &KnownInstance,
    profile: Option<&str>,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Option<String>, Failure> {
    let name = engine::chosen(instance, progress, cancel);
    then(name, |name| {
        if name != EngineName::Original {
            return Outcome::Completed(None);
        }
        let request = PlayRequest {
            profile: profile.map(str::to_owned),
            ..PlayRequest::default()
        };
        original_engine(env, instance, &request, progress, cancel).map(|ready| {
            Some(format!(
                "the game with `{}` and the Profile `{}`",
                name.word(),
                ready.plan.profile
            ))
        })
    })
}

/// The lines of the plan, in the order in which it happens.
fn changes(instance: &KnownInstance, ready: &Ready, request: &PlayRequest) -> Vec<String> {
    let mut lines = needs::addons_due(&instance.folder, &ready.plan.profile);
    let changes_mods = lines.iter().any(|line| !line.starts_with("note: "));
    match &ready.staging {
        (_, Some(tree)) => lines.push(tree.clone()),
        (_, None) if changes_mods && ready.place => {
            lines.push("prepare the mods of the Profile again, with the add-ons".to_owned());
        }
        _ => {}
    }
    if !request.no_backup {
        lines.push("back up the saves, unless the newest backup has them all".to_owned());
    }
    if ready.place && !cfg!(windows) {
        lines.push(format!(
            "place the Profile `{}` in the Wine prefix of the Instance",
            ready.plan.profile
        ));
    }
    lines.extend(ready.settings().lines(instance));
    lines.extend(ready.start.iter().cloned());
    lines
}

/// The outcome of a game that `ready` started and that ended with `ended`.
fn outcome(
    plan: PlayPlan,
    needs_proton: bool,
    (seen, mut around): (Seen, Around),
    engine_says: Vec<String>,
    ended: Result<Ended, EngineError>,
) -> Outcome<Played, Failure> {
    around.warnings.extend(seen.warnings);
    let (ended, why) = match ended {
        Ok(Ended::Done) => (GameEnd::Quit, None),
        Ok(Ended::Stopped) => (GameEnd::Stopped, None),
        Err(error @ (EngineError::Crashed(_) | EngineError::Failed(_))) => {
            let hint = if needs_proton && matches!(error, EngineError::Failed(_)) {
                ". When Proton is not found, name its program with --proton"
            } else {
                ""
            };
            (GameEnd::Failed, Some(format!("{error}{hint}")))
        }
        // The engine said no before there was a game.
        Err(error) => {
            let engine = plan.engine.word();
            let mut said = vec![format!(
                "the game was not started with `{engine}`: {error}. The saves are as they were; {}",
                other_way(plan.engine)
            )];
            said.extend(around.warnings);
            return Outcome::Failed(Failure::refused(said.join(". ")));
        }
    };
    Outcome::Completed(Played {
        profile: plan.profile,
        engine: plan.engine,
        ended,
        why,
        engine_says,
        changed: seen.done,
        around,
    })
}

fn played_text(played: &Played) -> String {
    let (time, profile) = (played.around.time(), &played.profile);
    let engine = played.engine.word();
    let mut lines = vec![match played.ended {
        GameEnd::Quit => {
            format!("played the Profile `{profile}` with `{engine}` for {time}")
        }
        GameEnd::Stopped => format!(
            "the game was stopped as asked, after {time} of the Profile `{profile}` with `{engine}`"
        ),
        GameEnd::Failed => format!(
            "the game with the Profile `{profile}` ended after {time}, and not because you quit: {}. `raul logs` shows \
             what it printed",
            played.why.as_deref().unwrap_or("nobody knows why")
        ),
    }];
    lines.extend(
        played
            .changed
            .iter()
            .map(|change| format!("before the start: {change}")),
    );
    lines.extend(played.around.lines());
    lines.extend(
        played
            .engine_says
            .iter()
            .map(|said| format!("`{engine}` said: {said}")),
    );
    lines.join("\n")
}

impl PlayAnswer {
    /// What a person reads of it.
    pub(super) fn text(&self) -> String {
        let played = self.played.as_ref().map(played_text);
        let stopped = self.stopped.as_deref().map(stopped_text);
        played.or(stopped).unwrap_or_default()
    }

    /// Whether everything went as asked.
    pub(super) fn verdict(&self) -> Verdict {
        let played = self.played.as_ref().map(played_verdict);
        let stopped = self.stopped.as_deref().map(stopped_verdict);
        played.or(stopped).unwrap_or(Verdict::Clean)
    }
}

fn played_verdict(played: &Played) -> Verdict {
    if played.ended == GameEnd::Failed || !played.around.warnings.is_empty() {
        Verdict::Problem
    } else {
        Verdict::Clean
    }
}

/// `play`.
pub(super) fn play(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<PlayRequest, PlayAnswer>(
        &["play"],
        "Start the game, or end one that runs.",
        "Starts the game with the engine of the Instance and waits until it has ended. Before the start it brings the \
         add-ons and the prepared mods up to date, places the Profile when the engine needs that, sets the game settings \
         that Tale of Two Wastelands needs when the Profile has it and you set none of your own, and backs up the saves \
         unless the newest backup has them all. Afterwards it collects what the game changed in the INIs and the plugin list, and \
         says how the game ended and which saves are new, changed or gone. It never writes into the folder of the game. \
         The Instance stays locked while the game runs. The command shows what it does and asks before it starts; \
         --yes does not ask, and --dry-run only shows it. What the game prints is in the log of the run (`raul logs`). \
         With --stop it starts nothing: it ends the game of --instance, or every game that `raul play` started on this \
         machine and that still runs.",
        super::PAGE,
    )
    .path_param("engine_program")
    .param_faces("engine_program", WITH_PATHS)
    .path_param("proton")
    .param_faces("proton", WITH_PATHS)
    .changes(true)
    .finish()?;
    let (planning, playing) = (env.clone(), env.clone());
    let start = on_instance(
        env,
        spec,
        move |instance: &KnownInstance, request: &PlayRequest, progress, cancel| {
            ready(&planning, instance, request, progress, cancel).map(|ready| Planned {
                changes: changes(instance, &ready, request),
                data: ready.plan,
            })
        },
        move |instance: &KnownInstance,
              request: PlayRequest,
              planned: PlayPlan,
              progress,
              cancel| {
            let request = PlayRequest {
                profile: Some(planned.profile.clone()),
                engine: Some(planned.engine),
                ..request
            };
            listening(&playing, &instance.folder, cancel, || {
                play_now(&playing, instance, &request, progress, cancel).map(|played| PlayAnswer {
                    played: Some(played),
                    stopped: None,
                })
            })
        },
        PlayAnswer::text,
        PlayAnswer::verdict,
    )?;
    Ok(with_stop(env, start))
}

/// Starts what `request` asks for, and waits until it has ended.
fn play_now(
    env: &Env,
    instance: &KnownInstance,
    request: &PlayRequest,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Played, Failure> {
    // First the add-ons, because they are Mods: what is started afterwards has them.
    let profile = request.profile.clone().unwrap_or_default();
    let mut seen = needs::addons(&instance.folder, &profile);
    let ready = ready(env, instance, request, progress, cancel);
    then(ready, |ready| {
        let prepare = PrepareRequest {
            instance: instance.folder.clone(),
            profile: Some(profile),
            staging: ready.staging.0,
            place: ready.place,
            back_up_saves: !request.no_backup,
        };
        // The other engines ask nobody who owns the game.
        let (notice, _beside) = if ready.plan.engine == EngineName::NvEngine {
            before_start(env, &instance.name, progress, cancel)
        } else {
            (None, Beside::default())
        };
        if let Some(notice) = notice {
            progress.report(&Event::new(notice.clone(), 0, 0));
            seen.done.push(notice);
        }
        let mut said = Vec::new();
        let ran = around(&prepare, progress, cancel, |progress| {
            match ready.settings().set(instance) {
                Ok(set) => seen.done.extend(set),
                Err(why) => seen.warnings.push(why),
            }
            progress.report(&Event::new("the game runs", 0, 0));
            let mut passing = Passing {
                to: progress,
                said: Vec::new(),
            };
            let ended = ready.engine.play(&ready.launch, &mut passing, cancel);
            said = passing.said;
            ended
        });
        let needs_proton = ready.place && !cfg!(windows) && request.proton.is_none();
        then(ran, |(around, ended)| {
            outcome(ready.plan, needs_proton, (seen, around), said, ended)
        })
    })
}
