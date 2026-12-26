// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! LOD through lodwright-rs, linked into `raul`: the request document the Toolbox builds from a Profile, checked
//! against the `lodwright-request` v1 schema lodwright publishes (a snapshot is in `contracts/snapshots/lodwright-rs/`),
//! and the manifest lodwright leaves in its output folder. [`generate`] calls lodwright's library API in process with
//! that request and keeps its output as one Mod per Profile, marked as generated LOD in its `meta.ini`.

mod content;
mod estimate;
mod far_shapes;
mod generate;
pub mod history;
mod include_rules;
mod inproc;
mod marker;
pub mod masters;
mod mods;
pub mod on_folder;
mod run_lock;
pub mod settings;
pub mod stale;

pub use content::ContentCounts;
pub use estimate::{LodEstimate, Raw, StepSeconds, estimate, estimate_of, raw};
pub use generate::{
    LODWRIGHT, LodOutcome, LodRequest, generate, generate_in_folder, generate_with_blocks,
    generate_with_cancel,
};
pub use include_rules::parse as include_rule;
pub use inproc::Tell;
pub use marker::{LEGACY_MOD_NAME, Marker, is_generated, meta_ini, mod_name, read_marker};
pub use mods::{
    GeneratedMod, LodMods, MODS_CONTRACT, MODS_SCHEMA_VERSION, generated_mods, utc_minute,
};
pub use run_lock::{lock_run, run_in_progress};
pub use stale::{Fingerprint, Staleness, State as StaleState};

use std::path::{Path, PathBuf};

use lodwright_contract::FullModelShapes;
use nvmod_instance::NvmodInstance;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The Contract name of the request.
pub const REQUEST_CONTRACT: &str = "lodwright-request";

/// The request version this build writes.
pub const REQUEST_VERSION: u32 = 1;

/// The `lodwright-request` v1 schema as lodwright publishes it.
pub const REQUEST_SCHEMA: &str =
    include_str!("../contracts/snapshots/lodwright-rs/lodwright-request.v1.json");

/// The Contract name of the manifest lodwright leaves in its output folder.
pub const MANIFEST_CONTRACT: &str = "lodwright-manifest";

/// The manifest versions this build reads.
pub const MANIFEST_VERSIONS: &[i64] = &[1];

/// The manifest's file name in the output folder.
pub const MANIFEST_FILE: &str = "manifest.json";

/// The LOD settings of a Profile: `raul-lod.toml` in the Profile's folder. Every field is optional; a Profile
/// without the file gets lodwright's defaults (every world, terrain, objects and trees, no exclusions).
pub const SETTINGS_FILE: &str = "raul-lod.toml";

/// The folder inside the Instance that holds lodwright's work folder of each Profile.
pub const WORK_DIR: &str = ".raul/lod";

/// The output folder of `profile` in the Instance at `root`: `<root>/.raul/lod/<Profile>/out`, where lodwright writes
/// and keeps its manifest between runs. Each Profile has its own, so switching Profiles does not make the next run of
/// the other one start over (ADR-0021).
#[must_use]
pub fn output_dir(root: &Path, profile: &str) -> PathBuf {
    root.join(WORK_DIR).join(profile).join("out")
}

/// The output folder every Profile shared before each had its own.
pub const SHARED_OUTPUT_DIR: &str = ".raul/lod/out";

/// How many plugins the game loads at most (the base game's own count included).
pub const MAX_PLUGINS: usize = 255;

/// The stub Plugin lodwright writes with a packed LOD (`output.pack`): the base name of the archive is fixed.
pub const PACKED_PLUGIN: &str = "Lodwright LOD.esp";

/// The LOD settings of a Profile. [`settings`] reads and changes them option by option.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// Worlds to generate (editor ids); empty means every world with terrain.
    pub worlds: Vec<String>,
    /// Which objects enter object LOD.
    pub inclusion: Inclusion,
    /// What is written.
    pub output: Output,
    /// What object LOD leaves out, beyond the inclusion rules.
    pub objects: ObjectOptions,
    /// What terrain LOD leaves out.
    pub terrain: TerrainOptions,
    /// What tree LOD builds, beyond its switch.
    pub trees: TreeOptions,
    /// Worker threads; lodwright decides when unset.
    pub threads: Option<u32>,
    /// A wish for the memory in MiB that the terrain step may hold: it only lowers how many blocks are built at once.
    pub memory_mib: Option<u64>,
    /// A limit in MiB for the memory of the whole run. A run that needs more is refused before it writes anything. It
    /// changes no file, so it is in no digest.
    pub memory_cap_mib: Option<u64>,
    /// Let the output folder lie inside a git working tree, which is refused otherwise (raul and lodwright both
    /// check). Not a LOD generation setting: it changes where output may go, not what is built.
    pub allow_in_repo: bool,
    /// Per terrain level: what differs from the defaults. When any level sets anything, the request lists all four
    /// levels, the rest at their defaults.
    pub levels: Levels,
}

