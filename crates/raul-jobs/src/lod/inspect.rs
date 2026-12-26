// SPDX-License-Identifier: GPL-3.0-only

//! Looking at LOD: the plan of the terrain, a raster of the heights, the check of a generated folder and single files.
//! Their answers hold numbers and names, never the content of a file.

use std::path::PathBuf;
use std::sync::Arc;

use lodwright_api::heightmap::{self, HeightmapRequest};
use lodwright_api::landmarks::{self, Comparison, LandmarksDoc};
use lodwright_api::{probe, terrain_plan, verify};
use lodwright_contract::{BandsDoc, Plan as TerrainPlan, Request, VerifyDoc};
use nvbase_jobs::{CancelToken, Event, Failure, Outcome, ProgressSink};
use raul_job::{Entry, Job, JobSpec, SpecError, Verdict};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::input::{Names, absolute};
use super::{INSPECT_PAGE, PAGE, failure, files_faces, opened, read};
use crate::env::Env;
use crate::nvmod::needs_staging;

/// The first word of a job that reads the plugins, which takes the time.
fn reading_plugins(progress: &mut dyn ProgressSink) {
    progress.report(&Event::new("lod.read_plugins", 0, 0));
}

/// What `lod plan` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LodPlanIn {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// The `Data` folder with the plugins, in the place of a Profile.
    pub data: Option<PathBuf>,
    /// The `plugins.txt` that gives the Load order, together with `data`.
    pub plugins: Option<PathBuf>,
    /// The name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first.
    pub plugin: Vec<String>,
    /// The editor id of the only world to plan. Without it, every world with terrain.
    pub world: Option<String>,
    /// List every block too.
    pub blocks: bool,
    /// How many blocks are built at the same time, for the estimate of the time. Without it, one for each core.
    pub threads: Option<u32>,
}

fn plan_terrain(env: &Env, asked: LodPlanIn) -> Result<TerrainPlan, Failure> {
    let plugins = Names {
        instance: asked.instance.as_deref(),
        profile: asked.profile.as_deref(),
        data: asked.data.as_deref(),
        plugins: asked.plugins.as_deref(),
        plugin: &asked.plugin,
    }
    .read(env)?;
    let terrain = plugins.request.map(|request| request.terrain);
    let terrain = terrain.unwrap_or_default();
    terrain_plan::plan(&terrain_plan::PlanRequest {
        data: plugins.data,
        plugins: plugins.names,
        world: asked.world,
        blocks: asked.blocks,
        threads: asked.threads,
        levels: terrain.levels,
        exclude_land: terrain.exclude_plugins,
        only_land: terrain.only_plugins,
    })
    .map_err(|e| failure(&e))
}

const PLAN_HELP: &str = "Plans the terrain of the worlds that the plugins of a Profile define, or the plugins in a \
folder: how many blocks there are for each level, with their vertices and triangles, and what they are expected to take \
on the disk. The levels are as the LOD settings of the Profile have them, and the land that the settings leave out is \
not counted, but for land that nobody sees. It builds nothing. The objects and the trees are not in the plan. `raul lod request` shows what a run for a \
Profile is asked to build.";

fn plan_job(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<LodPlanIn, TerrainPlan>(
        &["lod", "plan"],
        "Plan the terrain LOD of the worlds: blocks, triangles and size.",
        PLAN_HELP,
        PAGE,
    )
    .path_param("data")
    .path_param("plugins")
    .param_faces("data", files_faces())
    .param_faces("plugins", files_faces())
    .param_faces("plugin", files_faces())
    .finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |asked: LodPlanIn,
              progress: &mut dyn ProgressSink,
              _: &CancelToken|
              -> Outcome<TerrainPlan, Failure> {
            reading_plugins(progress);
            read(plan_terrain(&env, asked))
        },
        terrain_plan::text,
        |_: &TerrainPlan| Verdict::Clean,
    )))
}

