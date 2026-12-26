// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-core
//! The Instance and Profile data model: the one place these types are defined. Both are persisted as JSON with an
//! integer `schema_version`; a JSON Schema is generated from the types and checked in under `schemas/`. The
//! loaders read the current and the previous version, migrate forward in memory, and refuse a newer version with
//! a reason. Reading and writing files, and the backup before a migration, belong to `nvmod-instance`.

use crate::games::{Game, is_new_vegas, new_vegas};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fmt;
use std::path::PathBuf;

/// The newest schema version of `nvmod-instance.json` that this build reads and writes. Version 1 (the skeleton) is
/// still read. Version 3 adds only the game, so an Instance of New Vegas is still written as version 2: an older program
/// goes on reading it, and refuses one of Fallout 3 instead of taking it for New Vegas.
pub const INSTANCE_SCHEMA_VERSION: u32 = 3;
/// The version that an Instance of New Vegas is written as.
const NEW_VEGAS_SCHEMA_VERSION: u32 = 2;
/// The schema version of `profile.json` this build writes. Version 1 (no `picks`) is still read, as a Profile with
/// no picks.
pub const PROFILE_SCHEMA_VERSION: u32 = 2;

/// Where a base copy came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Storefront {
    /// Steam: `steam_api.dll` beside the executable.
    Steam,
    /// GOG: `goglog.ini`, or `goggame-<number>.info` with the number of the game.
    Gog,
    /// Epic: a `.egstore` folder. Not supported.
    Epic,
    /// No marker of a known store. Not supported.
    Unknown,
}

impl Storefront {
    /// The name for people.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Storefront::Steam => "Steam",
            Storefront::Gog => "GOG",
            Storefront::Epic => "Epic",
            Storefront::Unknown => "unknown storefront",
        }
    }

    /// Why this base copy is refused, or `None` when it is supported.
    #[must_use]
    pub fn refusal(self) -> Option<&'static str> {
        match self {
            Storefront::Steam | Storefront::Gog => None,
            Storefront::Epic => Some(
                "this is an Epic copy of the game; nvmod installs from a Steam or GOG base copy only",
            ),
            Storefront::Unknown => Some(
                "the storefront of this copy could not be recognised; nvmod installs from a Steam or GOG base copy only",
            ),
        }
    }
}

impl fmt::Display for Storefront {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// What the Instance runs on: the vanilla engine with the script extender DLLs, nv-rs with them built in, or
/// nvengine.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    /// The original engine (Proton on Linux, native on Windows); xNVSE and JIP LN are external DLLs.
    #[default]
    Vanilla,
    /// The nv-rs engine port, which has xNVSE and JIP LN built in.
    NvRs,
    /// The engine of this project. A program from before it existed refuses the file with the name it does not know,
    /// and leaves it as it is.
    #[serde(rename = "nvengine")]
    NvEngine,
}

impl Target {
    /// Every engine, the one of this project first.
    pub const ALL: [Target; 3] = [Target::NvEngine, Target::NvRs, Target::Vanilla];

    /// The name of the engine that a person types and reads. The file says `vanilla` for the original one.
    #[must_use]
    pub const fn engine(self) -> &'static str {
        match self {
            Target::Vanilla => "original",
            Target::NvRs => "nv-rs",
            Target::NvEngine => "nvengine",
        }
    }
}

/// The contents of `nvmod-instance.json`: an Instance and the base copy it points at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Instance {
    /// Version of this file's layout; see [`INSTANCE_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The game that the Instance is for. Absent for New Vegas, as in every file of schema 1 and 2.
    #[serde(default = "new_vegas", skip_serializing_if = "is_new_vegas")]
    pub game: Game,
    /// The absolute path of the base copy. Never written to.
    pub base: PathBuf,
    /// The storefront found when the Instance was made.
    pub storefront: Storefront,
    /// What the Instance runs on. Absent in a file of schema 1, which migrates to `vanilla`.
    #[serde(default)]
    pub target: Target,
    /// The programs `raul run` starts through the staged view (MO2's `customExecutables`). Absent when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub executables: Vec<Executable>,
    /// The Profile that is active (`raul profile select`). Absent until one is chosen: the only Profile there is
    /// is then the active one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_profile: Option<String>,
}

