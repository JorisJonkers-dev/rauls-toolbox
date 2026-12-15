// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-cli-legacy
// Seeded-Long-File: 2026-12-14
//! `raul scene` and `raul bench game`: the engine's picture, soak, sweep and bench tool, reached through the Profile.
//!
//! raul resolves what the bare tool wants by hand: the game folder (`raul config`), the Profile's Mods laid over it in
//! priority order, its active Plugins in Load order, the output folder under raul's data folder, the label and the
//! memory cap of the game start. The work itself is the engine's scene library (`fork_scene::tool`), linked into raul
//! and called in this process; only the game is a child process, and that is raul's own binary in the play mode (see
//! [`SceneLauncher`]).

use std::io::Write;
use std::path::{Path, PathBuf};

use fork_scene::tool;
use nvmod_instance::NvmodInstance;
use raul_core::config::{Config, Key};
use raul_core::context::Context;
use raul_core::update::BenchWindow;

mod benchmark;
mod pictures;
mod preflight;
mod stability;
mod stream;
pub use benchmark::{
    BenchEnd, BenchLive, BenchPlace, BenchRoute, BenchSummary, ROUTE_POINTS, bench_built_in,
    bench_built_in_live, bench_built_in_observed, parse_routes, parse_summary,
};
pub use pictures::{
    PICTURE_BYTES_MAX, PICTURE_PLACES, PICTURE_VARIANT, PicturesEnd, Rgb, pictures_built_in,
    read_picture, write_picture,
};
pub use preflight::{check_masters, masters_of};
pub use stability::{
    ENGINE_LINES_MAX, EngineLine, PlaceLine, SweepEnd, SweepList, SweepWhere, sweep_built_in,
};
pub use stream::{DIP_FPS, HITCH_MS, StreamLevel, StreamLine, Tailer};

/// What a sweep that was stopped answers with.
const STOPPED: &str = "the sweep was stopped";

const USAGE_LINE: &str = "scene takes `run`, `compare`, `soak`, `sweep` or `places`; `bench game` takes `--suite` (and `--window headless|minimized|fullscreen`, `--settings same|<file.json>`), `compare` or `summary`";
const STABILITY_USAGE: &str = "stability takes `--suite rapid|extended` or `--places <file|sweep-mojave|sweep-capital|sweep-rapid>`, and optionally `--instance <dir>` and `--profile <name>`";

/// The place files raul carries: a few Mojave views by day and by night, with only coordinates and editor ids in them.
pub const BUILT_IN_PLACES: &[(&str, &str)] = &[
    ("mojave-day", include_str!("../scenes/mojave-day.toml")),
    ("mojave-night", include_str!("../scenes/mojave-night.toml")),
];

/// The stability sweeps, kept in nv-rs (`docs/fork/scenes`) with the engine that loads them: the Mojave places, the
/// Capital Wasteland places that Tale of Two Wastelands adds, and the ten load zones most likely to crash (the Rapid test).
/// `--places sweep-mojave`, `--places sweep-capital` and `--places sweep-rapid` name them.
pub const SWEEP_PLACES: &[(&str, &str)] = &[
    (
        "sweep-mojave",
        include_str!("../../../components/nv-rs/docs/fork/scenes/sweep-mojave.toml"),
    ),
    (
        "sweep-capital",
        include_str!("../../../components/nv-rs/docs/fork/scenes/sweep-capital.toml"),
    ),
    (
        "sweep-rapid",
        include_str!("../../../components/nv-rs/docs/fork/scenes/sweep-rapid.toml"),
    ),
];

// ---------------------------------------------------------------------------------------------------------------
// What the engine is asked.

/// One start of the game, as raul has resolved it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Start {
    /// The program the game starts as (raul's own binary in the play mode, or a viewer the person names).
    pub viewer: PathBuf,
    /// The viewer is raul's own binary: it is started with the play-mode word first.
    pub play_mode: bool,
    /// The game folder.
    pub game: PathBuf,
    /// The place file.
    pub places: PathBuf,
    /// Where this start writes.
    pub out: PathBuf,
    /// The variant's name; empty for a start that has none (soak, sweep, bench).
    pub variant: String,
    /// Data folders laid over the game, lowest priority first.
    pub overlays: Vec<PathBuf>,
    /// The Plugins in Load order; empty: the engine takes the ones at the top of the first overlay.
    pub plugins: Vec<String>,
    /// `--only`: the places taken, by name.
    pub only: Vec<String>,
    /// `WxH`; empty: the engine's default.
    pub resolution: String,
    /// The loaded square of cells; 0: the game's own.
    pub grids: u32,
    /// Quick look: small pictures, short settle.
    pub quick: bool,
    /// Frames a soak holds each place; 0: the engine's default.
    pub frames: u32,
    /// The label of the start, shown by the system's monitor.
    pub label: String,
    /// The memory limit of one start (`10G`); empty: the engine's default share.
    pub mem: String,
    /// No memory cap (the person asked, or the capping program is not there).
    pub no_cap: bool,
    /// Where the card's memory is read for the start check; `None`: the engine's default (`/sys/class/drm`).
    pub gpu_sysfs: Option<PathBuf>,
    /// The lock file every game start of this machine takes (shared; a bench takes it exclusively).
    pub lock: Option<PathBuf>,
    /// A user-data template (`Documents/My Games/FalloutNV/Fallout.ini`) the start's own user data begins from.
    pub userdata: Option<PathBuf>,
    /// A bench: the suite and the baselines.
    pub suite: String,
    /// `--baseline` name.
    pub baseline: Option<String>,
    /// `--save-baseline` name.
    pub save_baseline: Option<String>,
    /// A bench: how the game's window is (`--window`, else the setting; minimized unless chosen).
    pub window: BenchWindow,
}

/// What raul asks of the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Pictures of the places, for one variant.
    Run(Start),
    /// The difference between two pictures or two folders of pictures.
    Compare {
        /// The first.
        a: PathBuf,
        /// The second.
        b: PathBuf,
        /// A second run of the first, to leave out what differs by itself.
        noise: Option<PathBuf>,
    },
    /// Hold every place for some frames and count stops and errors.
    Soak(Start),
    /// The stability sweep.
    Sweep(Start),
    /// The in-engine benchmark.
    Bench(Start),
    /// Two bench summaries side by side.
    BenchCompare {
        /// The first summary.
        a: PathBuf,
        /// The second.
        b: PathBuf,
    },
}