/// What `lod heightmap` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HeightmapIn {
    /// The file to write, a PGM image. It must not be there yet.
    pub out: PathBuf,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The `Data` folder with the plugins, in the place of a Profile.
    #[serde(default)]
    pub data: Option<PathBuf>,
    /// The `plugins.txt` that gives the Load order, together with `data`.
    #[serde(default)]
    pub plugins: Option<PathBuf>,
    /// The name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first.
    #[serde(default)]
    pub plugin: Vec<String>,
    /// The editor id of the world. It may be left out when the plugins define one world.
    #[serde(default)]
    pub world: Option<String>,
    /// The cells along an edge of a block, 4, 8, 16 or 32: the image covers whole blocks. Without it, 32.
    #[serde(default)]
    pub level: Option<u32>,
    /// Write also inside a git working tree.
    #[serde(default)]
    pub allow_in_repo: bool,
}

/// The image that `lod heightmap` wrote.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct HeightmapOut {
    /// The file.
    pub file: PathBuf,
    /// Samples from west to east.
    pub width: usize,
    /// Samples from south to north.
    pub height: usize,
    /// The height that black stands for, in game units.
    pub low: f32,
    /// The height that white stands for, in game units.
    pub high: f32,
    /// The cell in the south-west corner, east and north.
    pub origin_cell: [i32; 2],
}

impl HeightmapOut {
    fn text(&self) -> String {
        format!(
            "wrote {}: {} by {} samples, black is {} and white is {} game units, the south-west cell is {}, {}",
            self.file.display(),
            self.width,
            self.height,
            self.low,
            self.high,
            self.origin_cell[0],
            self.origin_cell[1]
        )
    }
}

fn write_heightmap(env: &Env, asked: HeightmapIn) -> Result<HeightmapOut, Failure> {
    let out = absolute(&asked.out)?;
    if out.exists() {
        return Err(Failure::refused(format!(
            "{} is there already; name another file or remove it",
            out.display()
        )));
    }
    let plugins = Names {
        instance: asked.instance.as_deref(),
        profile: asked.profile.as_deref(),
        data: asked.data.as_deref(),
        plugins: asked.plugins.as_deref(),
        plugin: &asked.plugin,
    }
    .read(env)?;
    // The folder decides, with its links followed: the file is not there yet.
    let folder = out.parent().and_then(|folder| folder.canonicalize().ok());
    if let (Some(folder), Ok(data)) = (folder, plugins.data.canonicalize())
        && folder.starts_with(&data)
    {
        return Err(Failure::refused(
            "the image does not go into the folder with the plugins; name a file in another folder",
        ));
    }
    let made = heightmap::heightmap(&HeightmapRequest {
        data: plugins.data,
        plugins: plugins.names,
        world: asked.world,
        level: asked.level.unwrap_or(heightmap::DEFAULT_LEVEL),
        out: out.clone(),
        allow_in_repo: asked.allow_in_repo,
    })
    .map_err(|e| failure(&e))?;
    Ok(HeightmapOut {
        file: out,
        width: made.width,
        height: made.height,
        low: made.low,
        high: made.high,
        origin_cell: [made.origin_cell.0, made.origin_cell.1],
    })
}

const HEIGHTMAP_HELP: &str = "Writes the heights of a world as a grey image of 16 bits, a PGM with north at the top. \
The plugins are those of a Profile, or those of --plugins in --data. It writes the file --out and nothing else, and \
refuses when that file is there already. The heights come from the plugins of the game and its mods, so the image does \
not belong in a repository.";

fn heightmap_job(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let mut draft = JobSpec::of::<HeightmapIn, HeightmapOut>(
        &["lod", "heightmap"],
        "Write the heights of a world as an image.",
        HEIGHTMAP_HELP,
        INSPECT_PAGE,
    )
    .changes(true)
    .no_plan("it writes one new file, the one that is named, and changes nothing that is there")
    .faces(files_faces());
    for name in ["out", "data", "plugins"] {
        draft = draft.path_param(name);
    }
    let spec = draft.finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |asked: HeightmapIn,
              progress: &mut dyn ProgressSink,
              _: &CancelToken|
              -> Outcome<HeightmapOut, Failure> {
            reading_plugins(progress);
            read(write_heightmap(&env, asked))
        },
        HeightmapOut::text,
        |_: &HeightmapOut| Verdict::Clean,
    )))
}

