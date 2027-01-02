// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! Writing a Mod list from an Instance (ADR-0023): the Profile's `modlist.txt` gives the Mods, their order and whether they are on,
//! `plugins.txt` and the Mod folders give the Plugins, and each Mod's `meta.ini` gives the Nexus mod id, file id, version and the
//! archive it came from. The archive name carries the upload time Nexus put in it, which names the file when the id is not known.
//!
//! The result is a [`ModList`] that passes [`ModList::problems`]; [`ModList::to_toml`] writes it and [`ModList::parse`] reads it back.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use nvmod_core::games::{of_organizer, values};

use crate::model::{Game, Group, ModEntry, ModList, PluginOrder, SCHEMA, Source, Target};

/// What to export and how to name the list.
#[derive(Debug, Clone)]
pub struct ExportOptions {
    /// The Profile; `None` takes the only one the Instance has.
    pub profile: Option<String>,
    /// The list id (a slug); `None` derives it from the Profile name.
    pub id: Option<String>,
    /// The list name; `None` uses the Profile name.
    pub name: Option<String>,
    /// The game of the Instance.
    pub game: Game,
    /// The base game the list builds on.
    pub target: Target,
}

impl Default for ExportOptions {
    fn default() -> Self {
        ExportOptions {
            profile: None,
            id: None,
            name: None,
            game: Game::Fnv,
            target: Target::Vanilla,
        }
    }
}

/// Why an export did not happen. `Display` is a plain sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportError {
    /// A file or folder of the Instance could not be read.
    Io(String),
    /// The Instance has no such Profile, or several and none was named.
    Profile(String),
    /// The list built from the Instance breaks a rule of the format (for example an id that is not a slug).
    Invalid(Vec<String>),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportError::Io(why) | ExportError::Profile(why) => write!(f, "{why}"),
            ExportError::Invalid(p) => write!(
                f,
                "the exported list breaks {}: {}",
                nvmod_core::plural(p.len(), "rule"),
                p.join("; ")
            ),
        }
    }
}

impl std::error::Error for ExportError {}

impl ModList {
    /// Write the list as TOML text that [`ModList::parse`] reads back.
    ///
    /// # Errors
    /// The message of the serializer, which only fails for a value TOML cannot hold.
    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(self)
            .map(|body| with_head(&body))
            .map_err(|e| e.to_string())
    }
}

/// `body`, the text of a list, below the lines that say what it is.
pub(crate) fn with_head(body: &str) -> String {
    format!(
        "# SPDX-License-Identifier: CC0-1.0\n# A mod list (schema {SCHEMA}, docs/adr/0023): references only, no mod file is in it.\n{body}"
    )
}

/// What the `meta.ini` of a Mod says about where it came from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Meta {
    /// The game that its number counts in, by the name that the program which wrote it has for that game.
    pub game: Option<String>,
    /// Its number at Nexus Mods.
    pub mod_id: Option<u64>,
    /// The number of the file at Nexus Mods.
    pub file: Option<u64>,
    /// The archive that it was installed from, with or without its folder.
    pub archive: Option<String>,
    /// Its version.
    pub version: Option<String>,
}

/// The files that a Profile is read from.
pub struct ProfileFiles<'a> {
    /// The folder with the folders of the Mods.
    pub mods: &'a Path,
    /// The folder with the folders of the Profiles.
    pub profiles: &'a Path,
    /// What the `meta.ini` in this folder of a Mod says.
    pub meta: &'a dyn Fn(&Path) -> Meta,
}

/// Export the Profile of the Instance at `instance` as a Mod list, as [`export_profile`] does.
///
/// # Errors
/// Those of [`export_profile`].
pub fn export_modlist(instance: &Path, options: &ExportOptions) -> Result<ModList, ExportError> {
    let files = ProfileFiles {
        mods: &instance.join("mods"),
        profiles: &instance.join("profiles"),
        meta: &|folder| read_meta(&folder.join("meta.ini")),
    };
    export_profile(&files, options)
}