/// Runs one request in this process, through the engine's scene library, and writes what the person should read to
/// `out`. Returns the exit code (0 fine, 1 the run ran and found a problem).
///
/// # Errors
/// Why the request could not be carried out at all.
fn execute(request: &Request, out: &mut dyn Write, err: &mut dyn Write) -> Result<i32, String> {
    // What the library says while it works (the memory cap, a start's memory, a hang) goes to the person at once.
    let say = |line: &str| {
        let _ = writeln!(std::io::stderr(), "{line}");
    };
    let ok = |ok: bool| i32::from(!ok);
    match request {
        Request::Run(s) => {
            let launcher = SceneLauncher::new(s);
            let mut req = tool::RunRequest::new(lib_start(s));
            req.variants = vec![tool::Variant {
                name: s.variant.clone(),
                overlays: s.overlays.clone(),
                env: Vec::new(),
            }];
            req.jobs = 1;
            if !s.resolution.is_empty() {
                req.resolution.clone_from(&s.resolution);
            }
            req.quick = s.quick;
            let r = tool::run(&req, &launcher, &say)?;
            let _ = write!(out, "{}", r.summary());
            Ok(ok(r.ok))
        }
        Request::Compare { a, b, noise } => {
            let r = tool::compare(&tool::CompareRequest {
                a: a.clone(),
                b: b.clone(),
                noise: noise.clone(),
                ..tool::CompareRequest::default()
            })?;
            let _ = writeln!(out, "{}", r.summary());
            Ok(ok(r.ok))
        }
        Request::Soak(s) => {
            let launcher = SceneLauncher::new(s);
            let r = tool::soak(&soak_request(s), &launcher, &say)?;
            let _ = write!(out, "{}", r.summary());
            Ok(ok(r.ok))
        }
        Request::Sweep(s) => {
            let launcher = SceneLauncher::new(s);
            let req = tool::SweepRequest {
                soak: sweep_soak(s),
            };
            let r = tool::sweep(&req, &launcher, &say)?;
            let _ = writeln!(out, "{}", r.markdown);
            let _ = writeln!(out, "sweep report: {}", r.report.display());
            Ok(ok(r.ok))
        }
        Request::Bench(s) => {
            let Some(lock) = s.lock.clone() else {
                return Err(
                    "a bench needs the game lock file (--game-lock, or a data folder for raul)"
                        .into(),
                );
            };
            let launcher = SceneLauncher::new(s);
            let mut req = tool::BenchRequest::new(lib_start(s), lock);
            req.soak = soak_request(s);
            req.soak.realtime = true;
            req.soak.exclusive = true;
            req.soak.passes = Some(5);
            req.soak
                .start
                .env
                .extend(benchmark::bench_env(s.window, None));
            req.suite = Some(s.suite.clone()).filter(|n| !n.is_empty());
            req.baseline.clone_from(&s.baseline);
            req.save_baseline.clone_from(&s.save_baseline);
            let r = tool::bench(&req, &launcher, &say)?;
            let _ = writeln!(out, "{}", r.markdown);
            let _ = writeln!(out, "summary: {}", r.summary.display());
            Ok(ok(r.ok))
        }
        Request::BenchCompare { a, b } => {
            let r = tool::bench_compare(&tool::BenchCompareRequest {
                a: a.clone(),
                b: b.clone(),
            })?;
            let _ = writeln!(out, "{}", r.summary());
            Ok(0)
        }
    }
    .inspect(|_| {
        let _ = err.flush();
    })
}

/// The library's start for what raul resolved.
fn lib_start(s: &Start) -> tool::Start {
    let mut start = tool::Start::new(
        s.viewer.clone(),
        s.game.clone(),
        s.places.clone(),
        s.out.clone(),
    );
    start.plugins.clone_from(&s.plugins);
    start.only.clone_from(&s.only);
    if s.grids > 0 {
        start
            .ini
            .push(("uGridsToLoad".to_owned(), s.grids.to_string()));
    }
    start.game_lock.clone_from(&s.lock);
    start.userdata.clone_from(&s.userdata);
    if let Some(root) = &s.gpu_sysfs {
        start.gpu_sysfs.clone_from(root);
    }
    start
}

/// The soak the request describes: the frames, and the one data folder laid over the game.
fn soak_request(s: &Start) -> tool::SoakRequest {
    let mut req = tool::SoakRequest::new(lib_start(s));
    if s.frames > 0 {
        req.frames = s.frames;
    }
    req.overlay = s.overlays.first().cloned();
    req
}

/// The soak of a sweep: a short look at each place instead of a long hold (issue 944). The player turns once around and
/// takes a few steps in 60 frames, none of them a warm-up; a place is ready after 30 still frames; a place that takes more
/// than 90 s to load, or a log silent that long, is a hang. A place passes when the engine gets through without stopping.
/// `--frames` changes the length of the look; the engine reads the look and the settle from its environment.
/// The game window is the one the person chose (the setting the benchmark uses, [`benchmark::window_env`]).
fn sweep_soak(s: &Start) -> tool::SoakRequest {
    let mut req = tool::SweepRequest::new(lib_start(s)).soak;
    req.frames = if s.frames > 0 { s.frames } else { LOOK_FRAMES };
    req.warmup = Some(0);
    req.start.timeout_s = LOOK_TIMEOUT_S;
    req.stall_s = LOOK_TIMEOUT_S.into();
    req.start
        .env
        .push(("NV_SCENE_LOOK".to_owned(), "1".to_owned()));
    req.start.env.push((
        "NV_SCENE_SETTLE_FRAMES".to_owned(),
        LOOK_SETTLE_FRAMES.to_string(),
    ));
    req.overlay = s.overlays.first().cloned();
    req.start.env.extend(benchmark::window_env(s.window));
    req
}

/// Frames of the look at each place of a stability test.
const LOOK_FRAMES: u32 = 60;
/// Seconds a place may take to load, and a log may stay silent, in a stability test.
const LOOK_TIMEOUT_S: u32 = 90;
/// Frames the player stands still before the look starts.
const LOOK_SETTLE_FRAMES: u32 = 30;

// ---------------------------------------------------------------------------------------------------------------
// The game child: raul's own binary in the play mode.

/// Starts the game for the engine's tool: `raul --play-mode <folder>` (the engine is linked into raul, ADR-0016), or
/// the program the person named with `--viewer`, through raul's runner, with the run's label and memory cap.
struct SceneLauncher {
    /// Set to stop: no further start is made, and the one that runs is asked to end.
    halt: Option<std::sync::Arc<Halt>>,
    cap: tool::Cap,
    /// The viewer is raul itself in the play mode: its first argument is the play-mode word.
    play_mode: bool,
}

/// A stop that reaches a game start the engine's tool has begun: the tool has no stop of its own.
#[derive(Debug, Default)]
struct Halt {
    stopped: std::sync::atomic::AtomicBool,
    /// The process id of the start that runs; 0 when none does.
    pid: std::sync::atomic::AtomicU32,
}

impl SceneLauncher {
    fn new(s: &Start) -> SceneLauncher {
        SceneLauncher {
            halt: None,
            cap: tool::Cap {
                label: s.label.clone(),
                who: "raul".to_owned(),
                mem: s.mem.clone(),
                off: s.no_cap,
            },
            play_mode: s.play_mode,
        }
    }
}

/// Whether a program of this name is in a folder of the path.
fn on_path(name: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file()))
}

impl tool::Launcher for SceneLauncher {
    fn describe(&self, concurrent: usize) -> String {
        self.cap.describe(&[], concurrent)
    }

