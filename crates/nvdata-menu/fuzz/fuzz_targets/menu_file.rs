// SPDX-License-Identifier: GPL-3.0-only
#![no_main]
use std::collections::BTreeMap;

use libfuzzer_sys::fuzz_target;
use nvdata_menu::{Element, Inventory, Limits, MenuDoc, Role};

/// Every element is found again from the one around it, once, and lies no deeper than the document says.
fn walk(element: Element<'_>, depth: usize, most: usize, seen: &mut usize) {
    assert!(depth <= most);
    *seen += 1;
    let _ = (
        element.name(),
        element.called(),
        element.source(),
        element.content(),
    );
    for child in element.children() {
        assert!(element.holds(child));
        walk(child, depth + 1, most, seen);
    }
}

// The input is a menu file, a byte 0, and the files that it can put in, called "1", "2" and so on, with a byte 0 between
// them. The limits are small, so that the fuzzer reaches them.
fuzz_target!(|data: &[u8]| {
    let limits = Limits {
        file_bytes: 4096,
        all_bytes: 16_384,
        elements: 200,
        depth: 12,
        files: 6,
        nested: 3,
        notes: 20,
    };
    let mut files = BTreeMap::new();
    let mut pieces = data.split(|byte| *byte == 0);
    let menu = pieces.next().unwrap_or_default();
    for (number, piece) in pieces.enumerate() {
        files.insert((number + 1).to_string(), piece.to_vec());
    }
    for doc in [
        MenuDoc::read("menu", menu, &mut files, &limits),
        MenuDoc::read_piece("menu", menu, &mut files, &limits),
    ]
    .into_iter()
    .flatten()
    {
        assert!(doc.len() <= limits.elements && doc.depth() <= limits.depth);
        assert!(doc.files().len() <= limits.files + 1 && doc.notes().len() <= limits.notes);
        let mut seen = 0;
        for element in doc.top() {
            walk(element, 1, doc.depth(), &mut seen);
        }
        assert!(seen == doc.len());
    }
    let mut inventory = Inventory::new();
    inventory.add("menu", menu, &mut files, &limits, &mut |_, _| false);
    let counted: u64 = inventory
        .names
        .iter()
        .filter(|((role, _), _)| matches!(role, Role::Object | Role::Trait | Role::Operator))
        .map(|(_, used)| used.uses)
        .sum();
    assert!(counted <= limits.elements as u64);
});
