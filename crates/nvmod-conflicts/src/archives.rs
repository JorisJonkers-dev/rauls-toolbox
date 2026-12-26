// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-conflicts
//! The archive axes of the conflicts, and the audit of which archives the game loads (read only).
//!
//! Fallout: New Vegas loads the archives named in `SArchiveList` (`[Archive]` of `fallout.ini`, in that order)
//! and, for each active plugin, the archive named like the plugin. That Fallout 3 does the same, with the same rules, is a
//! `[hypothesis]`. The rules below say where each fact comes from:
//!
//! - **Plugin-named archives** (`Foo.esp` loads `Foo.bsa`, and `Foo - Main.bsa` style names): taken from the
//!   nv-rs research note (`docs/research/nv-rs-build-and-install.md`), not read from the original engine. Only the
//!   exact name and the `<plugin> - <suffix>` form are modelled. `unverified`.
//! - **Several archives of one plugin** load by name (the same page, claim C24). `unverified`.
//! - **Archive against archive**: decided by [`nvdata_vfs::ArchiveStrength`] and not here. This file only gives the
//!   order the archives load in: `SArchiveList`, then the plugins in Load order. The rule is
//!   `[documented: geckwiki.com "BSA Files"]` (claim C24 of `specs/bsa/archive-layout.md`); other public pages
//!   disagree and nobody observed it. `unverified`.
//! - **Loose against archive**: a loose file wins over every archive when `bInvalidateOlderFiles=1` (the same
//!   claim). The nv-rs note says this is the default; MO2 forces the value in `initweaks.ini` (read from MO2's
//!   source). With the value off the engine compares file times, which is not modelled; the report says so.
//!   `unverified` for the engine's side.
//!
//! The report compares only the archives of Mods and Overwrite, not the base copy's own. Those load before the ones of
//! the plugins, so a Mod's archive loses to them; [`ADVICE`] tells the player. Only the audit of packed LOD
//! (`archive.packed-lod-loses`) looks at them.

use crate::{BASE_SOURCE, Kind, Layer, OVERWRITE_SOURCE, builder_of};
use nvdata_ini::Ini;
use nvdata_vfs::VPath;
use nvdata_vfs::lod_resolve::{MARKER_READER, marker_name};
use nvmod_core::{Finding, Severity};
use nvmod_instance::{NvmodInstance, find_ci};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;

/// The dummy archive MO2 puts first in `SArchiveList` when archive invalidation is on.
pub const INVALIDATION_BSA: &str = "Fallout - Invalidation.bsa";
/// Why the order of an archive conflict is not certain, repeated in the JSON.
pub const BASIS: &str = "from public documentation, not verified in the game: of two archives the one loaded first wins";
/// What a player can do about an archive that loses, repeated in the JSON.
pub const ADVICE: &str = "The game's own archives load before those of a Mod, so by this rule they win over them; this report does \
     not compare them. To make a Mod's file win, put it in the Mod as a loose file and keep archive invalidation on. \
     Against the archive of another Mod you can also move the Mod's plugin up in the Load order. With the script \
     extender plugin JIP LN, an empty file next to the archive with the archive's name and .override in place of .bsa \
     can let it win.";

/// What the INIs and the profile settings say about archives.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// `SArchiveList` in order; `None` when no INI was found (then nothing can be said about it).
    pub archive_list: Option<Vec<String>>,
    /// `bInvalidateOlderFiles` from `[Archive]` of `initweaks.ini`, else of `fallout.ini`.
    pub invalidate_older_files: Option<bool>,
    /// `AutomaticArchiveInvalidation` of the profile's `settings.ini`.
    pub automatic_invalidation: bool,
    /// Whether `fallout.ini` of the profile (or the base copy's default INI) exists.
    pub ini_found: bool,
}

fn read_ini(path: &std::path::Path) -> Option<Ini> {
    let bytes = nvdata_vfs::limited::read_limited(path).ok()?;
    Some(Ini::parse(&nvdata_text::decode(&bytes)))
}

fn truthy(value: &str) -> bool {
    matches!(value.trim().to_lowercase().as_str(), "1" | "true" | "yes")
}