    fn launch(&self, spec: &tool::StartSpec, log: std::fs::File) -> Result<tool::Launched, String> {
        use std::ffi::OsString;
        use std::sync::atomic::Ordering;
        if self
            .halt
            .as_ref()
            .is_some_and(|h| h.stopped.load(Ordering::SeqCst))
        {
            return Err(STOPPED.to_owned());
        }
        let mut words: Vec<OsString> = Vec::new();
        let mut scope_prefix = None;
        // The lock and the cap are programs of the Unix desktop the engine runs on; elsewhere the start has neither.
        if cfg!(unix) {
            // macOS ships no `flock`: a start there takes no lock.
            if let Some(lock) = spec.lock.as_ref().filter(|_| on_path("flock")) {
                words.push("flock".into());
                words.push(if lock.exclusive { "-x" } else { "-s" }.into());
                words.push((&lock.path).into());
            }
            let cap = self
                .cap
                .words(&spec.kind, &spec.name, &[], spec.concurrent)?;
            scope_prefix = cap.get(1).map(|label| format!("nvgame-{label}-"));
            words.extend(cap.into_iter().map(OsString::from));
        }
        words.push((&spec.viewer).into());
        if self.play_mode {
            words.push(crate::play::PLAY_MODE_ARG.into());
        }
        words.push((&spec.game_dir).into());
        let child = raul_runner::start_logged(&words, &spec.env, &spec.game_dir, log)?;
        if let Some(h) = &self.halt {
            h.pid.store(child.id(), Ordering::SeqCst);
        }
        Ok(tool::Launched {
            child,
            scope_prefix,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The Profile as a variant.

/// What a variant draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// The Profile as it is.
    Profile,
    /// The Profile without its generated LOD Mod and the stub Plugin that Mod carries.
    ProfileWithoutLod,
    /// The game's own data, no Mods.
    Game,
    /// A data folder laid over the game by hand.
    Folder(PathBuf),
}

impl Source {
    /// Reads `profile`, `profile-without-lod`, `game` or a folder.
    ///
    /// # Errors
    /// The word is none of those and not a folder.
    pub fn parse(word: &str) -> Result<Source, String> {
        match word {
            "profile" => Ok(Source::Profile),
            "profile-without-lod" => Ok(Source::ProfileWithoutLod),
            "game" => Ok(Source::Game),
            path if Path::new(path).is_dir() => Ok(Source::Folder(PathBuf::from(path))),
            other => Err(format!(
                "`{other}` is not a variant source: use profile, profile-without-lod, game, or a folder that exists"
            )),
        }
    }
}

/// A named variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variant {
    /// Names its folder of pictures: letters, digits, `-` and `_`.
    pub name: String,
    /// What it draws.
    pub source: Source,
}

/// A variant resolved to folders and Plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// The variant's name.
    pub name: String,
    /// Mod folders, lowest priority first.
    pub overlays: Vec<PathBuf>,
    /// Active Plugins in Load order.
    pub plugins: Vec<String>,
}

/// Whether the Profile lists a generated LOD Mod that is enabled.
#[must_use]
pub fn has_lod_mod(instance: &NvmodInstance, profile: &str) -> bool {
    raul_drivers::lod::generated_mods(instance, profile)
        .mods
        .iter()
        .any(|m| m.enabled)
}

/// Resolves `variant` against the Profile.
///
/// # Errors
/// The Profile's lists cannot be read, or a Mod folder is missing.
pub fn resolve(
    instance: &NvmodInstance,
    profile: &str,
    variant: &Variant,
) -> Result<Resolved, String> {
    let name = variant.name.clone();
    let without_lod = match &variant.source {
        Source::Game => {
            return Ok(Resolved {
                name,
                overlays: Vec::new(),
                plugins: Vec::new(),
            });
        }
        Source::Folder(f) => {
            return Ok(Resolved {
                name,
                overlays: vec![f.clone()],
                plugins: Vec::new(),
            });
        }
        Source::Profile => false,
        Source::ProfileWithoutLod => true,
    };
    // A profile is pictured on its Staging tree, the data `raul run` plays (built again where it is out of date);
    // without its far view, on the same tree built without the enabled generated LOD Mods into a folder of raul's
    // own beside the Instance's data. Either way the active plugins whose files are in that tree, in Load order.
    let fail = |e: nvmod_deploy::StageError| match e {
        nvmod_deploy::StageError::Refused(w) | nvmod_deploy::StageError::Failed(w) => w,
    };
    // Staging changes trees a running game reads: it takes the Instance lock `raul run` holds while the game plays.
    let _lock =
        nvmod_plan::InstanceLock::acquire(&instance.root, &format!("scene stage {profile}"))
            .map_err(|e| {
                format!(
                    "the Instance is in use, so `{profile}` cannot be staged for pictures now: {e}"
                )
            })?;
    // The add-ons are checked as before `raul run`, under the lock this holds; it never stops the pictures.
    crate::addons::before_game(&instance.root, Some(profile), false, &mut std::io::stderr());
    if without_lod {
        let lod: Vec<String> = raul_drivers::lod::generated_mods(instance, profile)
            .mods
            .into_iter()
            .filter(|m| m.enabled)
            .map(|m| m.name)
            .collect();
        let dest = without_lod_tree(instance, profile);
        let report = nvmod_deploy::stage_without(
            instance,
            profile,
            &lod,
            &dest,
            nvmod_deploy::Options::default(),
        )
        .map_err(|e| {
            format!(
                "the profile without its far view could not be staged: {}",
                fail(e)
            )
        })?;
        ensure_invalidation_archive(instance, profile, &report.tree)?;
        return Ok(Resolved {
            name,
            overlays: vec![report.tree],
            plugins: report.plugins,
        });
    }
    nvmod_deploy::stage(instance, profile, nvmod_deploy::Options::default())
        .map_err(|e| format!("the profile could not be staged: {}", fail(e)))?;
    let dir = instance.profile_dir(profile);
    let tree = nvmod_sort::staging_data(instance, profile)
        .map_err(|e| format!("the Staging tree of `{profile}` is missing: {e:?}"))?;
    ensure_invalidation_archive(instance, profile, &tree)?;
    let plugins = nvmod_sort::read_slots(&dir)
        .map_err(|e| format!("the Load order of `{profile}` cannot be read: {e:?}"))?
        .into_iter()
        .filter(|s| s.active)
        .map(|s| s.name)
        .collect();
    Ok(Resolved {
        name,
        overlays: vec![tree],
        plugins,
    })
}

/// The game's archives beat a Mod's loose files unless `Fallout - Invalidation.bsa` is in `Data`: when neither the base
/// copy nor the Staging `tree` has it, the dummy archive goes into the tree. A Profile that switches invalidation off
/// on purpose is left as it is.
fn ensure_invalidation_archive(
    instance: &NvmodInstance,
    profile: &str,
    tree: &Path,
) -> Result<(), String> {
    if raul_core::game_ini::invalidation_switched_off(&instance.profile_dir(profile)) {
        return Ok(());
    }
    let in_base = nvmod_instance::find_ci(
        &instance.config.base.join("Data"),
        raul_core::game_ini::INVALIDATION_BSA,
    )
    .is_some();
    if !in_base {
        raul_core::game_ini::ensure_invalidation_bsa(tree)?;
    }
    Ok(())
}

/// The user data every start of this run begins from: the game's own `Fallout_default.ini` with archive invalidation
/// on and, when the Profile has an INI with an archive list, that list (so loose Mod textures beat the vanilla
/// archives, as in the game). `None` when the Profile switches it off, or the game folder has no default INI.
fn userdata_template(
    game: &Path,
    profile_dir: Option<&Path>,
    run_dir: &Path,
) -> Result<Option<PathBuf>, String> {
    if profile_dir.is_some_and(raul_core::game_ini::invalidation_switched_off) {
        return Ok(None);
    }
    let Some(default) = nvmod_instance::find_ci(game, "Fallout_default.ini") else {
        return Ok(None);
    };
    let profile_ini = profile_dir.and_then(|d| nvmod_instance::find_ci(d, "Fallout.ini"));
    let text = raul_core::game_ini::archive_invalidation_seed(&default, profile_ini.as_deref())?;
    let template = run_dir.join("userdata-template");
    let dir = nvmod_plan::my_games(&template);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let file = dir.join("Fallout.ini");
    std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(Some(template))
}

/// The user data of a benchmark's own copy of the game configuration: the template with the game settings the bench runs
/// with written into it. `settings` are the bench's own (Custom); without them the copy takes the options of the
/// player's game files in `player` ("Same as the game settings"). The player's files are only read, never written.
fn bench_userdata(
    template: Option<PathBuf>,
    run_dir: &Path,
    player: Option<&Path>,
    settings: Option<&raul_core::game_settings::Values>,
) -> Result<Option<PathBuf>, String> {
    use raul_core::game_settings::{Texts, bench_texts, read_run_texts};
    let own = match player {
        Some(dir) => read_run_texts(dir).map_err(|e| e.to_string())?,
        None => Texts::default(),
    };
    if settings.is_none() && own == Texts::default() {
        return Ok(template);
    }
    let template = template.unwrap_or_else(|| run_dir.join("userdata-template"));
    let dir = nvmod_plan::my_games(&template);
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let seed = std::fs::read_to_string(dir.join("Fallout.ini")).unwrap_or_default();
    let texts = bench_texts(&seed, &own, settings);
    for (name, text) in [
        ("Fallout.ini", &texts.fallout),
        ("FalloutPrefs.ini", &texts.prefs),
        ("FalloutCustom.ini", &texts.custom),
    ] {
        if text.is_empty() {
            continue;
        }
        let file = dir.join(name);
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(Some(template))
}

/// Where the tree of `profile` without its far view is built: raul's own folder of the Instance.
#[must_use]
pub fn without_lod_tree(instance: &NvmodInstance, profile: &str) -> PathBuf {
    instance
        .root
        .join(".raul/scene")
        .join(format!("{profile}-without-lod"))
}

// ---------------------------------------------------------------------------------------------------------------
// The command line.

#[derive(Default)]
struct Flags {
    instance: Option<PathBuf>,
    profile: Option<String>,
    game: Option<PathBuf>,
    places: Option<String>,
    variants: Vec<(String, String)>,
    only: Vec<String>,
    out: Option<PathBuf>,
    resolution: String,
    grids: u32,
    quick: bool,
    frames: u32,
    viewer: Option<PathBuf>,
    lock: Option<PathBuf>,
    gpu_sysfs: Option<PathBuf>,
    mem: String,
    no_cap: bool,
    suite: Option<String>,
    baseline: Option<String>,
    save_baseline: Option<String>,
    window: Option<BenchWindow>,
    /// A bench: the game settings it runs with, instead of the ones the Profile's game files hold.
    settings: Option<raul_core::game_settings::Values>,
    noise: Option<PathBuf>,
    rest: Vec<String>,
}

fn parse(args: &[String]) -> Result<Flags, String> {
    let mut f = Flags::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a.as_str() {
            "--instance" => f.instance = Some(PathBuf::from(value()?)),
            "--profile" => f.profile = Some(value()?),
            "--game" => f.game = Some(PathBuf::from(value()?)),
            "--places" => f.places = Some(value()?),
            "--variant" => {
                let v = value()?;
                let (n, s) = v.split_once('=').ok_or_else(|| {
                    format!("--variant needs NAME=SOURCE (profile, profile-without-lod, game or a folder), not {v}")
                })?;
                f.variants.push((n.to_owned(), s.to_owned()));
            }
            "--only" => f.only = value()?.split(',').map(str::to_owned).collect(),
            "--out" => f.out = Some(PathBuf::from(value()?)),
            "--resolution" => f.resolution = value()?,
            "--grids" => {
                f.grids = value()?
                    .parse()
                    .ok()
                    .filter(|n: &u32| n % 2 == 1 && (3..=21).contains(n))
                    .ok_or("--grids is an odd number from 3 to 21")?;
            }
            "--quick" => f.quick = true,
            "--frames" => {
                f.frames = value()?
                    .parse()
                    .map_err(|_| "--frames needs a number".to_owned())?;
            }
            "--viewer" => f.viewer = Some(PathBuf::from(value()?)),
            "--game-lock" => f.lock = Some(PathBuf::from(value()?)),
            "--gpu-sysfs" => f.gpu_sysfs = Some(PathBuf::from(value()?)),
            "--mem" => f.mem = value()?,
            "--no-cap" => f.no_cap = true,
            "--suite" => f.suite = Some(value()?),
            "--baseline" => f.baseline = Some(value()?),
            "--save-baseline" => f.save_baseline = Some(value()?),
            "--window" => {
                let word = value()?;
                f.window = Some(BenchWindow::parse(&word).ok_or_else(|| {
                    format!("--window needs headless, minimized or fullscreen, not {word}")
                })?);
            }
            "--settings" => {
                let word = value()?;
                // `same` is the default: the options of the Profile's game files.
                if word != "same" {
                    let text = std::fs::read_to_string(&word)
                        .map_err(|e| format!("--settings {word}: {e}"))?;
                    f.settings = Some(
                        serde_json::from_str(&text)
                            .map_err(|e| format!("--settings {word}: not game settings: {e}"))?,
                    );
                }
            }
            "--noise" => f.noise = Some(PathBuf::from(value()?)),
            other if other.starts_with("--") => return Err(format!("unknown option {other}")),
            other => f.rest.push(other.to_owned()),
        }
    }
    for (name, _) in &f.variants {
        if name.is_empty()
            || !name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(format!(
                "the variant name `{name}` may hold letters, digits, - and _ only"
            ));
        }
    }
    Ok(f)
}

