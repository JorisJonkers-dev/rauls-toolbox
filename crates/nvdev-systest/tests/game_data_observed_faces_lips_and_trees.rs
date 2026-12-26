// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3: observations of the files of faces, lips and trees in the player's own archives and folders, read as
//! data (rung 2 of the source ladder, `docs/research-method.md`). They serve the requests `face-file-layouts`,
//! `lip-length-and-duration`, `lip-record-size` and `tree-file-layout` under `specs/observations/`.
//!
//! Joins `nvdata-bsa`, `nvdata-face` and `nvdata-tree`: only the archives of the game hold enough of these files. What is
//! done with a file is in `observed_counting/faces_lips_trees_files.rs`, and what is counted in
//! `observed_counting/faces_lips_trees.rs`; no name of a file and none of its bytes leaves the process.

use std::collections::BTreeMap;

use nvdata_testkit::game_data::{self, Findings, par_map};

#[path = "observed_counting/faces_lips_trees.rs"]
mod counting;
#[path = "observed_counting/faces_lips_trees_files.rs"]
mod files;

use counting::{Lips, Table};
use files::FLOOR_ARCHIVES;

#[test]
fn game_data_observed_faces_and_trees_have_the_layout_of_the_public_pages() {
    let name = "game_data_observed_faces_and_trees_have_the_layout_of_the_public_pages";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = roots.found(&["bsa", "egm", "egt", "tri", "ctl", "spt"]);
    let mut findings = Findings::new();
    for part in par_map(&found.files, files::faces_and_trees) {
        findings.merge(part);
    }
    if let Some(any) = found.files.first() {
        files::expected_of_faces_and_trees(&mut findings, any);
        files::enough_of_fallout3(&mut findings, roots.fallout3.is_some(), any);
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}

/// Nothing public describes these files, so nothing here can be refuted: the test fails when it finds none, and when it
/// cannot open one.
#[test]
fn game_data_observed_lips_say_how_long_they_are_and_how_large_a_record_is() {
    let name = "game_data_observed_lips_say_how_long_they_are_and_how_large_a_record_is";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = roots.found(&["bsa"]);
    let mut findings = Findings::new();
    let mut of_root: BTreeMap<_, Vec<Lips>> = BTreeMap::new();
    for (source, (part, lips)) in found.files.iter().zip(par_map(&found.files, files::lips)) {
        findings.merge(part);
        of_root.entry(source.root).or_default().extend(lips);
    }
    for (root, all) in &of_root {
        let mut table = Table::new();
        counting::summary(all, &mut table);
        for (key, count) in table {
            findings.count(&format!("{}.{key}", root.label()), count);
        }
    }
    if let Some(any) = found.files.first() {
        if findings.counted("game.lip.files") == 0 {
            findings.fail("observed.no_file_read", any, "lip");
        }
        files::enough_of_fallout3(&mut findings, roots.fallout3.is_some(), any);
    }
    findings.finish(name, &roots, FLOOR_ARCHIVES);
}
