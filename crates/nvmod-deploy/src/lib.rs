// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! The Staging tree: the merged view of the game's `Data` files and the active Mods, as a tree of lowercased paths
//! made of hard links (copies where links cannot be made). Built beside the Instance's mods, never inside the base
//! copy; the game executable is not part of it (nvmod never copies or shares it).
//!
//! Layout: `staging/<profile>/data/...` is the tree, `staging/<profile>.json` its manifest.
#![forbid(unsafe_code)]

pub mod glob;
mod incremental;
mod lock;
mod plan;
mod records;
pub mod stamp;
pub mod sweep;

#[cfg(test)]
mod scratch;

use nvdata_loadorder::pluginlist::parse_plugin_list;
use nvdata_vfs::limited::read_limited;
use nvmod_core::{Finding, Severity};
use nvmod_instance::links::{self, Placed};
use nvmod_instance::{NvmodInstance, find_ci};
use plan::Plan;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

pub use nvmod_assets::RULES_FILE as ASSET_RULES_FILE;
pub use plan::{Collision, is_mod_metadata, mod_files};
pub use records::Record;
pub use sweep::PROTECT_FILE;

/// One plugin of a Load order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    /// The file name as the lists spell it.
    pub name: String,
    /// Listed in `plugins.txt`.
    pub active: bool,
}

/// The plugins of `profile_dir` in `loadorder.txt` order (or `plugins.txt` order when there is no
/// `loadorder.txt`), each marked active when `plugins.txt` lists it. Plugins only in `plugins.txt` follow at the end.
///
/// # Errors
/// The reason, when the profile has neither list or a list cannot be read.
pub fn read_slots(profile_dir: &Path) -> Result<Vec<Slot>, String> {
    let read = |file: &str| -> Result<Option<Vec<String>>, String> {
        let path = profile_dir.join(file);
        if !path.is_file() {
            return Ok(None);
        }
        read_limited(&path)
            .map(|bytes| Some(parse_plugin_list(&bytes)))
            .map_err(|e| format!("{}: {e}", path.display()))
    };
    let active = read("plugins.txt")?;
    let order = read("loadorder.txt")?;
    if active.is_none() && order.is_none() {
        return Err(format!(
            "{} has neither plugins.txt nor loadorder.txt",
            profile_dir.display()
        ));
    }
    Ok(merge_slots(
        &order.unwrap_or_default(),
        &active.unwrap_or_default(),
    ))
}

/// The slots of a Load order: the names of `order` first, then the names only `active` lists, each once (the first
/// spelling, ignoring case) and marked active when `active` lists it.
fn merge_slots(order: &[String], active: &[String]) -> Vec<Slot> {
    let is_active = |name: &str| active.iter().any(|a| a.eq_ignore_ascii_case(name));
    let mut slots: Vec<Slot> = Vec::new();
    for name in order.iter().chain(active) {
        if !slots.iter().any(|s| s.name.eq_ignore_ascii_case(name)) {
            slots.push(Slot {
                name: name.clone(),
                active: is_active(name),
            });
        }
    }
    slots
}

/// The file of `name` in the `Data` folder of a Staging tree (paths are lowercase there), ignoring case.
#[must_use]
pub fn staged_file(data: &Path, name: &str) -> Option<PathBuf> {
    let direct = data.join(name.to_lowercase());
    if direct.is_file() {
        Some(direct)
    } else {
        find_ci(data, name).filter(|p| p.is_file())
    }
}

/// The Load order of `profile` when it has a list, for the file times of a new tree.
fn load_order(instance: &NvmodInstance, profile: &str) -> Result<Vec<Slot>, StageError> {
    let dir = instance.profile_dir(profile);
    if !dir.join("plugins.txt").is_file() && !dir.join("loadorder.txt").is_file() {
        return Ok(Vec::new());
    }
    read_slots(&dir).map_err(StageError::Refused)
}

/// Whether the plugin file times of the built tree of `profile` do not follow its `loadorder.txt`: what a game
/// that orders by file time would read as another order. `false` when there is no tree or no list.
#[must_use]
pub fn times_stale(instance: &NvmodInstance, profile: &str) -> bool {
    let data = instance.staging_dir(profile).join("data");
    data.is_dir()
        && load_order(instance, profile).is_ok_and(|order| stamp::times_stale(&data, &order))
}

/// How to build the tree.
#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Never try a hard link; copy every file.
    pub copy_only: bool,
    /// Build the whole tree again. Without it a run changes only what differs from the last one, when the
    /// manifest of the last run allows it (same layout, same way of building, a record for every file).
    pub full: bool,
}

/// Why staging did not produce a tree.
#[derive(Debug, PartialEq, Eq)]
pub enum StageError {
    /// Refused before anything was written (exit code 2).
    Refused(String),
    /// A step failed; what was started has been removed and the old tree is untouched (exit code 4).
    Failed(String),
}

/// What was built, also stored as the manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// Version of this file's layout.
    pub schema: u32,
    /// The profile staged.
    pub profile: String,
    /// Files in the tree.
    pub files: usize,
    /// Of those, hard links.
    pub linked: usize,
    /// Of those, copies.
    pub copied: usize,
    /// Files that a later Mod replaced.
    pub overridden: usize,
    /// What each file of the tree was when it was built, by lowercased path (schema 2). Only the file on disk has
    /// it: the [`Report`] of a run leaves it empty.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub records: BTreeMap<String, Record>,
    /// Built with `copy_only`.
    #[serde(default)]
    pub copy_only: bool,
    /// The protected globs the tree was built with.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub protect: Vec<String>,
}

/// The result of one staging run.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    /// What was built.
    #[serde(flatten)]
    pub manifest: Manifest,
    /// The folder of the tree.
    pub tree: String,
    /// Mods with files that collide after lowercasing.
    pub collisions: Vec<Collision>,
    /// Things worth knowing, such as a listed Mod without a folder.
    pub findings: Vec<Finding>,
    /// `full` (the whole tree was built) or `incremental` (only what differed was changed).
    pub mode: &'static str,
    /// File operations done: every file for a full build, the links, unlinks and replacements of an
    /// incremental run.
    pub operations: usize,
}

const SCHEMA: u32 = 2;

fn manifest_path(instance: &NvmodInstance, profile: &str) -> PathBuf {
    instance.staging_dir(profile).with_extension("json")
}