/// Read the settings of `profile`: its `fallout.ini` (the base copy's `Fallout_default.ini` when the profile has
/// none), `initweaks.ini` and `settings.ini`.
#[must_use]
pub fn read_settings(instance: &NvmodInstance, profile: &str) -> Settings {
    let dir = instance.profile_dir(profile);
    let ini = find_ci(&dir, "fallout.ini")
        .and_then(|p| read_ini(&p))
        .or_else(|| {
            find_ci(&instance.config.base, "fallout_default.ini").and_then(|p| read_ini(&p))
        });
    let tweaks = find_ci(&dir, "initweaks.ini").and_then(|p| read_ini(&p));
    let settings = find_ci(&dir, "settings.ini").and_then(|p| read_ini(&p));
    let archive_list = ini.as_ref().map(|ini| {
        ini.get("Archive", "SArchiveList")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .collect()
    });
    let invalidate = |ini: &Option<Ini>| {
        ini.as_ref()
            .and_then(|i| i.get("Archive", "bInvalidateOlderFiles"))
            .map(truthy)
    };
    Settings {
        archive_list,
        invalidate_older_files: invalidate(&tweaks).or_else(|| invalidate(&ini)),
        automatic_invalidation: settings
            .as_ref()
            .and_then(|s| s.get("General", "AutomaticArchiveInvalidation"))
            .is_some_and(truthy),
        ini_found: ini.is_some(),
    }
}

/// The active plugins of `profile` in Load order (empty when the lists cannot be read).
fn active_plugins(instance: &NvmodInstance, profile: &str) -> Vec<String> {
    let dir = instance.profile_dir(profile);
    let read = |file: &str| {
        nvdata_vfs::limited::read_limited(&dir.join(file))
            .map(|b| nvdata_loadorder::pluginlist::parse_plugin_list(&b))
            .ok()
    };
    let active = read("plugins.txt").unwrap_or_default();
    let mut order = read("loadorder.txt").unwrap_or_default();
    for name in &active {
        if !order.iter().any(|o| o.eq_ignore_ascii_case(name)) {
            order.push(name.clone());
        }
    }
    order
        .into_iter()
        .filter(|n| active.iter().any(|a| a.eq_ignore_ascii_case(n)))
        .collect()
}

fn is_plugin(name: &str) -> bool {
    let lower = name.to_lowercase();
    [".esp", ".esm", ".esl"].iter().any(|e| lower.ends_with(e))
}

fn stem(name: &str) -> &str {
    name.rsplit_once('.').map_or(name, |(s, _)| s)
}

/// Whether the archive `archive` is named like the plugin `plugin`: the same name, or `<plugin> - <suffix>`.
fn named_like(archive: &str, plugin: &str) -> bool {
    let (a, p) = (stem(archive).to_lowercase(), stem(plugin).to_lowercase());
    a == p
        || a.strip_prefix(&p)
            .is_some_and(|rest| rest.starts_with(" - "))
}

fn is_archive(path: &str) -> bool {
    !path.contains('/') && path.to_lowercase().ends_with(".bsa")
}

/// One archive of the virtual Data folder.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    /// The file name as the providing layer spells it.
    name: String,
    /// The layer that provides it.
    layer: usize,
}

/// The root-level archives of the Mod and Overwrite layers, the winning provider for each name (the first layer,
/// highest priority).
fn found_archives(layers: &[Layer]) -> Vec<Found> {
    let mut found = every_archive(layers);
    found.retain(|f| layers[f.layer].kind != Kind::Base);
    found
}

/// [`found_archives`] with those of the base copy.
fn every_archive(layers: &[Layer]) -> Vec<Found> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for (layer, l) in layers.iter().enumerate() {
        for file in l.files.iter().filter(|f| is_archive(f)) {
            if seen.insert(file.to_lowercase()) {
                found.push(Found {
                    name: file.clone(),
                    layer,
                });
            }
        }
    }
    found
}

/// What loads an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
enum LoadedBy {
    /// Named in `SArchiveList`, at this position (1 is first).
    List(usize),
    /// Named like an active plugin.
    Plugin(String),
}

impl LoadedBy {
    fn text(&self) -> String {
        match self {
            LoadedBy::List(at) => format!("SArchiveList #{at}"),
            LoadedBy::Plugin(name) => format!("plugin {name}"),
        }
    }

    fn tier(&self) -> nvdata_vfs::ArchiveTier {
        match self {
            LoadedBy::List(_) => nvdata_vfs::ArchiveTier::IniList,
            LoadedBy::Plugin(_) => nvdata_vfs::ArchiveTier::Plugin,
        }
    }
}

/// One archive the game loads, with what was read of its directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchiveInfo {
    /// The archive's file name.
    pub name: String,
    /// The Mod (or Overwrite) that provides it.
    pub provider: String,
    /// Why it loads: `SArchiveList #n` or `plugin <name>`.
    pub loaded_by: String,
    /// Files in its directory (0 when it could not be read).
    pub files: usize,
    /// Why the directory could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

fn layer_root(instance: &NvmodInstance, layer: &Layer) -> PathBuf {
    match layer.name.as_str() {
        OVERWRITE_SOURCE => instance.root.join(nvmod_deploy::OVERWRITE_DIR),
        BASE_SOURCE => {
            let base = &instance.config.base;
            find_ci(base, "Data").unwrap_or_else(|| base.join("Data"))
        }
        name => instance.mod_dir(name),
    }
}

