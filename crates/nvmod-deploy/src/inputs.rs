// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-stage
//! Reading what a Staging tree is made of: the base copy, the Mods of the Profile, its picks and the Overwrite folder.

use crate::plan::{self, Plan};
use crate::{OVERWRITE_DIR, StageError};
use nvdata_vfs::Vfs;
use nvmod_core::{Finding, Severity};
use nvmod_instance::{NvmodInstance, find_ci};
use std::path::{Path, PathBuf};

/// Read the plan: the base `Data` files, then the active Mods from the lowest priority to the highest.
pub(crate) fn plan_of(instance: &NvmodInstance, profile: &str) -> Result<Plan, StageError> {
    plan_without(instance, profile, &[])
}

/// The plan of `profile` with the enabled Mods named in `without` (any case) left out.
pub(crate) fn plan_without(
    instance: &NvmodInstance,
    profile: &str,
    without: &[String],
) -> Result<Plan, StageError> {
    let (inputs, order, mut findings) = read(instance, profile, without)?;
    let mut plan = Plan::build(inputs, &order);
    findings.append(&mut plan.findings);
    plan.findings = findings;
    Ok(plan)
}

/// The merged view of `profile` that its Staging tree is built from: every copy of every file, the strongest one last.
/// The base copy is in it as [`crate::BASE_SOURCE`] and the Overwrite folder as [`crate::OVERWRITE_SOURCE`].
///
/// # Errors
/// `Refused` when the profile's `modlist.txt`, its picks or the base `Data` folder cannot be read.
pub fn merged_view(instance: &NvmodInstance, profile: &str) -> Result<Vfs, StageError> {
    let (inputs, order, _) = read(instance, profile, &[])?;
    Ok(Plan::vfs_of(inputs, &order))
}

/// What the plan of `profile` is made of, the order its picks give, and what reading it found.
fn read(
    instance: &NvmodInstance,
    profile: &str,
    without: &[String],
) -> Result<(plan::Inputs, nvmod_assets::PickOrder, Vec<Finding>), StageError> {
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
    let picks = nvmod_instance::picks::load_picks(&nvbase_files::OsFs, &profile_dir)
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
    let rules = nvmod_instance::picks::load_rules(&nvbase_files::OsFs, &instance.root);
    if let Some(why) = rules.problem {
        findings.push(Finding::new(
            "stage.asset-rules-refused",
            Severity::Warning,
            nvmod_instance::picks::RULES_FILE,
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
    Ok((inputs, order, findings))
}

/// Every file under `dir` as the plan takes it: the path as the folder spells it with `/`, and the full path.
fn walked(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    plan::walk(dir, "", &mut files);
    files
}