/// The manifest of the last staging run of `profile`, when there is a readable one.
#[must_use]
pub fn read_manifest(instance: &NvmodInstance, profile: &str) -> Option<Manifest> {
    let text = fs::read_to_string(manifest_path(instance, profile)).ok()?;
    serde_json::from_str(&text).ok()
}

/// Read the plan: the base `Data` files, then the active Mods from the lowest priority to the highest.
fn plan_of(instance: &NvmodInstance, profile: &str) -> Result<Plan, StageError> {
    plan_without(instance, profile, &[])
}

/// The plan of `profile` with the enabled Mods named in `without` (any case) left out.
fn plan_without(
    instance: &NvmodInstance,
    profile: &str,
    without: &[String],
) -> Result<Plan, StageError> {
    let refuse = |m: String| StageError::Refused(m);
    let list = instance.profile_dir(profile).join("modlist.txt");
    let bytes = nvdata_vfs::limited::read_limited(&list)
        .map_err(|e| refuse(format!("{}: {e}", list.display())))?;
    let modlist = nvmod_mo2::Modlist::parse(&nvdata_text::decode(&bytes));
    let data = find_ci(&instance.config.base, "Data")
        .filter(|p| p.is_dir())
        .ok_or_else(|| {
            refuse(format!(
                "the base copy {} has no Data folder",
                instance.config.base.display()
            ))
        })?;
    // The picks of the Profile (ADR 0054). Without any, the plan below is built exactly as it always was.
    let profile_dir = instance.profile_dir(profile);
    let picks = nvmod_assets::load_picks(&nvbase_files::OsFs, &profile_dir)
        .map_err(|e| refuse(format!("{}: {e}", profile_dir.display())))?;
    let mut inputs = plan::Inputs {
        base: walked(&data),
        ..plan::Inputs::default()
    };
    let mut findings = Vec::new();
    // modlist.txt lists the highest priority first; the Load order is the reverse, and the later Mod wins.
    // A generated Mod (the Toolbox's far view, made for this Load order) wins over every other Mod wherever it
    // sits in the list: its far-view files belong together, and another Mod's file at one of its paths (a texture
    // pack's far-view atlas) would break the rest of it.
    let enabled: Vec<_> = modlist
        .enabled_mods()
        .filter(|entry| !without.iter().any(|w| w.eq_ignore_ascii_case(&entry.name)))
        .collect();
    let (generated, ordinary): (Vec<&nvmod_mo2::ModlistEntry>, Vec<_>) =
        enabled.iter().rev().partition(|entry| {
            nvmod_mo2::metaini::is_generated_mod_dir(&instance.mod_dir(&entry.name))
        });
    for (entry, is_generated) in ordinary
        .into_iter()
        .map(|entry| (entry, false))
        .chain(generated.iter().copied().map(|entry| (entry, true)))
    {
        let dir = instance.mod_dir(&entry.name);
        if dir.is_dir() {
            inputs.mods.push(plan::ModInput {
                name: entry.name.clone(),
                files: walked(&dir),
                generated: is_generated,
                archives: Vec::new(),
            });
        } else {
            findings.push(Finding::new(
                "stage.mod-folder-missing",
                Severity::Warning,
                entry.name.clone(),
                "listed in modlist.txt but has no folder in mods/; it is left out of the Staging tree",
            ));
        }
    }
    // A packed generated Mod keeps its files in an archive, and a loose file beats an archive in the game: the
    // VFS pins a generated Mod's archives above the loose files of everyone else, so that the archive's file is the
    // one the game reads and the loose files at its paths are left out of the tree.
    for entry in &generated {
        let dir = instance.mod_dir(&entry.name);
        let archives = plan::read_archives(&entry.name, &dir, &mut findings);
        if let Some(found) = inputs.mods.iter_mut().find(|m| m.name == entry.name) {
            found.archives = archives;
        }
    }
    // Overwrite, the folder that captures what programs write, sits above every Mod.
    let overwrite = instance.root.join(OVERWRITE_DIR);
    if overwrite.is_dir() {
        inputs.overwrite = Some(walked(&overwrite));
    }
    let rules = nvmod_assets::load_rules(&nvbase_files::OsFs, &instance.root);
    if let Some(why) = rules.problem {
        findings.push(Finding::new(
            "stage.asset-rules-refused",
            Severity::Warning,
            nvmod_assets::RULES_FILE,
            why,
        ));
    }
    let order = nvmod_assets::PickOrder::for_paths(
        &picks,
        &rules.rule_set,
        inputs
            .base
            .iter()
            .chain(inputs.mods.iter().flat_map(|m| &m.files))
            .map(|(relative, _)| relative.as_str()),
    );
    let mut plan = Plan::build(inputs, &order);
    findings.append(&mut plan.findings);
    plan.findings = findings;
    Ok(plan)
}

/// Every file under `dir` as the plan takes it: the path as the folder spells it with `/`, and the full path.
fn walked(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    plan::walk(dir, "", &mut files);
    files
}

/// What [`stage_without`] built.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WithoutReport {
    /// The profile.
    pub profile: String,
    /// The `Data` folder of the tree that was built.
    pub tree: PathBuf,
    /// The Mods that were left out, as `modlist.txt` spells them.
    pub left_out: Vec<String>,
    /// Files in the tree.
    pub files: usize,
    /// The active plugins whose file is in the tree, in Load order: the list a game on this tree loads. A plugin only
    /// a left-out Mod provided is not in it.
    pub plugins: Vec<String>,
}