/// The archives of `found` that the game loads, in load order: `SArchiveList` first, then the archives named like
/// the active plugins in Load order, those of one plugin by name.
fn loaded_archives(
    mut found: Vec<Found>,
    settings: &Settings,
    plugins: &[String],
) -> Vec<(Found, LoadedBy)> {
    found.sort_by_key(|f| f.name.to_lowercase());
    let mut loaded: Vec<(Found, LoadedBy)> = Vec::new();
    let mut take = |f: &Found, by: LoadedBy| {
        if !loaded
            .iter()
            .any(|(l, _)| l.name.eq_ignore_ascii_case(&f.name))
        {
            loaded.push((f.clone(), by));
        }
    };
    for (position, name) in settings.archive_list.iter().flatten().enumerate() {
        if let Some(f) = found.iter().find(|f| f.name.eq_ignore_ascii_case(name)) {
            take(f, LoadedBy::List(position + 1));
        }
    }
    for plugin in plugins {
        for f in found.iter().filter(|f| named_like(&f.name, plugin)) {
            take(f, LoadedBy::Plugin(plugin.clone()));
        }
    }
    loaded
}

/// An archive of a Mod that the game loads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedArchive {
    /// The Mod that provides it.
    pub provider: String,
    /// The archive's file name.
    pub name: String,
    /// The tier it loads in.
    pub tier: nvdata_vfs::ArchiveTier,
}

/// The archives the game loads in `profile`, in load order, out of `found`: the archives at the root of the Mod
/// folders as (Mod, file name), the Mod with the highest priority first. Of two archives with one name only the
/// first is in the virtual Data folder. An archive that nothing loads is not in the answer.
#[must_use]
pub fn load_order(
    instance: &NvmodInstance,
    profile: &str,
    found: &[(&str, &str)],
) -> Vec<LoadedArchive> {
    let mut seen = BTreeSet::new();
    let archives = found
        .iter()
        .enumerate()
        .filter(|(_, (_, name))| is_archive(name) && seen.insert(name.to_lowercase()))
        .map(|(layer, (_, name))| Found {
            name: (*name).to_owned(),
            layer,
        })
        .collect();
    loaded_archives(
        archives,
        &read_settings(instance, profile),
        &active_plugins(instance, profile),
    )
    .into_iter()
    .map(|(f, by)| LoadedArchive {
        provider: found[f.layer].0.to_owned(),
        tier: by.tier(),
        name: f.name,
    })
    .collect()
}

/// Who provides one side of an archive conflict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Provider {
    /// The Mod (or Overwrite).
    #[serde(rename = "mod")]
    pub name: String,
    /// `loose` or `archive`.
    pub kind: &'static str,
    /// The archive's file name, for an archive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archive: Option<String>,
}

/// A path that an archive provides and something else provides too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchiveConflict {
    /// The lowercased path.
    pub path: String,
    /// What the engine would use.
    pub winner: Provider,
    /// What it would not use, the likeliest first.
    pub losers: Vec<Provider>,
    /// `loose-over-archive` or `archive-load-order`.
    pub rule: &'static str,
    /// The rule is not read from the engine's source.
    pub unverified: bool,
}

/// The archive part of a conflicts report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchiveReport {
    /// `bInvalidateOlderFiles`, or `None` when no INI says. With it off, loose files do not always win; that is
    /// not modelled and the loose-over-archive rows are then only the likeliest outcome.
    pub invalidate_older_files: Option<bool>,
    /// Where the rules come from.
    pub basis: &'static str,
    /// What the player can do about an archive that loses ([`ADVICE`]); `None` when no archive loads.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advice: Option<&'static str>,
    /// The archives that load, in load order.
    pub archives: Vec<ArchiveInfo>,
    /// The paths where an archive and another provider collide.
    pub conflicts: Vec<ArchiveConflict>,
}

/// An archive of a Mod, as the VFS lists it: its place among the loaded archives, and the files it holds.
struct Held {
    name: String,
    files: Vec<String>,
}

impl nvdata_vfs::ArchiveListing for Held {
    fn name(&self) -> &str {
        &self.name
    }
    fn files(&self) -> Vec<String> {
        self.files.clone()
    }
}