/// The terrain levels the settings change, by their cell count (`[levels.4]` to `[levels.32]`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Levels {
    /// Level 4.
    #[serde(rename = "4", skip_serializing_if = "Option::is_none")]
    pub l4: Option<Level>,
    /// Level 8.
    #[serde(rename = "8", skip_serializing_if = "Option::is_none")]
    pub l8: Option<Level>,
    /// Level 16.
    #[serde(rename = "16", skip_serializing_if = "Option::is_none")]
    pub l16: Option<Level>,
    /// Level 32.
    #[serde(rename = "32", skip_serializing_if = "Option::is_none")]
    pub l32: Option<Level>,
}

impl Levels {
    /// The settings of `level` (4, 8, 16 or 32).
    #[must_use]
    pub fn of(&self, level: u32) -> Option<&Level> {
        match level {
            4 => self.l4.as_ref(),
            8 => self.l8.as_ref(),
            16 => self.l16.as_ref(),
            32 => self.l32.as_ref(),
            _ => None,
        }
    }
}

/// One terrain level's settings; each one the file leaves out takes its default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Level {
    /// The allowed vertical error is twice this many units.
    pub quality: Option<f32>,
    /// Vertex cap per block, 3 to 32767.
    pub max_vertices: Option<u32>,
    /// Diffuse texture edge in pixels, a power of two from 4 to 4096.
    pub diffuse_size: Option<u32>,
    /// Normal texture edge in pixels, a power of two from 4 to 4096.
    pub normal_size: Option<u32>,
    /// Write the land textures' specular into the alpha of the normal maps (off unless set).
    pub specular_alpha: Option<bool>,
    /// Hang a skirt under every border vertex of the level's blocks (off unless set).
    pub skirts: Option<bool>,
}