/// Export a Profile as a Mod list.
///
/// Mods keep the Profile's order, lowest priority first (`modlist.txt` has the highest first). A Mod with a Nexus id becomes a `nexus`
/// source; one without becomes `manual` with a note. Separators become groups.
///
/// # Errors
/// [`ExportError`] when the Instance or Profile cannot be read, or the result would break a rule of the format.
pub fn export_profile(
    files: &ProfileFiles<'_>,
    options: &ExportOptions,
) -> Result<ModList, ExportError> {
    let profile = pick_profile(files.profiles, options.profile.as_deref())?;
    let profile_dir = ci_child(files.profiles, &profile)
        .ok_or_else(|| ExportError::Profile(format!("the Profile `{profile}` has no folder")))?;
    let order = read_text(&profile_dir.join("modlist.txt"))?;
    let plugin_text = fs::read(profile_dir.join("plugins.txt"))
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned());
    let active = plugin_text.as_deref().map(profile_plugins);
    let mods_dir = files.mods;
    let folders = folder_names(mods_dir);

    let mut groups: Vec<Group> = Vec::new();
    let mut group_ids = BTreeSet::new();
    let mut used = BTreeSet::new();
    let mut mods = Vec::new();
    let mut current: Option<String> = None;
    for (name, on) in modlist_entries(&order).into_iter().rev() {
        if let Some(title) = name.strip_suffix("_separator") {
            let id = unique(&slug(title, "group"), &mut group_ids);
            groups.push(Group {
                id: id.clone(),
                title: title.to_string(),
            });
            current = Some(id);
            continue;
        }
        let folder = folders.get(&name.to_lowercase()).map(|f| mods_dir.join(f));
        let meta = folder
            .as_ref()
            .map_or_else(Meta::default, |f| (files.meta)(f));
        let plugins = folder
            .as_deref()
            .map_or_else(Vec::new, |f| mod_plugins(f, active.as_ref()));
        let (source, version) = source_of(&meta, folder.is_some(), options.game);
        mods.push(ModEntry {
            id: unique(&slug(&name, "mod"), &mut used),
            name,
            group: current.clone(),
            enabled: on,
            why_off: (!on).then(|| format!("switched off in the Profile `{profile}`")),
            version,
            plugins,
            hide: Vec::new(),
            source,
            how: None,
            note: None,
            fomod: None,
        });
    }

    let list = ModList {
        schema: SCHEMA.to_string(),
        id: options
            .id
            .clone()
            .unwrap_or_else(|| slug(&profile, "profile")),
        name: options.name.clone().unwrap_or_else(|| profile.clone()),
        description: Some(format!(
            "Exported from the Profile `{profile}`: {}.",
            nvmod_core::plural(mods.len(), "mod")
        )),
        game: options.game,
        target: options.target,
        plugins: PluginOrder::Loot,
        requires: match options.target {
            Target::Vanilla => vec![options.game.word().to_string()],
            Target::Ttw => Game::ALL.map(|game| game.word().to_string()).to_vec(),
        },
        groups,
        mods,
        picks: Vec::new(),
    };
    let problems = list.problems();
    if problems.is_empty() {
        Ok(list)
    } else {
        Err(ExportError::Invalid(problems))
    }
}

fn read_text(path: &Path) -> Result<String, ExportError> {
    fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .map_err(|e| ExportError::Io(format!("could not read {}: {e}", path.display())))
}

/// The Profile to export: the one named, else the Instance's only one.
fn pick_profile(dir: &Path, wanted: Option<&str>) -> Result<String, ExportError> {
    let mut found: Vec<String> = fs::read_dir(dir)
        .map_err(|e| ExportError::Io(format!("could not read {}: {e}", dir.display())))?
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    match wanted {
        Some(w) => found
            .iter()
            .find(|f| f.eq_ignore_ascii_case(w))
            .cloned()
            .ok_or_else(|| {
                ExportError::Profile(format!(
                    "the Instance has no Profile `{w}`; it has: {}",
                    found.join(", ")
                ))
            }),
        None => match found.len() {
            1 => Ok(found.remove(0)),
            0 => Err(ExportError::Profile("the Instance has no Profile".into())),
            _ => Err(ExportError::Profile(format!(
                "the Instance has several Profiles ({}); name one with --profile",
                found.join(", ")
            ))),
        },
    }
}

fn ci_child(dir: &Path, name: &str) -> Option<PathBuf> {
    nvbase_files::find_ci(
        &nvbase_files::OsFs,
        dir,
        name,
        nvbase_files::Want::Any,
        nvbase_files::CaseFold::Ascii,
    )
}

/// Lower-cased folder name to real folder name.
fn folder_names(dir: &Path) -> BTreeMap<String, String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir())
        .map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            (n.to_lowercase(), n)
        })
        .collect()
}

/// `modlist.txt` as (Mod name, enabled), highest priority first as the file has it. `*` (game-owned) and `#` lines are skipped.
fn modlist_entries(text: &str) -> Vec<(String, bool)> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim_end_matches('\r');
            let on = match line.chars().next()? {
                '+' => true,
                '-' => false,
                _ => return None,
            };
            let name = line[1..].trim();
            (!name.is_empty()).then(|| (name.to_string(), on))
        })
        .collect()
}

/// The Plugins `plugins.txt` lists, lower-cased, with the names as written.
fn profile_plugins(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .map(|l| l.trim_end_matches('\r').trim_start_matches('*').trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| (l.to_lowercase(), l.to_string()))
        .collect()
}

/// The Plugins in the top of a Mod folder that the Profile knows (all of them when there is no `plugins.txt`).
fn mod_plugins(folder: &Path, active: Option<&BTreeMap<String, String>>) -> Vec<String> {
    let mut out: Vec<String> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_file())
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let l = n.to_lowercase();
            [".esp", ".esm", ".esl"]
                .iter()
                .any(|x| l.ends_with(x))
                .then_some((l, n))
        })
        .filter_map(|(l, n)| match active {
            Some(a) => a.get(&l).cloned(),
            None => Some(n),
        })
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    out
}