/// The Mods and Overwrite of `layers` with only the files that are at one of the paths `packed` too. The other loose files
/// are most of a Mod list, and no archive is in conflict with them.
fn at_packed_paths<'a>(layers: &[Layer], packed: impl Iterator<Item = &'a String>) -> Vec<Layer> {
    let packed: HashSet<VPath> = packed.filter_map(|file| VPath::new(file).ok()).collect();
    let is_packed = |file: &&String| VPath::new(file).is_ok_and(|path| packed.contains(&path));
    layers
        .iter()
        .filter(|l| l.kind != Kind::Base)
        .map(|l| Layer {
            name: l.name.clone(),
            kind: l.kind,
            files: l.files.iter().filter(is_packed).cloned().collect(),
        })
        .collect()
}

/// The archive conflicts of `layers` (highest priority first, as [`crate::scan`] returns them).
///
/// Which copy of a path the game would use, and in which order the others lose, is asked of `nvdata-vfs`: the
/// archives of `SArchiveList` are its INI tier and the archives named like a plugin its plugin tier, each given in
/// load order.
#[must_use]
pub fn archive_report(instance: &NvmodInstance, profile: &str, layers: &[Layer]) -> ArchiveReport {
    let settings = read_settings(instance, profile);
    let plugins = active_plugins(instance, profile);
    let loaded = loaded_archives(found_archives(layers), &settings, &plugins);
    let mut infos = Vec::new();
    // The archives in load order; the name each is given in the VFS is its place in this list.
    let mut held: Vec<(nvdata_vfs::ArchiveTier, Held)> = Vec::new();
    let mut owners: BTreeMap<String, (String, String)> = BTreeMap::new();
    for (f, by) in &loaded {
        let layer = &layers[f.layer];
        let path = layer_root(instance, layer).join(&f.name);
        let (files, error) = match nvdata_bsa::read_file(&path) {
            Ok(dir) => {
                let count = dir.files.len();
                let place = held.len().to_string();
                owners.insert(place.clone(), (layer.name.clone(), f.name.clone()));
                held.push((
                    by.tier(),
                    Held {
                        name: place,
                        files: dir.files.into_iter().map(|e| e.path).collect(),
                    },
                ));
                (count, None)
            }
            Err(why) => (0, Some(why.to_string())),
        };
        infos.push(ArchiveInfo {
            name: f.name.clone(),
            provider: layer.name.clone(),
            loaded_by: by.text(),
            files,
            error,
        });
    }
    let mods = at_packed_paths(layers, held.iter().flat_map(|(_, archive)| &archive.files));
    let mut builder = builder_of(mods, &nvmod_assets::PickOrder::none());
    for (tier, archive) in &held {
        builder = builder.archive(*tier, archive);
    }
    let vfs = builder.build();
    let archive = |p: &nvdata_vfs::Provider| {
        let (name, archive) = owners.get(&p.source).cloned().unwrap_or_default();
        Provider {
            name,
            kind: "archive",
            archive: Some(archive),
        }
    };
    let is_archive =
        |p: &&nvdata_vfs::Provider| matches!(p.kind, nvdata_vfs::SourceKind::Archive(_));
    let mut conflicts = Vec::new();
    for (path, providers) in vfs.paths() {
        // The strongest copy first: what the game uses, then what it does not.
        let strongest_first: Vec<&nvdata_vfs::Provider> = providers.iter().rev().collect();
        let archives: Vec<&nvdata_vfs::Provider> =
            strongest_first.iter().copied().filter(is_archive).collect();
        let Some(top) = strongest_first.first() else {
            continue;
        };
        if archives.is_empty() {
            continue;
        }
        if is_archive(top) {
            if let [first, rest @ ..] = archives.as_slice()
                && !rest.is_empty()
            {
                conflicts.push(ArchiveConflict {
                    path: path.to_string(),
                    winner: archive(first),
                    losers: rest.iter().map(|p| archive(p)).collect(),
                    rule: "archive-load-order",
                    unverified: true,
                });
            }
        } else {
            conflicts.push(ArchiveConflict {
                path: path.to_string(),
                winner: Provider {
                    name: top.source.clone(),
                    kind: "loose",
                    archive: None,
                },
                losers: archives.iter().map(|p| archive(p)).collect(),
                rule: "loose-over-archive",
                unverified: true,
            });
        }
    }
    ArchiveReport {
        invalidate_older_files: settings.invalidate_older_files,
        basis: BASIS,
        advice: (!infos.is_empty()).then_some(ADVICE),
        archives: infos,
        conflicts,
    }
}

/// Every plugin name of the profile's lists, active or not.
fn listed_plugins(instance: &NvmodInstance, profile: &str) -> Vec<String> {
    let dir = instance.profile_dir(profile);
    let mut names: Vec<String> = Vec::new();
    for file in ["loadorder.txt", "plugins.txt"] {
        if let Ok(b) = nvdata_vfs::limited::read_limited(&dir.join(file)) {
            names.extend(nvdata_loadorder::pluginlist::parse_plugin_list(&b));
        }
    }
    names.retain(|n| is_plugin(n));
    names
}