/// The terrain levels of the request: none (the generator's defaults) when the settings change no level and not
/// `always`, else all four with what the settings change and the defaults for the rest.
#[must_use]
pub fn levels_of(settings: &Settings, always: bool) -> Vec<lodwright_contract::LevelRequest> {
    let any = LEVELS_ALL.iter().any(|l| settings.levels.of(*l).is_some());
    if !any && !always {
        return Vec::new();
    }
    let default = |level: u32, field: &str| {
        settings::default_value(&format!("levels.{level}.{field}"))
            .and_then(|v| v.as_f64())
            .unwrap_or_default()
    };
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // the defaults are small and whole
    LEVELS_ALL
        .iter()
        .map(|&level| {
            let set = settings.levels.of(level).cloned().unwrap_or_default();
            lodwright_contract::LevelRequest {
                level,
                quality: set.quality.unwrap_or(default(level, "quality") as f32),
                max_vertices: set
                    .max_vertices
                    .unwrap_or(default(level, "max_vertices") as u32),
                diffuse_size: set
                    .diffuse_size
                    .unwrap_or(default(level, "diffuse_size") as u32),
                normal_size: set
                    .normal_size
                    .unwrap_or(default(level, "normal_size") as u32),
                specular_alpha: set.specular_alpha.unwrap_or_else(|| {
                    settings::default_value(&format!("levels.{level}.specular_alpha"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or_default()
                }),
                skirts: set.skirts.unwrap_or_else(|| {
                    settings::default_value(&format!("levels.{level}.skirts"))
                        .and_then(|v| v.as_bool())
                        .unwrap_or_default()
                }),
            }
        })
        .collect()
}

const LEVELS_ALL: [u32; 4] = settings::LEVELS;

/// The parts of the request the settings decide: `terrain`, `objects`, `trees`, `inclusion` and `limits`.
#[must_use]
pub fn request_parts(settings: &Settings) -> Value {
    let mut limits = serde_json::Map::new();
    if let Some(t) = settings.threads {
        limits.insert("threads".into(), t.into());
    }
    if let Some(m) = settings.memory_mib {
        limits.insert("memory_mib".into(), m.into());
    }
    if let Some(m) = settings.memory_cap_mib {
        limits.insert("memory_cap_mib".into(), m.into());
    }
    let o = &settings.output;
    let i = &settings.inclusion;
    // off by default and written only when on, so a Profile that sets nothing keeps its request digest
    let mut objects = serde_json::Map::new();
    objects.insert("enabled".into(), o.objects.into());
    if settings.objects.drop_under_terrain {
        objects.insert("drop_under_terrain".into(), true.into());
    }
    if settings.objects.drop_under_water {
        objects.insert("drop_under_water".into(), true.into());
    }
    // raul's own default is on (the generator's is off); off is left out, as the generator's own default
    if settings.objects.far_glow {
        objects.insert("far_glow".into(), true.into());
    }
    if settings.objects.far_shapes {
        let limits = include_rules::limits(FullModelShapes {
            keep: settings.objects.far_shape_keep,
            max_error: settings.objects.far_shape_error,
        });
        objects.insert("shapes_from_full_models".into(), limits);
    }
    // absent by default and written only when set, like the object switches
    let mut terrain = json!({
        "enabled": o.terrain,
        "levels": levels_of(settings, false),
        "land_textures": o.land_textures,
        "water": o.water,
    });
    if let Some(depth) = settings.terrain.drop_under_water {
        terrain["drop_under_water"] = json!(depth);
    }
    if let Some(above) = settings.terrain.drop_unseen {
        terrain["drop_unseen"] = json!(above);
    }
    for (key, plugins) in [
        ("exclude_plugins", &settings.terrain.exclude_plugins),
        ("only_plugins", &settings.terrain.only_plugins),
    ] {
        if !plugins.is_empty() {
            terrain[key] = json!(plugins);
        }
    }
    // on in the generator unless the request turns it off
    if !settings.terrain.water_walls {
        terrain["water_walls"] = json!(false);
    }
    for (key, on) in [
        (
            "water_shared_vertices",
            settings.terrain.water_shared_vertices,
        ),
        ("water_polygons", settings.terrain.water_polygons),
    ] {
        if on {
            terrain[key] = json!(true);
        }
    }
    if !settings.terrain.texture_scales.is_empty() {
        terrain["texture_scales"] = json!(settings.terrain.texture_scales);
    }
    // written only below 1, so a Profile that sets nothing keeps its request digest
    let mut trees = json!({ "enabled": o.trees });
    if (settings.trees.density - 1.0).abs() > f32::EPSILON {
        trees["density"] = json!(settings.trees.density);
    }
    let mut request = json!({
        "terrain": terrain,
        "objects": objects,
        "trees": trees,
        "inclusion": {
            "exclude_plugins": i.exclude_plugins,
            "only_plugins": i.only_plugins,
            "exclude_records": i.exclude_records,
            "exclude_models": i.exclude_models,
        },
        "limits": limits,
    });
    // lodwright's own default is loose files, so the request names packing whenever it is on (the default here); it is
    // left out of lodwright's request digest
    if o.pack {
        request["output"] = json!({ "pack": true });
    }
    request
}

/// The `request_digest` lodwright gives `request`: equal digests mean an output folder stays up to date.
///
/// # Errors
///
/// The document does not read as a lodwright request.
pub fn digest(request: &Value) -> Result<String, String> {
    serde_json::from_value::<lodwright_contract::Request>(request.clone())
        .map(|r| r.digest())
        .map_err(|e| e.to_string())
}

/// Which objects enter object LOD (lodwright's inclusion rules).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Inclusion {
    /// Leave out objects from these plugins.
    pub exclude_plugins: Vec<String>,
    /// When not empty, keep only objects from these plugins.
    pub only_plugins: Vec<String>,
    /// Leave out these records (eight hex digits).
    pub exclude_records: Vec<String>,
    /// Leave out models matching these patterns.
    pub exclude_models: Vec<String>,
    /// Take objects in that nothing marks visible from far, each rule as [`include_rule`] reads it.
    pub include_rules: Vec<String>,
}

/// What terrain LOD leaves out of what it builds (options the generator added after its first release).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TerrainOptions {
    /// Leave out faces whose corners all lie at least this many world units below the water plane; unset keeps all.
    pub drop_under_water: Option<f32>,
    /// A vertical wall along the edge of the water planes (on unless turned off, as in the generator).
    pub water_walls: bool,
    /// Experimental: neighbouring water faces share their corners (off unless set).
    pub water_shared_vertices: bool,
    /// Experimental: water built from polygons that follow its shape (off unless set).
    pub water_polygons: bool,
    /// How often a land texture repeats across a cell quadrant in the diffuse maps, by its record id; a texture not
    /// listed repeats once.
    pub texture_scales: std::collections::BTreeMap<String, f32>,
    /// Leave out the land of these plugins: the cells that they change look as the plugins before them left them.
    pub exclude_plugins: Vec<String>,
    /// When not empty, only the land of these plugins counts.
    pub only_plugins: Vec<String>,
    /// Leave out land behind other land that no eye sees which is up to this many world units above the ground; unset
    /// keeps all. It needs all four levels, and [`levels_of`] never gives fewer.
    pub drop_unseen: Option<f32>,
}