/// What `lod verify` is asked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LodVerifyIn {
    /// The folder with generated LOD. Without it, the LOD that was generated for a Profile.
    pub folder: Option<PathBuf>,
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Another folder with generated LOD to compare the first one with.
    pub reference: Option<PathBuf>,
    /// Count a terrain block as different when less than this share of its water is the same, from 0 to 1. Needs
    /// `reference`.
    pub water_iou: Option<f64>,
    /// Count a terrain block as different when a height differs by more than this many game units. Needs `reference`.
    pub height_tolerance: Option<f64>,
    /// A file with differences that are accepted. Needs `reference`.
    pub known_differences: Option<PathBuf>,
    /// Read a folder inside a git working tree too.
    pub allow_in_repo: bool,
}

fn verify_folder(env: &Env, asked: LodVerifyIn) -> Result<VerifyDoc, Failure> {
    let compares = asked.water_iou.is_some()
        || asked.height_tolerance.is_some()
        || asked.known_differences.is_some();
    if compares && asked.reference.is_none() {
        return Err(Failure::invalid(
            "`--water-iou`, `--height-tolerance` and `--known-differences` are for a comparison: name the other \
             folder with `--reference`",
        ));
    }
    let folder = match asked.folder {
        Some(_) if asked.instance.is_some() || asked.profile.is_some() => {
            return Err(Failure::invalid(
                "name a folder or the Profile that the LOD is of, not both",
            ));
        }
        Some(folder) => folder,
        None => {
            let instance = env.resolve_instance(asked.instance.as_deref())?;
            let profile = opened(env, Some(&instance.name), asked.profile.as_deref())?;
            let folder = profile.output_dir();
            if !folder.exists() {
                // The build reads the plugins of the Staging tree, so without one that comes before it.
                needs_staging(instance, asked.profile.as_deref())?;
                let profile = profile.profile();
                let why = format!("the Profile `{profile}` has no generated LOD");
                let request = json!({"instance": instance.name, "profile": profile});
                return Err(Failure::refused(why).with_first("lod_generate", request));
            }
            folder
        }
    };
    let checked = verify::verify(&verify::VerifyRequest {
        folder: folder.clone(),
        reference: asked.reference,
        water_iou: asked.water_iou,
        height_tolerance: asked.height_tolerance,
        known_differences: asked.known_differences,
        allow_in_repo: asked.allow_in_repo,
    })
    .map_err(|e| failure(&e))?;
    if verify::is_empty(&checked) {
        return Err(Failure::refused(format!(
            "{} holds no LOD, neither loose nor in an archive, so nothing was checked; `raul lod generate` builds it",
            folder.display()
        )));
    }
    Ok(checked)
}

const VERIFY_HELP: &str = "Reads every file of generated LOD again and checks it: the blocks, their textures, the names \
and the settings of the worlds. The files in an archive are checked too, and nothing is unpacked for it. Without a \
folder it checks the LOD that was generated for a Profile. With --reference it also compares the folder with another \
one: the names, the blocks, the water and the heights. The exit code is 1 when it finds an error, or a difference that \
is not accepted, and 2 when the folder holds no LOD. It reads only. It says that the files are well formed, not that \
the game draws them well.";

fn verify_job(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let mut draft = JobSpec::of::<LodVerifyIn, VerifyDoc>(
        &["lod", "verify"],
        "Check generated LOD, and compare it with another one.",
        VERIFY_HELP,
        INSPECT_PAGE,
    )
    .positional("folder")
    .report(true);
    for name in ["folder", "reference", "known_differences"] {
        draft = draft.path_param(name).param_faces(name, files_faces());
    }
    let spec = draft.finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |asked: LodVerifyIn,
              progress: &mut dyn ProgressSink,
              _: &CancelToken|
              -> Outcome<VerifyDoc, Failure> {
            progress.report(&Event::new("lod.verify.reading", 0, 0));
            read(verify_folder(&env, asked))
        },
        verify::text,
        |document: &VerifyDoc| {
            if verify::is_clean(document) {
                Verdict::Clean
            } else {
                Verdict::Problem
            }
        },
    )))
}

/// The kinds of file that `lod probe` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum ProbeKind {
    /// A mesh.
    Nif,
    /// A texture.
    Dds,
    /// The LOD settings of a world.
    Settings,
    /// A list of trees.
    Dtl,
}