/// `raul scene ...`: `args` are the words after `scene`.
pub(crate) fn run(ctx: &Context, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let Some(verb) = args.first().map(String::as_str) else {
        return crate::usage(err, USAGE_LINE);
    };
    let flags = match parse(&args[1..]) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    match verb {
        "places" => places(&flags, out, err),
        "compare" => compare(&flags, out, err),
        "run" => run_variants(ctx, &flags, out, err),
        "soak" | "sweep" => one_start(ctx, verb, &format!("raul scene {verb}"), &flags, out, err),
        _ => crate::usage(err, USAGE_LINE),
    }
}

/// `raul stability ...`: the stability test, the sweep `raul scene sweep` runs too; `args` are the words after
/// `stability` (there is no verb: the command word is the action).
pub(crate) fn stability_test(
    ctx: &Context,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let mut flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{STABILITY_USAGE}")),
    };
    match (flags.suite.as_deref(), &flags.places) {
        (None, _) => {}
        (Some(_), Some(_)) => {
            return crate::usage(
                err,
                &format!("--suite and --places name the places twice\n{STABILITY_USAGE}"),
            );
        }
        (Some(suite), None) => match stability_suite_places(suite) {
            Some(list) => flags.places = Some(list.to_owned()),
            None => {
                return crate::usage(
                    err,
                    &format!("--suite is rapid or extended, not {suite}\n{STABILITY_USAGE}"),
                );
            }
        },
    }
    one_start(ctx, "sweep", "raul stability", &flags, out, err)
}

