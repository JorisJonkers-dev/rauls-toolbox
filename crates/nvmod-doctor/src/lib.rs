// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-doctor
//! The read-only NVSE doctor (milestone M1). It answers, without running anything and without writing anything:
//! which plugins of the script extender (xNVSE, or FOSE for Fallout 3) does this profile's merged view contain, which file wins, what does each one declare, and
//! what is wrong around them (game executable, files of the extender, launch target, `meta.ini` ids, profile lists).
//!
//! Facts the checks rest on that nobody has verified yet are listed in `docs/DECISIONS.md` ("Unverified
//! assumptions"); the constants below name them.
#![forbid(unsafe_code)]

mod base;
mod builtin;
mod engine_signs;
mod game;
mod order;
mod other_game;
mod our_engine;
mod plugins;
mod profile;
mod readiness;
mod refused;
mod report;
mod ttw_ini;

#[cfg(test)]
mod testing;

pub use base::{BaseExe, BaseReport, BaseSummary, check_base, check_instance};
pub use builtin::{CapabilitiesStatus, CapabilitiesUse, ExtenderCoverage, NvRsReport};
pub use our_engine::{OurEngineReport, Standing};
pub use readiness::{CategoryReadiness, CommandReadiness, DataOnly, Readiness};
pub use report::{ExeReport, GameReport, PluginReport, Report, Summary};
pub use ttw_ini::{TTW_MASTER, TTW_SETTINGS, TtwSetting};

use nvmod_catalog::Catalog;
use nvmod_core::{Finding, Game};
use nvmod_mo2::{Mo2Instance, Mo2Profile};
use std::path::Path;

/// The name under which files of the overwrite folder are indexed.
pub const OVERWRITE: &str = "<overwrite>";
/// The version of the report's JSON layout.
pub const SCHEMA_VERSION: u32 = 1;

/// What the player's catalogue overlay needs to say: files and entries that were ignored, and (for `dlls` present)
/// entries that are the player's own, not the shipped catalogue's.
pub(crate) fn overlay_findings(catalog: &Catalog, dlls: &[String]) -> Vec<Finding> {
    let mut found: Vec<Finding> = catalog
        .notes
        .iter()
        .map(|n| {
            Finding::new(
                n.code,
                nvmod_core::Severity::Warning,
                n.subject.clone(),
                n.message.clone(),
            )
        })
        .collect();
    for dll in dlls {
        if let Some(p) = catalog.by_dll(dll).filter(|p| !p.source.is_shipped()) {
            found.push(Finding::new(
                "catalog.user-entry",
                nvmod_core::Severity::Info,
                dll.clone(),
                format!(
                    "recognised from your own catalogue overlay (source = {}), id {}",
                    p.source.label(),
                    p.id
                ),
            ));
        }
    }
    found
}

/// Run every check. The catalogue is of New Vegas, so for another game none is used.
#[must_use]
pub fn run(
    instance: &Mo2Instance,
    profile: &Mo2Profile,
    game_dir: Option<&Path>,
    catalog: &Catalog,
) -> Report {
    let mut findings: Vec<Finding> = Vec::new();
    let none = Catalog::empty();
    let game_dir = game_dir.or(instance.game_path.as_deref());
    let of = game::game_of(instance, game_dir);
    let known = of.game == Game::NewVegas;
    let catalog = if known { catalog } else { &none };
    let game = game::check(game_dir, of, &mut findings);
    findings.extend(profile::check(
        instance,
        profile,
        catalog,
        &profile::MO2,
        |_| true,
    ));
    let plugins = plugins::check(
        &plugins::mo2_view(instance, profile, of),
        &plugins::Around {
            game: of,
            base: None,
            say_unknown: known,
            told_elsewhere: &|_| false,
        },
        catalog,
        &mut findings,
    );
    let enabled: Vec<_> = profile.modlist.enabled_mods().collect();
    findings.extend(refused::check(
        enabled
            .iter()
            .rev()
            .map(|entry| (entry.name.as_str(), instance.mod_dir(&entry.name))),
    ));
    findings.extend(other_game::check(
        enabled
            .iter()
            .map(|entry| (entry.name.as_str(), instance.mod_dir(&entry.name))),
        of.game,
        profile.plugins.as_deref().unwrap_or_default(),
    ));
    let by_itself = game_dir.is_some_and(|dir| nvmod_instance::patched_by(of, dir).is_some());
    findings.extend(game::launch_target(instance, &game, by_itself));
    let dlls: Vec<String> = plugins.iter().map(|p| p.dll.clone()).collect();
    findings.extend(overlay_findings(catalog, &dlls));
    let summary = Summary::of(&findings, &plugins);
    Report {
        schema_version: SCHEMA_VERSION,
        instance: instance.root.display().to_string(),
        profile: profile.name.clone(),
        game,
        plugins,
        findings,
        summary,
    }
}