/// What `lod probe` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProbeIn {
    /// What the file is: `nif` for a mesh, `dds` for a texture, `settings` for the LOD settings of a world, `dtl` for a
    /// list of trees.
    pub kind: ProbeKind,
    /// The file.
    pub file: PathBuf,
    /// Read a file inside a git working tree too.
    #[serde(default)]
    pub allow_in_repo: bool,
}

/// What `lod probe` found.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Probed {
    /// What the file is.
    pub kind: ProbeKind,
    /// The numbers and the structure. The fields depend on the kind.
    pub report: Value,
    /// The same as text.
    #[serde(skip)]
    #[schemars(skip)]
    text: String,
}

fn probe_file(asked: &ProbeIn) -> Result<Probed, Failure> {
    let kind = match asked.kind {
        ProbeKind::Nif => probe::Kind::Nif,
        ProbeKind::Dds => probe::Kind::Dds,
        ProbeKind::Settings => probe::Kind::Settings,
        ProbeKind::Dtl => probe::Kind::Dtl,
    };
    let report = probe::probe(kind, &asked.file, asked.allow_in_repo).map_err(|e| failure(&e))?;
    Ok(Probed {
        kind: asked.kind,
        report: serde_json::from_str(&report.to_json())
            .map_err(|e| Failure::internal(format!("the report is not JSON: {e}")))?,
        text: report.to_text(),
    })
}

const PROBE_HELP: &str = "Prints the structure and the numbers of one file: the blocks and shapes of a mesh, the header \
and the channels of a texture, or the size and the first numbers of the LOD settings or of a list of trees. It prints \
nothing of what the file shows. A file that is not of that kind ends with exit code 3.";

fn probe_job() -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<ProbeIn, Probed>(
        &["lod", "probe"],
        "Print the structure and the numbers of one LOD file.",
        PROBE_HELP,
        INSPECT_PAGE,
    )
    .positional("kind")
    .positional("file")
    .path_param("file")
    .faces(files_faces())
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        |asked: ProbeIn, _: &mut dyn ProgressSink, _: &CancelToken| -> Outcome<Probed, Failure> {
            read(probe_file(&asked))
        },
        |probed: &Probed| probed.text.clone(),
        |_: &Probed| Verdict::Clean,
    )))
}

/// What `lod landmarks` is asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LandmarksIn {
    /// The list of landmarks, a file with a line for each and tabs between the columns.
    pub list: PathBuf,
    /// The name of the Instance. Without it, the current Instance.
    #[serde(default)]
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    #[serde(default)]
    pub profile: Option<String>,
    /// The `Data` folder with the plugins, in the place of a Profile.
    #[serde(default)]
    pub data: Option<PathBuf>,
    /// The `plugins.txt` that gives the Load order, together with `data`.
    #[serde(default)]
    pub plugins: Option<PathBuf>,
    /// The name of a plugin in `data`, after those of `plugins` or without a file at all. The masters come first.
    #[serde(default)]
    pub plugin: Vec<String>,
    /// The folder with the LOD. Without it, the one of the Profile.
    #[serde(default)]
    pub lod: Option<PathBuf>,
    /// A report to compare with: what this command printed earlier with `--json`.
    #[serde(default)]
    pub baseline: Option<PathBuf>,
    /// The share of its triangles that a landmark may lose before it counts as lost, from 0 to 1. Without it, 0.2.
    #[serde(default)]
    pub allowed_drop: Option<f64>,
}

/// Which landmarks are in the LOD.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct LandmarksOut {
    /// The landmarks.
    #[serde(flatten)]
    pub report: LandmarksDoc,
    /// What changed since the baseline. None without a baseline.
    pub comparison: Option<Comparison>,
}

impl LandmarksOut {
    fn text(&self) -> String {
        let mut text = self.report.text();
        if let Some(comparison) = &self.comparison {
            text.push_str(&comparison.text());
        }
        text
    }
}

