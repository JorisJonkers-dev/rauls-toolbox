// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! What the Mods page shows about each Mod beyond its place in the list, read from the Instance itself: the version
//! and note in the Mod's `meta.ini`, the plugin files and NVSE plugins in its folder, how big the folder is, and when
//! the install journal says it was installed. Nothing here is guessed: a fact the Instance does not hold is `None`
//! or empty, and the page leaves it out.

use nvmod_instance::{NvmodInstance, find_ci};
use nvmod_mo2::metaini::MetaIni;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The plugin file extensions of the game.
const PLUGIN_EXTENSIONS: [&str; 3] = ["esp", "esm", "esl"];

/// What the Instance holds about one Mod.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModFacts {
    /// `version` in the Mod's `meta.ini`, as written. Nvmod writes it only when the archive's name says it.
    pub version: Option<String>,
    /// The note of the Mod (`notes` in its `meta.ini`, which `raul mods note` writes), else its `comments`.
    pub note: Option<String>,
    /// The plugin files at the top of the Mod's folder, sorted.
    pub plugins: Vec<String>,
    /// The folder holds an NVSE plugin (`NVSE/Plugins/*.dll`): a Mod that runs inside the script extender.
    pub engine_plugin: bool,
    /// The bytes of every file of the folder.
    pub size: u64,
    /// When the install journal says the Mod was installed, in milliseconds since 1970 UTC.
    pub installed_ms: Option<u64>,
}

/// The facts of the Mods `names` of the Instance at `instance`, read for `profile`. A Mod with no folder is left out.
/// An Instance that cannot be opened gives none.
#[must_use]
pub fn read(instance: &Path, profile: &str, names: &[String]) -> BTreeMap<String, ModFacts> {
    let Ok(open) = NvmodInstance::open_read_only(instance) else {
        return BTreeMap::new();
    };
    let installs: BTreeMap<String, u64> = nvmod_journal::list(&open, profile)
        .into_iter()
        .filter(|e| e.kind == nvmod_journal::KIND_INSTALL && e.status == "complete")
        .map(|e| (e.mod_name.to_lowercase(), e.at_ms))
        .collect();
    let mods = instance.join("mods");
    names
        .iter()
        .filter_map(|name| {
            let folder = find_ci(&mods, name)?;
            let mut facts = of_folder(&folder);
            facts.installed_ms = installs.get(&name.to_lowercase()).copied();
            Some((name.clone(), facts))
        })
        .collect()
}

/// A profile that loses a Mod when it is removed, and how many of its saved versions hold the Mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holder {
    /// The profile.
    pub profile: String,
    /// How many of its saved versions list the Mod (read from their snapshots).
    pub versions: usize,
}

/// The profiles that a removal of the Mod `name` takes it out of, in the Instance's own order, each with the number
/// of its saved versions that hold it: a profile is named when its `modlist.txt` lists the Mod or a saved version
/// of it does. An Instance that cannot be opened gives none.
#[must_use]
pub fn removal_holders(instance: &Path, name: &str) -> Vec<Holder> {
    let Ok(open) = NvmodInstance::open_read_only(instance) else {
        return Vec::new();
    };
    open.profile_names()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|profile| {
            let bytes =
                std::fs::read(open.profile_dir(&profile).join("modlist.txt")).unwrap_or_default();
            let listed = nvmod_mo2::Modlist::parse(&nvdata_text::decode(&bytes))
                .entries
                .iter()
                .any(|e| e.name.eq_ignore_ascii_case(name));
            let versions = raul_core::versions::versions_holding(&open, &profile, name);
            (listed || versions > 0).then_some(Holder { profile, versions })
        })
        .collect()
}

/// The last complete change in the journals of every profile: the one `raul rollback` takes back, because that takes
/// the last change of the Instance, whichever profile it was made in.
fn last_entry(instance: &Path) -> Option<nvmod_journal::EntrySummary> {
    let open = NvmodInstance::open_read_only(instance).ok()?;
    open.profile_names()
        .ok()?
        .into_iter()
        .flat_map(|p| nvmod_journal::list(&open, &p))
        .filter(|e| e.status == "complete")
        .max_by(|a, b| a.id.cmp(&b.id))
}

/// Whether the last change of the Instance is the install of the Mod `name`: the one change Undo would take back.
#[must_use]
pub fn last_change_installed(instance: &Path, _profile: &str, name: &str) -> bool {
    last_entry(instance).is_some_and(|e| {
        e.kind == nvmod_journal::KIND_INSTALL && e.mod_name.eq_ignore_ascii_case(name)
    })
}