/// The Oblivion archive version nv-rs reads besides 104.
const NV_RS_EXTRA_VERSION: u32 = 103;

/// `archive.unsupported-version`: the archive has a version the directory reader does not support. The severity
/// follows what the engine loads: nv-rs reads version 103 as well as 104, so 103 is a warning (the directory
/// cannot be listed or checked here, the engine still loads it); any other version is an error.
fn unsupported_version(subject: &str, version: u32) -> Finding {
    let (severity, rule) = if version == NV_RS_EXTRA_VERSION {
        (
            Severity::Warning,
            "nv-rs loads version 103 and 104 archives, so this is a warning; the archive's files are not checked here",
        )
    } else {
        (
            Severity::Error,
            "nv-rs loads only version 103 and 104 archives, so an archive of another version is an error",
        )
    };
    Finding::new(
        "archive.unsupported-version",
        severity,
        subject.to_owned(),
        format!(
            "the archive has version {version}, which the directory reader does not support (104 is); {rule}"
        ),
    )
}

/// `archive.corrupt-header` for every archive, `archive.not-listed` for those the game does not load.
fn unloaded_and_damaged(
    instance: &NvmodInstance,
    profile: &str,
    layers: &[Layer],
    settings: &Settings,
) -> Vec<Finding> {
    let plugins = listed_plugins(instance, profile);
    let loaded = loaded_archives(
        found_archives(layers),
        settings,
        &active_plugins(instance, profile),
    );
    let mut findings = Vec::new();
    for f in found_archives(layers) {
        let layer = &layers[f.layer];
        let subject = format!("{}: {}", layer.name, f.name);
        // A damaged header is reported whether or not the archive loads.
        match nvdata_bsa::read_file(&layer_root(instance, layer).join(&f.name)) {
            Ok(_) => {}
            // A version this reader does not know is not a damaged header.
            Err(nvdata_bsa::BsaError::UnsupportedVersion(version)) => {
                findings.push(unsupported_version(&subject, version));
            }
            Err(why) => findings.push(Finding::new(
                "archive.corrupt-header",
                Severity::Error,
                subject.clone(),
                format!("the archive's directory cannot be read: {why}"),
            )),
        }
        if settings.archive_list.is_none()
            || loaded
                .iter()
                .any(|(l, _)| l.name.eq_ignore_ascii_case(&f.name))
        {
            continue;
        }
        findings.push(match plugins.iter().find(|p| named_like(&f.name, p)) {
            None => Finding::new(
                "archive.not-listed",
                Severity::Warning,
                subject,
                "the game never loads it: it is not named like a plugin and not in SArchiveList".to_owned(),
            ),
            Some(owner) => Finding::new(
                "archive.not-listed",
                Severity::Info,
                subject,
                format!("the game does not load it: its plugin {owner} is not active and it is not in SArchiveList"),
            ),
        });
    }
    findings
}

/// `archive.listed-missing`: an `SArchiveList` entry that nothing provides.
fn listed_missing(instance: &NvmodInstance, layers: &[Layer], settings: &Settings) -> Vec<Finding> {
    let data = find_ci(&instance.config.base, "Data");
    let provided = |name: &str| {
        layers
            .iter()
            .any(|l| l.files.iter().any(|f| f.eq_ignore_ascii_case(name)))
            || data.as_deref().is_some_and(|d| find_ci(d, name).is_some())
    };
    settings
        .archive_list
        .iter()
        .flatten()
        .filter(|name| {
            let made_at_launch =
                settings.automatic_invalidation && name.eq_ignore_ascii_case(INVALIDATION_BSA);
            !made_at_launch && !provided(name)
        })
        .map(|name| {
            Finding::new(
                "archive.listed-missing",
                Severity::Warning,
                name.clone(),
                "is named in SArchiveList but no Mod, Overwrite or the base copy provides it"
                    .to_owned(),
            )
        })
        .collect()
}

/// `archive.invalidation`: the profile asks for invalidation but the INI value or the list entry is missing.
fn invalidation(profile: &str, settings: &Settings) -> Vec<Finding> {
    let mut findings = Vec::new();
    if !settings.automatic_invalidation {
        return findings;
    }
    let mut add = |message: String| {
        findings.push(Finding::new(
            "archive.invalidation",
            Severity::Warning,
            profile,
            message,
        ));
    };
    if settings.invalidate_older_files != Some(true) {
        add("the profile turns archive invalidation on but bInvalidateOlderFiles=1 is not set in [Archive] of its INIs; loose files may lose to older archives".to_owned());
    }
    let entry = settings
        .archive_list
        .iter()
        .flatten()
        .any(|n| n.eq_ignore_ascii_case(INVALIDATION_BSA));
    if !entry {
        add(format!(
            "the profile turns archive invalidation on but SArchiveList has no `{INVALIDATION_BSA}` entry"
        ));
    }
    findings
}

