// SPDX-License-Identifier: GPL-3.0-only

//! Tests of the observe module. Every number, id and name here is made up for the tests: no
//! file of the game is read, and no run of the game has happened.
//!
//! Four kinds of tests:
//!
//! - The plugins `observe write` writes are read back with the reader of `crates/nvdata-esm`
//!   and hold what the request says: the ids, the masters, the order of the groups and the
//!   records, and the script texts beside them.
//! - The script texts are checked as far as this repository can check them without the game:
//!   balanced blocks, the shape `CompileScript` documents, every word either a word of the
//!   language, a variable declared in the text or a function on the page
//!   `crates/nvdata-script/EVERY-FUNCTION.md` (the list below was checked against that page),
//!   no editor id of the plugins anywhere in a text, and the keys the scripts print are the
//!   keys the rows declare, both ways.
//! - The table of each page under `specs/observations/` agrees with the rows, both ways.
//! - Per request, made-up print-outs, one file per start: one as expected, one refuted in one
//!   row, one with a line missing, one cut off, and the files that break the rules of
//!   `observe read` (a row of another start, a start missing or named twice, a line after the
//!   end marker, a line with an unknown key, a line that lost a key, a line of another
//!   request) — and the verdict `observe read` gives for each.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use nvdata_esm::Plugin;
use nvdata_esm::container::{Node, Record};

use super::plugin::REFR_PERSISTENT;
use super::printout::{Check, KeyType, Value, Verdict};
use super::read::read;
use super::request::{CheckKind, NamedPlugin, Request, RowSpec};
use super::requests::all;
use super::write::write_all;

// ---------------------------------------------------------------------------
// Reading the written plugins back
// ---------------------------------------------------------------------------

fn parse_plugin(bytes: &[u8]) -> Plugin<'_> {
    Plugin::parse(bytes).expect("a written plugin reads back")
}

fn walk_records<'a>(nodes: &'a [Node<'a>], out: &mut Vec<&'a Record<'a>>) {
    for node in nodes {
        match node {
            Node::Record(record) => out.push(record),
            Node::Group(group) => walk_records(&group.children, out),
        }
    }
}

/// All records of a plugin, the header record first, in file order.
fn records_of<'a>(plugin: &'a Plugin<'a>) -> Vec<&'a Record<'a>> {
    let mut out = Vec::new();
    walk_records(plugin.nodes(), &mut out);
    out
}

/// The masters of a plugin, in the order of its `MAST` subrecords.
fn masters(plugin: &Plugin<'_>) -> Vec<String> {
    let Some(Node::Record(header)) = plugin.nodes().first() else {
        panic!("a plugin starts with its header record");
    };
    assert_eq!(&header.header.sig, b"TES4");
    header
        .subrecords()
        .expect("the header record holds subrecords")
        .iter()
        .filter(|sub| &sub.sig == b"MAST")
        .map(|sub| {
            String::from_utf8_lossy(&sub.data)
                .trim_end_matches('\0')
                .to_string()
        })
        .collect()
}

/// The data of one subrecord of a record.
fn subrecord(record: &Record<'_>, sig: [u8; 4]) -> Option<Vec<u8>> {
    record
        .subrecords()
        .ok()?
        .into_iter()
        .find(|sub| sub.sig == sig)
        .map(|sub| sub.data)
}

fn edid(record: &Record<'_>) -> String {
    let data = subrecord(record, *b"EDID").expect("the record has an editor id");
    String::from_utf8_lossy(&data)
        .trim_end_matches('\0')
        .to_string()
}

/// The records with this signature, in file order.
fn of_sig<'a>(records: &[&'a Record<'a>], sig: [u8; 4]) -> Vec<&'a Record<'a>> {
    records
        .iter()
        .filter(|record| record.header.sig == sig)
        .copied()
        .collect()
}

/// The weight of a `MISC` record: the second f32 of its `DATA` (the layout of
/// crates/nvdata-records/layouts/fnv/misc.json).
fn misc_weight(record: &Record<'_>) -> f32 {
    let data = subrecord(record, *b"DATA").expect("a MISC record has DATA");
    assert_eq!(data.len(), 8, "MISC DATA is value (i32) then weight (f32)");
    f32::from_le_bytes(data[4..8].try_into().expect("four bytes"))
}

/// The top groups of a plugin, as their record signatures, in file order.
fn top_group_sigs(plugin: &Plugin<'_>) -> Vec<[u8; 4]> {
    plugin
        .nodes()
        .iter()
        .filter_map(|node| match node {
            Node::Group(group) if group.header.group_type == 0 => Some(group.header.label),
            _ => None,
        })
        .collect()
}

fn plugin_named<'a>(request: &'a Request, start_name: &str, name: &str) -> &'a NamedPlugin {
    let start = request
        .starts
        .iter()
        .find(|start| start.name == start_name)
        .unwrap_or_else(|| panic!("the request {} has the start {start_name}", request.id));
    start
        .plugins
        .iter()
        .find(|plugin| plugin.name == name)
        .unwrap_or_else(|| panic!("the start {start_name} has the plugin {name}"))
}

#[test]
fn plugin_31_holds_the_quest() {
    let request = Request::named("script-int-variable-width").expect("request 31 exists");
    assert_eq!(request.starts.len(), 1);
    let plugin = plugin_named(&request, "play", "ObserveIntWidth.esp");
    let bytes = plugin.file.build();
    let parsed = parse_plugin(&bytes);
    assert_eq!(masters(&parsed), vec!["FalloutNV.esm".to_string()]);
    let records = records_of(&parsed);
    assert_eq!(
        records.len(),
        2,
        "the header record and one quest, nothing else"
    );
    let quests = of_sig(&records, *b"QUST");
    assert_eq!(quests.len(), 1);
    let quest = quests[0];
    assert_eq!(quest.header.form_id.as_u32(), 0x0100_0800);
    assert_eq!(edid(quest), "ObserveIntWidthQuest");
    let data = subrecord(quest, *b"DATA").expect("the quest has DATA");
    assert_eq!(data.len(), 8);
    assert_eq!(&data[4..8], &0.01_f32.to_le_bytes(), "the quest delay");
}