/// The id of the last complete change of the Instance, in any profile: the one Undo would take back. A toast that
/// offers Undo remembers it, and only takes it back while it is still the last.
#[must_use]
pub fn last_change_id(instance: &Path, _profile: &str) -> Option<String> {
    last_entry(instance).map(|e| e.id)
}

/// The version an archive's file name carries when it is named the way Nexus Mods names its files
/// (`<name>-<modid>-<version>-<timestamp>.<ext>`): the rule nvmod writes a Mod's `meta.ini` version with.
#[must_use]
pub fn version_of_archive(file_name: &str) -> Option<String> {
    nvmod_mo2::metaini::parse_nexus_name(file_name).map(|n| n.version)
}

/// The facts of one Mod folder, without the install time (the journal holds it).
fn of_folder(folder: &Path) -> ModFacts {
    let mut facts = ModFacts::default();
    if let Ok(bytes) = std::fs::read(folder.join("meta.ini")) {
        let fields = MetaIni::parse(&bytes).fields();
        facts.version = fields.version.filter(|v| !v.trim().is_empty());
        facts.note = fields
            .notes
            .filter(|v| !v.trim().is_empty())
            .or(fields.comments.filter(|v| !v.trim().is_empty()));
    }
    let mut files = Vec::new();
    walk(folder, &mut files);
    for (path, bytes) in &files {
        facts.size += bytes;
        let relative = path.strip_prefix(folder).unwrap_or(path);
        let parts: Vec<String> = relative
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect();
        match parts.as_slice() {
            [file] if is_plugin(file) => {
                facts.plugins.push(relative.to_string_lossy().into_owned());
            }
            [a, b, file] if a == "nvse" && b == "plugins" && is_dll(file) => {
                facts.engine_plugin = true;
            }
            _ => {}
        }
    }
    facts.plugins.sort_by_key(|p| p.to_lowercase());
    facts
}

fn is_dll(file: &str) -> bool {
    Path::new(file)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("dll"))
}

fn is_plugin(file: &str) -> bool {
    Path::new(file)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PLUGIN_EXTENSIONS.contains(&e))
}

/// Every file under `dir` with its size, not following links.
fn walk(dir: &Path, out: &mut Vec<(PathBuf, u64)>) {
    let walked = nvbase_files::Walk::new()
        .run(&nvbase_files::OsFs, dir)
        .unwrap_or_default();
    out.extend(walked.files.into_iter().map(|f| (f.path, f.size)));
}

/// One script extender the engine carries, from the capabilities file the engine wrote into the Instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Builtin {
    /// Its name, as the engine's capabilities file spells it.
    pub name: String,
    /// How many of its script commands the engine runs.
    pub implemented: u64,
    /// How many script commands it has in all.
    pub total: u64,
}

impl Builtin {
    /// Whether every command of it is there.
    #[must_use]
    pub fn complete(&self) -> bool {
        self.implemented >= self.total
    }
}

#[derive(serde::Deserialize)]
struct Capabilities {
    #[serde(default)]
    extenders: Vec<Extender>,
}

#[derive(serde::Deserialize)]
struct Extender {
    name: String,
    commands: Commands,
}

#[derive(serde::Deserialize)]
struct Commands {
    implemented: u64,
    total: u64,
}