/// `archive.packed-lod-loses`: the archive of a generated Mod holds files that an archive loaded before it holds too.
///
/// A file that somebody also has loose is left out: a loose file wins over every archive. For the others the game shows
/// the files of the other archive: [hypothesis], from the rule of [`nvdata_vfs::ArchiveStrength`],
/// until the observation `archive-same-file-winner` has run. JIP LN lets an archive with a marker win, so a Profile
/// that has it gets no finding, and neither does an Instance for the engine of nv-rs, which reads the marker itself
/// (`docs/components/lodwright/contracts.md`).
fn packed_lod_loses(
    instance: &NvmodInstance,
    profile: &str,
    layers: &[Layer],
    settings: &Settings,
) -> Vec<Finding> {
    let has = |layer: &Layer, file: &str| layer.files.iter().any(|f| f.eq_ignore_ascii_case(file));
    let markers_count = instance.config.target == nvmod_core::Target::NvRs
        || layers.iter().any(|l| has(l, MARKER_READER));
    // The archives of generated Mods that no marker helps.
    let helpless = |f: &Found| {
        let layer = &layers[f.layer];
        layer.kind == Kind::Mod
            && !(markers_count && has(layer, &marker_name(&f.name)))
            && nvmod_mo2::metaini::is_generated_mod_dir(&instance.mod_dir(&layer.name))
    };
    let plugins = active_plugins(instance, profile);
    let loaded = loaded_archives(every_archive(layers), settings, &plugins);
    let packed: BTreeSet<usize> = (0..loaded.len())
        .filter(|&place| helpless(&loaded[place].0))
        .collect();
    let files_of = |place: usize| {
        let found = &loaded[place].0;
        let path = layer_root(instance, &layers[found.layer]).join(&found.name);
        let listed = nvdata_bsa::read_file(&path).map(|dir| dir.files);
        let files = listed.unwrap_or_default().into_iter();
        files.map(|e| e.path.to_lowercase()).collect::<Vec<_>>()
    };
    let mut ours: BTreeSet<String> = packed.iter().flat_map(|&place| files_of(place)).collect();
    for file in layers.iter().flat_map(|layer| &layer.files) {
        ours.remove(&file.to_lowercase());
    }
    if ours.is_empty() {
        return Vec::new();
    }
    let mut builder = nvdata_vfs::VfsBuilder::new();
    for (place, (_, by)) in loaded.iter().enumerate() {
        let mut files = files_of(place);
        files.retain(|path| ours.contains(path));
        let name = place.to_string();
        builder = builder.archive(by.tier(), &Held { name, files });
    }
    let mut lost: BTreeMap<usize, (usize, BTreeSet<usize>)> = BTreeMap::new();
    for (_, providers) in builder.build().paths() {
        let mut places = providers.iter().map(|p| p.source.parse::<usize>().ok());
        let Some(winner) = places.next_back().flatten() else {
            continue;
        };
        for loser in places.flatten().filter(|place| packed.contains(place)) {
            let (files, winners) = lost.entry(loser).or_default();
            *files += 1;
            winners.insert(winner);
        }
    }
    let name = |place: usize| loaded[place].0.name.as_str();
    lost.into_iter()
        .map(|(place, (files, winners))| {
            let winners: Vec<&str> = winners.into_iter().map(name).collect();
            Finding::new(
                "archive.packed-lod-loses",
                Severity::Warning,
                format!("{}: {}", layers[loaded[place].0.layer].name, name(place)),
                format!(
                    "{files} of its file(s) are also in {}, which the game loads first, and of two archives with the \
                     same file the one loaded first wins ([hypothesis]: from public documentation, not verified in the \
                     game). You may still see the original distant land. Install JIP LN, which reads the .override file \
                     next to the archive and lets it win, or turn packing off (output.pack) and generate the LOD again.",
                    winners.join(", ")
                ),
            )
        })
        .collect()
}

/// The audit: `archive.not-listed`, `archive.listed-missing`, `archive.invalidation`, `archive.packed-lod-loses` and
/// `archive.corrupt-header` for `profile`. Read only. `layers` come from [`crate::scan`] with the base copy.
#[must_use]
pub fn audit(instance: &NvmodInstance, profile: &str, layers: &[Layer]) -> Vec<Finding> {
    let settings = read_settings(instance, profile);
    let mut findings = unloaded_and_damaged(instance, profile, layers, &settings);
    findings.extend(listed_missing(instance, layers, &settings));
    findings.extend(invalidation(profile, &settings));
    findings.extend(packed_lod_loses(instance, profile, layers, &settings));
    findings
}