#[test]
#[allow(clippy::too_many_lines)] // one start per place, each checked in full
fn plugin_32_holds_the_references() {
    let request = Request::named("script-reference-equality").expect("request 32 exists");
    assert_eq!(request.starts.len(), 3);
    let indexes = [
        0x800_u32, 0x801, 0x802, 0x803, 0x804, 0x808, 0x810, 0x840, 0x880, 0x8C0, 0x900,
    ];
    for (start_name, pads) in [("place-01", 0_usize), ("place-08", 7), ("place-40", 63)] {
        let start = request
            .starts
            .iter()
            .find(|start| start.name == start_name)
            .expect("the start exists");
        assert_eq!(
            start.plugins.len(),
            pads + 1,
            "the pads and the test plugin"
        );
        for (i, plugin) in start.plugins[..pads].iter().enumerate() {
            assert_eq!(plugin.name, format!("ObservePad{:02}.esp", i + 1));
            let bytes = plugin.file.build();
            let parsed = parse_plugin(&bytes);
            assert_eq!(
                masters(&parsed),
                Vec::<String>::new(),
                "a pad has no masters"
            );
            assert_eq!(
                records_of(&parsed).len(),
                1,
                "a pad holds only its header record"
            );
        }
        let plugin = &start.plugins[pads];
        assert_eq!(plugin.name, "ObserveRefEquality.esp");
        let bytes = plugin.file.build();
        let parsed = parse_plugin(&bytes);
        assert_eq!(masters(&parsed), Vec::<String>::new());
        assert_eq!(
            top_group_sigs(&parsed),
            vec![*b"ACTI", *b"CELL"],
            "the activator group before the cell group"
        );
        let records = records_of(&parsed);
        let activators = of_sig(&records, *b"ACTI");
        assert_eq!(activators.len(), 1);
        assert_eq!(activators[0].header.form_id.as_u32(), 0xA00);
        assert_eq!(edid(activators[0]), "ObserveRefBase");
        let cells = of_sig(&records, *b"CELL");
        assert_eq!(cells.len(), 1);
        assert_eq!(cells[0].header.form_id.as_u32(), 0x400);
        assert_eq!(edid(cells[0]), "ObserveRefCell");
        let refs = of_sig(&records, *b"REFR");
        assert_eq!(refs.len(), indexes.len());
        for (record, index) in refs.iter().zip(indexes) {
            assert_eq!(record.header.form_id.as_u32(), index);
            assert_eq!(
                subrecord(record, *b"NAME").expect("a placed reference has NAME"),
                0xA00_u32.to_le_bytes(),
                "the base form of the reference"
            );
            assert_ne!(
                record.header.flags & REFR_PERSISTENT,
                0,
                "the reference is persistent"
            );
        }
        // The nesting of the interior cell: block, sub-block, cell with its children, the
        // persistent children with the references (specs/esm/group-hierarchy.md).
        let Some(Node::Group(cell_top)) = parsed
            .nodes()
            .iter()
            .find(|node| matches!(node, Node::Group(group) if group.header.label == *b"CELL"))
        else {
            panic!("the CELL top group exists");
        };
        let [Node::Group(block)] = cell_top.children.as_slice() else {
            panic!("the CELL top group holds one block group");
        };
        assert_eq!(block.header.group_type, 2);
        assert_eq!(block.header.label_i32(), 4, "block = last digit of 1024");
        let [Node::Group(subblock)] = block.children.as_slice() else {
            panic!("the block holds one sub-block group");
        };
        assert_eq!(subblock.header.group_type, 3);
        assert_eq!(
            subblock.header.label_i32(),
            2,
            "sub-block = digit before last of 1024"
        );
        let [Node::Record(cell), Node::Group(children)] = subblock.children.as_slice() else {
            panic!("the sub-block holds the cell record and its children group");
        };
        assert_eq!(&cell.header.sig, b"CELL");
        assert_eq!(children.header.group_type, 6);
        assert_eq!(u32::from_le_bytes(children.header.label), 0x400);
        let [Node::Group(persistent)] = children.children.as_slice() else {
            panic!("the children group holds the persistent group");
        };
        assert_eq!(persistent.header.group_type, 8);
        assert_eq!(u32::from_le_bytes(persistent.header.label), 0x400);
        let refs_in_group: Vec<&Record<'_>> = persistent
            .children
            .iter()
            .filter_map(|node| match node {
                Node::Record(record) => Some(record),
                Node::Group(_) => None,
            })
            .collect();
        assert_eq!(refs_in_group.len(), indexes.len());
    }
}

#[test]
fn plugin_33a_holds_the_objects_above_the_master_count() {
    let request = Request::named("plugin-form-id-above-master-count").expect("request 33a exists");
    assert_eq!(request.starts.len(), 2);
    for (start_name, pads) in [("place-01", 0_usize), ("place-04", 3)] {
        let start = request
            .starts
            .iter()
            .find(|start| start.name == start_name)
            .expect("the start exists");
        assert_eq!(start.plugins.len(), pads + 1);
        let plugin = &start.plugins[pads];
        assert_eq!(plugin.name, "ObserveAboveMaster.esp");
        let bytes = plugin.file.build();
        let parsed = parse_plugin(&bytes);
        assert_eq!(masters(&parsed), vec!["FalloutNV.esm".to_string()]);
        assert_eq!(top_group_sigs(&parsed), vec![*b"ACTI", *b"CELL"]);
        let records = records_of(&parsed);
        let activators = of_sig(&records, *b"ACTI");
        let ids: Vec<u32> = activators
            .iter()
            .map(|record| record.header.form_id.as_u32())
            .collect();
        assert_eq!(ids, vec![0x0100_0800, 0x0200_0900]);
        let edids: Vec<String> = activators.iter().map(|record| edid(record)).collect();
        assert_eq!(edids, vec!["ObserveAboveActiCal", "ObserveAboveActiHigh"]);
        let cells = of_sig(&records, *b"CELL");
        assert_eq!(cells.len(), 1);
        assert_eq!(cells[0].header.form_id.as_u32(), 0x0100_0400);
        assert_eq!(edid(cells[0]), "ObserveAboveCell");
        let refs = of_sig(&records, *b"REFR");
        assert_eq!(refs.len(), 3);
        let expected = [
            (0x0100_0801_u32, 0x0100_0800_u32, "ObserveAboveRefCal"),
            (0x0200_0901, 0x0200_0900, "ObserveAboveRefHigh"),
            (0xFE00_0902, 0x0100_0800, "ObserveAboveRefFe"),
        ];
        for (record, (id, base, name)) in refs.iter().zip(expected) {
            assert_eq!(record.header.form_id.as_u32(), id);
            assert_eq!(
                subrecord(record, *b"NAME").expect("NAME"),
                base.to_le_bytes()
            );
            assert_eq!(edid(record), name);
            assert_ne!(record.header.flags & REFR_PERSISTENT, 0);
        }
    }
}

