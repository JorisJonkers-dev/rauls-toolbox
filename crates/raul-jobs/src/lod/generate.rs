// SPDX-License-Identifier: GPL-3.0-only

//! `raul lod generate`, for a Profile or for files. Both are a plan first. They are one job with two entries: the one
//! for a Profile holds the lock of its Instance, and the one for files has no Instance.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use lodwright_api::terrain_plan;
use lodwright_api::{GenerateOutcome, GenerateRequest, MemoryNeed};
use lodwright_contract::{
    BlockCounts, DROP_UNSEEN_RANGE, Event as BlockLine, FullModelShapes, Limits, Request,
    ResultDoc, StepProfile, TerrainRequest, Written,
};
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_drivers::Stop;
use raul_drivers::events::{Event as RunEvent, Status};
use raul_drivers::lod::masters::LeftOut;
use raul_drivers::lod::on_folder::ProfileLod;
use raul_drivers::lod::{self, LodEstimate, LodRequest, StaleState};
use raul_job::{ChangingEntry, Job, JobSpec, Planned, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::about::{estimate_text, worlds_text};
use super::input::{Names, absolute};
use super::{PAGE, failure, files_faces, mib, says};
use crate::env::{Env, KnownInstance};
use crate::nvmod::needs_staging;
use crate::on_instance::{NamesInstance, on_instance, or_plain};

/// How long a run may take when the request does not say it.
const DEFAULT_TIMEOUT: Duration = Duration::from_hours(2);

/// The longest time that a request may give a run: a week.
const MAX_TIMEOUT_SECS: u64 = 7 * 24 * 60 * 60;

/// What a program that looks at the disk says of the free space of a folder.
type FreeSpace = Option<fn(&Path) -> Option<u64>>;

/// A part of the LOD that a run for files can leave out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Part {
    /// The colours of the land textures in the terrain.
    LandTextures,
    /// The water in the terrain.
    Water,
    /// The distant objects.
    Objects,
    /// The distant trees.
    Trees,
}

/// What `lod generate` is asked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is one flag of the command"
)]
pub struct LodGenerateIn {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// The editor id of a world to build. Without one, the worlds that the LOD settings of the Profile name, or every
    /// world with terrain.
    pub world: Vec<String>,
    /// Write also when the output folder is inside a git working tree.
    pub allow_in_repo: bool,
    /// Stop after this many seconds, at the most a week. Without it, two hours. The next run goes on where this one
    /// was.
    pub timeout_secs: Option<u64>,
    /// Print a line for each block as it is done. With `--json` each is a JSON value on a line of its own, before the
    /// result.
    pub blocks: bool,
    /// For files: the `Data` folder with the plugins and their files.
    pub data: Option<PathBuf>,
    /// For files: the `plugins.txt` that gives the Load order.
    pub plugins: Option<PathBuf>,
    /// For files: the name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come
    /// first.
    pub plugin: Vec<String>,
    /// For files: the folder that the LOD is written to.
    pub out: Option<PathBuf>,
    /// For files: a part to leave out. A Profile says it in its LOD settings, like the next ones.
    pub leave_out: Vec<Part>,
    /// For files: draw objects that have no far model with a simplified copy of their full model.
    pub far_shapes: bool,
    /// For files: the share of the triangles that such a copy keeps, up to 1. Without it, 0.25.
    pub far_shape_keep: Option<f32>,
    /// For files: how far such a copy may stray from its model, as a share of its size. Without it, 0.05.
    pub far_shape_error: Option<f32>,
    /// For files: also draw the objects from far that match this rule, such as
    /// `lights/*.nif|plugin=Lamps.esp|far-shape`. `raul lod settings show` explains `inclusion.include_rules`.
    pub include: Vec<String>,
    /// For files: how many blocks to build at the same time. Without it, one for each core.
    pub threads: Option<u32>,
    /// For files: the most memory that the whole run may use, in MiB. A run that needs more is refused at its start,
    /// with the number that is enough. Without it, there is no limit.
    pub memory_cap: Option<u64>,
    /// For files: leave out the land of this plugin. The land looks there as the plugins before it left it, and the
    /// objects of the plugin stay.
    pub exclude_land: Vec<String>,
    /// For files: build the land from this plugin only, or from those that are named.
    pub only_land: Vec<String>,
    /// For files: leave out land behind other land that no eye can see which is up to this many units of the game above the
    /// ground, 512 to 100000. A higher number keeps more. Without it, all land is built.
    pub drop_unseen: Option<f32>,
    /// For files: write also into a folder that holds other files. They stay, but for those with the name of a file of
    /// the LOD.
    pub overwrite: bool,
}