/// The place list a stability suite loads: Rapid is the ten load zones most likely to crash, Extended the Mojave places
/// (the Capital Wasteland ones are `--places sweep-capital`).
fn stability_suite_places(suite: &str) -> Option<&'static str> {
    match suite {
        "rapid" => Some("sweep-rapid"),
        "extended" => Some("sweep-mojave"),
        _ => None,
    }
}

/// `raul bench game ...`: `args` are the words after `game`.
pub(crate) fn bench_game(
    ctx: &Context,
    args: &[String],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let flags = match parse(args) {
        Ok(f) => f,
        Err(why) => return crate::usage(err, &format!("{why}\n{USAGE_LINE}")),
    };
    if flags.rest.first().map(String::as_str) == Some("compare") {
        let [_, a, b] = flags.rest.as_slice() else {
            return crate::usage(err, "bench game compare needs <a.json> <b.json>");
        };
        return go(
            &Request::BenchCompare {
                a: a.into(),
                b: b.into(),
            },
            out,
            err,
        );
    }
    if flags.rest.first().map(String::as_str) == Some("summary") {
        let [_, file] = flags.rest.as_slice() else {
            return crate::usage(err, "bench game summary needs <summary.json>");
        };
        return benchmark::print_summary(Path::new(file), out, err);
    }
    if flags.suite.is_none() {
        return crate::usage(
            err,
            "bench game needs --suite route|quick|mojave|soak|capital",
        );
    }
    one_start(ctx, "bench", "raul scene bench", &flags, out, err)
}

/// Runs a request and turns its result into the exit code, saying plainly what went wrong.
fn go(request: &Request, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let result = execute(request, out, err);
    finish(err, result)
}

fn refused(err: &mut dyn Write, verb: &str, why: &str) -> u8 {
    refused_as(err, &format!("raul scene {verb}"), why)
}

/// The refusal under the command's own name, so `raul stability` does not answer as `raul scene sweep`.
fn refused_as(err: &mut dyn Write, name: &str, why: &str) -> u8 {
    let _ = writeln!(err, "{name}: refused: {why}");
    crate::REFUSED
}

fn finish(err: &mut dyn Write, result: Result<i32, String>) -> u8 {
    match result {
        Ok(0) => crate::OK,
        Ok(1) => crate::FOUND,
        Ok(code) => {
            let _ = writeln!(err, "raul scene: the tool ended with status {code}");
            crate::FAILED
        }
        Err(why) => {
            let _ = writeln!(err, "raul scene: {why}");
            crate::FAILED
        }
    }
}

/// Writes the built-in place files into `--out` (or the current folder).
fn places(flags: &Flags, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let dir = flags.out.clone().unwrap_or_else(|| PathBuf::from("."));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return refused(err, "places", &format!("{}: {e}", dir.display()));
    }
    for (name, text) in BUILT_IN_PLACES {
        let file = dir.join(format!("{name}.toml"));
        if file.exists() {
            let _ = writeln!(out, "{} is there already; left as it is", file.display());
            continue;
        }
        if let Err(e) = std::fs::write(&file, text) {
            return refused(err, "places", &format!("{}: {e}", file.display()));
        }
        let _ = writeln!(out, "wrote {}", file.display());
    }
    crate::OK
}

fn compare(flags: &Flags, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let [a, b] = flags.rest.as_slice() else {
        return crate::usage(
            err,
            "scene compare needs <a> <b> (two pictures or two folders)",
        );
    };
    let code = go(
        &Request::Compare {
            a: a.into(),
            b: b.into(),
            noise: flags.noise.clone(),
        },
        out,
        err,
    );
    let _ = writeln!(
        out,
        "A number alone does not pass a view: open both pictures before you say they are equal."
    );
    code
}

/// The place file: a file that exists, or the name of a built-in one (written into `run_dir`).
fn places_file(word: &str, run_dir: &Path) -> Result<PathBuf, String> {
    if Path::new(word).is_file() {
        return std::path::absolute(word).map_err(|e| format!("{word}: {e}"));
    }
    if let Some((name, text)) = BUILT_IN_PLACES
        .iter()
        .chain(SWEEP_PLACES)
        .find(|(n, _)| *n == word)
    {
        std::fs::create_dir_all(run_dir).map_err(|e| format!("{}: {e}", run_dir.display()))?;
        let file = run_dir.join(format!("{name}.toml"));
        std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
        return Ok(file);
    }
    let known: Vec<&str> = BUILT_IN_PLACES
        .iter()
        .chain(SWEEP_PLACES)
        .map(|(n, _)| *n)
        .collect();
    Err(format!(
        "no place file `{word}` (a file, or one that raul carries: {})",
        known.join(", ")
    ))
}

/// What every start of one command shares, resolved.
struct Setup {
    instance: Option<(NvmodInstance, String)>,
    start: Start,
    run_dir: PathBuf,
}

/// Where one run writes: `--out`, or a folder named by the Profile and the second under raul's data folder.
fn run_folder(f: &Flags, who: &str) -> Result<PathBuf, String> {
    let stamp = {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let minute = raul_drivers::lod::utc_minute(secs)
            .replace(" UTC", "")
            .replace(' ', "T")
            .replace(':', "");
        format!("{minute}{:02}Z", secs % 60)
    };
    let run_dir = match &f.out {
        Some(o) => std::path::absolute(o).map_err(|e| format!("{}: {e}", o.display()))?,
        None => raul_core::data::folder()
            .ok_or("raul has no data folder here (set RAUL_DATA_DIR to an absolute folder, or pass --out)")?
            .join("scene")
            .join(who)
            .join(&stamp),
    };
    // Two runs in the same second get folders of their own.
    let run_dir = if f.out.is_none() && run_dir.exists() {
        (2..100)
            .map(|n| PathBuf::from(format!("{}-{n}", run_dir.display())))
            .find(|p| !p.exists())
            .ok_or("raul has run too many scenes in this second")?
    } else {
        run_dir
    };
    Ok(run_dir)
}