/// One entry of an Instance's executables registry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Executable {
    /// The name `raul run` takes; unique in the Instance, compared without regard to case.
    pub title: String,
    /// The program, as a path on this machine (a `.exe` runs through Proton on Linux).
    pub binary: String,
    /// The arguments as one string, split on spaces with double quotes grouping words. `%DATA%` is the staged
    /// `Data` folder, `%INSTANCE%` the Instance folder and `%PROFILE%` the profile name.
    #[serde(default)]
    pub arguments: String,
    /// The folder to run in; the program's own folder when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_directory: Option<String>,
    /// The Steam app id the program runs under; the game's own id when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_app_id: Option<u32>,
    /// Whether front ends leave the entry out of their lists.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

impl Instance {
    /// A new Instance of New Vegas.
    #[must_use]
    pub fn new(base: PathBuf, storefront: Storefront) -> Instance {
        Instance {
            schema_version: NEW_VEGAS_SCHEMA_VERSION,
            game: Game::NewVegas,
            base,
            storefront,
            target: Target::Vanilla,
            executables: Vec::new(),
            selected_profile: None,
        }
    }

    /// The same Instance for `game`.
    #[must_use]
    pub fn of(self, game: Game) -> Instance {
        Instance {
            schema_version: match game {
                Game::NewVegas => NEW_VEGAS_SCHEMA_VERSION,
                Game::Fallout3 => INSTANCE_SCHEMA_VERSION,
            },
            game,
            ..self
        }
    }
}

/// One Mod in a Profile's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProfileMod {
    /// The Mod's folder name in the Instance.
    pub name: String,
    /// Whether the Mod is enabled in this Profile.
    pub enabled: bool,
}

/// One pick of a Profile (ADR 0054): for the asset group `group`, the Mod `mod` wins. Within a group the earlier pick
/// is the stronger. The types that give the words meaning live in `nvmod-assets`; this record only stores them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProfilePick {
    /// The asset group's id, such as `roads`.
    pub group: String,
    /// The Mod's folder name in the Instance.
    #[serde(rename = "mod")]
    pub mod_name: String,
}

/// The contents of a Profile's `profile.json`: a named Load order together with the list of enabled Mods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Profile {
    /// Version of this file's layout; see [`PROFILE_SCHEMA_VERSION`].
    pub schema_version: u32,
    /// The Profile's name, which is also its folder name.
    pub name: String,
    /// The Mods in priority order, highest first, as in MO2's `modlist.txt` (the first Mod wins a file conflict).
    pub mods: Vec<ProfileMod>,
    /// All Plugin file names in Load order, later wins.
    pub load_order: Vec<String>,
    /// The Plugins that are active, in Load order.
    pub active_plugins: Vec<String>,
    /// The picks of asset groups, strongest first within a group (schema 2; a schema 1 file has none).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<ProfilePick>,
}

impl Profile {
    /// A new, empty Profile of the current schema.
    #[must_use]
    pub fn new(name: &str) -> Profile {
        Profile {
            schema_version: PROFILE_SCHEMA_VERSION,
            name: name.to_owned(),
            mods: Vec::new(),
            load_order: Vec::new(),
            active_plugins: Vec::new(),
            picks: Vec::new(),
        }
    }
}

/// Why a persisted document was not accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The document is of a schema version newer than this build reads (exit code 2).
    Newer {
        /// The document kind, `Instance` or `Profile`.
        kind: &'static str,
        /// The version found.
        found: u32,
        /// The newest version this build reads.
        supported: u32,
    },
    /// The document is not valid JSON of the expected shape, or carries no usable schema version.
    Malformed(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Newer {
                kind,
                found,
                supported,
            } => write!(
                f,
                "this {kind} is of schema {found}, which is newer than this nvmod reads (schema {supported}); \
                 update nvmod, nothing was changed"
            ),
            LoadError::Malformed(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for LoadError {}

/// An Instance read from a document, and the version it was migrated from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedInstance {
    /// The Instance at the current schema.
    pub instance: Instance,
    /// The schema version of the document when it was older, else `None`.
    pub migrated_from: Option<u32>,
}

fn version_of(value: &Value, keys: &[&str]) -> Result<u32, LoadError> {
    let found = keys.iter().find_map(|key| value.get(*key));
    found
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| LoadError::Malformed(format!("no integer `{}` in the file", keys[0])))
}

fn malformed(e: &serde_json::Error) -> LoadError {
    LoadError::Malformed(e.to_string())
}