#[test]
fn plugin_33b_holds_the_missing_records() {
    let request = Request::named("plugin-record-missing-from-master").expect("request 33b exists");
    assert_eq!(request.starts.len(), 4);
    // The load order of every start, and which plugins are active in it.
    let names: Vec<&str> = request.starts[0]
        .plugins
        .iter()
        .map(|plugin| plugin.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "ObservePad.esp",
            "ObserveM.esp",
            "ObserveT.esp",
            "ObserveU.esp"
        ]
    );
    let actives: Vec<Vec<usize>> = request
        .starts
        .iter()
        .map(|start| start.active.clone())
        .collect();
    assert_eq!(
        actives,
        vec![vec![0, 1], vec![0, 1, 2], vec![0, 1, 2, 3], vec![0, 1, 3]]
    );

    let pad = plugin_named(&request, "cal-m-alone", "ObservePad.esp");
    let bytes = pad.file.build();
    let parsed = parse_plugin(&bytes);
    assert_eq!(masters(&parsed), Vec::<String>::new());
    assert_eq!(records_of(&parsed).len(), 1);

    let m = plugin_named(&request, "cal-m-alone", "ObserveM.esp");
    let bytes = m.file.build();
    let parsed = parse_plugin(&bytes);
    assert_eq!(masters(&parsed), vec!["FalloutNV.esm".to_string()]);
    let records = records_of(&parsed);
    let items = of_sig(&records, *b"MISC");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].header.form_id.as_u32(), 0x0100_0800);
    assert_eq!(edid(items[0]), "ObserveMissingItemM");
    assert_eq!(misc_weight(items[0]), 1.0);

    let t = plugin_named(&request, "m-t", "ObserveT.esp");
    let bytes = t.file.build();
    let parsed = parse_plugin(&bytes);
    assert_eq!(
        masters(&parsed),
        vec!["FalloutNV.esm".to_string(), "ObserveM.esp".to_string()]
    );
    assert_eq!(top_group_sigs(&parsed), vec![*b"MISC", *b"CELL"]);
    let records = records_of(&parsed);
    let items = of_sig(&records, *b"MISC");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].header.form_id.as_u32(), 0x0100_0900);
    assert_eq!(edid(items[0]), "ObserveMissingItemT");
    assert_eq!(misc_weight(items[0]), 2.0);
    assert_eq!(items[1].header.form_id.as_u32(), 0x0100_0800);
    assert_eq!(edid(items[1]), "ObserveMissingItemM");
    assert_eq!(misc_weight(items[1]), 3.0);
    let cells = of_sig(&records, *b"CELL");
    assert_eq!(cells.len(), 1);
    assert_eq!(cells[0].header.form_id.as_u32(), 0x0200_0400);
    assert_eq!(edid(cells[0]), "ObserveMissingCellT");
    let refs = of_sig(&records, *b"REFR");
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].header.form_id.as_u32(), 0x0200_0901);
    assert_eq!(
        subrecord(refs[0], *b"NAME").expect("NAME"),
        0x0100_0900_u32.to_le_bytes()
    );
    assert_eq!(edid(refs[0]), "ObserveMissingRefT");
    assert_ne!(refs[0].header.flags & REFR_PERSISTENT, 0);

    let u = plugin_named(&request, "m-u", "ObserveU.esp");
    let bytes = u.file.build();
    let parsed = parse_plugin(&bytes);
    assert_eq!(
        masters(&parsed),
        vec!["FalloutNV.esm".to_string(), "ObserveM.esp".to_string()]
    );
    let records = records_of(&parsed);
    let items = of_sig(&records, *b"MISC");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].header.form_id.as_u32(), 0x0100_0900);
    assert_eq!(edid(items[0]), "ObserveMissingItemU");
    assert_eq!(misc_weight(items[0]), 4.0);
}