/// How much of the trees tree LOD builds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TreeOptions {
    /// The share of the trees that are kept, from 0 to 1; 1 keeps every tree (the generator's own default).
    pub density: f32,
}

impl Default for TreeOptions {
    fn default() -> TreeOptions {
        TreeOptions { density: 1.0 }
    }
}

/// What object LOD leaves out of what it builds, and what it adds (options the generator added after its first
/// release).
#[allow(clippy::struct_excessive_bools)] // each one is a switch of the request
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ObjectOptions {
    /// Leave out faces that lie wholly under the land.
    pub drop_under_terrain: bool,
    /// Leave out faces that lie wholly under the water.
    pub drop_under_water: bool,
    /// Far objects keep the glow of lit windows, signs and lamps (on unless set off: raul's own default).
    pub far_glow: bool,
    /// Objects without a far model are drawn with a simplified copy of their full model.
    pub far_shapes: bool,
    /// The share of the triangles that such a copy keeps.
    pub far_shape_keep: f32,
    /// How far such a copy may stray from the full model, as a share of its size.
    pub far_shape_error: f32,
}

impl Default for ObjectOptions {
    fn default() -> ObjectOptions {
        let limits = FullModelShapes::default();
        ObjectOptions {
            drop_under_terrain: false,
            drop_under_water: false,
            far_glow: true,
            far_shapes: false,
            far_shape_keep: limits.keep,
            far_shape_error: limits.max_error,
        }
    }
}

impl Default for TerrainOptions {
    fn default() -> TerrainOptions {
        TerrainOptions {
            drop_under_water: None,
            water_walls: true,
            water_shared_vertices: false,
            water_polygons: false,
            texture_scales: std::collections::BTreeMap::new(),
            exclude_plugins: Vec::new(),
            only_plugins: Vec::new(),
            drop_unseen: None,
        }
    }
}

/// What lodwright writes.
#[allow(clippy::struct_excessive_bools)] // each one is a switch of the request
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Output {
    /// Terrain LOD.
    pub terrain: bool,
    /// Blend land textures into the terrain.
    pub land_textures: bool,
    /// Water planes in the terrain.
    pub water: bool,
    /// Object LOD.
    pub objects: bool,
    /// Tree LOD.
    pub trees: bool,
    /// Pack the generated files into one archive with a stub Plugin instead of leaving them loose (on unless turned
    /// off). Read when the LOD is generated.
    pub pack: bool,
}

impl Default for Output {
    fn default() -> Output {
        Output {
            terrain: true,
            land_textures: true,
            water: true,
            objects: true,
            trees: true,
            pack: true,
        }
    }
}

impl Settings {
    /// The settings of `profile`: its `raul-lod.toml`, or the defaults when it has none.
    ///
    /// # Errors
    ///
    /// The file exists but cannot be read or holds something these settings do not have.
    pub fn load(instance: &NvmodInstance, profile: &str) -> Result<Settings, String> {
        Settings::load_file(&instance.profile_dir(profile).join(SETTINGS_FILE))
    }

    /// The settings in `file`, checked as [`settings::check_table`] does, or the defaults when it does not exist.
    ///
    /// # Errors
    ///
    /// The file exists but cannot be read, or holds a key or value that is refused; the reason is in plain words.
    pub fn load_file(file: &Path) -> Result<Settings, String> {
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Settings::default()),
            Err(e) => return Err(format!("{}: {e}", file.display())),
        };
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| format!("{}: {e}", file.display()))?;
        settings::check_table(&table).map_err(|r| format!("{}: {}", file.display(), r.line()))
    }
}