/// Read an Instance document. Schemas 2 and 3 are read as they are; schema 1 (which names its version `schema` and has no
/// `target`) is migrated forward in memory; a newer version is refused.
///
/// # Errors
/// [`LoadError::Newer`] for a schema newer than [`INSTANCE_SCHEMA_VERSION`]; [`LoadError::Malformed`] for text that
/// is not an Instance of schema 1 to 3.
pub fn load_instance(text: &str) -> Result<LoadedInstance, LoadError> {
    let value: Value = serde_json::from_str(text).map_err(|e| malformed(&e))?;
    let version = version_of(&value, &["schema_version", "schema"])?;
    match version {
        NEW_VEGAS_SCHEMA_VERSION..=INSTANCE_SCHEMA_VERSION => {
            let instance: Instance = serde_json::from_value(value).map_err(|e| malformed(&e))?;
            // The version is what an older program goes by, so a file in which the two disagree is read as neither game.
            if instance.clone().of(instance.game).schema_version != version {
                return Err(LoadError::Malformed(format!(
                    "schema {version} is not the one of an Instance of {}",
                    crate::games::values(instance.game).name
                )));
            }
            Ok(LoadedInstance {
                instance,
                migrated_from: None,
            })
        }
        1 => migrate_instance_v1(value).map(|instance| LoadedInstance {
            instance,
            migrated_from: Some(1),
        }),
        found if found > INSTANCE_SCHEMA_VERSION => Err(LoadError::Newer {
            kind: "Instance",
            found,
            supported: INSTANCE_SCHEMA_VERSION,
        }),
        found => Err(LoadError::Malformed(format!(
            "an Instance of schema {found} is not known to this nvmod"
        ))),
    }
}

/// Schema 1: `{"schema":1,"base":...,"storefront":...}`. Schema 2 renames `schema` to `schema_version` and adds
/// `target`, which is `vanilla` for every Instance made before it existed.
fn migrate_instance_v1(value: Value) -> Result<Instance, LoadError> {
    #[derive(Deserialize)]
    struct V1 {
        base: PathBuf,
        storefront: Storefront,
    }
    let old: V1 = serde_json::from_value(value).map_err(|e| malformed(&e))?;
    Ok(Instance::new(old.base, old.storefront))
}

/// Read a Profile document. Schema 2 is read as it is; schema 1 (which has no `picks`) is read as a Profile with no
/// picks, at the current schema; a newer version is refused.
///
/// # Errors
/// [`LoadError::Newer`] for a schema newer than [`PROFILE_SCHEMA_VERSION`]; [`LoadError::Malformed`] otherwise.
pub fn load_profile(text: &str) -> Result<Profile, LoadError> {
    let value: Value = serde_json::from_str(text).map_err(|e| malformed(&e))?;
    let version = version_of(&value, &["schema_version"])?;
    if version > PROFILE_SCHEMA_VERSION {
        return Err(LoadError::Newer {
            kind: "Profile",
            found: version,
            supported: PROFILE_SCHEMA_VERSION,
        });
    }
    if version == 0 {
        return Err(LoadError::Malformed(format!(
            "a Profile of schema {version} is not known to this nvmod"
        )));
    }
    let mut profile: Profile = serde_json::from_value(value).map_err(|e| malformed(&e))?;
    if version < PROFILE_SCHEMA_VERSION {
        // Schema 1 had no `picks`; a file of it names none, and is written back as the current schema.
        profile.picks.clear();
        profile.schema_version = PROFILE_SCHEMA_VERSION;
    }
    Ok(profile)
}

/// The JSON Schema of an Instance, as pretty JSON with a trailing newline (the text of `schemas/instance.v3.json`).
///
/// # Panics
/// Never in practice: a generated schema always serialises.
#[must_use]
pub fn instance_schema() -> String {
    schema_text(&schemars::schema_for!(Instance))
}

/// The JSON Schema of a Profile (the text of `schemas/profile.v1.json`).
///
/// # Panics
/// Never in practice: a generated schema always serialises.
#[must_use]
pub fn profile_schema() -> String {
    schema_text(&schemars::schema_for!(Profile))
}