/// What one plugin of the request #34 is expected to hold: its name, its masters, and its
/// items as (form id, editor id, weight).
type ExpectedPlugin = (
    &'static str,
    Vec<&'static str>,
    Vec<(u32, &'static str, f32)>,
);

#[test]
fn plugin_34_holds_the_zero_form_ids() {
    let request = Request::named("plugin-form-id-zero-several-masters").expect("request 34 exists");
    assert_eq!(request.starts.len(), 5);
    let orders: Vec<Vec<&str>> = request
        .starts
        .iter()
        .map(|start| {
            start
                .plugins
                .iter()
                .map(|plugin| plugin.name.as_str())
                .collect()
        })
        .collect();
    assert_eq!(
        orders,
        vec![
            vec!["ObserveZeroA.esp", "ObserveZeroB.esp"],
            vec!["ObserveZeroA.esp", "ObserveZeroB.esp", "ObserveZeroT.esp"],
            vec!["ObserveZeroB.esp", "ObserveZeroA.esp", "ObserveZeroT.esp"],
            vec!["ObserveZeroA.esp", "ObserveZeroB.esp", "ObserveZeroT2.esp"],
            vec!["ObserveZeroB.esp", "ObserveZeroA.esp", "ObserveZeroT2.esp"],
        ]
    );

    // name, masters, and the items as (form id, editor id, weight)
    let expected: [ExpectedPlugin; 4] = [
        (
            "ObserveZeroA.esp",
            vec![],
            vec![
                (0x0000_0800, "ObserveZeroItemA800", 10.0),
                (0x0000_0801, "ObserveZeroItemA801", 11.0),
            ],
        ),
        (
            "ObserveZeroB.esp",
            vec![],
            vec![
                (0x0000_0800, "ObserveZeroItemB800", 20.0),
                (0x0000_0801, "ObserveZeroItemB801", 21.0),
            ],
        ),
        (
            "ObserveZeroT.esp",
            vec!["ObserveZeroA.esp", "ObserveZeroB.esp"],
            vec![
                (0x0000_0800, "ObserveZeroItemT800", 30.0),
                (0x0100_0801, "ObserveZeroItemT801", 31.0),
            ],
        ),
        (
            "ObserveZeroT2.esp",
            vec!["ObserveZeroB.esp", "ObserveZeroA.esp"],
            vec![
                (0x0000_0800, "ObserveZeroItemT2800", 40.0),
                (0x0100_0801, "ObserveZeroItemT2801", 41.0),
            ],
        ),
    ];
    for (name, masters_expected, items_expected) in expected {
        let plugin = request
            .starts
            .iter()
            .flat_map(|start| start.plugins.iter())
            .find(|plugin| plugin.name == name)
            .unwrap_or_else(|| panic!("the plugin {name} exists"));
        let bytes = plugin.file.build();
        let parsed = parse_plugin(&bytes);
        let masters_actual: Vec<String> = masters(&parsed);
        assert_eq!(
            masters_actual,
            masters_expected
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            "the masters of {name}"
        );
        let records = records_of(&parsed);
        let items = of_sig(&records, *b"MISC");
        assert_eq!(items.len(), items_expected.len(), "the items of {name}");
        for (record, (id, edid_expected, weight)) in items.iter().zip(items_expected) {
            assert_eq!(record.header.form_id.as_u32(), id);
            assert_eq!(edid(record), edid_expected);
            assert_eq!(misc_weight(record), weight);
        }
    }
}

#[test]
fn write_all_writes_one_folder_per_start() {
    let requests = all();
    let total: usize = requests.iter().map(|request| request.starts.len()).sum();
    let dir = tempfile::tempdir().expect("a temporary folder");
    let report = write_all(&requests, dir.path()).expect("write all requests");
    assert_eq!(report.starts, total);
    assert_eq!(report.folders.len(), total);
    assert!(
        report
            .text
            .contains(&format!("need {total} starts of the game")),
        "the summary says how many starts of the game it takes: {}",
        report.text
    );
    for request in &requests {
        for start in &request.starts {
            let folder = dir.path().join(request.id).join(start.name);
            assert!(
                folder.join("load-order.txt").is_file(),
                "load order in {folder:?}"
            );
            assert!(
                folder.join("START-HERE.txt").is_file(),
                "START-HERE in {folder:?}"
            );
            for plugin in &start.plugins {
                let bytes = std::fs::read(folder.join(&plugin.name)).expect("the plugin file");
                let parsed = parse_plugin(&bytes);
                assert!(
                    matches!(
                        parsed.nodes().first(),
                        Some(Node::Record(record)) if record.header.sig == *b"TES4"
                    ),
                    "a written plugin starts with its header record"
                );
            }
            for script in &start.scripts {
                let path = folder
                    .join("nvse")
                    .join("user_defined_functions")
                    .join(script.path);
                let text = std::fs::read_to_string(&path).expect("the script file");
                assert_eq!(text, script.source, "the script text of {}", script.path);
            }
        }
    }
    // One start with plugins that are not active: the load order says so.
    let folder = dir
        .path()
        .join("plugin-record-missing-from-master")
        .join("m-t");
    let load_order =
        std::fs::read_to_string(folder.join("load-order.txt")).expect("the load order page");
    assert!(load_order.contains("01 ObservePad.esp"));
    assert!(load_order.contains("02 ObserveM.esp"));
    assert!(load_order.contains("03 ObserveT.esp"));
    assert!(load_order.contains("Not active"));
    assert!(load_order.contains("ObserveU.esp"));
    let start_here =
        std::fs::read_to_string(folder.join("START-HERE.txt")).expect("the START-HERE page");
    assert!(start_here.contains("Call (CompileScript "));
    assert!(start_here.contains("observe read plugin-record-missing-from-master"));
    assert!(start_here.contains("class B"));
}

// ---------------------------------------------------------------------------
// The script texts, as far as this repository can check them
// ---------------------------------------------------------------------------

/// The words of the language the scripts use, beside the blocks they open.
const KEYWORDS: &[&str] = &[
    "Begin",
    "End",
    "Function",
    "GameMode",
    "scriptname",
    "if",
    "elseif",
    "else",
    "endif",
    "let",
    "set",
    "to",
    "return",
    "int",
    "float",
    "ref",
    "string_var",
    "array",
    "array_var",
    "long",
    "short",
    "player",
    "while",
    "loop",
];

/// The types a `let` statement or a declaration can name.
const TYPES: &[&str] = &[
    "int",
    "float",
    "ref",
    "string_var",
    "array",
    "array_var",
    "long",
    "short",
];

/// Every function the scripts call, each on the page
/// `crates/nvdata-script/EVERY-FUNCTION.md` (checked against that page when this list was
/// written): the page lists them with a link to the public page that documents them.
const FUNCTIONS: &[&str] = &[
    "Ar_List",
    "Ar_Size",
    "BuildRef",
    "CompileScript",
    "Con_LoadGame",
    "Con_QuitGame",
    "Con_SCOF",
    "Con_Save",
    "Disable",
    "GetBaseObject",
    "GetDisabled",
    "GetIsReference",
    "GetModIndex",
    "GetVariable",
    "GetWeight",
    "IsFormValid",
    "IsModLoaded",
    "IsReference",
    "LogicalAnd",
    "PrintToConsole",
    "SetEventHandler",
    "SetScript",
    "StartQuest",
];

/// The words of one line, without the comment and without the string literals; a word that
/// starts with a digit is a number and not returned.
fn words(line: &str) -> Vec<String> {
    let line = line.split(';').next().unwrap_or("");
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    let flush = |current: &mut String, out: &mut Vec<String>| {
        if !current.is_empty() {
            if current.starts_with(|c: char| c.is_ascii_digit()) {
                current.clear();
            } else {
                out.push(std::mem::take(current));
            }
        }
    };
    for ch in line.chars() {
        if ch == '"' {
            flush(&mut current, &mut out);
            in_string = !in_string;
        } else if in_string {
            // Inside a string literal: nothing is a word.
        } else if ch.is_alphanumeric() || ch == '_' {
            current.push(ch);
        } else {
            flush(&mut current, &mut out);
        }
    }
    flush(&mut current, &mut out);
    out
}

/// The variables a script text declares: the names of its `let` and `set` statements, its
/// function parameters, its bare declarations (`int obsStarted`) and the name of its
/// script-name line.
fn locals_of(text: &str) -> BTreeSet<String> {
    let mut locals = BTreeSet::new();
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("");
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("let ") {
            let mut parts = rest.split_whitespace();
            if let Some(first) = parts.next() {
                let name = if TYPES.contains(&first) {
                    parts.next().unwrap_or(first)
                } else {
                    first
                };
                locals.insert(name.to_string());
            }
        } else if let Some(name) = trimmed
            .strip_prefix("set ")
            .and_then(|rest| rest.split_whitespace().next())
        {
            locals.insert(name.to_string());
        }
        if let Some(rest) = trimmed.strip_prefix("scriptname ")
            && let Some(name) = rest.split_whitespace().next()
        {
            locals.insert(name.to_string());
        }
        let mut parts = trimmed.split_whitespace();
        let declaration = match (parts.next(), parts.next(), parts.next()) {
            (Some(first), Some(second), None) if TYPES.contains(&first) => Some(second),
            _ => None,
        };
        if let Some(name) = declaration {
            locals.insert(name.to_string());
        }
        if trimmed.starts_with("Begin Function") {
            let mut rest = trimmed;
            while let Some(open) = rest.find('{') {
                let Some(close) = rest[open..].find('}').map(|at| open + at) else {
                    break;
                };
                for part in rest[open + 1..close].split(|c: char| c == ',' || c.is_whitespace()) {
                    if !part.is_empty() && !TYPES.contains(&part) {
                        locals.insert(part.to_string());
                    }
                }
                rest = &rest[close + 1..];
            }
        }
    }
    locals
}

/// The first line of a text that is not empty and not a comment.
fn first_content_line(text: &str) -> &str {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with(';'))
        .unwrap_or("")
}