impl NamesInstance for LodGenerateIn {
    fn instance(&self) -> Option<&str> {
        self.instance.as_deref()
    }
}

/// The parameters that only a run for files has.
const FILES_ONLY: [&str; 15] = [
    "data",
    "plugins",
    "plugin",
    "out",
    "leave_out",
    "far_shapes",
    "far_shape_keep",
    "far_shape_error",
    "include",
    "threads",
    "memory_cap",
    "exclude_land",
    "only_land",
    "drop_unseen",
    "overwrite",
];

/// Whether `request` is for files: it names one of the four.
fn is_for_files(request: &Value) -> bool {
    let named = |name: &&str| match request.get(name) {
        None | Some(Value::Null) => false,
        Some(Value::Array(names)) => !names.is_empty(),
        Some(_) => true,
    };
    ["data", "plugins", "plugin", "out"].iter().any(named)
}

/// Whether `request` says something that a Profile says in its LOD settings.
fn says_a_setting(request: &LodGenerateIn) -> bool {
    !request.leave_out.is_empty()
        || request.far_shapes
        || request.far_shape_keep.is_some()
        || request.far_shape_error.is_some()
        || !request.include.is_empty()
        || request.threads.is_some()
        || request.memory_cap.is_some()
        || !request.exclude_land.is_empty()
        || !request.only_land.is_empty()
        || request.drop_unseen.is_some()
        || request.overwrite
}

/// What `lod generate` did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Generated {
    /// The Profile. None for files.
    pub profile: Option<String>,
    /// The mod that holds the LOD. None for files.
    pub mod_name: Option<String>,
    /// The folder that holds the LOD. None for a Profile.
    pub folder: Option<PathBuf>,
    /// The LOD was already there for the same plugins and settings, so nothing was built.
    pub up_to_date: bool,
    /// Whether something was written.
    pub changed: bool,
    /// The files of the LOD.
    pub files: u64,
    /// The worlds that were asked for. None means every world with terrain.
    pub worlds: Vec<String>,
    /// How many files of each kind the run built, for each world. None when nothing was built. LOD that is packed holds
    /// them in its archive.
    pub built: Vec<Written>,
    /// How many blocks of terrain were built, and how many were kept from the run before. None without terrain.
    pub terrain_blocks: Option<BlockCounts>,
    /// The most memory that the run used, in MiB. None where the system does not say it.
    pub peak_memory_mib: Option<u64>,
    /// How long each step took, what it wrote and how much memory it used, in the order of the run.
    pub steps: Vec<StepProfile>,
    /// What was left out or did not go as planned.
    pub warnings: Vec<String>,
    /// What the run built and what it took, for a person.
    #[serde(skip)]
    facts: Vec<String>,
}

impl Generated {
    /// The same with what `run` says of itself. A run that found the LOD up to date built nothing, so it says nothing.
    fn with_run(mut self, run: Option<ResultDoc>) -> Self {
        let Some(run) = run.filter(|_| !self.up_to_date) else {
            return self;
        };
        self.facts = says::facts(&run);
        self.built = run.written;
        self.terrain_blocks = run.blocks;
        self.peak_memory_mib = run.peak_memory_mib;
        self.steps = run.steps;
        self
    }