/// The keys of `meta.ini` this export reads, from `[General]`, keys lower-cased.
fn read_meta(path: &Path) -> Meta {
    let Ok(bytes) = fs::read(path) else {
        return Meta::default();
    };
    let text = String::from_utf8_lossy(&bytes);
    let mut section = String::new();
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(s) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            section = s.to_lowercase();
        } else if section == "general"
            && let Some((k, v)) = line.split_once('=')
        {
            out.insert(
                k.trim().to_lowercase(),
                v.trim().trim_matches('"').to_string(),
            );
        }
    }
    let number = |key: &str| out.get(key).and_then(|value| value.parse().ok());
    Meta {
        mod_id: number("modid"),
        file: number("fileid"),
        game: out.remove("gamename"),
        archive: out.remove("installationfile"),
        version: out.remove("version"),
    }
}

/// The source and the version a person reads for one Mod.
/// `game` is where its Mod number counts when `meta` does not say it.
fn source_of(meta: &Meta, has_folder: bool, game: Game) -> (Source, Option<String>) {
    let archive = meta
        .archive
        .as_ref()
        .map(|f| f.rsplit(['/', '\\']).next().unwrap_or(f).trim().to_string())
        .filter(|f| !f.is_empty());
    let mod_id = meta.mod_id.filter(|id| *id > 0);
    let from_name = mod_id
        .zip(archive.as_deref())
        .map(|(id, a)| archive_parts(a, id));
    let meta_version = meta
        .version
        .as_ref()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && !is_placeholder(v));
    let version = meta_version.or_else(|| from_name.as_ref().and_then(|p| p.version.clone()));
    let source = match mod_id {
        Some(mod_id) => Source::Nexus {
            game: match meta.game.as_deref().filter(|name| !name.is_empty()) {
                // Mod Organizer 2 has names of its own for the games.
                Some(name) => of_organizer(name)
                    .map_or(name, |game| values(game).nexus)
                    .to_owned(),
                None => game.values().nexus.to_owned(),
            },
            mod_id,
            file: meta.file.filter(|file| *file > 0),
            file_name: archive,
            file_pattern: None,
            size: None,
            md5: None,
            uploaded: from_name.and_then(|p| p.uploaded),
        },
        None => Source::Manual {
            url: None,
            file_name: archive,
            file_pattern: None,
            note: Some(
                if has_folder {
                    "no Nexus mod id in this mod's meta.ini; find the file yourself"
                } else {
                    "the Profile lists this mod but the Instance has no folder for it; find the file yourself"
                }
                .to_string(),
            ),
        },
    };
    (source, version)
}

/// MO2 writes `d2026.3.1.0` (a date) when a Mod has no version of its own.
fn is_placeholder(v: &str) -> bool {
    v.strip_prefix('d')
        .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))
}

struct ArchiveParts {
    version: Option<String>,
    uploaded: Option<u64>,
}

/// `Name-<modid>-<v1>-<v2>-<epoch>.7z`: the upload time (Unix seconds) is the last segment and the version is what sits between the
/// mod id and it, joined with dots.
fn archive_parts(archive: &str, mod_id: u64) -> ArchiveParts {
    let stem = archive.rsplit_once('.').map_or(archive, |(s, _)| s);
    let mut segs: Vec<&str> = stem.split('-').collect();
    let uploaded = segs
        .last()
        .filter(|s| (9..=10).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|s| s.parse::<u64>().ok());
    if uploaded.is_some() {
        segs.pop();
    }
    let version = segs
        .iter()
        .rposition(|s| s.parse::<u64>() == Ok(mod_id))
        .map(|i| segs[i + 1..].join("."))
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.'));
    ArchiveParts { version, uploaded }
}

fn slug(text: &str, fallback: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out = out.trim_matches('-').to_string();
    if out.is_empty() {
        fallback.to_string()
    } else {
        out
    }
}

pub(crate) fn unique(base: &str, used: &mut BTreeSet<String>) -> String {
    let mut id = base.to_string();
    let mut n = 2;
    while !used.insert(id.clone()) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_upload_time_and_version_come_out_of_the_archive_name() {
        let p = archive_parts("Some mod-12345-2-0-1-1700000000.7z", 12345);
        assert_eq!(p.uploaded, Some(1_700_000_000));
        assert_eq!(p.version.as_deref(), Some("2.0.1"));
        let p = archive_parts("Plain.zip", 7);
        assert_eq!((p.uploaded, p.version), (None, None));
    }

    #[test]
    fn slugs_are_unique_and_never_empty() {
        let mut used = BTreeSet::new();
        assert_eq!(unique(&slug("3D Rain!", "mod"), &mut used), "3d-rain");
        assert_eq!(unique(&slug("3d rain", "mod"), &mut used), "3d-rain-2");
        assert_eq!(slug("???", "mod"), "mod");
    }
}