/// All script texts of all requests, as (request id, path, source), each path once per request.
fn script_texts() -> Vec<(String, String, String)> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for request in all() {
        for start in &request.starts {
            for script in &start.scripts {
                if seen.insert((request.id.to_string(), script.path.to_string())) {
                    out.push((
                        request.id.to_string(),
                        script.path.to_string(),
                        script.source.to_string(),
                    ));
                }
            }
        }
    }
    out
}

#[test]
fn script_blocks_are_balanced() {
    for (request, path, text) in script_texts() {
        let (mut begins, mut ends, mut whiles, mut loops, mut ifs, mut endifs) =
            (0_usize, 0_usize, 0_usize, 0_usize, 0_usize, 0_usize);
        for line in text.lines() {
            let Some(first) = line
                .split(';')
                .next()
                .unwrap_or("")
                .split_whitespace()
                .next()
            else {
                continue;
            };
            match first {
                "Begin" => begins += 1,
                "End" => ends += 1,
                "while" => whiles += 1,
                "loop" => loops += 1,
                "if" => ifs += 1,
                "endif" => endifs += 1,
                _ => {}
            }
        }
        assert_eq!(begins, ends, "Begin and End in {request}/{path}");
        assert_eq!(whiles, loops, "while and loop in {request}/{path}");
        assert_eq!(ifs, endifs, "if and endif in {request}/{path}");
    }
}

#[test]
fn script_texts_have_the_shape_compile_script_documents() {
    for (request, path, text) in script_texts() {
        let first = first_content_line(&text);
        if path.ends_with("quest.txt") {
            // The script of the quest: a script-name line and a GameMode block, compiled at
            // run time and attached with SetScript, never called as a function
            // (specs/script/xnvse-scripts-and-variables.md C20 to C23).
            assert!(
                first.starts_with("scriptname "),
                "{request}/{path} begins with a script-name line"
            );
            assert!(
                text.lines()
                    .any(|line| line.trim_start().starts_with("Begin GameMode")),
                "{request}/{path} has a GameMode block"
            );
        } else {
            // A user-defined function: the file must not begin with a script-name line
            // (specs/script/xnvse-scripts-and-variables.md C23).
            assert!(
                first.starts_with("Begin Function"),
                "{request}/{path} begins with a Function block, got: {first}"
            );
            assert!(
                !text
                    .lines()
                    .any(|line| line.trim_start().starts_with("scriptname")),
                "{request}/{path} has no script-name line"
            );
        }
    }
}

#[test]
fn script_words_are_documented() {
    for (request, path, text) in script_texts() {
        let locals = locals_of(&text);
        for line in text.lines() {
            for word in words(line) {
                let known = KEYWORDS.contains(&word.as_str())
                    || locals.contains(&word)
                    || FUNCTIONS.contains(&word.as_str());
                assert!(
                    known,
                    "{request}/{path}: the word `{word}` is not a word of the language, not a declared variable and not on crates/nvdata-script/EVERY-FUNCTION.md"
                );
            }
        }
    }
}

/// The string literals of a text.
fn string_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    for line in text.lines() {
        let line = line.split(';').next().unwrap_or("");
        for ch in line.chars() {
            if ch == '"' {
                if in_string {
                    out.push(std::mem::take(&mut current));
                }
                in_string = !in_string;
            } else if in_string {
                current.push(ch);
            }
        }
    }
    out
}

#[test]
fn script_prints_match_the_rows() {
    for request in all() {
        // The keys each step declares, from the rows.
        let mut declared: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for row in &request.rows {
            declared
                .entry(row.step)
                .or_default()
                .extend(row.keys.iter().map(|(key, _)| *key));
        }
        // The keys each step prints, from the script texts of the request.
        let mut printed: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for start in &request.starts {
            for script in &start.scripts {
                for literal in string_literals(script.source) {
                    if !literal.starts_with("observe ") {
                        continue;
                    }
                    let words: Vec<&str> = literal.split_whitespace().collect();
                    assert!(
                        words.len() >= 3,
                        "the literal `{literal}` names a request and a step"
                    );
                    assert_eq!(words[1], request.id, "the request id in `{literal}`");
                    let step = words[2];
                    assert!(
                        declared.contains_key(step),
                        "the step `{step}` of `{literal}` is declared in the rows"
                    );
                    let keys: BTreeSet<String> = words[3..]
                        .iter()
                        .filter(|word| word.contains('='))
                        .map(|word| word.split('=').next().unwrap_or("").to_string())
                        .collect();
                    printed.entry(step.to_string()).or_default().extend(keys);
                }
            }
        }
        let printed_declared: BTreeMap<&str, BTreeSet<&str>> = printed
            .iter()
            .map(|(step, keys)| {
                (
                    step.as_str(),
                    keys.iter().map(String::as_str).collect::<BTreeSet<&str>>(),
                )
            })
            .collect();
        assert_eq!(
            declared, printed_declared,
            "the keys the scripts of {} print are the keys its rows declare, both ways",
            request.id
        );
    }
}

#[test]
fn every_request_prints_done_and_ends_the_game() {
    for request in all() {
        let joined: String = request
            .starts
            .iter()
            .flat_map(|start| start.scripts.iter().map(|script| script.source))
            .collect();
        assert!(
            joined.contains(&format!("\"done {} start=", request.id)),
            "{} prints `done {} start=<name>`",
            request.id,
            request.id
        );
        assert!(
            joined.contains("Con_QuitGame"),
            "{} ends the game with Con_QuitGame",
            request.id
        );
    }
}

// ---------------------------------------------------------------------------
// The rows, and the verdicts of made-up print-outs
// ---------------------------------------------------------------------------

#[test]
fn row_specs_are_consistent() {
    for request in all() {
        let start_names: BTreeSet<&str> = request.starts.iter().map(|start| start.name).collect();
        let mut types: BTreeMap<(&str, &str), KeyType> = BTreeMap::new();
        let mut names: BTreeSet<(String, String, String)> = BTreeSet::new();
        for row in &request.rows {
            assert!(
                start_names.contains(row.start),
                "the row of step `{}` names the start `{}`, which the request {} does not have",
                row.step,
                row.start,
                request.id
            );
            for (key, ty) in &row.keys {
                if let Some(previous) = types.insert((row.step, *key), *ty) {
                    assert_eq!(
                        previous, *ty,
                        "the key `{key}` of step `{}` has one type",
                        row.step
                    );
                }
            }
            for (key, _) in &row.name {
                assert!(
                    row.keys.iter().any(|(declared, _)| declared == key),
                    "the name key `{key}` of step `{}` is a declared key",
                    row.step
                );
                assert!(
                    !row.checks.iter().any(|(checked, _, _)| checked == key),
                    "the name key `{key}` of step `{}` is not also checked",
                    row.step
                );
            }
            for (key, _, _) in &row.checks {
                assert!(
                    row.keys.iter().any(|(declared, _)| declared == key),
                    "the checked key `{key}` of step `{}` is a declared key",
                    row.step
                );
            }
            let name = row
                .name
                .iter()
                .map(|(key, value)| format!("{key}={}", value.text()))
                .collect::<Vec<_>>()
                .join(" ");
            assert!(
                names.insert((row.start.to_string(), row.step.to_string(), name.clone())),
                "the row `{name}` of step `{}` of the start `{}` is named once",
                row.step,
                row.start
            );
        }
    }
}