/// Build the Staging tree of `profile` without the enabled Mods `without` into `dest` (the tree is `dest/data`),
/// for a picture or a test of the profile as it would be without them. The profile, its lists and its own Staging
/// tree are not touched; `dest` is replaced only when the new tree is complete.
///
/// # Errors
/// `Refused` when the profile cannot be read, `without` names a Mod the profile does not enable, or `dest` lies in
/// the Instance's `mods`, `profiles`, `staging`, `overwrite` or `run` folder or in the base copy, or holds the
/// Instance or the base copy; `Failed` when a file cannot be linked or copied (the partial tree is removed and an old
/// tree at `dest` stays).
pub fn stage_without(
    instance: &NvmodInstance,
    profile: &str,
    without: &[String],
    dest: &Path,
    options: Options,
) -> Result<WithoutReport, StageError> {
    let refuse = |m: String| Err(StageError::Refused(m));
    if !instance.profile_dir(profile).is_dir() {
        return refuse(format!("the Instance has no profile `{profile}`"));
    }
    // `a` is `b` or lies inside it, links followed where the path exists.
    let inside = |a: &Path, b: &Path| {
        let b = fs::canonicalize(b).unwrap_or_else(|_| b.to_path_buf());
        let mut probe = a.to_path_buf();
        loop {
            if fs::canonicalize(&probe).unwrap_or_else(|_| probe.clone()) == b {
                return true;
            }
            if !probe.pop() {
                return false;
            }
        }
    };
    let base = &instance.config.base;
    // the Instance's own folders (Mods, profiles, Staging trees, Overwrite, run logs) and the base copy are never the
    // destination; a folder of a tool beside them (raul keeps its own under `.raul`) may be
    let owned = ["mods", "profiles", "staging", OVERWRITE_DIR, "run"];
    if owned.iter().any(|f| inside(dest, &instance.root.join(f))) || inside(dest, base) {
        return refuse(format!(
            "{} is inside the Instance's mods, profiles, Staging trees, Overwrite or base copy; pick another folder",
            dest.display()
        ));
    }
    // The folder is replaced whole: it must not hold the Instance or the base copy.
    if inside(&instance.root, dest) || inside(base, dest) {
        return refuse(format!(
            "{} holds the Instance or its base copy and would be replaced whole; pick an empty or new folder",
            dest.display()
        ));
    }
    let list = instance.profile_dir(profile).join("modlist.txt");
    let bytes =
        read_limited(&list).map_err(|e| StageError::Refused(format!("{}: {e}", list.display())))?;
    let modlist = nvmod_mo2::Modlist::parse(&nvdata_text::decode(&bytes));
    let mut left_out = Vec::new();
    for name in without {
        match modlist
            .enabled_mods()
            .find(|e| e.name.eq_ignore_ascii_case(name))
        {
            Some(entry) => left_out.push(entry.name.clone()),
            None => {
                return refuse(format!(
                    "profile `{profile}` does not enable a Mod `{name}`"
                ));
            }
        }
    }
    // One build at a time writes this `dest`, in this process or another.
    let mut lock_name = dest.file_name().unwrap_or_default().to_os_string();
    lock_name.push(".nvmod-lock");
    let _lock = lock::hold(&dest.with_file_name(lock_name)).map_err(StageError::Failed)?;
    let plan = plan_without(instance, profile, without)?;
    let protect = sweep::protected_globs(instance, profile);
    let order = load_order(instance, profile)?;
    // The new tree is built beside `dest` under a name of its own (never `dest` itself, whatever its extension).
    let mut partial_name = dest.file_name().unwrap_or_default().to_os_string();
    partial_name.push(".nvmod-partial");
    let partial = dest.with_file_name(partial_name);
    let _ = fs::remove_dir_all(&partial);
    let failed = |why: String| {
        let _ = fs::remove_dir_all(&partial);
        StageError::Failed(format!(
            "{why}; rolled back, {} is untouched",
            dest.display()
        ))
    };
    build(&plan, &partial.join("data"), options, &protect).map_err(failed)?;
    let order: Vec<Slot> = order
        .into_iter()
        .filter(|slot| staged_file(&partial.join("data"), &slot.name).is_some())
        .collect();
    stamp::apply(&stamp::plan(&partial.join("data"), &order)).map_err(failed)?;
    swap(&partial, dest).map_err(failed)?;
    Ok(WithoutReport {
        profile: profile.to_owned(),
        tree: dest.join("data"),
        left_out,
        files: plan.files.len(),
        plugins: order
            .into_iter()
            .filter(|s| s.active)
            .map(|s| s.name)
            .collect(),
    })
}

/// Folder of the Instance that holds Overwrite, the highest layer.
pub const OVERWRITE_DIR: &str = "overwrite";

/// Mods of `profile` whose files collide after lowercasing.
///
/// # Errors
/// `Refused` when the profile's `modlist.txt` or the base `Data` folder cannot be read.
pub fn collisions(instance: &NvmodInstance, profile: &str) -> Result<Vec<Collision>, StageError> {
    Ok(plan_of(instance, profile)?.collisions)
}

/// The Doctor's findings about the Staging tree of `profile`.
#[must_use]
pub fn doctor_findings(instance: &NvmodInstance, profile: &str) -> Vec<Finding> {
    let interrupted = incremental::journal_path(instance, profile).is_file();
    let manifest = read_manifest(instance, profile);
    let mut findings = manifest_findings(profile, interrupted, manifest.as_ref());
    if let Ok(changes) = sweep::scan(instance, profile)
        && !changes.is_empty()
    {
        findings.push(unswept_finding(profile, changes.len()));
    }
    findings.extend(collision_findings(
        &collisions(instance, profile).unwrap_or_default(),
    ));
    findings
}

/// What the journal and the manifest of a profile say: a run that stopped half way, no tree, or a tree of copies.
fn manifest_findings(
    profile: &str,
    interrupted: bool,
    manifest: Option<&Manifest>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    if interrupted {
        findings.push(Finding::new(
            "stage.interrupted",
            Severity::Warning,
            profile,
            "a staging run stopped half way, so the Staging tree may be part old and part new; run `nvmod stage`, which puts it right",
        ));
    }
    match manifest {
        None => findings.push(Finding::new(
            "stage.missing",
            Severity::Info,
            profile,
            "no Staging tree has been built for this profile; run `nvmod stage`",
        )),
        Some(m) if m.copied > 0 => findings.push(Finding::new(
            "stage.degraded",
            Severity::Warning,
            profile,
            format!(
                "{} of {} files in the Staging tree are copies, not hard links: it takes more space and does not follow edits of the mods",
                m.copied, m.files
            ),
        )),
        Some(_) => {}
    }
    findings
}

/// The finding for `count` paths of the tree that differ from what was built.
fn unswept_finding(profile: &str, count: usize) -> Finding {
    Finding::new(
        "stage.unswept",
        Severity::Warning,
        profile,
        format!(
            "{count} path(s) of the Staging tree differ from what was built (a program wrote, replaced or removed them); run `nvmod sweep` to take the output into Overwrite and put the Mods' files back"
        ),
    )
}