fn find_landmarks(env: &Env, asked: &LandmarksIn) -> Result<LandmarksOut, Failure> {
    let allowed_drop = asked.allowed_drop.unwrap_or(0.2);
    if !(0.0..=1.0).contains(&allowed_drop) {
        return Err(Failure::invalid(
            "`--allowed-drop` takes a number from 0 to 1",
        ));
    }
    let list = landmarks::read_landmarks(&asked.list).map_err(|e| failure(&e))?;
    let baseline = asked
        .baseline
        .as_deref()
        .map(landmarks::read_report)
        .transpose()
        .map_err(|e| failure(&e))?;
    let plugins = Names {
        instance: asked.instance.as_deref(),
        profile: asked.profile.as_deref(),
        data: asked.data.as_deref(),
        plugins: asked.plugins.as_deref(),
        plugin: &asked.plugin,
    }
    .read(env)?;
    let Some(output) = asked.lod.clone().or(plugins.output.clone()) else {
        return Err(Failure::invalid(
            "with `--data` the folder with the LOD is needed too: `--lod`",
        ));
    };
    // What a rule of the Profile takes in or leaves out is what the answer has to go by.
    let request = plugins.request.unwrap_or_else(|| {
        let names: Vec<&str> = plugins.names.iter().map(String::as_str).collect();
        Request::new(
            &plugins.data.to_string_lossy(),
            &names,
            &output.to_string_lossy(),
        )
    });
    let report = landmarks::check_landmarks(&request, &output, &list).map_err(|e| failure(&e))?;
    Ok(LandmarksOut {
        comparison: baseline.map(|before| landmarks::compare(&before, &report, allowed_drop)),
        report,
    })
}

const LANDMARKS_HELP: &str = "Looks up named landmarks in generated LOD: whether each is there, and in which block and \
shape, and else why not. For a Profile it goes by the LOD settings, so a landmark that a setting leaves out says so. \
The landmarks are the lines of a file that you write. With --baseline it compares with an earlier answer, saved with --json, and ends with exit code 1 when a landmark that was there is gone or lost too many triangles. It reads the \
blocks of objects as loose files, so it does not find them in LOD that is packed into an archive.";

fn landmarks_job(env: &Env) -> Result<Arc<dyn Job>, SpecError> {
    let mut draft = JobSpec::of::<LandmarksIn, LandmarksOut>(
        &["lod", "landmarks"],
        "Look up named landmarks in generated LOD.",
        LANDMARKS_HELP,
        INSPECT_PAGE,
    )
    .positional("list")
    .faces(files_faces())
    .report(true);
    for name in ["list", "data", "plugins", "lod", "baseline"] {
        draft = draft.path_param(name);
    }
    let spec = draft.finish()?;
    let env = env.clone();
    Ok(Arc::new(Entry::new(
        spec,
        move |asked: LandmarksIn,
              progress: &mut dyn ProgressSink,
              _: &CancelToken|
              -> Outcome<LandmarksOut, Failure> {
            reading_plugins(progress);
            read(find_landmarks(&env, &asked))
        },
        LandmarksOut::text,
        |found: &LandmarksOut| match &found.comparison {
            Some(comparison) if comparison.failed() => Verdict::Problem,
            _ => Verdict::Clean,
        },
    )))
}

/// What `lod bands` is asked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BandsIn {
    /// The answers of `raul lod verify --json`, one file each.
    pub report: Vec<PathBuf>,
}

const BANDS_HELP: &str = "Reads several answers of `raul lod verify --json` for the same plugins and prints the smallest \
and the largest value of every number in them. That says how much two runs may differ before it means something.";

fn bands_job() -> Result<Arc<dyn Job>, SpecError> {
    let spec = JobSpec::of::<BandsIn, BandsDoc>(
        &["lod", "bands"],
        "Show how far the numbers of several checks of LOD are apart.",
        BANDS_HELP,
        INSPECT_PAGE,
    )
    .positional("report")
    .path_param("report")
    .faces(files_faces())
    .finish()?;
    Ok(Arc::new(Entry::new(
        spec,
        |asked: BandsIn, _: &mut dyn ProgressSink, _: &CancelToken| -> Outcome<BandsDoc, Failure> {
            read(verify::bands(&asked.report).map_err(|e| failure(&e)))
        },
        verify::bands_text,
        |_: &BandsDoc| Verdict::Clean,
    )))
}

/// The jobs of this file.
pub(super) fn jobs(env: &Env) -> Result<[Arc<dyn Job>; 6], SpecError> {
    Ok([
        plan_job(env)?,
        heightmap_job(env)?,
        verify_job(env)?,
        probe_job()?,
        landmarks_job(env)?,
        bands_job()?,
    ])
}