fn default_value(ty: KeyType) -> Value {
    match ty {
        KeyType::Int => Value::Int(0),
        KeyType::Id => Value::Id(0),
        KeyType::Float => Value::Float(0.0),
        KeyType::Bool => Value::Bool(false),
    }
}

/// A value of the same kind, but different.
fn different(value: Value) -> Value {
    match value {
        Value::Int(number) => Value::Int(number + 1),
        Value::Id(id) => Value::Id(id.wrapping_add(1)),
        Value::Float(number) => Value::Float(number + 1.0),
        Value::Bool(flag) => Value::Bool(!flag),
    }
}

/// The values of the line of a row, as the print-out would hold them when every check passes.
fn line_values(row: &RowSpec) -> Vec<(String, Value)> {
    let mut out: Vec<(String, Value)> = Vec::new();
    for (key, ty) in &row.keys {
        let value = if let Some((_, value)) = row.name.iter().find(|(name, _)| name == key) {
            *value
        } else if let Some((_, check, _)) = row.checks.iter().find(|(checked, _, _)| checked == key)
        {
            match check {
                Check::Eq(value) => *value,
                Check::AnyOf(options) => options[0],
                Check::NotEq(forbidden) => different(*forbidden),
                // `Present` needs no value, and `EqKey` is resolved below, against the line.
                Check::Present | Check::EqKey(_) => default_value(*ty),
            }
        } else {
            default_value(*ty)
        };
        out.push(((*key).to_string(), value));
    }
    // The checks that compare with another key of the same line.
    for (key, check, _) in &row.checks {
        let Check::EqKey(other) = check else {
            continue;
        };
        let Some(value) = out
            .iter()
            .find(|(name, _)| name.as_str() == *other)
            .map(|(_, value)| *value)
        else {
            continue;
        };
        if let Some(slot) = out.iter_mut().find(|(name, _)| name.as_str() == *key) {
            slot.1 = value;
        }
    }
    out
}

fn line_text(request_id: &str, row: &RowSpec, values: &[(String, Value)]) -> String {
    let mut text = format!("observe {request_id} {}", row.step);
    for (key, value) in values {
        text.push(' ');
        text.push_str(key);
        text.push('=');
        text.push_str(&value.text());
    }
    text
}

/// The lines of one start, in the order of its rows, each holding what its checks expect.
fn start_lines(request: &Request, start: &str) -> Vec<String> {
    request
        .rows
        .iter()
        .filter(|row| row.start == start)
        .map(|row| line_text(request.id, row, &line_values(row)))
        .collect()
}

/// The made-up lines of a request, by the name of the start.
fn expected_lines(request: &Request) -> BTreeMap<String, Vec<String>> {
    request
        .starts
        .iter()
        .map(|start| (start.name.to_string(), start_lines(request, start.name)))
        .collect()
}

/// The made-up files of a request: one per start, its lines and then the end marker that
/// names the start. The label of a file is the name of its start.
fn files_of(request: &Request, lines: &BTreeMap<String, Vec<String>>) -> Vec<(String, String)> {
    request
        .starts
        .iter()
        .map(|start| {
            let mut text = lines
                .get(start.name)
                .cloned()
                .unwrap_or_default()
                .join("\n");
            text.push('\n');
            let _ = writeln!(text, "done {} start={}", request.id, start.name);
            (start.name.to_string(), text)
        })
        .collect()
}

/// The made-up print-out of a request in which every row holds what its checks expect:
/// one file per start.
fn expected_files(request: &Request) -> Vec<(String, String)> {
    files_of(request, &expected_lines(request))
}

/// Replaces the value of one key on the line of one row of one start in the made-up
/// lines. `name` holds the name keys that find the row.
fn mutate_line(
    request: &Request,
    lines: &mut BTreeMap<String, Vec<String>>,
    start: &str,
    step: &str,
    name: &[(&str, Value)],
    key: &str,
    value: Value,
) {
    let rows: Vec<&RowSpec> = request
        .rows
        .iter()
        .filter(|row| row.start == start)
        .collect();
    let at = rows
        .iter()
        .position(|row| {
            row.step == step
                && name.iter().all(|(key, value)| {
                    row.name
                        .iter()
                        .any(|(other, other_value)| other == key && other_value == value)
                })
        })
        .unwrap_or_else(|| panic!("the row of step `{step}` with {name:?} exists"));
    let row = rows[at];
    let mut values = line_values(row);
    let slot = values
        .iter_mut()
        .find(|(name, _)| name == key)
        .unwrap_or_else(|| panic!("the row of step `{step}` has the key `{key}`"));
    slot.1 = value;
    lines.get_mut(start).expect("the start")[at] = line_text(request.id, row, &values);
}

#[test]
fn made_up_printout_as_expected() {
    for request in all() {
        let output = read(&request, &expected_files(&request));
        assert_eq!(
            output.verdict,
            Verdict::AsExpected,
            "{}: {}",
            request.id,
            output.verdict
        );
        assert!(
            output.left_out.is_empty(),
            "{}: nothing is left out, got {:?}",
            request.id,
            output.left_out
        );
        assert!(output.tables.contains("Recorded values"));
    }
}

/// A value that fails a check, when one exists.
fn failing_value(check: &Check, values: &[(String, Value)]) -> Option<Value> {
    match check {
        Check::Eq(value) => Some(different(*value)),
        Check::EqKey(other) => {
            let other = values.iter().find(|(key, _)| key.as_str() == *other)?.1;
            Some(different(other))
        }
        Check::AnyOf(options) => {
            let mut candidate = different(options[0]);
            for _ in 0..8 {
                if !options.contains(&candidate) {
                    return Some(candidate);
                }
                candidate = different(candidate);
            }
            None
        }
        Check::NotEq(forbidden) => Some(*forbidden),
        Check::Present => None,
    }
}