#[allow(clippy::too_many_lines)]
fn setup(ctx: &Context, verb: &str, f: &Flags) -> Result<Setup, String> {
    let instance_root = f.instance.clone().or_else(|| {
        ctx.config_file()
            .and_then(|c| Config::load(&c).ok())
            .and_then(|c| c.get(Key::Instance))
    });
    let instance = match instance_root {
        Some(root) => {
            let i = NvmodInstance::open_read_only(&root)
                .map_err(|e| format!("{}: {e}", root.display()))?;
            let p = i
                .resolve_profile(f.profile.as_deref())
                .map_err(|e| e.to_string())?;
            Some((i, p))
        }
        None if f.profile.is_some() => {
            return Err(
                "no Instance: pass --instance <dir> or run `raul config set storage.root <dir>`"
                    .into(),
            );
        }
        None => None,
    };
    // The game an Instance plays is its base copy, as for `raul run`; the setting is only for runs without one.
    let game = f
        .game
        .clone()
        .or_else(|| instance.as_ref().map(|(i, _)| i.config.base.clone()))
        .or_else(|| {
            ctx.config_file()
                .and_then(|c| Config::load(&c).ok())
                .and_then(|c| c.get(Key::GameNewVegas))
        })
        .ok_or("no game folder: pass --game <dir> or --instance <dir>, or run `raul config set game.newvegas <dir>`")?;
    // Said here, before a game folder is built from it, rather than by the game child later.
    if !game.is_dir() {
        return Err(format!(
            "the game folder {} is not a folder: pass --game <dir>, or fix the Instance's base",
            game.display()
        ));
    }
    let who = instance
        .as_ref()
        .map_or("game".to_owned(), |(_, p)| p.clone());
    let run_dir = run_folder(f, &who)?;
    let places = match &f.places {
        Some(w) => places_file(w, &run_dir)?,
        None if verb == "bench" => PathBuf::new(),
        None => {
            return Err(
                "--places <file> is needed (a place file, or mojave-day / mojave-night)".into(),
            );
        }
    };
    // The game child is raul's own binary in the play mode, unless the person names a program.
    let (viewer, play_mode) = match &f.viewer {
        Some(v) => (v.clone(), false),
        None if crate::play::enabled() => {
            (std::env::current_exe().map_err(|e| e.to_string())?, true)
        }
        None => {
            return Err("this raul has no engine in it: pass --viewer <program> naming a game viewer, or use the full raul".into());
        }
    };
    let mut userdata = userdata_template(
        &game,
        instance.as_ref().map(|(i, p)| i.profile_dir(p)).as_deref(),
        &run_dir,
    )?;
    if verb == "bench" {
        let player = instance.as_ref().map(|(i, p)| nvmod_plan::run_dir(i, p));
        userdata = bench_userdata(userdata, &run_dir, player.as_deref(), f.settings.as_ref())?;
    }
    let lock = f
        .lock
        .clone()
        .or_else(|| raul_core::data::folder().map(|d| d.join("scene").join("game.lock")));
    let (no_cap, mem) = if f.no_cap || !gamerun_present() {
        (true, f.mem.clone())
    } else {
        (false, f.mem.clone())
    };
    Ok(Setup {
        instance,
        run_dir: run_dir.clone(),
        start: Start {
            viewer,
            play_mode,
            game,
            places,
            out: run_dir,
            only: f.only.clone(),
            resolution: f.resolution.clone(),
            grids: f.grids,
            quick: f.quick,
            frames: f.frames,
            label: format!("raul-scene-{verb}-{who}"),
            mem,
            no_cap,
            lock,
            userdata,
            gpu_sysfs: f.gpu_sysfs.clone(),
            suite: f.suite.clone().unwrap_or_default(),
            baseline: f.baseline.clone(),
            save_baseline: f.save_baseline.clone(),
            window: f.window.unwrap_or_else(|| stored_window(ctx)),
            ..Start::default()
        },
    })
}

/// The benchmark window the person's settings say; minimized when they say nothing.
fn stored_window(ctx: &Context) -> BenchWindow {
    ctx.settings_file().map_or_else(BenchWindow::default, |f| {
        raul_core::update::Settings::load(&f).benchmark_window
    })
}

/// Whether the memory-capping program of this machine is there; without it a start has no cap, and says so.
fn gamerun_present() -> bool {
    std::env::var_os("HOME")
        .map(|h| Path::new(&h).join(".local/bin/gamerun"))
        .is_some_and(|p| p.is_file())
}

#[allow(clippy::too_many_lines)]
fn run_variants(ctx: &Context, f: &Flags, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let s = match setup(ctx, "run", f) {
        Ok(s) => s,
        Err(why) => return refused(err, "run", &why),
    };
    // The variants: those given, else the Profile's pair (with and without its LOD Mod) or the Profile alone.
    let mut variants = Vec::new();
    for (name, word) in &f.variants {
        match Source::parse(word) {
            Ok(source) => variants.push(Variant {
                name: name.clone(),
                source,
            }),
            Err(why) => return refused(err, "run", &why),
        }
    }
    if variants.is_empty() {
        match &s.instance {
            Some((i, p)) if has_lod_mod(i, p) => {
                variants.push(Variant {
                    name: "with-lod".into(),
                    source: Source::Profile,
                });
                variants.push(Variant {
                    name: "without-lod".into(),
                    source: Source::ProfileWithoutLod,
                });
            }
            Some(_) => variants.push(Variant {
                name: "profile".into(),
                source: Source::Profile,
            }),
            None => variants.push(Variant {
                name: "game".into(),
                source: Source::Game,
            }),
        }
    }
    let _ = writeln!(
        out,
        "raul scene run: {} variant(s), pictures under {}",
        variants.len(),
        s.run_dir.display()
    );
    if s.start.no_cap {
        let _ = writeln!(
            out,
            "raul scene run: no memory cap on the game start (--no-cap, or the capping program is not installed)"
        );
    }
    let mut code = crate::OK;
    let mut done: Vec<String> = Vec::new();
    for v in &variants {
        let resolved = match (&s.instance, &v.source) {
            (Some((i, p)), _) => resolve(i, p, v),
            (None, Source::Profile | Source::ProfileWithoutLod) => {
                Err("this variant needs a Profile: pass --instance <dir>".to_owned())
            }
            (None, _) => Ok(resolve_without(v)),
        };
        let r = match resolved {
            Ok(r) => r,
            Err(why) => return refused(err, "run", &why),
        };
        let mut start = s.start.clone();
        start.variant.clone_from(&r.name);
        start.overlays = r.overlays;
        start.plugins = r.plugins;
        let _ = writeln!(out, "raul scene run: {} ...", r.name);
        let c = go(&Request::Run(start), out, err);
        if c != crate::OK {
            let _ = writeln!(
                err,
                "raul scene run: variant {} did not finish; its folder is {}",
                r.name,
                s.run_dir.join(&r.name).display()
            );
            code = c;
            break;
        }
        done.push(r.name);
    }
    if code == crate::OK && done.len() > 1 {
        let first = s.run_dir.join(&done[0]).join("pictures");
        for name in &done[1..] {
            let _ = writeln!(out, "--- {name} against {}", done[0]);
            let c = go(
                &Request::Compare {
                    a: first.clone(),
                    b: s.run_dir.join(name).join("pictures"),
                    noise: None,
                },
                out,
                err,
            );
            if c != crate::OK {
                code = c;
            }
        }
        let _ = writeln!(
            out,
            "Open both pictures of each name before you say they are equal or different."
        );
    }
    code
}

