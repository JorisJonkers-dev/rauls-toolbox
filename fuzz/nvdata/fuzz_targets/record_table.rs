// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use std::io::Cursor;

use libfuzzer_sys::fuzz_target;
use nvdata_records::table::{BodyReader, Limits, LoadedTable, TableLoader, scan_plugin};
use nvdata_resolve::LoadOrder;

/// The load order. The seeds name the first two as masters, and one that is not here.
const NAMES: [&str; 3] = ["MadeUpBase.esm", "MadeUpPatch.esp", "MadeUpLast.esp"];

/// Limits low enough that an input can pass each of them.
const LIMITS: Limits = Limits {
    max_depth: 4,
    max_nodes: 200,
    max_versions: 300,
    max_problems: 10,
};

fn load(order: &LoadOrder, files: &[Vec<u8>], reading: impl Iterator<Item = usize>) -> LoadedTable {
    let keys: Vec<_> = order.iter().collect();
    let mut loader = TableLoader::new(order, LIMITS);
    for at in reading {
        loader.add(
            scan_plugin(order, keys[at], Cursor::new(&files[at]), &LIMITS).expect("in the order"),
        );
    }
    loader.finish()
}

// Input: for each plugin of the load order a byte that picks the mode, the length as two bytes (low byte first) and
// that many bytes; the last plugin takes what is left. An odd mode puts the plugin signature in front, so that no seed
// has to hold a file that starts with it (the guard refuses those).
fuzz_target!(|data: &[u8]| {
    let mut rest = data;
    let mut files = Vec::new();
    for at in 0..NAMES.len() {
        let mut file = Vec::new();
        if let [mode, low, high, bytes @ ..] = rest {
            let length = usize::from(u16::from_le_bytes([*low, *high])).min(bytes.len());
            let (own, after) = bytes.split_at(if at + 1 == NAMES.len() {
                bytes.len()
            } else {
                length
            });
            if mode % 2 == 1 {
                file.extend_from_slice(b"TES4");
            }
            file.extend_from_slice(own);
            rest = after;
        }
        files.push(file);
    }
    let order = LoadOrder::from_names(NAMES).expect("three names");
    let loaded = load(&order, &files, 0..3);
    // The order of reading changes neither the table nor the problems.
    assert_eq!(load(&order, &files, (0..3).rev()), loaded);

    let table = &loaded.table;
    assert!(table.version_count() + loaded.nameless.len() <= LIMITS.max_versions);
    assert!(loaded.problems.len() <= (LIMITS.max_problems + 1) * NAMES.len());
    for problem in &loaded.problems {
        let _ = problem.to_string();
    }
    for versions in table.records() {
        let id = versions[0].id;
        assert!(versions.is_sorted_by_key(|version| (version.plugin, version.handle.offset)));
        assert_eq!(table.versions(id), versions);
        assert_eq!(table.winner(id), versions.last());
        assert_eq!(
            table.object(id),
            versions.last().filter(|version| !version.deleted)
        );
    }
    // What the walk kept is there to read.
    let mut readers: Vec<_> = files
        .iter()
        .map(|file| BodyReader::new(Cursor::new(file)))
        .collect();
    for version in table.records().flatten().chain(&loaded.nameless) {
        let at = version.plugin.position().expect("a plugin");
        let record = readers[at].record(version).expect("the record is there");
        assert_eq!(record.offset, version.handle.offset);
    }
});