    fn text(&self) -> String {
        let place = match (&self.mod_name, &self.folder) {
            (Some(name), _) => format!("the mod `{name}`"),
            (None, Some(folder)) => folder.display().to_string(),
            (None, None) => "the LOD".to_owned(),
        };
        let mut lines = vec![if self.up_to_date {
            format!(
                "{place} is up to date: {}, nothing was built",
                crate::instance::plural(self.files, "file")
            )
        } else {
            format!(
                "wrote the LOD of {} to {place}: {}",
                worlds_text(&self.worlds),
                crate::instance::plural(self.files, "file")
            )
        }];
        lines.extend(self.facts.iter().cloned());
        lines.extend(self.warnings.iter().map(|line| says::warning(line)));
        lines.join("\n")
    }
}

/// Refuses a run that needs `need` bytes where `folder` is or will be, when it is known that they are not free.
fn check_space(free: FreeSpace, folder: &Path, need: u64) -> Result<(), Failure> {
    let there = folder.ancestors().find(|folder| folder.exists());
    match free.zip(there).and_then(|(free, folder)| free(folder)) {
        Some(free) if free < need => Err(Failure::refused(format!(
            "the LOD needs about {} MiB and {} MiB are free where it is built; make room, or build fewer worlds",
            mib(need),
            free / (1024 * 1024)
        ))),
        _ => Ok(()),
    }
}

/// The lines of a plan about the land that is left out and the memory, when the request says something of them.
fn limit_lines(limits: &Limits, terrain: &TerrainRequest) -> Vec<String> {
    let mut lines = Vec::new();
    if !terrain.exclude_plugins.is_empty() {
        let named = terrain.exclude_plugins.join(", ");
        lines.push(format!("leave out the land of {named}"));
    }
    if !terrain.only_plugins.is_empty() {
        let named = terrain.only_plugins.join(", ");
        lines.push(format!("take land from {named} and from no other plugin"));
    }
    if terrain.drop_unseen.is_some() {
        lines.push(
            "leave out the land that nobody sees; the size is given as if it stayed".to_owned(),
        );
    }
    if let Some(mib) = limits.memory_cap_mib {
        lines.push(format!(
            "use at most {mib} MiB of memory; a run that needs more stops, and says how much"
        ));
    }
    lines
}

/// The failure of a run that may not use the memory it needs: `text` says so, and here is what to do. The number that is
/// enough is the one of the generator; when it was not counted to the end, there is none. `of` is the Instance and the
/// Profile; a run for files has its limit on the command line.
fn too_little_memory(text: &str, need: MemoryNeed, of: Option<(&str, &str)>) -> Failure {
    let refused =
        |next: &str| Failure::refused(says::with_code(&format!("{text}. {next}"), "memory_limit"));
    let key = need.limit.trim_start_matches("limits.");
    match (of, need.enough_mib) {
        (None, Some(enough)) => {
            refused(&format!("Run it again with `--memory-cap {enough}`, which is enough"))
        }
        (None, None) => refused("Run it again with a higher `--memory-cap`, or without one"),
        (Some((instance, profile)), Some(enough)) => refused(&format!(
            "Set the LOD setting `{key}` to {enough}, which is enough, and generate again"
        ))
        .with_first(
            "lod_settings_set",
            json!({"instance": instance, "profile": profile, "key": key, "value": [enough.to_string()]}),
        ),
        (Some(_), None) => refused(&format!(
            "Give the LOD setting `{key}` a higher value, or take the limit off with `raul lod settings unset {key}`, and \
             generate again"
        )),
    }
}

/// What a run for a Profile would do. It says everything the run depends on, so a plan is refused when the plugins,
/// the settings or the LOD are other ones by the time it is applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct ProfilePlan {
    profile: String,
    mod_name: String,
    replaces: bool,
    up_to_date: bool,
    plugins: Vec<String>,
    worlds: Vec<String>,
    request_digest: String,
    /// The limit for the memory, which is not in the digest because it changes no file.
    memory_cap_mib: Option<u64>,
    left_out: Vec<LeftOut>,
    estimate: Option<LodEstimate>,
    /// What the settings say of the land that is left out and of the memory.
    limit_lines: Vec<String>,
}

