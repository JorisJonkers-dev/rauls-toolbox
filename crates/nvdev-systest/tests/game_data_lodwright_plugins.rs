// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `lodwright-core` and the game's plugins (`docs/testing.md`, "The game-data lane").
//!
//! `lodwright_core::plugin::read_with` reads every `.esm` and `.esp` under the roots, keeping land layers and
//! placed references; then the plugins of the game root and the Fallout 3 root are put in load order (each master
//! before the plugins that name it) and every worldspace is assembled with `WorldIndex`. It sits with the other lane
//! tests that cross families (`lodwright-core` has no dependency on the test kit of the lane). Only counts and error
//! kinds are printed.

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use lodwright_core::Error;
use lodwright_core::plugin::{self, Plugin, ReadOptions};
use lodwright_core::worldspace::{Inheritance, WorldIndex};
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest plugins of the game root the lane must read. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;
/// A plugin larger than this is read with no other big one at the same time.
const BIG_PLUGIN_BYTES: u64 = 64 * 1024 * 1024;
static BIG_ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn plugins(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["esm", "esp"]))
}

fn error_kind(error: &Error) -> &'static str {
    match error {
        Error::Truncated { .. } => "truncated",
        Error::Malformed(_) => "malformed",
        Error::Decompress => "decompress",
        Error::MissingMaster(_) => "missing_master",
        Error::VhgtLength { .. } | Error::VhgtOffset => "vhgt",
        Error::SubrecordLength { .. } => "subrecord_length",
        _ => "other",
    }
}

fn read_one(findings: &mut Findings, source: &Source) {
    findings.checked(source.root);
    if is_empty_file(findings, "lodwright_plugin", source) {
        return;
    }
    let Ok(bytes) = std::fs::read(&source.path) else {
        findings.fail("lodwright_plugin.io", source, "");
        return;
    };
    let options = ReadOptions {
        land_layers: true,
        objects: true,
    };
    let started = Instant::now();
    let result = plugin::read_with(&bytes, options);
    findings.time(
        "lodwright_plugin.read",
        source,
        started.elapsed(),
        bytes.len() as u64,
    );
    match result {
        Ok(plugin) => {
            findings.count("plugins.read", 1);
            findings.count("masters", plugin.masters.len() as u64);
            findings.count("worlds", plugin.worlds.len() as u64);
            findings.count(
                "land_cells",
                plugin.worlds.iter().map(|w| w.cells.len() as u64).sum(),
            );
            findings.count(
                "placed_refs",
                plugin.worlds.iter().map(|w| w.refs.len() as u64).sum(),
            );
            findings.count("land_textures", plugin.land_textures.len() as u64);
            findings.count("texture_sets", plugin.texture_sets.len() as u64);
            findings.count("base_objects", plugin.objects.len() as u64);
            findings.count("lights", plugin.lights.len() as u64);
            // The same bytes, read for heights only, name the same masters and worlds.
            match plugin::read(&bytes) {
                Ok(light) if light.masters == plugin.masters => {
                    findings.count("agree.options.masters", 1);
                    if light.worlds.len() == plugin.worlds.len() {
                        findings.count("agree.options.worlds", 1);
                    } else {
                        findings.fail("disagree.options.worlds", source, "");
                    }
                }
                Ok(_) => findings.fail("disagree.options.masters", source, ""),
                Err(error) => findings.fail(
                    &format!("lodwright_plugin.read_heights.{}", error_kind(&error)),
                    source,
                    "",
                ),
            }
        }
        Err(error) => findings.fail(
            &format!("lodwright_plugin.read.{}", error_kind(&error)),
            source,
            "",
        ),
    }
}

fn read_checks(source: &Source) -> Findings {
    let mut findings = Findings::new();
    guarded(&mut findings, "lodwright_plugin", source, |findings| {
        if source.len() > BIG_PLUGIN_BYTES {
            let _turn = BIG_ONE_AT_A_TIME
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            read_one(findings, source);
        } else {
            read_one(findings, source);
        }
    });
    findings
}

/// The plugins of `kind` read for heights, each master before the plugins that name it.
fn load_order(findings: &mut Findings, found: &Found, kind: RootKind) -> Vec<(String, Plugin)> {
    let mut pending: Vec<(String, Plugin)> = Vec::new();
    for source in found.files.iter().filter(|file| file.root == kind) {
        if let Ok(bytes) = std::fs::read(&source.path)
            && let Ok(plugin) = plugin::read(&bytes)
        {
            pending.push((source.name(), plugin));
        }
    }
    pending.sort_by_key(|(name, _)| name.to_lowercase());
    let mut ordered: Vec<(String, Plugin)> = Vec::new();
    while !pending.is_empty() {
        let placed: Vec<String> = ordered.iter().map(|(n, _)| n.to_lowercase()).collect();
        let at = pending.iter().position(|(_, plugin)| {
            plugin.masters.iter().all(|master| {
                placed.contains(&master.to_lowercase())
                    || !pending.iter().any(|(n, _)| n.eq_ignore_ascii_case(master))
            })
        });
        let Some(at) = at else {
            findings.count("load_order.cycle_among_masters", pending.len() as u64);
            break;
        };
        ordered.push(pending.remove(at));
    }
    ordered
}

fn assemble(findings: &mut Findings, found: &Found, kind: RootKind, folder: &std::path::Path) {
    let any = Source {
        root: kind,
        path: folder.to_path_buf(),
    };
    let order = load_order(findings, found, kind);
    findings.count(
        &format!("load_order.plugins.{}", kind.label()),
        order.len() as u64,
    );
    let started = Instant::now();
    let index = match WorldIndex::new(&order) {
        Ok(index) => index,
        Err(error) => {
            findings.fail(
                &format!("lodwright_worlds.index.{}", error_kind(&error)),
                &any,
                "",
            );
            return;
        }
    };
    findings.time(
        "lodwright_worlds.index",
        &any,
        started.elapsed(),
        order.len() as u64,
    );
    let mut cells_by_world: BTreeMap<u32, usize> = BTreeMap::new();
    for (id, _) in index.worlds() {
        let started = Instant::now();
        match index.build(&order, id, Inheritance::FlaggedDefaults) {
            Some(world) => {
                findings.time(
                    "lodwright_worlds.build",
                    &any,
                    started.elapsed(),
                    world.cell_count() as u64,
                );
                findings.count("worlds.built", 1);
                findings.count("worlds.cells", world.cell_count() as u64);
                cells_by_world.insert(id, world.cell_count());
                // The seam error of a world with terrain is finite; a NaN would mean a height was read wrongly.
                if world.cell_count() > 0 && !world.max_seam_error().is_finite() {
                    findings.fail("lodwright_worlds.seam_error_not_finite", &any, "");
                }
            }
            None => findings.fail("lodwright_worlds.build.no_world", &any, ""),
        }
    }
    findings.count(
        "worlds.with_terrain",
        cells_by_world.values().filter(|c| **c > 0).count() as u64,
    );
}

#[test]
fn game_data_plugins_read_with_the_lodwright_reader_and_their_worldspaces_assemble() {
    let name = "game_data_plugins_read_with_the_lodwright_reader_and_their_worldspaces_assemble";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    for part in par_map(&found.files, read_checks) {
        findings.merge(part);
    }
    for (kind, folder) in roots.all() {
        // The mods root holds the game's plugins again, so its worlds are the game's.
        if kind != RootKind::Mods {
            assemble(&mut findings, found, kind, folder);
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
