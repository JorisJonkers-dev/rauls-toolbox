// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `nvdata-esm` and `nvdata-resolve` (`docs/testing.md`, "The game-data lane").
//!
//! No lower level can show this: a unit test of either crate has no plugin whose masters are the real game's.
//! For the plugins found under each root a load order is built (masters first, then by name; the mods root is
//! given the game's plugins in front of its own, as an install has them) and `nvdata-resolve` must build a
//! `MasterMap` for every plugin whose header reads. Only counts and error kinds are printed.

use std::collections::BTreeSet;
use std::fs::File;
use std::sync::OnceLock;
use std::time::Instant;

use nvdata_esm::{Encoding, Rules, read_header_from};
use nvdata_resolve::{Error, LoadOrder, MasterMap, PluginKey};
use nvdata_testkit::game_data::{self, Findings, Found, RootKind, Roots, Source, guarded};

/// Floor: the fewest plugins of the game root that must have a master map. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;

fn plugins(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["esm", "esp"]))
}

fn resolve_error(error: &Error) -> &'static str {
    match error {
        Error::EmptyPluginName { .. } => "empty_plugin_name",
        Error::DuplicatePlugin { .. } => "duplicate_plugin",
        Error::TooManyPlugins { .. } => "too_many_plugins",
        Error::TooManyMasters { .. } => "too_many_masters",
        Error::UnknownPlugin { .. } => "unknown_plugin",
        Error::MissingMaster { .. } => "missing_master",
        _ => "other",
    }
}

/// The plugins of the roots that go in the load order of `kind`, masters first and then by name, each name once.
fn names_for(found: &Found, kind: RootKind) -> Vec<(String, bool)> {
    let mut seen = BTreeSet::new();
    let mut names = Vec::new();
    let wanted =
        |root: RootKind| root == kind || (kind == RootKind::Mods && root == RootKind::Game);
    for file in found.files.iter().filter(|file| wanted(file.root)) {
        let name = file.name();
        if seen.insert(name.to_lowercase()) {
            let master = file.extension() == "esm";
            names.push((name, master));
        }
    }
    names.sort_by_key(|(name, master)| (!master, name.to_lowercase()));
    names
}

fn map_masters(findings: &mut Findings, source: &Source, order: &LoadOrder) {
    let Ok(file) = File::open(&source.path) else {
        findings.fail("resolve.master_map.io", source, "");
        return;
    };
    let length = file.metadata().map_or(0, |meta| meta.len());
    let Ok(header) = read_header_from(file, length, Rules::TOLERANT) else {
        // The plugin reader's test counts a header that does not read.
        findings.count("skipped.master_map.header_not_read", 1);
        return;
    };
    let masters = header.master_names(Encoding::Windows1252);
    let Ok(key) = PluginKey::new(&source.name()) else {
        findings.fail("resolve.plugin_key.empty_plugin_name", source, "");
        return;
    };
    let started = Instant::now();
    let map = MasterMap::new(order, &key, &masters);
    findings.time("resolve.master_map", source, started.elapsed(), length);
    match map {
        Ok(map) => {
            findings.count("master_maps.built", 1);
            findings.count("masters.mapped", map.master_count() as u64);
        }
        Err(error) => findings.fail(
            &format!("resolve.master_map.{}", resolve_error(&error)),
            source,
            "",
        ),
    }
}

#[test]
fn game_data_a_master_map_is_built_for_every_plugin_of_a_load_order_of_the_plugins_present() {
    let name =
        "game_data_a_master_map_is_built_for_every_plugin_of_a_load_order_of_the_plugins_present";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    for (kind, folder) in roots.all() {
        let names = names_for(found, kind);
        let any = Source {
            root: kind,
            path: folder.to_path_buf(),
        };
        let order = LoadOrder::from_names(names.iter().map(|(name, _)| name));
        let order = match order {
            Ok(order) => order,
            Err(error) => {
                findings.fail(
                    &format!("resolve.load_order.{}", resolve_error(&error)),
                    &any,
                    "",
                );
                continue;
            }
        };
        findings.count(
            &format!("load_order.plugins.{}", kind.label()),
            order.len() as u64,
        );
        for file in found.files.iter().filter(|file| file.root == kind) {
            findings.checked(kind);
            guarded(&mut findings, "resolve.master_map", file, |findings| {
                map_masters(findings, file, &order);
            });
        }
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