fn schema_text(schema: &schemars::Schema) -> String {
    let mut text = serde_json::to_string_pretty(schema).expect("a schema serialises");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};
    use std::path::Path;

    /// Compare the checked-in schema with the generated one; `NVMOD_BLESS=1` rewrites the file.
    fn check_schema(file: &str, generated: &str) {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("schemas")
            .join(file);
        if std::env::var_os("NVMOD_BLESS").is_some() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, generated).unwrap();
        }
        let checked_in = std::fs::read_to_string(&path).unwrap_or_default();
        assert!(
            checked_in == generated,
            "schemas/{file} differs from the schema generated from the Rust types; if the change is intended, \
             bump the schema version and run the tests with NVMOD_BLESS=1 to rewrite it"
        );
    }

    #[test]
    fn the_checked_in_instance_schema_is_the_generated_one() {
        covers(&[ids::instance::model::JSON_SCHEMAS]);
        check_schema("instance.v3.json", &instance_schema());
    }

    #[test]
    fn the_checked_in_profile_schema_is_the_generated_one() {
        covers(&[ids::instance::model::JSON_SCHEMAS]);
        check_schema("profile.v2.json", &profile_schema());
    }

    #[test]
    fn the_schema_files_are_named_after_their_version() {
        assert_eq!(INSTANCE_SCHEMA_VERSION, 3);
        assert_eq!(PROFILE_SCHEMA_VERSION, 2);
    }

    #[test]
    fn a_current_instance_round_trips() {
        covers(&[ids::instance::model::CURRENT_SCHEMA]);
        let i = Instance::new(PathBuf::from("/games/fnv"), Storefront::Gog);
        let text = serde_json::to_string(&i).unwrap();
        let loaded = load_instance(&text).unwrap();
        assert_eq!(loaded.instance, i);
        assert_eq!(loaded.migrated_from, None);
    }

    #[test]
    fn schema_1_migrates_to_the_current_schema() {
        let old = r#"{"schema":1,"base":"/games/fnv","storefront":"steam"}"#;
        let loaded = load_instance(old).unwrap();
        assert_eq!(loaded.migrated_from, Some(1));
        assert_eq!(
            loaded.instance,
            Instance::new(PathBuf::from("/games/fnv"), Storefront::Steam)
        );
    }

    #[test]
    fn every_engine_is_written_under_its_own_word_and_an_unknown_one_is_refused_by_name() {
        let on = |target: &str| {
            load_instance(&format!(
                r#"{{"schema_version":2,"base":"/x","storefront":"gog","target":"{target}"}}"#
            ))
        };
        for (target, word, engine) in [
            (Target::Vanilla, "vanilla", "original"),
            (Target::NvRs, "nv-rs", "nv-rs"),
            (Target::NvEngine, "nvengine", "nvengine"),
        ] {
            assert_eq!(serde_json::to_value(target).unwrap(), word);
            assert_eq!(on(word).unwrap().instance.target, target);
            assert_eq!(target.engine(), engine);
            assert!(Target::ALL.contains(&target));
        }
        // What a program does with an engine that came after it: it reads nothing, so it writes nothing.
        let why = on("later").unwrap_err();
        assert!(matches!(why, LoadError::Malformed(_)), "{why:?}");
        assert!(why.to_string().contains("`later`"), "{why}");
    }

    #[test]
    fn a_newer_instance_is_refused_with_a_reason() {
        covers(&[ids::instance::model::NEWER_SCHEMA_REFUSED]);
        let why =
            load_instance(r#"{"schema_version":4,"base":"/x","storefront":"steam"}"#).unwrap_err();
        assert!(
            matches!(
                why,
                LoadError::Newer {
                    found: 4,
                    supported: 3,
                    ..
                }
            ),
            "{why}"
        );
        assert!(why.to_string().contains("schema 4"));
        assert!(why.to_string().contains("newer"));
    }

    /// The text of an Instance of New Vegas from before an Instance could say its game.
    const BEFORE: &str = r#"{
  "schema_version": 2,
  "base": "/games/fnv",
  "storefront": "gog",
  "target": "vanilla"
}"#;

    #[test]
    fn an_instance_from_before_is_one_of_new_vegas_and_is_written_as_it_was() {
        let loaded = load_instance(BEFORE).unwrap();
        assert_eq!(loaded.migrated_from, None);
        assert_eq!(loaded.instance.game, Game::NewVegas);
        let written = serde_json::to_string_pretty(&loaded.instance).unwrap();
        assert_eq!(written, BEFORE);
        let new = Instance::new(PathBuf::from("/games/fnv"), Storefront::Gog);
        assert_eq!(serde_json::to_string_pretty(&new).unwrap(), BEFORE);
    }

    #[test]
    fn an_instance_of_fallout_3_says_so_and_an_older_program_refuses_it() {
        let new = Instance::new(PathBuf::from("/games/f3"), Storefront::Steam).of(Game::Fallout3);
        let text = serde_json::to_string(&new).unwrap();
        assert!(
            text.starts_with(r#"{"schema_version":3,"game":"fallout3","#),
            "{text}"
        );
        assert_eq!(load_instance(&text).unwrap().instance, new);
        // An older program reads schema 1 and 2 only, and one of New Vegas stays that.
        assert_eq!(new.of(Game::NewVegas).schema_version, 2);
        // A game that comes later is refused by its name, and nothing is guessed.
        let later = text.replace("fallout3", "later");
        let why = load_instance(&later).unwrap_err();
        assert!(why.to_string().contains("`later`"), "{why}");
    }

    #[test]
    fn garbage_zero_and_unknown_versions_are_malformed() {
        for text in [
            "{",
            "{}",
            r#"{"schema_version":"2"}"#,
            r#"{"schema_version":0,"base":"/x","storefront":"gog"}"#,
            r#"{"schema_version":2,"base":"/x"}"#,
            r#"{"schema":1,"base":"/x"}"#,
            r#"{"schema_version":-1}"#,
            // A version that says one game while the file says, or leaves out, the other.
            r#"{"schema_version":3,"base":"/x","storefront":"gog"}"#,
            r#"{"schema_version":2,"game":"fallout3","base":"/x","storefront":"gog"}"#,
        ] {
            assert!(
                matches!(load_instance(text), Err(LoadError::Malformed(_))),
                "{text}"
            );
        }
    }

    #[test]
    fn a_profile_round_trips_and_a_newer_one_is_refused() {
        let mut p = Profile::new("Default");
        p.mods.push(ProfileMod {
            name: "A".into(),
            enabled: true,
        });
        p.load_order = vec!["FalloutNV.esm".into()];
        p.active_plugins = vec!["FalloutNV.esm".into()];
        let text = serde_json::to_string(&p).unwrap();
        assert_eq!(load_profile(&text).unwrap(), p);
        let why = load_profile(r#"{"schema_version":3}"#).unwrap_err();
        assert!(
            matches!(
                why,
                LoadError::Newer {
                    found: 3,
                    supported: 2,
                    ..
                }
            ),
            "{why}"
        );
        assert!(matches!(
            load_profile(r#"{"schema_version":0}"#),
            Err(LoadError::Malformed(_))
        ));
        assert!(load_profile("[]").is_err());
    }

    const V1_PROFILE: &str = r#"{"schema_version":1,"name":"Old","mods":[{"name":"A","enabled":true}],"load_order":["FalloutNV.esm"],"active_plugins":["FalloutNV.esm"]}"#;

    #[test]
    fn a_schema_1_profile_reads_as_a_profile_with_no_picks_at_the_current_schema() {
        covers(&[ids::staging::asset_groups::PROFILE_SCHEMA_1_NO_PICKS]);
        let p = load_profile(V1_PROFILE).unwrap();
        assert_eq!(p.name, "Old");
        assert_eq!(p.mods.len(), 1);
        assert_eq!(p.picks, []);
        assert_eq!(p.schema_version, PROFILE_SCHEMA_VERSION);
    }

    #[test]
    fn a_schema_1_file_that_carries_picks_is_not_trusted_to_have_them() {
        // `picks` did not exist in schema 1: whatever a file of that version holds under the name is dropped.
        let text = V1_PROFILE.replace(
            "\"active_plugins\"",
            "\"picks\":[{\"group\":\"roads\",\"mod\":\"A\"}],\"active_plugins\"",
        );
        assert_eq!(load_profile(&text).unwrap().picks, []);
    }

    #[test]
    fn picks_round_trip_in_order_and_an_empty_list_is_not_written() {
        covers(&[ids::staging::asset_groups::PROFILE_STORES_PICKS]);
        let mut p = Profile::new("Default");
        let empty = serde_json::to_string(&p).unwrap();
        assert!(!empty.contains("picks"), "{empty}");
        p.picks = vec![
            ProfilePick {
                group: "roads".into(),
                mod_name: "B".into(),
            },
            ProfilePick {
                group: "roads".into(),
                mod_name: "A".into(),
            },
        ];
        let text = serde_json::to_string(&p).unwrap();
        assert!(text.contains(r#""mod":"B""#), "{text}");
        assert_eq!(load_profile(&text).unwrap(), p);
    }

    #[test]
    fn a_pick_with_an_unknown_key_is_malformed() {
        let text = r#"{"schema_version":2,"name":"P","mods":[],"load_order":[],"active_plugins":[],"picks":[{"group":"roads","mod":"A","file":"x"}]}"#;
        assert!(matches!(load_profile(text), Err(LoadError::Malformed(_))));
    }

    #[test]
    fn the_storefront_has_labels_and_refusals() {
        assert_eq!(Storefront::Gog.to_string(), "GOG");
        assert!(Storefront::Steam.refusal().is_none());
        assert!(Storefront::Epic.refusal().unwrap().contains("Epic"));
        assert!(Storefront::Unknown.refusal().is_some());
        assert_eq!(Storefront::Steam.label(), "Steam");
        assert_eq!(Storefront::Epic.label(), "Epic");
        assert_eq!(Storefront::Unknown.label(), "unknown storefront");
    }
}