/// The script extenders built into the engine, as `<instance>/nv-rs/capabilities.json` lists them. The file is there
/// once the engine is the Instance's target; with no file, or one that cannot be read, there are none to show.
#[must_use]
pub fn builtin(instance: &Path) -> Vec<Builtin> {
    let Ok(text) = std::fs::read_to_string(raul_core::capabilities::file(instance)) else {
        return Vec::new();
    };
    let Ok(file) = serde_json::from_str::<Capabilities>(&text) else {
        return Vec::new();
    };
    file.extenders
        .into_iter()
        .map(|e| Builtin {
            name: e.name,
            implemented: e.commands.implemented,
            total: e.commands.total,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, relative: &str, bytes: &[u8]) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("raul-mod-facts-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_removal_names_the_profiles_that_list_the_mod_or_hold_it_in_a_version_with_the_counts() {
        use nvdata_testkit::TempDir;
        use nvmod_testkit::BaseBuilder;
        let base = TempDir::new("holders-base");
        BaseBuilder::steam().write(base.path());
        let inst = TempDir::new("holders-inst");
        let root = inst.path().join("fnv");
        let instance = NvmodInstance::create(&root, base.path()).unwrap();
        for p in ["Default", "Hardcore", "Empty"] {
            if !instance.profile_dir(p).is_dir() {
                instance.create_profile(p).unwrap();
            }
        }
        write(&root, "mods/Alpha/a.esp", b"x");
        write(&root, "profiles/Default/modlist.txt", b"+Alpha\n");
        write(&root, "profiles/Hardcore/modlist.txt", b"+Alpha\n");
        write(&root, "profiles/Empty/modlist.txt", b"");
        let open = NvmodInstance::open(&root).unwrap();
        raul_core::versions::save(&open, "Default", "One", 1_794_657_600).unwrap();
        raul_core::versions::save(&open, "Default", "Two", 1_794_657_700).unwrap();
        // Hardcore lists it but has no version; Empty has neither; a later edit leaves Default's versions as saved.
        write(&root, "profiles/Default/modlist.txt", b"");
        assert_eq!(
            removal_holders(&root, "alpha"),
            [
                Holder {
                    profile: "Default".into(),
                    versions: 2
                },
                Holder {
                    profile: "Hardcore".into(),
                    versions: 0
                },
            ]
        );
        assert!(removal_holders(&root, "Nobody").is_empty());
        assert!(removal_holders(&inst.path().join("not-an-instance"), "Alpha").is_empty());
    }

    #[test]
    fn a_folder_tells_its_plugins_size_version_note_and_engine_plugin() {
        let dir = scratch("folder");
        write(&dir, "Mod.esp", b"1234");
        write(&dir, "b.ESM", b"12");
        write(&dir, "meshes/deep/readme.esp", b"ignored: not at the top");
        write(&dir, "NVSE/Plugins/thing.dll", b"dll");
        let meta = b"[General]\r\nversion=1.2.3\r\nnotes=Does a thing.\r\n";
        write(&dir, "meta.ini", meta);
        let facts = of_folder(&dir);
        assert_eq!(facts.plugins, ["b.ESM", "Mod.esp"]);
        assert!(facts.engine_plugin);
        assert_eq!(facts.version.as_deref(), Some("1.2.3"));
        assert_eq!(facts.note.as_deref(), Some("Does a thing."));
        assert_eq!(facts.size, 4 + 2 + 23 + 3 + meta.len() as u64);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_nexus_style_name_carries_its_version_and_another_name_none() {
        assert_eq!(
            version_of_archive("Some Mod-1234-1-2-3-1700000000.zip").as_deref(),
            Some("1.2.3")
        );
        assert_eq!(version_of_archive("Some Mod.zip"), None);
    }

    #[test]
    fn a_folder_with_only_files_has_no_plugins_and_no_version() {
        let dir = scratch("files");
        write(&dir, "textures/a.dds", b"x");
        write(
            &dir,
            "meta.ini",
            b"[General]\r\ncomments=From the comments\r\n",
        );
        let facts = of_folder(&dir);
        assert!(facts.plugins.is_empty());
        assert!(!facts.engine_plugin);
        assert_eq!(facts.version, None);
        assert_eq!(facts.note.as_deref(), Some("From the comments"));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_folder_that_is_not_there_or_a_blank_note_gives_nothing() {
        let dir = scratch("blank");
        write(&dir, "meta.ini", b"[General]\r\nversion= \r\nnotes= \r\n");
        let facts = of_folder(&dir);
        assert_eq!((facts.version, facts.note), (None, None));
        assert_eq!(of_folder(&dir.join("absent")), ModFacts::default());
        assert!(read(&dir.join("no-instance"), "Default", &["A".into()]).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn the_engine_file_lists_its_extenders_and_how_far_each_is() {
        let dir = scratch("engine");
        assert!(builtin(&dir).is_empty());
        write(
            &dir,
            "nv-rs/capabilities.json",
            br#"{"schema_version":1,"extenders":[
              {"id":"a","name":"A","commands":{"implemented":3,"total":3,"implemented_names":[]}},
              {"id":"b","name":"B","commands":{"implemented":1,"total":4,"implemented_names":["x"]}}]}"#,
        );
        let found = builtin(&dir);
        assert_eq!(found.len(), 2);
        assert!(found[0].complete());
        assert!(!found[1].complete());
        assert_eq!((found[1].implemented, found[1].total), (1, 4));
        write(&dir, "nv-rs/capabilities.json", b"not json");
        assert!(builtin(&dir).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