impl ProfilePlan {
    fn lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "build the LOD of {} from {}",
            worlds_text(&self.worlds),
            crate::instance::plural(self.plugins.len(), "plugin")
        )];
        lines.extend(self.estimate.as_ref().map(estimate_text));
        lines.extend(self.limit_lines.iter().cloned());
        lines.extend(self.left_out.iter().map(LeftOut::words));
        lines.push(if self.replaces {
            format!("put it in the place of the mod `{}`", self.mod_name)
        } else {
            format!(
                "add it as the mod `{}`, above the other mods",
                self.mod_name
            )
        });
        if self.up_to_date {
            lines.push("the LOD looks up to date; when it is, nothing is written".to_owned());
        }
        lines
    }
}

fn timeout_of(request: &LodGenerateIn) -> Result<Duration, Failure> {
    match request.timeout_secs {
        None => Ok(DEFAULT_TIMEOUT),
        Some(secs) if (1..=MAX_TIMEOUT_SECS).contains(&secs) => Ok(Duration::from_secs(secs)),
        Some(_) => Err(Failure::invalid(format!(
            "`--timeout-secs` takes a number from 1 to {MAX_TIMEOUT_SECS}"
        ))),
    }
}

fn plan_profile(
    free: FreeSpace,
    instance: &KnownInstance,
    request: &LodGenerateIn,
) -> Result<Planned<ProfilePlan>, Failure> {
    if says_a_setting(request) {
        return Err(Failure::invalid(
            "`--leave-out`, `--far-shapes` and its limits, `--include`, `--threads`, `--memory-cap`, `--exclude-land`, \
             `--only-land`, `--drop-unseen` and `--overwrite` go with `--data`; a Profile says it in its LOD settings \
             (`raul lod settings`)",
        ));
    }
    timeout_of(request)?;
    needs_staging(instance, request.profile.as_deref())?;
    let profile =
        ProfileLod::open(&instance.folder, request.profile.as_deref()).map_err(Failure::refused)?;
    let plan = profile
        .plan_of_run(&request.world, request.allow_in_repo)
        .map_err(Failure::refused)?;
    // The terrain may be off in the settings; then there are no figures, and the run goes on without them.
    let estimate = profile.estimate(&request.world, request.allow_in_repo).ok();
    let up_to_date = profile.staleness().state == StaleState::Current;
    if let Some(estimate) = &estimate
        && !up_to_date
    {
        // The LOD is built in a folder of its own and is then copied into the Mod.
        check_space(
            free,
            &plan.output_dir,
            estimate.output_bytes.saturating_mul(2),
        )?;
    }
    let mods = profile.mods();
    let request: Request = serde_json::from_value(plan.request.clone())
        .map_err(|error| Failure::internal(format!("the request does not read: {error}")))?;
    let data = ProfilePlan {
        profile: profile.profile().to_owned(),
        replaces: mods.mods.iter().any(|found| found.own || found.legacy),
        mod_name: mods.own_name,
        up_to_date,
        request_digest: request.digest(),
        limit_lines: limit_lines(&request.limits, &request.terrain),
        memory_cap_mib: request.limits.memory_cap_mib,
        worlds: request.worlds,
        plugins: plan.plugins,
        left_out: plan.left_out,
        estimate,
    };
    Ok(Planned {
        changes: data.lines(),
        data,
    })
}

/// Hands an event of a run on. The text of a warning is no progress, and is given back.
fn forward(
    progress: &mut dyn ProgressSink,
    event: RunEvent,
    block: Option<&BlockLine>,
) -> Option<String> {
    if let Some(block) = block {
        says::block(progress, block);
    }
    let (label, done, of) = match event {
        RunEvent::Phase { phase } => (says::step_label(&phase, None), 0, 0),
        RunEvent::Progress {
            phase,
            done,
            of,
            minutes_left,
            ..
        } => (says::step_label(&phase, minutes_left), done, of),
        RunEvent::Warning { message } => return Some(message),
        RunEvent::Started { .. } | RunEvent::Result { .. } | RunEvent::Finished { .. } => {
            return None;
        }
    };
    progress.report(&Event::new(label, done, of));
    None
}