fn resolve_without(v: &Variant) -> Resolved {
    Resolved {
        name: v.name.clone(),
        overlays: match &v.source {
            Source::Folder(f) => vec![f.clone()],
            _ => Vec::new(),
        },
        plugins: Vec::new(),
    }
}

/// The one start of a soak, a sweep or a bench: the Profile as it is, on its Staging tree (the game's own data without an
/// Instance).
fn profile_start(s: &Setup) -> Result<Start, String> {
    let mut start = s.start.clone();
    if let Some((i, p)) = &s.instance {
        let r = resolve(
            i,
            p,
            &Variant {
                name: "profile".into(),
                source: Source::Profile,
            },
        )?;
        start.overlays = r.overlays;
        start.plugins = r.plugins;
        // The tool takes one data folder for a soak, a sweep or a bench: the Profile's Staging tree is that folder.
        start.overlays = vec![nvmod_sort::staging_data(i, p).map_err(|e| format!("{e:?}"))?];
        // A plugin whose master is not installed stops the game in its first frame, in every place alike: say so now.
        let mut dirs = start.overlays.clone();
        dirs.push(start.game.join("Data"));
        preflight::check_masters(&start.plugins, &dirs)?;
    }
    Ok(start)
}

/// A soak, a sweep or a bench: one start over the Profile as it is (or the game's own data without an Instance).
/// `name` is the command as the player typed it, for the lines it prints.
fn one_start(
    ctx: &Context,
    verb: &str,
    name: &str,
    f: &Flags,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let s = match setup(ctx, verb, f) {
        Ok(s) => s,
        Err(why) => return refused_as(err, name, &why),
    };
    let start = match profile_start(&s) {
        Ok(start) => start,
        Err(why) => return refused_as(err, name, &why),
    };
    let request = match verb {
        "soak" => Request::Soak(start),
        "sweep" => Request::Sweep(start),
        _ => Request::Bench(start),
    };
    let _ = writeln!(out, "{name}: results under {}", s.run_dir.display());
    go(&request, out, err)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start() -> Start {
        Start {
            viewer: "/v".into(),
            game: "/game".into(),
            places: "/p.toml".into(),
            out: "/out".into(),
            variant: "a".into(),
            overlays: vec!["/m1".into(), "/m2".into()],
            plugins: vec!["A.esm".into(), "B.esp".into()],
            label: "raul-scene-run-P-a".into(),
            lock: Some("/l".into()),
            ..Start::default()
        }
    }

    #[test]
    fn a_scene_starts_from_a_user_data_template_whose_archive_list_begins_with_the_invalidation_archive()
     {
        let root = std::env::temp_dir().join(format!("raul-scene-ini-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (game, profile, run) = (root.join("game"), root.join("profile"), root.join("run"));
        for d in [&game, &profile, &run] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(
            game.join("Fallout_default.ini"),
            "[Archive]\r\nbUseArchives=1\r\nSArchiveList=Fallout - Textures.bsa, Fallout - Meshes.bsa\r\n",
        )
        .unwrap();
        let template = userdata_template(&game, None, &run).unwrap().unwrap();
        let ini =
            std::fs::read_to_string(nvmod_plan::my_games(&template).join("Fallout.ini")).unwrap();
        assert_eq!(
            raul_core::game_ini::get(&ini, "Archive", "SArchiveList").unwrap(),
            "Fallout - Invalidation.bsa, Fallout - Textures.bsa, Fallout - Meshes.bsa"
        );
        assert_eq!(
            raul_core::game_ini::get(&ini, "Archive", "bInvalidateOlderFiles").unwrap(),
            "1"
        );
        // The Profile's own list is the one kept.
        std::fs::write(
            profile.join("Fallout.ini"),
            "[Archive]\r\nSArchiveList=Fallout - Textures.bsa, Mine.bsa\r\n",
        )
        .unwrap();
        let template = userdata_template(&game, Some(&profile), &run)
            .unwrap()
            .unwrap();
        let ini =
            std::fs::read_to_string(nvmod_plan::my_games(&template).join("Fallout.ini")).unwrap();
        assert_eq!(
            raul_core::game_ini::get(&ini, "Archive", "SArchiveList").unwrap(),
            "Fallout - Invalidation.bsa, Fallout - Textures.bsa, Mine.bsa"
        );
        // Switched off on purpose: no template. No default INI: none either.
        std::fs::write(
            profile.join("settings.ini"),
            "[General]\nAutomaticArchiveInvalidation=false\n",
        )
        .unwrap();
        assert_eq!(
            userdata_template(&game, Some(&profile), &run).unwrap(),
            None
        );
        assert_eq!(userdata_template(&root, None, &run).unwrap(), None);
        let mut s = start();
        s.userdata = Some(template.clone());
        assert_eq!(lib_start(&s).userdata, Some(template));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn the_library_start_carries_the_plugins_in_load_order_the_grids_and_the_lock() {
        let mut s = start();
        s.grids = 7;
        s.only = vec!["goodsprings".into()];
        let l = lib_start(&s);
        assert_eq!(l.plugins, ["A.esm", "B.esp"]);
        assert_eq!(l.only, ["goodsprings"]);
        assert_eq!(l.ini, [("uGridsToLoad".to_owned(), "7".to_owned())]);
        assert_eq!(l.game_lock, Some(PathBuf::from("/l")));
        assert_eq!(
            (l.viewer, l.game, l.places, l.out),
            ("/v".into(), "/game".into(), "/p.toml".into(), "/out".into())
        );
    }

    #[test]
    fn a_soak_takes_the_first_data_folder_and_the_frames_and_a_sweep_keeps_its_own_defaults() {
        let mut s = start();
        s.frames = 40;
        let soak = soak_request(&s);
        assert_eq!((soak.frames, soak.overlay), (40, Some("/m1".into())));
        s.frames = 0;
        assert_eq!(soak_request(&s).frames, 600);
        // A sweep is a short look: 60 frames, no warm-up, the engine told to look and to settle in 30 frames.
        let look = sweep_soak(&s);
        assert_eq!((look.frames, look.warmup), (60, Some(0)));
        assert_eq!((look.start.timeout_s, look.stall_s), (90, 90));
        let env = |k: &str| {
            look.start
                .env
                .iter()
                .find(|(n, _)| n == k)
                .map(|(_, v)| v.as_str())
        };
        assert_eq!(env("NV_SCENE_LOOK"), Some("1"));
        assert_eq!(env("NV_SCENE_SETTLE_FRAMES"), Some("30"));
        s.frames = 20;
        assert_eq!(sweep_soak(&s).frames, 20);
    }

    #[test]
    fn a_sweep_starts_the_game_in_the_window_the_person_chose() {
        let mut s = start();
        for mode in BenchWindow::ALL {
            s.window = mode;
            let env = sweep_soak(&s).start.env;
            for pair in benchmark::window_env(mode) {
                assert!(env.contains(&pair), "{mode:?}: {pair:?}");
            }
        }
        s.window = BenchWindow::Headless;
        assert!(
            sweep_soak(&s)
                .start
                .env
                .contains(&("NV_D3D9_OFFSCREEN".to_owned(), "1".to_owned())),
            "headless makes no window"
        );
    }

    #[test]
    fn the_cap_follows_the_label_the_memory_limit_and_no_cap() {
        let mut s = start();
        s.mem = "10G".into();
        let l = SceneLauncher::new(&s);
        assert_eq!(l.cap.label, "raul-scene-run-P-a");
        assert_eq!(l.cap.who, "raul");
        assert!(tool::Launcher::describe(&l, 1).contains("10G"));
        s.no_cap = true;
        assert!(tool::Launcher::describe(&SceneLauncher::new(&s), 1).contains("OFF"));
    }

    #[cfg(unix)]
    #[test]
    fn the_launcher_starts_the_play_mode_of_the_viewer_in_the_game_folder_with_the_environment() {
        use std::os::unix::fs::PermissionsExt;
        let dir = nvdata_testkit::TempDir::new("scene-launcher");
        let viewer = dir.path().join("viewer.sh");
        std::fs::write(&viewer, "#!/bin/sh\necho \"$@\" \"$MARK\" $(pwd)\n").unwrap();
        std::fs::set_permissions(&viewer, std::fs::Permissions::from_mode(0o755)).unwrap();
        let game = dir.path().join("game");
        std::fs::create_dir_all(&game).unwrap();
        let mut s = start();
        s.no_cap = true;
        s.play_mode = true;
        let spec = tool::StartSpec {
            kind: "run".into(),
            name: "a".into(),
            viewer,
            game_dir: game.clone(),
            env: vec![("MARK".into(), "marked".into())],
            concurrent: 1,
            lock: None,
        };
        let log = dir.path().join("log");
        let mut launched = tool::Launcher::launch(
            &SceneLauncher::new(&s),
            &spec,
            std::fs::File::create(&log).unwrap(),
        )
        .unwrap();
        assert!(launched.child.wait().unwrap().success());
        let line = std::fs::read_to_string(&log).unwrap();
        // The child's working folder is printed by `pwd`, which resolves links (macOS keeps temp folders under /var,
        // a link to /private/var).
        let real = game.canonicalize().unwrap();
        assert_eq!(
            line.trim(),
            format!("--play-mode {} marked {}", game.display(), real.display())
        );
    }

    #[test]
    fn sources_are_the_three_words_or_a_folder_that_exists() {
        assert_eq!(Source::parse("game"), Ok(Source::Game));
        assert_eq!(Source::parse("profile"), Ok(Source::Profile));
        assert!(Source::parse("/no/such/folder").is_err());
        assert!(matches!(Source::parse("."), Ok(Source::Folder(_))));
    }

    #[test]
    fn the_built_in_place_files_hold_only_places_and_the_night_one_sets_the_hour() {
        for (name, text) in BUILT_IN_PLACES {
            assert!(
                text.starts_with("# SPDX-License-Identifier: GPL-3.0-only"),
                "{name}"
            );
            assert_eq!(text.matches("[[place]]").count(), 4, "{name}");
            assert_eq!(
                text.matches("hour = 22.5").count(),
                if name.ends_with("night") { 4 } else { 0 },
                "{name}"
            );
        }
    }

    #[test]
    fn a_bench_copy_gets_the_custom_settings_and_the_players_files_stay_as_they_are() {
        use raul_core::game_settings::{Values, Window, read_run, read_run_texts};
        let root = nvdata_testkit::TempDir::new("bench-userdata");
        let (player, run_dir) = (root.path().join("player"), root.path().join("run"));
        let folder = nvmod_plan::my_games(&player.join("userdata"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("FalloutPrefs.ini"),
            "[Display]\r\niSize W=2560\r\niSize H=1440\r\nbFull Screen=1\r\n",
        )
        .unwrap();
        let before = read_run_texts(&player).unwrap();
        let custom = Values {
            width: 1280,
            height: 720,
            window: Window::Windowed,
            ..Values::default()
        };
        let copy = bench_userdata(None, &run_dir, Some(&player), Some(&custom))
            .unwrap()
            .unwrap();
        let prefs =
            std::fs::read_to_string(nvmod_plan::my_games(&copy).join("FalloutPrefs.ini")).unwrap();
        assert_eq!(
            raul_core::game_ini::get(&prefs, "Display", "iSize W").unwrap(),
            "1280"
        );
        assert_eq!(
            raul_core::game_ini::get(&prefs, "Display", "bFull Screen").unwrap(),
            "0"
        );
        assert_eq!(read_run_texts(&player).unwrap(), before);
        assert_eq!(read_run(&player).unwrap().width, 2560);
        // Same as the game settings: the copy holds what the player's files hold.
        let same = bench_userdata(None, &run_dir, Some(&player), None)
            .unwrap()
            .unwrap();
        let prefs =
            std::fs::read_to_string(nvmod_plan::my_games(&same).join("FalloutPrefs.ini")).unwrap();
        assert_eq!(
            raul_core::game_ini::get(&prefs, "Display", "iSize W").unwrap(),
            "2560"
        );
        assert_eq!(read_run_texts(&player).unwrap(), before);
    }

    #[test]
    fn a_bench_without_game_files_or_settings_keeps_the_template_it_had() {
        let root = nvdata_testkit::TempDir::new("bench-userdata-none");
        assert_eq!(bench_userdata(None, root.path(), None, None).unwrap(), None);
        let kept = Some(PathBuf::from("/t"));
        assert_eq!(
            bench_userdata(kept.clone(), root.path(), None, None).unwrap(),
            kept
        );
    }

    #[test]
    fn settings_come_from_a_json_file_or_are_the_same_as_the_game() {
        let dir = nvdata_testkit::TempDir::new("bench-settings-flag");
        let file = dir.path().join("s.json");
        std::fs::write(&file, r#"{"width":800,"height":600}"#).unwrap();
        let args = |w: &str| vec!["--settings".to_owned(), w.to_owned()];
        assert!(parse(&args("same")).unwrap().settings.is_none());
        let f = parse(&args(&file.display().to_string())).unwrap();
        assert_eq!(f.settings.unwrap().width, 800);
        assert!(parse(&args("/no/such/file.json")).is_err());
        std::fs::write(&file, "nope").unwrap();
        assert!(parse(&args(&file.display().to_string())).is_err());
    }
}