/// One finding per Mod whose files collide after lowercasing.
fn collision_findings(collisions: &[Collision]) -> Vec<Finding> {
    collisions
        .iter()
        .map(|c| {
            Finding::new(
                "stage.case-collision",
                Severity::Warning,
                c.mod_name.clone(),
                format!(
                    "files differ only in case ({}); the Staging tree keeps `{}`",
                    c.paths.join(", "),
                    c.kept
                ),
            )
        })
        .collect()
}

/// Build the Staging tree of `profile`, replacing the old one only when the new one is complete.
///
/// # Errors
/// `Refused` when the profile or the base `Data` folder cannot be read; `Failed` when a file cannot be linked or
/// copied (the partial tree is removed and the old tree stays).
pub fn stage(
    instance: &NvmodInstance,
    profile: &str,
    options: Options,
) -> Result<Report, StageError> {
    if !instance.profile_dir(profile).is_dir() {
        return Err(StageError::Refused(format!(
            "the Instance has no profile `{profile}`"
        )));
    }
    let failed = |why: String| {
        StageError::Failed(format!(
            "{why}; rolled back, the old Staging tree is untouched"
        ))
    };
    // One build at a time per profile, in this process or another: two builds must never write one partial tree.
    // A build that had to wait finds the finished tree the other one made and uses it (below).
    let before = fs::read(manifest_path(instance, profile)).ok();
    let lock = lock::hold(&lock::staging_lock(instance, profile)).map_err(StageError::Failed)?;
    let options =
        if lock.waited && options.full && fs::read(manifest_path(instance, profile)).ok() != before
        {
            Options {
                full: false,
                ..options
            }
        } else {
            options
        };
    let plan = plan_of(instance, profile)?;
    // A run that was killed half way left a journal: put the tree back first.
    incremental::recover(instance, profile).map_err(|why| {
        StageError::Failed(format!(
            "the last run did not finish and could not be undone: {why}"
        ))
    })?;
    let protect = sweep::protected_globs(instance, profile);
    let old = (!options.full)
        .then(|| {
            incremental::usable(
                instance,
                profile,
                read_manifest(instance, profile),
                options.copy_only,
                &protect,
            )
        })
        .flatten();
    let order = load_order(instance, profile)?;
    let (copied, operations, mode) = match old {
        Some(old) => {
            let applied = incremental::run(instance, profile, &plan, &old, &order, &protect)
                .map_err(failed)?;
            (applied.copied, applied.operations, "incremental")
        }
        None => (
            build_full(instance, profile, &plan, options, &protect, &order).map_err(
                |e| match e {
                    StageError::Failed(why) => failed(why),
                    refused @ StageError::Refused(_) => refused,
                },
            )?,
            plan.files.len(),
            "full",
        ),
    };
    let final_dir = instance.staging_dir(profile);
    let records = plan
        .owners
        .iter()
        .filter_map(|(key, (provider, source))| {
            let from = plan.files.get(key)?;
            Record::of(
                &final_dir.join("data").join(key),
                from,
                provider,
                source,
                !copied.contains(key),
            )
            .map(|record| (key.clone(), record))
        })
        .collect();
    let mut manifest = Manifest {
        schema: SCHEMA,
        profile: profile.to_owned(),
        files: plan.files.len(),
        linked: plan.files.len() - copied.len(),
        copied: copied.len(),
        overridden: plan.overridden,
        records,
        copy_only: options.copy_only,
        protect,
    };
    let text = serde_json::to_string_pretty(&manifest).map_err(|e| failed(e.to_string()))?;
    write_atomic(&manifest_path(instance, profile), &(text + "\n")).map_err(failed)?;
    manifest.records.clear();
    Ok(Report {
        manifest,
        tree: final_dir.join("data").display().to_string(),
        collisions: plan.collisions,
        findings: plan.findings,
        mode,
        operations,
    })
}

/// Build the whole tree beside the old one and swap it in. Returns the keys that are copies.
fn build_full(
    instance: &NvmodInstance,
    profile: &str,
    plan: &Plan,
    options: Options,
    protect: &[String],
    order: &[Slot],
) -> Result<std::collections::BTreeSet<String>, StageError> {
    let final_dir = instance.staging_dir(profile);
    let partial = lock::appended(&final_dir, ".partial");
    let _ = fs::remove_dir_all(&partial);
    let cleanup = |why: String| {
        let _ = fs::remove_dir_all(&partial);
        StageError::Failed(why)
    };
    let copied = build(plan, &partial.join("data"), options, protect).map_err(cleanup)?;
    // The game orders plugins by file time: the new tree gets the times of the Load order, as `sort --apply`
    // gives them, so building the tree again never undoes a sort.
    stamp::apply(&stamp::plan(&partial.join("data"), order)).map_err(cleanup)?;
    swap(&partial, &final_dir).map_err(cleanup)?;
    Ok(copied)
}

/// Write `text` to `path` whole or not at all (through [`nvbase_files::Atomic`]).
fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    nvbase_files::Atomic::new()
        .write(&nvbase_files::OsFs, path, text.as_bytes())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn swap(partial: &Path, final_dir: &Path) -> Result<(), String> {
    let io = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    if final_dir.exists() {
        fs::remove_dir_all(final_dir).map_err(|e| io(final_dir, e))?;
    }
    fs::rename(partial, final_dir).map_err(|e| io(final_dir, e))
}