fn apply_profile(
    instance: &KnownInstance,
    request: LodGenerateIn,
    plan: ProfilePlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Generated, Failure> {
    let timeout = match timeout_of(&request) {
        Ok(timeout) => timeout,
        Err(failure) => return Outcome::Failed(failure),
    };
    let profile = plan.profile;
    let run = LodRequest {
        instance: instance.folder.clone(),
        profile: Some(profile.clone()),
        worlds: request.world,
        dry_run: false,
        allow_in_repo: request.allow_in_repo,
        timeout,
    };
    let mut warnings = Vec::new();
    let stopped = || cancel.is_cancelled();
    let ended = lod::generate_with_blocks(&run, Stop::Run(&stopped), &mut |event, block| {
        let block = block.filter(|_| request.blocks);
        warnings.extend(forward(progress, event, block));
    });
    let result = ended.result;
    if let (Some(need), Some(error)) = (ended.memory, &result.error) {
        let of = Some((instance.name.as_str(), profile.as_str()));
        return Outcome::Failed(too_little_memory(&error.message, need, of));
    }
    let why = result.error.map_or_else(
        || "the run ended without a reason".to_owned(),
        |e| says::with_code(&e.message, &e.fixed_code()),
    );
    match result.status {
        Status::Success => {
            let run = result
                .lodwright
                .and_then(|document| serde_json::from_value(document).ok());
            Outcome::Completed(
                Generated {
                    profile: Some(result.profile),
                    mod_name: result.mod_name,
                    up_to_date: result.up_to_date,
                    changed: ended.changed,
                    files: result.files.unwrap_or(0),
                    worlds: result.worlds,
                    warnings,
                    ..Generated::default()
                }
                .with_run(run),
            )
        }
        Status::Cancelled => Outcome::Cancelled,
        Status::Refused | Status::Unsupported => Outcome::Failed(Failure::refused(why)),
        Status::Unverifiable => Outcome::Failed(Failure::corrupt(why)),
        Status::Failed => Outcome::Failed(Failure::failed(why)),
    }
}

/// What a run for files would do.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct FilesPlan {
    request: Request,
    overwrite: bool,
    allow_in_repo: bool,
}

impl FilesPlan {
    fn job(&self) -> GenerateRequest {
        GenerateRequest {
            request: self.request.clone(),
            overwrite: self.overwrite,
            allow_in_repo: self.allow_in_repo,
        }
    }
}

/// The limits of the far shapes from full models. None when nobody asks for them.
fn far_shapes(asked: &LodGenerateIn) -> Result<Option<FullModelShapes>, Failure> {
    if !asked.far_shapes {
        if asked.far_shape_keep.is_some() || asked.far_shape_error.is_some() {
            return Err(Failure::invalid(
                "`--far-shape-keep` and `--far-shape-error` go with `--far-shapes`",
            ));
        }
        return Ok(None);
    }
    let usual = FullModelShapes::default();
    let limits = FullModelShapes {
        keep: asked.far_shape_keep.unwrap_or(usual.keep),
        max_error: asked.far_shape_error.unwrap_or(usual.max_error),
    };
    if !limits.is_valid() {
        return Err(Failure::invalid(
            "`--far-shape-keep` takes a number above 0 and at most 1, and `--far-shape-error` one from 0 to 1",
        ));
    }
    Ok(Some(limits))
}