#[cfg(test)]
mod tests {
    use super::{ADVICE, ArchiveReport, archive_report};
    use crate::{audit_archives, scan};
    use nvdata_bsa::lod_writer::{PackEntry, write};
    use nvmod_core::{Finding, Severity};
    use nvmod_instance::NvmodInstance;
    use nvmod_testkit::{BaseBuilder, covers, ids};
    use std::path::{Path, PathBuf};

    const ROCK: &str = "meshes/made/rock.nif";

    /// A folder of this test alone, removed when it is dropped.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn put(root: &Path, file: &str, bytes: &[u8]) {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }

    /// A base copy, an empty Instance and the bytes of an archive that holds [`ROCK`].
    fn instance(tag: &str) -> (Scratch, NvmodInstance, Vec<u8>) {
        let dir = std::env::temp_dir().join(format!("nvmod-archives-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let scratch = Scratch(dir);
        let (base, root) = (scratch.0.join("base"), scratch.0.join("fnv"));
        BaseBuilder::steam().write(&base);
        let instance = NvmodInstance::create(&root, &base).unwrap();
        instance.create_profile("Default").unwrap();
        let bsa = write(&[PackEntry {
            path: ROCK.to_owned(),
            data: b"made up".to_vec(),
            compress: false,
        }])
        .unwrap();
        (scratch, instance, bsa)
    }

    /// The report of a Profile with the Mods Alpha, Beta and Gamma, each with one archive that holds [`ROCK`].
    /// Gamma's is in `SArchiveList`, the others load with `plugins`, given in Load order.
    fn report(tag: &str, plugins: &[&str], loose: Option<&str>) -> ArchiveReport {
        let (_scratch, instance, bsa) = instance(tag);
        let root = instance.root.clone();
        for (name, archive) in [
            ("Alpha", "Alpha.bsa"),
            ("Beta", "Beta.bsa"),
            ("Gamma", "Gamma - Main.bsa"),
        ] {
            put(&root, &format!("mods/{name}/{archive}"), &bsa);
        }
        if let Some(name) = loose {
            put(&root, &format!("mods/{name}/{ROCK}"), b"loose");
        }
        let profile = root.join("profiles/Default");
        put(&profile, "modlist.txt", b"+Alpha\r\n+Beta\r\n+Gamma\r\n");
        let list = plugins.join("\r\n");
        put(&profile, "plugins.txt", list.as_bytes());
        put(&profile, "loadorder.txt", list.as_bytes());
        put(
            &profile,
            "fallout.ini",
            b"[Archive]\r\nSArchiveList=Gamma - Main.bsa\r\nbInvalidateOlderFiles=1\r\n",
        );
        let layers = scan(&instance, "Default", false).unwrap();
        archive_report(&instance, "Default", &layers)
    }

    /// The one conflict of `report`: the archives (or `loose`), the winner first.
    fn strongest_first(report: &ArchiveReport) -> Vec<&str> {
        let [conflict] = report.conflicts.as_slice() else {
            panic!("one conflict expected: {:?}", report.conflicts);
        };
        assert!(conflict.unverified);
        std::iter::once(&conflict.winner)
            .chain(&conflict.losers)
            .map(|p| p.archive.as_deref().unwrap_or(p.kind))
            .collect()
    }

    #[test]
    fn the_archive_loaded_first_wins_and_the_load_order_of_the_plugins_decides_not_the_mod_list() {
        covers(&[ids::staging::conflicts::ARCHIVE_AXES]);
        let first = report("order-ab", &["Alpha.esp", "Beta.esp"], None);
        assert_eq!(
            strongest_first(&first),
            ["Gamma - Main.bsa", "Alpha.bsa", "Beta.bsa"]
        );
        let turned = report("order-ba", &["Beta.esp", "Alpha.esp"], None);
        assert_eq!(
            strongest_first(&turned),
            ["Gamma - Main.bsa", "Beta.bsa", "Alpha.bsa"]
        );
    }

    #[test]
    fn the_archives_of_one_plugin_load_by_name_whatever_the_mod_list_says() {
        covers(&[ids::staging::conflicts::ARCHIVE_AXES]);
        let found = |name: &str| super::Found {
            name: name.to_owned(),
            layer: 0,
        };
        let found = [
            "Made.bsa",
            "made - Sound.bsa",
            "Made - Main.bsa",
            "Other.bsa",
        ]
        .map(found);
        let loaded = super::loaded_archives(
            found.to_vec(),
            &super::Settings::default(),
            &["Made.esp".to_owned()],
        );
        let names: Vec<&str> = loaded.iter().map(|(f, _)| f.name.as_str()).collect();
        assert_eq!(names, ["Made - Main.bsa", "made - Sound.bsa", "Made.bsa"]);
    }

    #[test]
    fn a_loose_file_wins_over_the_archive_loaded_first() {
        covers(&[ids::staging::conflicts::ARCHIVE_AXES]);
        let report = report("loose", &["Alpha.esp", "Beta.esp"], Some("Beta"));
        assert_eq!(
            strongest_first(&report),
            ["loose", "Gamma - Main.bsa", "Alpha.bsa", "Beta.bsa"]
        );
    }

    #[test]
    fn a_packed_lod_that_loses_to_an_archive_of_the_game_is_a_finding_unless_jip_ln_reads_its_marker()
     {
        covers(&[ids::staging::conflicts::ARCHIVE_PACKED_LOD]);
        let (scratch, mut instance, bsa) = instance("lod");
        let root = instance.root.clone();
        let far = "mods/Generated LOD (Default)";
        put(&scratch.0, "base/Data/Fallout - Meshes.bsa", &bsa);
        put(&root, &format!("{far}/Lodwright LOD.bsa"), &bsa);
        put(&root, &format!("{far}/Lodwright LOD.override"), b"");
        let meta = b"[raulGeneratedLod]\r\ngenerated=true\r\nprofile=Default\r\n";
        put(&root, &format!("{far}/meta.ini"), meta);
        let profile = root.join("profiles/Default");
        let mods = b"+Generated LOD (Default)\r\n-JIP\r\n";
        put(&profile, "modlist.txt", mods);
        let list = |names: &str| {
            put(&profile, "plugins.txt", names.as_bytes());
            put(&profile, "loadorder.txt", names.as_bytes());
        };
        list("Lodwright LOD.esp");
        let ini = b"[Archive]\r\nSArchiveList=Fallout - Meshes.bsa\r\n";
        put(&profile, "fallout.ini", ini);
        let findings = |instance: &NvmodInstance| -> Vec<Finding> {
            let mut findings = audit_archives(instance, "Default").unwrap();
            findings.retain(|f| f.code == "archive.packed-lod-loses");
            findings
        };
        let found = findings(&instance);
        let [finding] = found.as_slice() else {
            panic!("one finding expected: {found:?}");
        };
        assert_eq!(finding.severity, Severity::Warning);
        assert_eq!(
            finding.subject,
            "Generated LOD (Default): Lodwright LOD.bsa"
        );
        for word in [
            "1 of its file(s)",
            "Fallout - Meshes.bsa",
            "[hypothesis]",
            "JIP LN",
            "output.pack",
        ] {
            assert!(
                finding.message.contains(word),
                "{word}: {}",
                finding.message
            );
        }
        assert!(!finding.message.contains("  "), "{}", finding.message);
        // A loose copy, whoever has it, wins over both archives.
        let loose = root.join(far).join(ROCK.replace('\\', "/"));
        put(
            &root,
            &format!("{far}/{}", ROCK.replace('\\', "/")),
            b"made up",
        );
        assert_eq!(findings(&instance), []);
        std::fs::remove_file(loose).unwrap();
        // The archive that does not load does not lose.
        list("");
        assert_eq!(findings(&instance), []);
        list("Lodwright LOD.esp");
        // An engine that reads the marker by itself.
        instance.config.target = nvmod_core::Target::NvRs;
        assert_eq!(findings(&instance), []);
        instance.config.target = nvmod_core::Target::Vanilla;
        // JIP LN in a Mod that is turned on reads the marker; without the marker it does not help.
        put(&root, "mods/JIP/nvse/plugins/jip_nvse.dll", b"made up");
        assert_eq!(findings(&instance).len(), 1, "the Mod is off");
        let mods = b"+Generated LOD (Default)\r\n+JIP\r\n";
        put(&profile, "modlist.txt", mods);
        assert_eq!(findings(&instance), []);
        std::fs::remove_file(root.join(far).join("Lodwright LOD.override")).unwrap();
        assert_eq!(findings(&instance).len(), 1);
    }

    #[test]
    fn the_report_says_that_the_rule_is_not_verified_and_what_the_player_can_do() {
        let report = report("texts", &["Alpha.esp"], None);
        assert!(report.basis.contains("not verified in the game"));
        assert_eq!(report.advice, Some(ADVICE));
        for word in [
            "game's own archives",
            "loose file",
            "Load order",
            ".override",
        ] {
            assert!(ADVICE.contains(word), "{word}");
        }
    }
}