/// What a request is built from.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The Profile's active plugins, in Load order.
    pub plugins: Vec<String>,
    /// The Profile's Staging tree `Data` folder, which lodwright reads.
    pub data_folder: PathBuf,
    /// Where lodwright writes.
    pub output_dir: PathBuf,
    /// The request document.
    pub request: Value,
    /// The output folder may lie inside a git working tree: the Profile's settings or the run allow it. lodwright is
    /// told so, since it checks too; it is not part of the request.
    pub allow_in_repo: bool,
    /// The plugins left out because a master is missing, with what they need: not in `plugins`, not in the request.
    pub left_out: Vec<masters::LeftOut>,
}

/// Build the request for `profile` of `instance`: the active plugins in Load order, the Staging tree's `Data`
/// folder, the Profile's settings, and `worlds` when given (they replace the settings' worlds). The output folder
/// is the Profile's own, `<instance>/.raul/lod/<Profile>/out` ([`output_dir`]), where the manifest stays between
/// runs. The request is checked against the
/// `lodwright-request` v1 schema before it is returned.
///
/// An output folder inside a git working tree is refused unless `allow_in_repo` (this run only) or the Profile's
/// `allow_in_repo` key allows it.
///
/// # Errors
///
/// Why no request can be built: the Profile has no Load order or no Staging tree, its settings cannot be read, the
/// output folder is refused, or the request does not pass the schema.
pub fn plan(
    instance: &NvmodInstance,
    profile: &str,
    worlds: &[String],
    allow_in_repo: bool,
) -> Result<Plan, String> {
    let settings = Settings::load(instance, profile)?;
    let allow_in_repo = allow_in_repo || settings.allow_in_repo;
    let (plugins, data_folder, left_out) = inputs(instance, profile)?;
    let absolute = |p: &Path| std::path::absolute(p).map_err(|e| format!("{}: {e}", p.display()));
    let output_dir = output_dir(&absolute(&instance.root)?, profile);
    // lodwright's own rule for the output folder, checked before it is asked.
    if output_dir.starts_with(&data_folder) {
        return Err(format!(
            "the output folder {} lies inside the data folder {}",
            output_dir.display(),
            data_folder.display()
        ));
    }
    if !allow_in_repo && let Some(repo) = output_dir.ancestors().find(|a| a.join(".git").exists()) {
        return Err(format!(
            "the output folder {} lies inside the git working tree {}, where LOD is not written unless it is \
             allowed: allow it for this Profile with `allow_in_repo = true` in its {SETTINGS_FILE}, or for one run \
             with --allow-in-repo",
            output_dir.display(),
            repo.display()
        ));
    }
    let worlds = if worlds.is_empty() {
        settings.worlds.clone()
    } else {
        worlds.to_vec()
    };
    for (key, named) in [
        ("terrain.exclude_plugins", &settings.terrain.exclude_plugins),
        ("terrain.only_plugins", &settings.terrain.only_plugins),
    ] {
        let there = |name: &&String| plugins.iter().any(|p| p.eq_ignore_ascii_case(name));
        if let Some(gone) = named.iter().find(|name| !there(name)) {
            return Err(format!(
                "the LOD setting `{key}` names `{gone}`, and the LOD of this Profile is built without that plugin: it is \
                 off, or a master of it is missing. Turn it on, or take its name out of the setting with `raul lod \
                 settings set {key}` and the names that stay"
            ));
        }
    }
    let parts = request_parts(&settings);
    // The stub of a packed LOD takes a Plugin slot of its own: with every slot taken there is no room for it.
    if !parts["output"].is_null() && plugins.len() >= MAX_PLUGINS {
        return Err(format!(
            "the Load order has {} active plugins and the game takes {MAX_PLUGINS}; the packed LOD needs one more for \
             its own Plugin, so there is no room. Turn off \"{}\" in the LOD settings, or turn off a plugin you do not \
             need, then generate again",
            plugins.len(),
            settings::catalogue::PACK
        ));
    }
    let mut request = json!({
        "schema_version": REQUEST_VERSION,
        "contract": REQUEST_CONTRACT,
        "data_folder": data_folder.display().to_string(),
        "plugins": plugins,
        "worlds": worlds,
        "output_dir": output_dir.display().to_string(),
        "terrain": parts["terrain"],
        "objects": parts["objects"],
        "trees": parts["trees"],
        "inclusion": parts["inclusion"],
        "limits": parts["limits"],
    });
    if !parts["output"].is_null() {
        request["output"] = parts["output"].clone();
    }
    if settings.output.objects {
        // The far blocks carry the light points of lamps. The engine shows them only by night and only with its
        // `light.far_lights` switch on (the `modern` preset); with the switch off it draws the far view as one
        // without them. Turning this on changes the request, so a far view made before asks to be generated again.
        request["objects"]["far_lights"] = json!(true);
        // Objects that no plugin marks visible from far but whose model ships a far model (`<model>_lod.nif`) are
        // drawn far too, as the far views that come with mod lists draw them: without it, such objects vanish from
        // the far view while the game's own or a pack's far view showed them.
        request["objects"]["far_model_without_flag"] = json!(true);
        let rules = far_shapes::rules_for_load_order(&data_folder, &plugins, &worlds);
        if !rules.is_empty() {
            request["objects"]["shapes_from_shipped_blocks"] = json!(rules);
        }
        // The person's own rules come first: of two rules with a far shape for one model the first one gives it.
        let mut include = include_rules::own(&settings.inclusion.include_rules, &plugins);
        include.extend(include_rules::rules_for_load_order(
            &plugins,
            settings.objects.far_glow,
        ));
        if !include.is_empty() {
            request["inclusion"]["include_rules"] = json!(include);
        }
    }
    check_request(&request)?;
    Ok(Plan {
        plugins,
        data_folder,
        output_dir,
        request,
        allow_in_repo,
        left_out,
    })
}