fn files_request(asked: &LodGenerateIn) -> Result<FilesPlan, Failure> {
    let names = Names {
        instance: asked.instance.as_deref(),
        profile: asked.profile.as_deref(),
        data: asked.data.as_deref(),
        plugins: asked.plugins.as_deref(),
        plugin: &asked.plugin,
    };
    let (Some(plugins), Some(out)) = (names.named_files()?, &asked.out) else {
        return Err(Failure::invalid(
            "a run for files takes `--data`, `--plugins` or `--plugin`, and `--out`",
        ));
    };
    timeout_of(asked)?;
    let names: Vec<&str> = plugins.names.iter().map(String::as_str).collect();
    let mut request = Request::new(
        &plugins.data.to_string_lossy(),
        &names,
        &absolute(out)?.to_string_lossy(),
    );
    request.worlds.clone_from(&asked.world);
    request.terrain.land_textures = !asked.leave_out.contains(&Part::LandTextures);
    request.terrain.water = !asked.leave_out.contains(&Part::Water);
    request.objects.enabled = !asked.leave_out.contains(&Part::Objects);
    request.trees.enabled = !asked.leave_out.contains(&Part::Trees);
    request.limits.threads = asked.threads;
    if asked.memory_cap == Some(0) {
        return Err(Failure::invalid(
            "`--memory-cap` takes a number of MiB, 1 or more; leave it out for no limit",
        ));
    }
    request.limits.memory_cap_mib = asked.memory_cap;
    let (low, high) = DROP_UNSEEN_RANGE;
    if asked
        .drop_unseen
        .is_some_and(|above| !(low..=high).contains(&above))
    {
        return Err(Failure::invalid(format!(
            "`--drop-unseen` takes a number from {low} to {high}"
        )));
    }
    request.terrain.drop_unseen = asked.drop_unseen;
    for (option, named) in [
        ("--exclude-land", &asked.exclude_land),
        ("--only-land", &asked.only_land),
    ] {
        let there = |name: &&String| request.plugins.iter().any(|p| p.eq_ignore_ascii_case(name));
        if let Some(gone) = named.iter().find(|name| !there(name)) {
            return Err(Failure::invalid(format!(
                "`{option}` names {gone}, which is not one of the plugins of this run; write its name as the Load order \
                 has it, or leave it out"
            )));
        }
    }
    request
        .terrain
        .exclude_plugins
        .clone_from(&asked.exclude_land);
    request.terrain.only_plugins.clone_from(&asked.only_land);
    request.objects.shapes_from_full_models = far_shapes(asked)?;
    let rules = asked.include.iter().map(|rule| lod::include_rule(rule));
    request.inclusion.include_rules = rules
        .collect::<Result<_, _>>()
        .map_err(|why| Failure::invalid(format!("`--include`: {why}")))?;
    Ok(FilesPlan {
        request,
        overwrite: asked.overwrite,
        allow_in_repo: asked.allow_in_repo,
    })
}

fn plan_files(free: FreeSpace, asked: &LodGenerateIn) -> Result<Planned<FilesPlan>, Failure> {
    let data = files_request(asked)?;
    lodwright_api::check_output(&data.job()).map_err(|e| failure(&e))?;
    let request = &data.request;
    let terrain = terrain_plan::plan(&terrain_plan::PlanRequest {
        data: PathBuf::from(&request.data_folder),
        plugins: request.plugins.clone(),
        world: match request.worlds.as_slice() {
            [only] => Some(only.clone()),
            _ => None,
        },
        blocks: false,
        threads: request.limits.threads,
        levels: Vec::new(),
        exclude_land: request.terrain.exclude_plugins.clone(),
        only_land: request.terrain.only_plugins.clone(),
    })
    .map_err(|e| failure(&e))?;
    let named = |world: &&String| {
        let mut found = terrain.worlds.iter();
        !found.any(|w| w.name.eq_ignore_ascii_case(world))
    };
    if let Some(missing) = request.worlds.iter().find(named) {
        return Err(Failure::invalid(format!(
            "the plugins define no world with terrain that is called {missing}"
        )));
    }
    let wanted = |name: &str| {
        request.worlds.is_empty() || request.worlds.iter().any(|w| w.eq_ignore_ascii_case(name))
    };
    let worlds: Vec<_> = terrain
        .worlds
        .iter()
        .filter(|world| wanted(&world.name))
        .collect();
    let blocks: u64 = worlds
        .iter()
        .flat_map(|world| &world.levels)
        .map(|level| level.blocks)
        .sum();
    let bytes: u64 = worlds
        .iter()
        .filter_map(|world| world.estimate.as_ref())
        .map(|estimate| estimate.output_bytes)
        .sum();
    let out = Path::new(&request.output_dir);
    check_space(free, out, bytes)?;
    let mut changes = vec![
        format!(
            "build the LOD of {} from {}: {} with {} of terrain, about {} MiB without \
             the objects and trees",
            worlds_text(&request.worlds),
            crate::instance::plural(request.plugins.len(), "plugin"),
            crate::instance::plural(worlds.len(), "world"),
            crate::instance::plural(blocks, "block"),
            mib(bytes)
        ),
        format!("write it to {}", out.display()),
    ];
    changes.splice(1..1, limit_lines(&request.limits, &request.terrain));
    if data.overwrite && out.exists() {
        changes
            .push("write over the files there that have the name of a file of the LOD".to_owned());
    }
    Ok(Planned { changes, data })
}