/// Link or copy every file of the plan into `dest`. Returns the keys that are copies.
fn build(
    plan: &Plan,
    dest: &Path,
    options: Options,
    protect: &[String],
) -> Result<std::collections::BTreeSet<String>, String> {
    let mut copied = std::collections::BTreeSet::new();
    fs::create_dir_all(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    for (key, path) in &plan.files {
        let target = dest.join(key);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let protected = protect.iter().any(|g| glob::selects(g, key));
        // Never a copy onto a target that may be a link of the source (see `nvmod_instance::links`).
        let placed = links::link_or_copy(path, &target, options.copy_only || protected)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if placed == Placed::Copied {
            copied.insert(key.clone());
        }
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scratch::{Scratch, read, scratch};
    use nvdata_testkit::{BsaBuilder, write_file};

    fn names(slots: &[Slot]) -> Vec<(&str, bool)> {
        slots.iter().map(|s| (s.name.as_str(), s.active)).collect()
    }

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    fn manifest(copied: usize, files: usize) -> Manifest {
        Manifest {
            schema: SCHEMA,
            profile: "P".to_owned(),
            files,
            linked: files - copied,
            copied,
            overridden: 0,
            records: BTreeMap::new(),
            copy_only: false,
            protect: Vec::new(),
        }
    }

    fn refusal(result: Result<Report, StageError>) -> String {
        match result {
            Err(StageError::Refused(why)) => why,
            other => panic!("expected a refusal, got {other:?}"),
        }
    }

    fn staged(s: &Scratch) -> Report {
        stage(&s.instance, "Default", Options::default()).expect("stage")
    }

    fn tree(s: &Scratch) -> PathBuf {
        s.instance.staging_dir("Default").join("data")
    }

    // The load order

    #[test]
    fn slots_follow_the_load_order_and_plugins_only_in_the_active_list_come_last() {
        let slots = merge_slots(&strings(&["A.esm", "B.esp"]), &strings(&["B.esp", "C.esp"]));
        assert_eq!(
            names(&slots),
            [("A.esm", false), ("B.esp", true), ("C.esp", true)]
        );
    }

    #[test]
    fn a_plugin_listed_twice_in_another_case_is_one_slot_with_the_first_spelling() {
        let slots = merge_slots(&strings(&["Far.esp", "FAR.ESP"]), &strings(&["far.esp"]));
        assert_eq!(names(&slots), [("Far.esp", true)]);
    }

    #[test]
    fn no_lists_give_no_slots() {
        assert_eq!(merge_slots(&[], &[]), []);
    }

    #[test]
    fn a_profile_with_only_plugins_txt_has_those_plugins_active_in_that_order() {
        let s = scratch();
        fs::remove_file(s.instance.profile_dir("Default").join("loadorder.txt")).expect("remove");
        let slots = read_slots(&s.instance.profile_dir("Default")).expect("slots");
        assert_eq!(names(&slots), [("FalloutNV.esm", true), ("Far.esp", true)]);
    }

    #[test]
    fn a_profile_with_only_loadorder_txt_has_no_active_plugin() {
        let s = scratch();
        fs::remove_file(s.instance.profile_dir("Default").join("plugins.txt")).expect("remove");
        let slots = read_slots(&s.instance.profile_dir("Default")).expect("slots");
        assert_eq!(
            names(&slots),
            [("FalloutNV.esm", false), ("Far.esp", false)]
        );
    }

    #[test]
    fn a_profile_with_both_lists_marks_what_plugins_txt_lists() {
        let s = scratch();
        s.put(
            "profiles/Default/loadorder.txt",
            b"FalloutNV.esm\r\nFar.esp\r\nOther.esp\r\n",
        );
        let slots = read_slots(&s.instance.profile_dir("Default")).expect("slots");
        assert_eq!(
            names(&slots),
            [
                ("FalloutNV.esm", true),
                ("Far.esp", true),
                ("Other.esp", false)
            ]
        );
    }

    #[test]
    fn a_profile_with_neither_list_is_an_error_naming_the_folder() {
        let s = scratch();
        let dir = s.instance.profile_dir("Default");
        fs::remove_file(dir.join("loadorder.txt")).expect("remove");
        fs::remove_file(dir.join("plugins.txt")).expect("remove");
        let why = read_slots(&dir).expect_err("no lists");
        assert!(
            why.contains("neither plugins.txt nor loadorder.txt"),
            "{why}"
        );
        assert!(why.contains(&dir.display().to_string()), "{why}");
    }

    #[test]
    fn a_list_that_cannot_be_read_is_an_error_naming_its_file() {
        let s = scratch();
        let dir = s.instance.profile_dir("Default");
        let big = vec![b'a'; 17 * 1024 * 1024];
        fs::write(dir.join("plugins.txt"), big).expect("write");
        let why = read_slots(&dir).expect_err("too large");
        assert!(why.contains("plugins.txt"), "{why}");
    }

    #[test]
    fn a_profile_without_lists_has_an_empty_load_order_for_the_file_times() {
        let s = scratch();
        let dir = s.instance.profile_dir("Default");
        fs::remove_file(dir.join("loadorder.txt")).expect("remove");
        fs::remove_file(dir.join("plugins.txt")).expect("remove");
        assert_eq!(load_order(&s.instance, "Default"), Ok(Vec::new()));
    }

    #[test]
    fn a_staged_file_is_found_by_its_lowercase_name_or_in_any_case_and_a_folder_is_not_a_file() {
        let s = scratch();
        staged(&s);
        let data = tree(&s);
        assert_eq!(staged_file(&data, "Far.esp"), Some(data.join("far.esp")));
        assert!(staged_file(&data, "missing.esp").is_none());
        assert!(staged_file(&data, "Meshes").is_none(), "a folder");
    }

    #[test]
    fn a_tree_that_does_not_exist_is_not_stale() {
        let s = scratch();
        assert!(!times_stale(&s.instance, "Default"));
    }

    #[test]
    fn a_new_tree_has_the_times_of_the_load_order_and_a_changed_time_makes_it_stale() {
        let s = scratch();
        staged(&s);
        assert!(!times_stale(&s.instance, "Default"));
        let path = tree(&s).join("far.esp");
        let file = fs::OpenOptions::new()
            .write(true)
            .open(&path)
            .expect("open");
        file.set_modified(std::time::SystemTime::now())
            .expect("time");
        assert!(times_stale(&s.instance, "Default"));
    }

    // The findings

    #[test]
    fn a_profile_that_stopped_half_way_is_an_interrupted_warning() {
        let f = manifest_findings("P", true, Some(&manifest(0, 3)));
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("stage.interrupted", Severity::Warning)
        );
        assert_eq!(f[0].subject, "P");
    }

    #[test]
    fn a_profile_with_no_manifest_is_a_missing_info() {
        let f = manifest_findings("P", false, None);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("stage.missing", Severity::Info)
        );
    }

    #[test]
    fn a_tree_with_copies_is_a_degraded_warning_that_counts_them() {
        let f = manifest_findings("P", false, Some(&manifest(2, 5)));
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].severity),
            ("stage.degraded", Severity::Warning)
        );
        assert!(f[0].message.starts_with("2 of 5 files"), "{}", f[0].message);
    }

    #[test]
    fn a_tree_of_links_with_no_journal_has_no_manifest_finding() {
        assert_eq!(manifest_findings("P", false, Some(&manifest(0, 5))), []);
    }

    #[test]
    fn an_interrupted_run_with_no_manifest_is_both_interrupted_and_missing() {
        let codes: Vec<_> = manifest_findings("P", true, None)
            .iter()
            .map(|f| f.code)
            .collect();
        assert_eq!(codes, ["stage.interrupted", "stage.missing"]);
    }

    #[test]
    fn the_unswept_finding_counts_the_paths() {
        let f = unswept_finding("P", 3);
        assert_eq!((f.code, f.severity), ("stage.unswept", Severity::Warning));
        assert!(f.message.starts_with("3 path(s)"), "{}", f.message);
    }

    #[test]
    fn a_collision_finding_names_the_mod_the_paths_and_the_kept_one() {
        let c = Collision {
            mod_name: "Mod".to_owned(),
            paths: strings(&["A.nif", "a.nif"]),
            kept: "A.nif".to_owned(),
        };
        let f = collision_findings(&[c]);
        assert_eq!(f.len(), 1);
        assert_eq!(
            (f[0].code, f[0].subject.as_str()),
            ("stage.case-collision", "Mod")
        );
        assert!(f[0].message.contains("(A.nif, a.nif)") && f[0].message.contains("`A.nif`"));
        assert_eq!(collision_findings(&[]), []);
    }

    #[test]
    fn the_doctor_sees_a_profile_that_was_never_staged_as_missing() {
        let s = scratch();
        let codes: Vec<_> = doctor_findings(&s.instance, "Default")
            .iter()
            .map(|f| f.code)
            .collect();
        assert_eq!(codes, ["stage.missing"]);
    }

    #[test]
    fn the_doctor_has_nothing_to_say_about_a_tree_just_built() {
        let s = scratch();
        staged(&s);
        assert_eq!(doctor_findings(&s.instance, "Default"), []);
    }

    #[test]
    fn the_doctor_reports_a_journal_a_copied_tree_and_what_a_program_changed() {
        let s = scratch();
        stage(
            &s.instance,
            "Default",
            Options {
                copy_only: true,
                full: false,
            },
        )
        .expect("stage");
        write_file(&s.instance.staging_dir("Default"), "data/new.txt", b"x");
        fs::write(incremental::journal_path(&s.instance, "Default"), "{}").expect("journal");
        let mut codes: Vec<_> = doctor_findings(&s.instance, "Default")
            .iter()
            .map(|f| f.code)
            .collect();
        codes.sort_unstable();
        // The journal also makes the sweep refuse, so only the first two are told.
        assert_eq!(codes, ["stage.degraded", "stage.interrupted"]);
    }

    #[test]
    fn the_doctor_reports_paths_a_program_wrote_into_the_tree() {
        let s = scratch();
        staged(&s);
        write_file(&s.instance.staging_dir("Default"), "data/new.txt", b"x");
        let f = doctor_findings(&s.instance, "Default");
        assert_eq!(
            f.iter().map(|f| f.code).collect::<Vec<_>>(),
            ["stage.unswept"]
        );
    }

    #[test]
    fn the_doctor_reports_files_of_one_mod_that_differ_only_in_case() {
        let s = scratch();
        staged(&s);
        if !nvdata_testkit::case_sensitive(&s.instance.root) {
            return;
        }
        s.put("mods/Far/Meshes/rock.nif", b"another");
        let codes: Vec<_> = doctor_findings(&s.instance, "Default")
            .iter()
            .map(|f| f.code)
            .collect();
        assert!(codes.contains(&"stage.case-collision"), "{codes:?}");
    }

    // Building

    #[test]
    fn a_first_build_is_full_and_the_report_counts_files_without_the_records() {
        let s = scratch();
        let report = staged(&s);
        assert_eq!(report.mode, "full");
        assert_eq!(report.operations, report.manifest.files);
        assert_eq!(report.manifest.files, 4, "master, plugin and two meshes");
        assert_eq!(report.manifest.linked + report.manifest.copied, 4);
        assert_eq!(
            report.manifest.overridden, 2,
            "the mod meshes over the base mesh"
        );
        assert_eq!(report.manifest.records, BTreeMap::new());
        assert!(!report.manifest.copy_only);
        assert_eq!(report.tree, tree(&s).display().to_string());
    }

    #[test]
    fn the_manifest_on_disk_keeps_a_record_for_every_file() {
        let s = scratch();
        let report = staged(&s);
        let on_disk = read_manifest(&s.instance, "Default").expect("manifest");
        assert_eq!(on_disk.records.len(), report.manifest.files);
        assert_eq!(on_disk.schema, SCHEMA);
        assert_eq!(on_disk.records["far.esp"].provider, "Far");
        assert_eq!(
            on_disk.records["meshes/pebble.nif"].source.to_lowercase(),
            "meshes/pebble.nif"
        );
    }

    #[test]
    fn the_highest_priority_mod_wins_a_path_and_the_lowest_is_the_base_copy() {
        let s = scratch();
        staged(&s);
        assert_eq!(read(&tree(&s).join("meshes/rock.nif")), b"far rock");
        assert_eq!(read(&tree(&s).join("meshes/pebble.nif")), b"pebble");
    }

    #[test]
    fn a_second_build_is_incremental_and_does_nothing_when_nothing_changed() {
        let s = scratch();
        staged(&s);
        let again = staged(&s);
        assert_eq!((again.mode, again.operations), ("incremental", 0));
    }

    #[test]
    fn full_asks_for_the_whole_tree_again() {
        let s = scratch();
        staged(&s);
        let again = stage(
            &s.instance,
            "Default",
            Options {
                copy_only: false,
                full: true,
            },
        )
        .expect("stage");
        assert_eq!(again.mode, "full");
    }

    #[test]
    fn a_change_of_the_way_of_building_makes_the_next_run_full() {
        let s = scratch();
        staged(&s);
        let again = stage(
            &s.instance,
            "Default",
            Options {
                copy_only: true,
                full: false,
            },
        )
        .expect("stage");
        assert_eq!(again.mode, "full");
        assert_eq!(
            again.manifest.copied, again.manifest.files,
            "every file is a copy"
        );
        assert_eq!(again.manifest.linked, 0);
        assert!(again.manifest.copy_only);
    }

    #[test]
    fn a_path_in_the_protect_file_is_staged_as_a_copy() {
        let s = scratch();
        s.put("profiles/Default/nvmod-protect.txt", b"meshes/pebble.nif\n");
        let report = staged(&s);
        assert_eq!(report.manifest.copied, 1);
        assert_eq!(report.manifest.protect, ["meshes/pebble.nif"]);
    }

    #[test]
    fn a_mod_added_after_the_first_build_shows_up_in_an_incremental_one() {
        let s = scratch();
        staged(&s);
        s.put("mods/Extra/extra.txt", b"extra");
        s.put(
            "profiles/Default/modlist.txt",
            b"+Extra\r\n+Far\r\n+Rocks\r\n",
        );
        let again = staged(&s);
        assert_eq!((again.mode, again.operations), ("incremental", 1));
        assert_eq!(read(&tree(&s).join("extra.txt")), b"extra");
    }

    #[test]
    fn a_profile_that_does_not_exist_is_refused_before_anything_is_written() {
        let s = scratch();
        let why = refusal(stage(&s.instance, "Nope", Options::default()));
        assert!(why.contains("no profile `Nope`"), "{why}");
        assert!(!s.instance.staging_dir("Nope").exists());
    }

    #[test]
    fn a_profile_without_a_modlist_is_refused() {
        let s = scratch();
        fs::remove_file(s.instance.profile_dir("Default").join("modlist.txt")).expect("remove");
        let why = refusal(stage(&s.instance, "Default", Options::default()));
        assert!(why.contains("modlist.txt"), "{why}");
    }

    #[test]
    fn a_base_copy_without_a_data_folder_is_refused() {
        let s = scratch();
        fs::remove_dir_all(s.instance.config.base.join("Data")).expect("remove");
        let why = refusal(stage(&s.instance, "Default", Options::default()));
        assert!(why.contains("has no Data folder"), "{why}");
    }

    #[test]
    fn a_listed_mod_without_a_folder_is_a_finding_and_is_left_out() {
        let s = scratch();
        s.put(
            "profiles/Default/modlist.txt",
            b"+Ghost\r\n+Far\r\n+Rocks\r\n",
        );
        let report = staged(&s);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].code, "stage.mod-folder-missing");
        assert_eq!(report.findings[0].subject, "Ghost");
    }

    #[test]
    fn a_disabled_mod_is_not_in_the_tree() {
        let s = scratch();
        s.put("profiles/Default/modlist.txt", b"-Far\r\n+Rocks\r\n");
        staged(&s);
        assert!(!tree(&s).join("far.esp").exists());
        assert_eq!(read(&tree(&s).join("meshes/rock.nif")), b"rocks rock");
    }

    #[test]
    fn the_overwrite_folder_sits_above_every_mod() {
        let s = scratch();
        s.put("overwrite/meshes/rock.nif", b"overwrite rock");
        staged(&s);
        assert_eq!(read(&tree(&s).join("meshes/rock.nif")), b"overwrite rock");
    }

    #[test]
    fn collisions_lists_the_mods_whose_files_differ_only_in_case() {
        let s = scratch();
        if !nvdata_testkit::case_sensitive(&s.instance.root) {
            assert_eq!(collisions(&s.instance, "Default").expect("plan"), []);
            return;
        }
        s.put("mods/Far/Meshes/rock.nif", b"another");
        let found = collisions(&s.instance, "Default").expect("plan");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].mod_name, "Far");
    }

    #[test]
    fn collisions_of_a_profile_that_cannot_be_read_is_a_refusal() {
        let s = scratch();
        fs::remove_file(s.instance.profile_dir("Default").join("modlist.txt")).expect("remove");
        assert!(matches!(
            collisions(&s.instance, "Default"),
            Err(StageError::Refused(_))
        ));
    }

    #[test]
    fn a_generated_mod_wins_over_a_mod_listed_above_it_and_an_ordinary_mod_loses_its_place() {
        let s = scratch();
        s.put("mods/Gen/meshes/rock.nif", b"generated rock");
        s.put(
            "mods/Gen/meta.ini",
            b"[raulGeneratedLod]\r\ngenerated=true\r\nprofile=Default\r\n",
        );
        // `Far` is listed above `Gen`, so it would win; a generated mod wins wherever it is listed.
        s.put(
            "profiles/Default/modlist.txt",
            b"+Far\r\n+Gen\r\n+Rocks\r\n",
        );
        staged(&s);
        assert_eq!(read(&tree(&s).join("meshes/rock.nif")), b"generated rock");
    }

    #[test]
    fn a_packed_generated_mod_makes_loose_files_at_its_archive_paths_give_way() {
        let s = scratch();
        let bsa = BsaBuilder::new().file("meshes/pebble.nif", 4).bytes();
        s.put("mods/Gen/Gen.bsa", &bsa);
        s.put(
            "mods/Gen/meta.ini",
            b"[raulGeneratedLod]\r\ngenerated=true\r\nprofile=Default\r\n",
        );
        s.put(
            "profiles/Default/modlist.txt",
            b"+Gen\r\n+Far\r\n+Rocks\r\n",
        );
        staged(&s);
        assert!(
            !tree(&s).join("meshes/pebble.nif").exists(),
            "the archive's file is the one the game reads"
        );
        assert_eq!(read(&tree(&s).join("meshes/rock.nif")), b"far rock");
    }

    #[test]
    fn a_failed_build_leaves_the_old_tree_and_no_partial_one() {
        let s = scratch();
        staged(&s);
        // A file of the plan that vanishes between the plan and the build cannot be simulated; a source that is
        // a broken link is skipped by the walk. What can fail here is the manifest: a folder in its place.
        let manifest = s.instance.staging_dir("Default").with_extension("json");
        fs::remove_file(&manifest).expect("remove");
        fs::create_dir(&manifest).expect("a folder where the manifest goes");
        let result = stage(&s.instance, "Default", Options::default());
        assert!(matches!(result, Err(StageError::Failed(_))), "{result:?}");
        assert!(tree(&s).join("far.esp").is_file(), "the old tree stays");
        assert!(!lock::appended(&s.instance.staging_dir("Default"), ".partial").exists());
    }

    // Building without some mods

    #[test]
    fn a_tree_without_a_mod_has_the_next_providers_files_and_not_its_plugin() {
        let s = scratch();
        let dest = s.dir.path().join("pictures/without-far");
        let report = stage_without(
            &s.instance,
            "Default",
            &strings(&["far"]),
            &dest,
            Options::default(),
        )
        .expect("stage without");
        assert_eq!(report.left_out, ["Far"], "named as modlist.txt spells it");
        assert_eq!(report.tree, dest.join("data"));
        assert_eq!(report.files, 3);
        assert_eq!(read(&dest.join("data/meshes/rock.nif")), b"rocks rock");
        assert!(!dest.join("data/far.esp").exists());
        assert_eq!(report.plugins, ["FalloutNV.esm"]);
    }

    #[test]
    fn a_tree_without_nothing_has_the_whole_profile_and_its_active_plugins() {
        let s = scratch();
        let dest = s.dir.path().join("all");
        let report =
            stage_without(&s.instance, "Default", &[], &dest, Options::default()).expect("build");
        assert_eq!(report.plugins, ["FalloutNV.esm", "Far.esp"]);
        assert_eq!(read(&dest.join("data/meshes/rock.nif")), b"far rock");
    }

    #[test]
    fn building_without_a_mod_leaves_the_profiles_own_tree_and_lists_as_they_are() {
        let s = scratch();
        staged(&s);
        let before = read(&tree(&s).join("meshes/rock.nif"));
        let list = read(&s.instance.profile_dir("Default").join("modlist.txt"));
        stage_without(
            &s.instance,
            "Default",
            &strings(&["Far"]),
            &s.dir.path().join("elsewhere"),
            Options::default(),
        )
        .expect("build");
        assert_eq!(read(&tree(&s).join("meshes/rock.nif")), before);
        assert_eq!(
            read(&s.instance.profile_dir("Default").join("modlist.txt")),
            list
        );
        assert!(tree(&s).join("far.esp").is_file());
    }

    fn without_refusal(s: &Scratch, without: &[&str], dest: &Path) -> String {
        refusal(
            stage_without(
                &s.instance,
                "Default",
                &strings(without),
                dest,
                Options::default(),
            )
            .map(|_| unreachable!("a refusal was expected")),
        )
    }

    #[test]
    fn building_without_a_mod_the_profile_does_not_enable_is_refused_naming_it() {
        let s = scratch();
        let why = without_refusal(&s, &["Nope"], &s.dir.path().join("x"));
        assert!(why.contains("does not enable a Mod `Nope`"), "{why}");
        assert!(!s.dir.path().join("x").exists());
    }

    #[test]
    fn building_without_a_mod_the_profile_has_disabled_is_refused() {
        let s = scratch();
        s.put("profiles/Default/modlist.txt", b"-Far\r\n+Rocks\r\n");
        let why = without_refusal(&s, &["Far"], &s.dir.path().join("x"));
        assert!(why.contains("does not enable"), "{why}");
    }

    #[test]
    fn building_without_in_a_profile_that_does_not_exist_is_refused() {
        let s = scratch();
        let result = stage_without(
            &s.instance,
            "Nope",
            &[],
            &s.dir.path().join("x"),
            Options::default(),
        );
        assert!(matches!(result, Err(StageError::Refused(w)) if w.contains("no profile `Nope`")));
    }

    #[test]
    fn a_destination_inside_a_folder_of_the_instance_is_refused() {
        let s = scratch();
        let own = s.instance.staging_dir("Default");
        for (dest, word) in [
            (own.clone(), "Staging trees"),
            (own.join("data"), "Staging trees"),
            (s.instance.profile_dir("Default"), "profiles"),
            (s.instance.root.join("overwrite/x"), "Overwrite"),
            (s.instance.root.join("mods/Rocks/x"), "mods"),
            (s.instance.root.join("run/x"), "mods"),
            (s.instance.config.base.join("Data/x"), "base copy"),
        ] {
            let why = without_refusal(&s, &["Far"], &dest);
            assert!(why.contains(word), "{}: {why}", dest.display());
        }
    }

    #[test]
    fn a_destination_that_holds_the_instance_or_its_base_copy_is_refused() {
        let s = scratch();
        for dest in [
            s.dir.path().to_path_buf(),
            s.instance.root.clone(),
            s.instance.config.base.clone(),
        ] {
            let why = without_refusal(&s, &["Far"], &dest);
            assert!(
                why.contains("would be replaced whole") || why.contains("base copy"),
                "{why}"
            );
        }
        assert!(
            s.instance.root.join("mods/Far/Far.esp").is_file(),
            "nothing removed"
        );
    }

    #[test]
    fn a_second_build_into_one_destination_replaces_the_tree_whole() {
        let s = scratch();
        let dest = s.dir.path().join("again");
        stage_without(&s.instance, "Default", &[], &dest, Options::default()).expect("first");
        assert!(dest.join("data/far.esp").is_file());
        stage_without(
            &s.instance,
            "Default",
            &strings(&["Far"]),
            &dest,
            Options::default(),
        )
        .expect("second");
        assert!(
            !dest.join("data/far.esp").exists(),
            "no file of the last tree is left"
        );
        assert!(!s.dir.path().join("again.nvmod-partial").exists());
    }

    #[test]
    fn a_destination_named_like_a_partial_tree_is_built_like_any_other() {
        let s = scratch();
        let dest = s.dir.path().join("trees.partial");
        stage_without(&s.instance, "Default", &[], &dest, Options::default()).expect("first");
        let report = stage_without(
            &s.instance,
            "Default",
            &strings(&["Far"]),
            &dest,
            Options::default(),
        )
        .expect("second");
        assert_eq!(read(&report.tree.join("meshes/rock.nif")), b"rocks rock");
    }

    #[test]
    fn a_build_without_a_mod_that_cannot_swap_in_its_tree_is_rolled_back() {
        let s = scratch();
        let dest = s.dir.path().join("blocked");
        // A file where the destination folder's parent must be: the swap cannot rename the new tree into place.
        fs::write(s.dir.path().join("occupied"), b"file").expect("file");
        let result = stage_without(
            &s.instance,
            "Default",
            &[],
            &s.dir.path().join("occupied/under"),
            Options::default(),
        );
        assert!(matches!(result, Err(StageError::Failed(_))), "{result:?}");
        assert!(!dest.exists());
    }
}