/// The Profile's active plugins in Load order and its Staging tree's `Data` folder (absolute).
fn inputs(
    instance: &NvmodInstance,
    profile: &str,
) -> Result<(Vec<String>, PathBuf, Vec<masters::LeftOut>), String> {
    let slots = nvmod_sort::read_slots(&instance.profile_dir(profile)).map_err(|e| describe(&e))?;
    let plugins: Vec<String> = slots
        .into_iter()
        .filter(|s| s.active)
        .map(|s| s.name)
        // The stub of a packed LOD Mod is the generator's own output, not something it is built from: left in, the
        // request (and the fingerprint) would change by the run's own result.
        .filter(|n| !n.eq_ignore_ascii_case(PACKED_PLUGIN))
        .collect();
    if plugins.is_empty() {
        return Err(format!("profile `{profile}` has no active plugin"));
    }
    let data_folder = nvmod_sort::staging_data(instance, profile).map_err(|e| describe(&e))?;
    let data_folder =
        std::path::absolute(&data_folder).map_err(|e| format!("{}: {e}", data_folder.display()))?;
    // A plugin whose master is missing cannot load in the game and would make lodwright refuse the whole Load order:
    // it and what needs it are left out, and the run says so.
    let (plugins, left_out) = masters::split(plugins, &data_folder);
    if plugins.is_empty() {
        return Err(format!(
            "every active plugin of profile `{profile}` is left out because a master is missing"
        ));
    }
    Ok((plugins, data_folder, left_out))
}

/// The plugins `profile`'s run would leave out because a master is missing, and what each needs.
///
/// # Errors
/// The Load order or the Staging tree cannot be read, or every plugin is left out.
pub fn left_out(instance: &NvmodInstance, profile: &str) -> Result<Vec<masters::LeftOut>, String> {
    inputs(instance, profile).map(|(_, _, left)| left)
}

/// What the settings of `profile` would quietly build nothing for: world names no plugin defines, inclusion rules
/// naming a plugin that is not active, and rules that leave no plugin for object LOD. Worlds are read from the
/// plugins only when the settings name any. Settings that cannot be read give no warnings (the settings commands
/// refuse them).
#[must_use]
pub fn settings_warnings(instance: &NvmodInstance, profile: &str) -> Vec<settings::Warning> {
    let Ok(s) = Settings::load(instance, profile) else {
        return Vec::new();
    };
    let found = inputs(instance, profile);
    let plugins = found.as_ref().ok().map(|(p, _, _)| p.as_slice());
    let worlds = if s.worlds.is_empty() {
        Ok(Vec::new())
    } else {
        found
            .as_ref()
            .map_err(Clone::clone)
            .and_then(|(p, data, _)| {
                lodwright_api::load::load_worlds(data, p)
                    .map(|w| w.iter().map(|w| w.name().to_owned()).collect())
                    .map_err(|e| e.summary)
            })
    };
    settings::warnings(&s, plugins, worlds.as_deref().map_err(String::as_str))
}