fn apply_files(
    asked: &LodGenerateIn,
    plan: &FilesPlan,
    progress: &mut dyn ProgressSink,
    cancel: &CancelToken,
) -> Outcome<Generated, Failure> {
    let timeout = match timeout_of(asked) {
        Ok(timeout) => timeout,
        Err(failure) => return Outcome::Failed(failure),
    };
    let out = PathBuf::from(&plan.request.output_dir);
    let mut tell = |event, block: Option<&BlockLine>| {
        forward(progress, event, block.filter(|_| asked.blocks));
    };
    let document = match lod::generate_in_folder(&plan.job(), cancel, timeout, &mut tell) {
        Ok(GenerateOutcome::Done { result }) => *result,
        Ok(GenerateOutcome::Cancelled) => return Outcome::Cancelled,
        Err(error) => {
            return Outcome::Failed(match error.memory {
                Some(need) => too_little_memory(&error.line(), need, None),
                None => failure(&error),
            });
        }
    };
    if document.status != lodwright_contract::Status::Ok {
        return Outcome::Failed(Failure::failed(says::with_code(
            &document.reason,
            &document.code,
        )));
    }
    let files = lod::read_manifest(&out)
        .ok()
        .flatten()
        .and_then(|manifest| manifest["files"].as_array().map(Vec::len))
        .unwrap_or(0);
    let up_to_date = document.code == "up_to_date";
    Outcome::Completed(
        Generated {
            folder: Some(out),
            up_to_date,
            changed: !up_to_date,
            files: files as u64,
            worlds: plan.request.worlds.clone(),
            warnings: document.warnings.clone(),
            ..Generated::default()
        }
        .with_run(Some(document)),
    )
}

const HELP: &str = "Builds the distant land, water, objects and trees. For a Profile it reads the active plugins and \
the prepared mods, builds what the LOD settings say (`raul lod settings`) and keeps the result as one mod, `Generated \
LOD (<Profile>)`, which takes the place of the one before. For files it reads the plugins of --plugins and --plugin \
from --data and writes to --out; no Instance is touched. It first shows what it will build and how much room that \
takes, and refuses when there is not enough. A run can take long. It can be stopped, and then the mod stays as it was and the next run \
goes on with the blocks that are done. A second run with the same plugins and settings builds nothing.";

/// `lod generate`.
pub(super) fn job(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let mut draft = JobSpec::of::<LodGenerateIn, Generated>(
        &["lod", "generate"],
        "Build the LOD of a Profile, or of plugins in a folder.",
        HELP,
        PAGE,
    )
    .changes(true);
    for name in ["data", "plugins", "out"] {
        draft = draft.path_param(name);
    }
    for name in FILES_ONLY {
        draft = draft.param_faces(name, files_faces());
    }
    let spec = draft.finish()?;
    let free = env.free_space;
    let profile = on_instance(
        env,
        spec.clone(),
        move |instance, request: &LodGenerateIn, _, _| match plan_profile(free, instance, request) {
            Ok(planned) => Outcome::Completed(planned),
            Err(failure) => Outcome::Failed(failure),
        },
        apply_profile,
        Generated::text,
        |_| Verdict::Clean,
    )?;
    let files = ChangingEntry::new(
        spec,
        move |request: &LodGenerateIn, _: &mut dyn ProgressSink, _: &CancelToken| match plan_files(
            free, request,
        ) {
            Ok(planned) => Outcome::Completed(planned),
            Err(failure) => Outcome::Failed(failure),
        },
        |asked: LodGenerateIn,
         plan: FilesPlan,
         progress: &mut dyn ProgressSink,
         cancel: &CancelToken| apply_files(&asked, &plan, progress, cancel),
        Generated::text,
        |_: &Generated| Verdict::Clean,
    );
    Ok(or_plain(profile, files, is_for_files))
}
