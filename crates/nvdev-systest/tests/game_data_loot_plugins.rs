// SPDX-License-Identifier: GPL-3.0-only
//! Test level T3, joining `loot-core` and the game's plugins (`docs/testing.md`, "The game-data lane").
//!
//! For every `.esm` and `.esp` under the roots, `loot_core::plugin_header::read_header_from` (from a file) and
//! `parse_header` (from bytes) must give the same header, and its master list must be the one `nvdata-esm` reads.
//! Then the plugins of each root are sorted with `loot_core::sort::sort`, with no metadata and no overlaps: the
//! result must hold every plugin once, put each master before the plugins that name it, and be unique. Only counts
//! and error kinds are printed.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::sync::OnceLock;
use std::time::Instant;

use loot_core::plugin_header::{self, PluginHeader};
use loot_core::sort::{self, GraphError, NoOverlaps, PluginInput};
use nvdata_esm::{Encoding, Rules, read_header_from};
use nvdata_testkit::game_data::{
    self, Findings, Found, RootKind, Roots, Source, guarded, is_empty_file, note_caps, par_map,
};

/// Floor: the fewest plugins of the game root the lane must read. New Vegas has 10.
const FLOOR_PLUGINS: usize = 5;
/// The most bytes from the start of a plugin given to `parse_header` (a header is far smaller).
const HEAD_BYTES: u64 = 4 * 1024 * 1024;

fn plugins(roots: &Roots) -> &'static Found {
    static FOUND: OnceLock<Found> = OnceLock::new();
    FOUND.get_or_init(|| roots.found(&["esm", "esp"]))
}

fn header_checks(source: &Source) -> (Findings, Option<PluginHeader>) {
    let mut findings = Findings::new();
    let mut read = None;
    guarded(&mut findings, "loot_header", source, |findings| {
        read = header_inner(findings, source);
    });
    (findings, read)
}

fn header_inner(findings: &mut Findings, source: &Source) -> Option<PluginHeader> {
    findings.checked(source.root);
    if is_empty_file(findings, "loot_header", source) {
        return None;
    }
    let length = source.len();
    let started = Instant::now();
    let from_file =
        File::open(&source.path).and_then(|file| plugin_header::read_header_from(file, length));
    findings.time("loot_header.read", source, started.elapsed(), length);
    let header = match from_file {
        Ok(header) => header,
        Err(error) => {
            let kind = if error.get_ref().is_some() {
                "invalid"
            } else {
                "io"
            };
            findings.fail(&format!("loot_header.read.{kind}"), source, "");
            return None;
        }
    };
    findings.count("headers.read", 1);
    findings.count("masters", header.masters.len() as u64);

    let mut head = Vec::new();
    let from_bytes = File::open(&source.path)
        .and_then(|file| file.take(HEAD_BYTES).read_to_end(&mut head))
        .map_err(|_| ())
        .and_then(|_| plugin_header::parse_header(&head).map_err(|_| ()));
    match from_bytes {
        Ok(other) if other == header => findings.count("agree.file_bytes", 1),
        Ok(_) => findings.fail("disagree.file_bytes.header_differs", source, ""),
        Err(()) => findings.fail("loot_header.parse.refused", source, ""),
    }

    let raw =
        File::open(&source.path).and_then(|file| read_header_from(file, length, Rules::TOLERANT));
    match raw {
        Ok(raw) if raw.master_names(Encoding::Windows1252) == header.masters => {
            findings.count("agree.nvdata_masters", 1);
        }
        Ok(_) => findings.fail("disagree.nvdata_masters.masters_differ", source, ""),
        Err(_) => findings.fail("disagree.nvdata_masters.nvdata_refuses", source, ""),
    }
    Some(header)
}

fn sort_error(error: &GraphError) -> &'static str {
    match error {
        GraphError::TooMany(_) => "too_many",
        GraphError::Cycle(_) => "cycle",
        GraphError::MasterOrder { .. } => "master_order",
        GraphError::GroupCycle(_) => "group_cycle",
        GraphError::TooMuchWork => "too_much_work",
        GraphError::Cancelled => "cancelled",
        _ => "other",
    }
}

fn sort_root(
    findings: &mut Findings,
    kind: RootKind,
    folder: &std::path::Path,
    inputs: &[PluginInput],
    early: &[String],
) {
    let any = Source {
        root: kind,
        path: folder.to_path_buf(),
    };
    if inputs.is_empty() {
        return;
    }
    let started = Instant::now();
    let sorted = sort::sort(inputs, &[], early, &NoOverlaps);
    findings.time("loot_sort", &any, started.elapsed(), inputs.len() as u64);
    let sorted = match sorted {
        Ok(sorted) => sorted,
        Err(error) => {
            findings.fail(&format!("loot_sort.{}", sort_error(&error)), &any, "");
            return;
        }
    };
    findings.count(
        &format!("sorted.plugins.{}", kind.label()),
        sorted.order.len() as u64,
    );
    let mut seen = vec![false; inputs.len()];
    for &at in &sorted.order {
        if let Some(slot) = seen.get_mut(at) {
            *slot = true;
        }
    }
    if sorted.order.len() != inputs.len() || seen.contains(&false) {
        findings.fail("loot_sort.order_not_a_permutation", &any, "");
        return;
    }
    let position: HashMap<String, usize> = sorted
        .order
        .iter()
        .enumerate()
        .map(|(place, &at)| (inputs[at].name.to_lowercase(), place))
        .collect();
    for (place, &at) in sorted.order.iter().enumerate() {
        for master in &inputs[at].masters {
            match position.get(&master.to_lowercase()) {
                Some(&before) if before < place => findings.count("sorted.master_before_plugin", 1),
                Some(_) => findings.fail("loot_sort.master_after_plugin", &any, ""),
                None => findings.count("sorted.master_not_present", 1),
            }
        }
    }
    if sorted.unique {
        findings.count("sorted.unique", 1);
    } else {
        findings.fail("loot_sort.order_not_unique", &any, "");
    }
}

#[test]
fn game_data_plugin_headers_read_for_loot_agree_with_the_data_reader_and_sort_into_a_valid_order() {
    let name = "game_data_plugin_headers_read_for_loot_agree_with_the_data_reader_and_sort_into_a_valid_order";
    let Some(roots) = game_data::start(name) else {
        return;
    };
    let found = plugins(&roots);
    let mut findings = Findings::new();
    if let Some(any) = found.files.first() {
        note_caps(&mut findings, found, any);
    }
    let mut headers: Vec<(Source, PluginHeader)> = Vec::new();
    let results = par_map(&found.files, header_checks);
    for (source, (part, header)) in found.files.iter().zip(results) {
        findings.merge(part);
        if let Some(header) = header {
            headers.push((source.clone(), header));
        }
    }
    for (kind, folder) in roots.all() {
        let early = vec![if kind == RootKind::Fallout3 {
            "Fallout3.esm".to_owned()
        } else {
            "FalloutNV.esm".to_owned()
        }];
        let mut inputs: Vec<PluginInput> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        // The mods root is given the game's plugins first, as an install has them.
        for (source, header) in headers
            .iter()
            .filter(|(s, _)| s.root == kind || (kind == RootKind::Mods && s.root == RootKind::Game))
        {
            if seen.insert(source.name().to_lowercase()) {
                let mut input = PluginInput::new(&source.name());
                input.is_master = header.is_master();
                input.masters.clone_from(&header.masters);
                inputs.push(input);
            }
        }
        sort_root(&mut findings, kind, folder, &inputs, &early);
    }
    findings.finish(name, &roots, FLOOR_PLUGINS);
}