#[test]
fn made_up_printout_refuted_in_one_row() {
    for request in all() {
        let mut lines = expected_lines(&request);
        // The first row with a hypothesis check that can fail, and the key that fails it.
        let mut changed = false;
        'starts: for start in &request.starts {
            let rows: Vec<&RowSpec> = request
                .rows
                .iter()
                .filter(|row| row.start == start.name)
                .collect();
            for (at, row) in rows.iter().enumerate() {
                let values = line_values(row);
                for (key, check, kind) in &row.checks {
                    if *kind != CheckKind::Hypothesis {
                        continue;
                    }
                    let Some(failing) = failing_value(check, &values) else {
                        continue;
                    };
                    let mut values = values;
                    if let Some(slot) = values.iter_mut().find(|(name, _)| name.as_str() == *key) {
                        slot.1 = failing;
                    }
                    lines.get_mut(start.name).expect("the start of the row")[at] =
                        line_text(request.id, row, &values);
                    changed = true;
                    break 'starts;
                }
            }
        }
        assert!(changed, "{} has a hypothesis row that can fail", request.id);
        let output = read(&request, &files_of(&request, &lines));
        match &output.verdict {
            Verdict::Refuted { row, .. } => {
                assert!(
                    request.rows.iter().any(|spec| row.contains(spec.step)),
                    "{}: the refuted row names a step of the request, got `{row}`",
                    request.id
                );
            }
            other => panic!("{}: expected a refuted verdict, got {other}", request.id),
        }
    }
}

#[test]
fn made_up_printout_missing_line() {
    for request in all() {
        let mut lines = expected_lines(&request);
        // One line of the first start is missing.
        let first = request.starts[0].name;
        let at = lines.get(first).expect("the first start").len() / 2;
        lines.get_mut(first).expect("the first start").remove(at);
        let output = read(&request, &files_of(&request, &lines));
        match &output.verdict {
            Verdict::NotDecided { why } => {
                assert!(
                    why.contains("missing"),
                    "{}: a missing line is not decided because a row is missing, got: {why}",
                    request.id
                );
            }
            other => panic!(
                "{}: expected a not-decided verdict, got {other}",
                request.id
            ),
        }
    }
}

#[test]
fn made_up_printout_cut_off() {
    for request in all() {
        let mut lines = expected_lines(&request);
        // The last line of the last start is cut inside its first key, before the
        // equals sign.
        let last = request.starts[request.starts.len() - 1].name;
        let at = lines.get(last).expect("the last start").len() - 1;
        let line = lines.get(last).expect("the last start")[at].clone();
        let cut = line.find('=').expect("a line has a value");
        lines.get_mut(last).expect("the last start")[at] = line[..cut].to_string();
        let output = read(&request, &files_of(&request, &lines));
        match &output.verdict {
            Verdict::NotDecided { why } => {
                assert!(
                    why.contains("without a value"),
                    "{}: a cut-off line is not decided, with the line in the reason, got: {why}",
                    request.id
                );
            }
            other => panic!(
                "{}: expected a not-decided verdict, got {other}",
                request.id
            ),
        }
    }
}

#[test]
fn read_rejects_a_row_of_another_start() {
    let request = Request::named("script-reference-equality").expect("request 32 exists");
    let mut lines = expected_lines(&request);
    // A line of the start place-08 stands in the file of place-01.
    let foreign = lines.get("place-08").expect("place-08")[0].clone();
    lines.get_mut("place-01").expect("place-01").push(foreign);
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("another start"),
            "a row of another start is not decided, with the line in the reason, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
}

#[test]
fn read_rejects_a_missing_or_twice_named_start() {
    let request = Request::named("script-reference-equality").expect("request 32 exists");
    // No file names the start place-40.
    let mut files = expected_files(&request);
    files.retain(|(label, _)| label != "place-40");
    let output = read(&request, &files);
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("missing") && why.contains("place-40"),
            "a start no file names is not decided, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
    // Two files name the start place-01.
    let mut files = expected_files(&request);
    let duplicate = files[0].clone();
    files.push(duplicate);
    let output = read(&request, &files);
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("2 files"),
            "a start named by two files is not decided, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
}

#[test]
fn read_rejects_lines_that_do_not_belong() {
    let request = Request::named("script-reference-equality").expect("request 32 exists");

    // A line after the end marker.
    let mut files = expected_files(&request);
    files[0]
        .1
        .push_str("observe script-reference-equality cal place=1 idx=0 found=1 id=01000800\n");
    let output = read(&request, &files);
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("after the end marker"),
            "a line after the end marker is not decided, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }

    // A line with a key no row of the step declares.
    let mut lines = expected_lines(&request);
    lines.get_mut("place-01").expect("place-01").push(
        "observe script-reference-equality cal place=1 idx=0 found=1 id=01000800 bogus=1"
            .to_string(),
    );
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("bogus"),
            "a line with an unknown key is not decided, with the line in the reason, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }

    // A line that lost one of its keys.
    let mut lines = expected_lines(&request);
    lines.get_mut("place-01").expect("place-01")[0] =
        "observe script-reference-equality cal place=1 idx=0 id=01000800".to_string();
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("holds the keys"),
            "a line that lost a key is not decided, with the line in the reason, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }

    // A line that holds a key twice.
    let mut lines = expected_lines(&request);
    lines.get_mut("place-01").expect("place-01")[0] =
        "observe script-reference-equality cal place=1 idx=0 found=1 found=0 id=01000800"
            .to_string();
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("twice"),
            "a line with a key twice is not decided, with the line in the reason, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }

    // A line that names another request.
    let mut lines = expected_lines(&request);
    lines
        .get_mut("place-01")
        .expect("place-01")
        .push("observe script-int-variable-width cal idx=0 calibration_read=1".to_string());
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("script-int-variable-width"),
            "a line of another request is not decided, with the line in the reason, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
}

#[test]
fn read_lefts_out_a_number_whose_calibration_failed() {
    let request = Request::named("script-int-variable-width").expect("request 31 exists");
    let mut lines = expected_lines(&request);
    // The calibration row of the number at idx 8 comes back wrong: that number alone
    // is left out of the answer, and the run goes on with the rows that remain.
    mutate_line(
        &request,
        &mut lines,
        "play",
        "cal",
        &[("idx", Value::Int(8))],
        "calibration_read",
        Value::Float(1.0),
    );
    let output = read(&request, &files_of(&request, &lines));
    assert_eq!(output.verdict, Verdict::AsExpected, "{}", output.verdict);
    assert_eq!(
        output.left_out.len(),
        1,
        "one number is left out, got {:?}",
        output.left_out
    );
    assert!(
        output.left_out[0].contains("idx=8"),
        "the verdict says which number was left out, got {}",
        output.left_out[0]
    );
}