fn describe(e: &nvmod_sort::Error) -> String {
    match e {
        nvmod_sort::Error::Refused(why) | nvmod_sort::Error::Failed(why) => why.clone(),
    }
}

/// Check `request` against the `lodwright-request` v1 schema.
///
/// # Errors
///
/// The first few ways it does not match, for people.
///
/// # Panics
///
/// Never: the schema is a fixed, valid document.
pub fn check_request(request: &Value) -> Result<(), String> {
    let schema: Value = serde_json::from_str(REQUEST_SCHEMA).expect("the request schema is JSON");
    let validator = jsonschema::validator_for(&schema).expect("the request schema is valid");
    let errors: Vec<String> = validator
        .iter_errors(request)
        .take(5)
        .map(|e| format!("{}: {e}", e.instance_path()))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the request does not match lodwright-request v{REQUEST_VERSION}: {}",
            errors.join("; ")
        ))
    }
}

/// The manifest lodwright left in `output_dir`, or `None` when there is none.
///
/// # Errors
///
/// [`LodErrorCode::ContractRefused`] for a manifest of a newer version; [`LodErrorCode::ToolFailed`] when it
/// cannot be read or is not a `lodwright-manifest`. Each with a reason for people.
pub fn read_manifest(output_dir: &Path) -> Result<Option<Value>, (LodErrorCode, String)> {
    let failed = |why: String| (LodErrorCode::ToolFailed, why);
    let file = output_dir.join(MANIFEST_FILE);
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(failed(format!("{}: {e}", file.display()))),
    };
    let doc: Value =
        serde_json::from_str(&text).map_err(|e| failed(format!("{}: {e}", file.display())))?;
    if doc["contract"] != MANIFEST_CONTRACT {
        return Err(failed(format!(
            "{} is not a {MANIFEST_CONTRACT} document",
            file.display()
        )));
    }
    let newest = MANIFEST_VERSIONS.iter().max().copied().unwrap_or(1);
    match doc["schema_version"].as_i64() {
        Some(v) if MANIFEST_VERSIONS.contains(&v) => Ok(Some(doc)),
        Some(v) if v > newest => Err((
            LodErrorCode::ContractRefused,
            format!(
                "{} is {MANIFEST_CONTRACT} version {v}; this raul reads version {newest}",
                file.display()
            ),
        )),
        Some(v) => Err(failed(format!(
            "{} is {MANIFEST_CONTRACT} version {v}, which this raul does not read",
            file.display()
        ))),
        None => Err(failed(format!("{} has no schema_version", file.display()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    #[test]
    fn the_manifest_is_read_back_and_one_of_another_kind_or_version_is_refused() {
        let dir = TempDir::new("raul-manifest");
        assert_eq!(read_manifest(dir.path()), Ok(None));
        let write = |text: &str| write_file(dir.path(), MANIFEST_FILE, text.as_bytes());
        write(r#"{"schema_version":1,"contract":"lodwright-manifest","files":[]}"#);
        assert_eq!(
            read_manifest(dir.path()).unwrap().unwrap()["files"],
            json!([])
        );
        write(r#"{"schema_version":2,"contract":"lodwright-manifest"}"#);
        let (code, why) = read_manifest(dir.path()).unwrap_err();
        assert_eq!(code, LodErrorCode::ContractRefused);
        assert!(why.contains("version 2"), "{why}");
        write(r#"{"schema_version":1,"contract":"lodwright-result"}"#);
        assert!(
            read_manifest(dir.path())
                .unwrap_err()
                .1
                .contains("not a lodwright-manifest")
        );
        write(r#"{"contract":"lodwright-manifest"}"#);
        assert!(
            read_manifest(dir.path())
                .unwrap_err()
                .1
                .contains("no schema_version")
        );
        write("not json");
        assert!(read_manifest(dir.path()).is_err());
    }

    #[test]
    fn the_default_settings_switch_everything_on() {
        let s: Settings = toml::from_str("").unwrap();
        assert_eq!(s, Settings::default());
        assert!(s.output.terrain && s.output.objects && s.output.trees);
        assert!(toml::from_str::<Settings>("[output]\nsky = true\n").is_err());
    }

    #[test]
    fn output_in_a_git_folder_is_allowed_only_when_the_settings_say_so() {
        assert!(!Settings::default().allow_in_repo);
        let s: Settings = toml::from_str("allow_in_repo = true\n").unwrap();
        assert!(s.allow_in_repo);
        assert_eq!(s.output, Output::default(), "the key changes nothing else");
    }
}

/// The Contract name of the result of `raul lod generate`.
pub const CONTRACT: &str = "raul-lod-result";

/// The version of that result this build prints.
pub const SCHEMA_VERSION: u32 = 1;

/// The result of `raul lod generate` (Contract `raul-lod-result`, version 1), carried by the `result` event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LodResult {
    /// The document version; 1.
    #[schemars(extend("const" = 1))]
    pub schema_version: u32,
    /// Always `raul-lod-result`.
    #[schemars(extend("const" = "raul-lod-result"))]
    pub contract: String,
    /// How the run ended; the same as the `finished` event's.
    pub status: crate::events::Status,
    /// lodwright found its earlier output current for the same request and inputs and wrote nothing, and the Mod
    /// was already there: nothing changed.
    pub up_to_date: bool,
    /// A dry run: the request was built and checked, and nothing was run or written.
    pub dry_run: bool,
    /// The Instance.
    pub instance: PathBuf,
    /// The Profile.
    pub profile: String,
    /// The Profile's LOD Mod (`Generated LOD (<Profile>)`), or `null` when the run did not get that far.
    #[serde(rename = "mod")]
    pub mod_name: Option<String>,
    /// Files in the Mod, or `null` when no Mod was written.
    pub files: Option<u64>,
    /// The worlds the request names; empty for every world with terrain.
    pub worlds: Vec<String>,
    /// The request file, or `null`: lodwright is called in process with the request, so no file is written.
    pub request: Option<PathBuf>,
    /// lodwright, linked into `raul` (its name and version), or `null` when no generation started.
    pub tool: Option<crate::events::ToolInfo>,
    /// The `lodwright-result` document of the run, as lodwright returned it, or `null` when it returned none.
    pub lodwright: Option<Value>,
    /// Set unless the status is `success`.
    pub error: Option<LodError>,
}

/// Why `raul lod generate` did not succeed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LodError {
    /// The stable code callers match on.
    pub code: LodErrorCode,
    /// For `lodwright_failed` and `unsupported`: lodwright's own `code`, for example `output_not_empty`.
    pub lodwright_code: Option<String>,
    /// Prose for people; never matched on.
    pub message: String,
}

impl LodError {
    /// The code that says the most: the one of lodwright, or the run's own.
    #[must_use]
    pub fn fixed_code(&self) -> String {
        self.lodwright_code
            .clone()
            .unwrap_or_else(|| self.code.name())
    }
}

impl LodErrorCode {
    /// The code as the documents write it.
    #[must_use]
    pub fn name(self) -> String {
        serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_str().map(str::to_owned))
            .unwrap_or_default()
    }
}

/// The stable error codes of `raul lod generate`. The exit code of each is in `contracts/README.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LodErrorCode {
    /// The Instance does not exist or cannot be opened (exit code 2).
    InstanceInvalid,
    /// The Profile does not exist (exit code 2).
    ProfileMissing,
    /// No request can be built from the Profile: no Load order, no Staging tree, settings that cannot be read, an
    /// output folder lodwright refuses, or a Mod that is not generated LOD has the LOD Mod's name (exit code 2).
    PlanRefused,
    /// Not produced: lodwright is linked into `raul`, so there is no program to find (exit code 2).
    ToolMissing,
    /// Not produced: lodwright is linked into `raul`, so there is no program to check (exit code 3).
    ToolUnverifiable,
    /// The generation stopped unexpectedly, ran past the timeout, reported a status that is not `ok`, or the work
    /// folder could not be made (exit code 4).
    ToolFailed,
    /// The output folder holds a manifest of a version this build does not read (exit code 2).
    ContractRefused,
    /// lodwright's generation failed (exit code 4), or refused to start because it needs more memory than the settings
    /// allow (exit code 2); `lodwright_code` says why.
    LodwrightFailed,
    /// lodwright cannot do what the request asks yet (exit code 2). Nothing was written. Not produced by the linked
    /// library, which reports such a request as `LodwrightFailed`.
    Unsupported,
    /// The run was cancelled (exit code 4); the Instance is as it was.
    Cancelled,
    /// lodwright succeeded but putting its output into the Instance failed and was rolled back (exit code 4).
    AddModFailed,
    /// Another run of the same Profile is going; this one did not start (exit code 2).
    RunInProgress,
}