#[test]
fn read_waits_when_the_guard_calibration_fails() {
    let request = Request::named("script-int-variable-width").expect("request 31 exists");
    let mut lines = expected_lines(&request);
    // The calibration row of the number at idx 1 is a guard: if it fails, the readout
    // is in single precision and the whole request waits.
    mutate_line(
        &request,
        &mut lines,
        "play",
        "cal",
        &[("idx", Value::Int(1))],
        "calibration_read",
        Value::Float(1.0),
    );
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("idx=1"),
            "a failed guard calibration is not decided, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
}

#[test]
fn read_treats_a_load_that_did_not_happen_as_not_decided() {
    let request = Request::named("script-int-variable-width").expect("request 31 exists");
    let mut lines = expected_lines(&request);
    // The mark on a row after the load says the load did not happen: the values in
    // memory are not saved ones, so the run does not decide.
    mutate_line(
        &request,
        &mut lines,
        "play",
        "var",
        &[
            ("idx", Value::Int(0)),
            ("stored_by", Value::Int(0)),
            ("after_load", Value::Bool(true)),
        ],
        "mark",
        Value::Bool(true),
    );
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("mark"),
            "a load that did not happen is not decided, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
}

#[test]
fn read_refutes_when_a_form_stands_at_place_00() {
    let request = Request::named("plugin-form-id-zero-several-masters").expect("request 34 exists");
    let mut lines = expected_lines(&request);
    // The setup row says a form 000800 stands at place 00: the page counts that as
    // refuting the hypothesis, not as a failed guard.
    mutate_line(
        &request,
        &mut lines,
        "t-a-b",
        "setup",
        &[("setup", Value::Int(1))],
        "form_at_00_800",
        Value::Bool(true),
    );
    let output = read(&request, &files_of(&request, &lines));
    match &output.verdict {
        Verdict::Refuted { row, .. } => assert!(
            row.contains("setup"),
            "a form at place 00 refutes the hypothesis, got: {row}"
        ),
        other => panic!("expected a refuted verdict, got {other}"),
    }
}

#[test]
fn read_waits_when_an_id_prints_in_another_width() {
    let request = Request::named("plugin-form-id-above-master-count").expect("request 33a exists");
    // Every id of the made-up print-out in another width: six digits instead of eight,
    // the two top digits dropped. The calibration rows carry the id as a guard, so the
    // run is not decided, not refuted.
    let narrowed: Vec<(String, String)> = expected_files(&request)
        .iter()
        .map(|(label, text)| {
            let mut out = String::new();
            for line in text.lines() {
                let words: Vec<String> = line
                    .split_whitespace()
                    .map(|word| match word.split_once('=') {
                        Some((key, value))
                            if matches!(key, "id" | "base")
                                && value.len() == 8
                                && value.chars().all(|c| c.is_ascii_hexdigit()) =>
                        {
                            format!("{key}={}", &value[2..])
                        }
                        _ => word.to_string(),
                    })
                    .collect();
                out.push_str(&words.join(" "));
                out.push('\n');
            }
            (label.clone(), out)
        })
        .collect();
    let output = read(&request, &narrowed);
    match &output.verdict {
        Verdict::NotDecided { why } => assert!(
            why.contains("guard `id`"),
            "ids of another width are not decided by the id guard, got: {why}"
        ),
        other => panic!("expected a not-decided verdict, got {other}"),
    }
}

#[test]
fn no_script_text_names_a_form_by_its_editor_id() {
    // Every editor id of every record of every plugin of every start, read back from
    // the written bytes.
    let mut edids: BTreeSet<String> = BTreeSet::new();
    for request in all() {
        for start in &request.starts {
            for plugin in &start.plugins {
                let bytes = plugin.file.build();
                let parsed = parse_plugin(&bytes);
                for record in records_of(&parsed) {
                    if let Some(data) = subrecord(record, *b"EDID") {
                        edids.insert(
                            String::from_utf8_lossy(&data)
                                .trim_end_matches('\0')
                                .to_string(),
                        );
                    }
                }
            }
        }
    }
    assert!(!edids.is_empty(), "the plugins have editor ids");
    for (request, path, text) in script_texts() {
        for token in text.split(|c: char| !c.is_alphanumeric()) {
            if token.is_empty() {
                continue;
            }
            assert!(
                !edids.contains(token),
                "{request}/{path}: the token `{token}` is the editor id of a record of the plugins"
            );
        }
    }
}

/// The steps a row of a page table names, from the backticked words of its Meaning
/// cell; the phrase `(all steps)` names every step of the request.
fn page_steps(cell: &str, all: &[&str]) -> BTreeSet<String> {
    if cell.contains("(all steps)") {
        return all.iter().map(|step| (*step).to_string()).collect();
    }
    let mut steps = BTreeSet::new();
    let mut rest = cell;
    while let Some(open) = rest.find('`') {
        let Some(close) = rest[open + 1..].find('`').map(|at| open + 1 + at) else {
            break;
        };
        steps.insert(rest[open + 1..close].to_string());
        rest = &rest[close + 1..];
    }
    steps
}

#[test]
fn page_tables_agree_with_the_rows() {
    for request in all() {
        let path = format!(
            "{}/../../specs/observations/{}.md",
            env!("CARGO_MANIFEST_DIR"),
            request.id
        );
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("the page {path} reads: {error}"));
        let after = text
            .split("## Recorded values")
            .nth(1)
            .unwrap_or_else(|| panic!("the page {path} has a Recorded values section"));
        // Up to the next section: the tables of the sections below are not this table.
        let section = after.split("\n## ").next().unwrap_or(after);
        let all_steps = request.steps();
        // The page: key -> the steps its Meaning cell names.
        let mut page: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for line in section.lines() {
            let line = line.trim();
            if !line.starts_with('|') {
                continue;
            }
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            if cells.len() < 5 {
                continue;
            }
            let name = cells[1];
            if name.is_empty() || name == "Name" || name.starts_with('-') {
                continue;
            }
            let steps = page_steps(cells[4], &all_steps);
            assert!(
                !steps.is_empty(),
                "{path}: the row `{name}` names its steps in the Meaning cell"
            );
            for step in &steps {
                assert!(
                    all_steps.contains(&step.as_str()),
                    "{path}: the row `{name}` names the step `{step}`, which the request does not have"
                );
            }
            page.insert(name.to_string(), steps);
        }
        // The rows: key -> the steps that declare it.
        let mut declared: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for row in &request.rows {
            for (key, _) in &row.keys {
                declared
                    .entry((*key).to_string())
                    .or_default()
                    .insert(row.step.to_string());
            }
        }
        assert_eq!(
            page.keys().collect::<BTreeSet<_>>(),
            declared.keys().collect::<BTreeSet<_>>(),
            "{path}: the keys of the page table are the keys of the rows, both ways"
        );
        for (key, steps) in &declared {
            assert_eq!(
                page.get(key),
                Some(steps),
                "{path}: the steps of the key `{key}` agree, both ways"
            );
        }
    }
}
