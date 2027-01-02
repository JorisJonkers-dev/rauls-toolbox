// SPDX-License-Identifier: GPL-3.0-only

//! The five observation requests as this module runs them: their plugins, their starts, their
//! script texts and the rows with what the hypothesis expects.
//!
//! Why the scripts are text files and not compiled bytes in the plugins: `nvdata-script-compile`
//! compiles the plain language only, no crate of this repository encodes a program back to
//! compiled bytes, and the opcodes of the extender's functions are not known (the observation
//! `xnvse-function-opcodes` is still open). The way taken is the one xNVSE itself documents:
//! `CompileScript` (alias `GetUDFFromFile`) compiles a text file at run time, relative to
//! `Data/nvse/user_defined_functions` (specs/script/xnvse-scripts-and-variables.md C20 to C23,
//! page <https://geckwiki.com/index.php?title=CompileScript>, saved 2026-11-21). No other
//! plugin takes part; the script runner of JIP LN is not used, because JIP LN changes the
//! arithmetic two of the requests are about.
//!
//! No script text names a form of the plugins by its editor id: an editor id of a plugin is not
//! known to a text compiled at run time (specs/script/jip-script-runner.md C7 says the opposite
//! for a neighbour of it), and a text that names a form that is not loaded may not compile at
//! all. Every form a script needs is built from the place of its plugin and its object index
//! with `GetModIndex` and `BuildRef`, tested with `IsFormValid` before anything else is done
//! with it, and a form that is not there gives a row that says so.

use nvdata_testkit::plugin_file::PluginFile;

use crate::observe::plugin;
use crate::observe::printout::{Check, KeyType, Value};
use crate::observe::request::{CheckKind, NamedPlugin, Request, RowSpec, ScriptFile, Start};

/// The base master, always at place 00.
const BASE: &str = plugin::BASE_MASTER;

// The script texts, as they stand in the repository under observe-scripts/.
const BOOT31: &str = include_str!("../../observe-scripts/script-int-variable-width/boot.txt");
const QUEST31: &str = include_str!("../../observe-scripts/script-int-variable-width/quest.txt");
const AFTER31: &str = include_str!("../../observe-scripts/script-int-variable-width/afterload.txt");
const PROBE32: &str = include_str!("../../observe-scripts/script-reference-equality/probe.txt");
const PROBE33A: &str =
    include_str!("../../observe-scripts/plugin-form-id-above-master-count/probe.txt");
const AFTER33A: &str =
    include_str!("../../observe-scripts/plugin-form-id-above-master-count/afterload.txt");
const PROBE33B: &str =
    include_str!("../../observe-scripts/plugin-record-missing-from-master/probe.txt");
const PROBE34: &str =
    include_str!("../../observe-scripts/plugin-form-id-zero-several-masters/probe.txt");

/// The number list of the request #31, as its page names it: nine whole numbers, the negatives
/// of the first four, and 0.5 as a number an int should not keep.
const NUMBERS31: [f64; 14] = [
    16_777_216.0,
    16_777_217.0,
    2_147_483_647.0,
    2_147_483_648.0,
    4_294_967_295.0,
    4_294_967_296.0,
    4_294_967_297.0,
    9_007_199_254_740_991.0,
    9_007_199_254_740_992.0,
    -16_777_216.0,
    -16_777_217.0,
    -2_147_483_647.0,
    -2_147_483_648.0,
    0.5,
];

/// The value the script of #31 sets the variable and the mark to after each save, before the
/// load: known values that differ from every number of the list, so only what comes back from
/// the save can pass.
const SENTINEL31: f64 = -1.0;

/// The bits of the request #31 and their masks.
const BITS31: [(i64, i64); 4] = [
    (0, 1),
    (23, 8_388_608),
    (24, 16_777_216),
    (31, 2_147_483_648),
];

/// The eleven object indexes of the request #32, with the editor id of each placed reference.
const REFS32: [(&str, u32); 11] = [
    ("ObserveRef800", 0x800),
    ("ObserveRef801", 0x801),
    ("ObserveRef802", 0x802),
    ("ObserveRef803", 0x803),
    ("ObserveRef804", 0x804),
    ("ObserveRef808", 0x808),
    ("ObserveRef810", 0x810),
    ("ObserveRef840", 0x840),
    ("ObserveRef880", 0x880),
    ("ObserveRef8C0", 0x8C0),
    ("ObserveRef900", 0x900),
];

/// The base form of the references of the request #32.
const BASE32: u32 = 0xA00;

/// The objects of the request #33a: number, id in the file, object index, whether it is a
/// placed reference, the object index of its base form.
const OBJS33A: [(u32, u32, u32, bool, u32); 5] = [
    (0, 0x0100_0800, 0x800, false, 0),
    (1, 0x0100_0801, 0x801, true, 0x800),
    (2, 0x0200_0900, 0x900, false, 0),
    (3, 0x0200_0901, 0x901, true, 0x900),
    (4, 0xFE00_0902, 0x902, true, 0x800),
];

/// The starts of the request #33b, by their active set: 0 = M alone, 1 = M and T, 2 = M, T and
/// U, 3 = M and U.
const STARTS33B: [&str; 4] = ["cal-m-alone", "m-t", "m-t-u", "m-u"];

/// The starts of the request #34, by their setup: 0 = A and B alone, 1 = T with A before B,
/// 2 = T with B before A, 3 = T2 with A before B, 4 = T2 with B before A.
const STARTS34: [&str; 5] = ["cal-a-b", "t-a-b", "t-b-a", "t2-a-b", "t2-b-a"];

fn named(name: &str, file: PluginFile) -> NamedPlugin {
    NamedPlugin {
        name: name.to_owned(),
        file,
    }
}

fn script(path: &'static str, source: &'static str) -> ScriptFile {
    ScriptFile { path, source }
}

fn pad(count: usize) -> Vec<NamedPlugin> {
    (1..=count)
        .map(|i| named(&format!("ObservePad{i:02}.esp"), plugin::empty()))
        .collect()
}

/// Whether two ids round to the same single-precision number, the hypothesis of #32:
/// to the nearest one, and halfway to the one whose last bit is 0.
#[allow(clippy::cast_precision_loss, clippy::float_cmp)] // the hypothesis is exactly this rounding
fn rounds_equal(a: u32, b: u32) -> bool {
    (a as f32) == (b as f32)
}

/// All five requests, in the order of their issues.
#[must_use]
pub fn all() -> Vec<Request> {
    vec![
        request31(),
        request32(),
        request33a(),
        request33b(),
        request34(),
    ]
}

/// The request #31, script-int-variable-width: one start, one quest, one script text that
/// stores each number with a let statement and with a set statement and reads it back before
/// and after a save and a load.
#[allow(clippy::too_many_lines, clippy::cast_possible_wrap)] // one request per function; row indexes are small
fn request31() -> Request {
    let quest_plugin = plugin::with_base_master(plugin::top_groups(
        Vec::new(),
        Vec::new(),
        None,
        vec![plugin::quest(0x0100_0800, "ObserveIntWidthQuest", 0.01)],
    ));
    let start = Start {
        name: "play",
        plugins: vec![named("ObserveIntWidth.esp", quest_plugin)],
        active: Vec::new(),
        scripts: vec![
            script("script-int-variable-width/boot.txt", BOOT31),
            script("script-int-variable-width/quest.txt", QUEST31),
            script("script-int-variable-width/afterload.txt", AFTER31),
        ],
        needs_world: true,
        world_step: "Begin a new game or load a save first. The block of the quest script runs only in play, and the script is attached at run time, so the world must be up before the console line.".to_owned(),
        console_line: "Call (CompileScript \"script-int-variable-width/boot.txt\") \"observe31.txt\"".to_owned(),
        output_file: "observe31.txt".to_owned(),
        extra_steps: "The run saves and loads the game itself, once per number and kind of store (28 times), and ends the game. Do not touch the keyboard while it runs.".to_owned(),
    };

    let mut rows = Vec::new();
    // The boot row: whether the quest form built from the place and the object index is there.
    rows.push(RowSpec {
        start: "play",
        step: "boot",
        keys: vec![("quest_found", KeyType::Bool)],
        name: Vec::new(),
        checks: vec![(
            "quest_found",
            Check::Eq(Value::Bool(true)),
            CheckKind::Guard,
        )],
        meaning: "Whether the quest form built from the place and the object index is there",
    });
    // The calibration rows: each number handed straight to the print path. A number that does
    // not come back exactly is left out of the answer with its rows; 16777217 is the exception
    // its page names: if it fails, the readout is in single precision and the whole request
    // waits for a better one.
    for (i, number) in NUMBERS31.iter().enumerate() {
        let kind = if i == 1 {
            CheckKind::Guard
        } else {
            CheckKind::Calibration
        };
        rows.push(RowSpec {
            start: "play",
            step: "cal",
            keys: vec![("idx", KeyType::Int), ("calibration_read", KeyType::Float)],
            name: vec![("idx", Value::Int(i as i64))],
            checks: vec![("calibration_read", Check::Eq(Value::Float(*number)), kind)],
            meaning: "The number of the list, handed straight to the print path",
        });
    }
    // The survival row: whether the script compiled at run time still ran after the first load.
    rows.push(RowSpec {
        start: "play",
        step: "survival",
        keys: vec![("survived", KeyType::Bool)],
        name: Vec::new(),
        checks: vec![("survived", Check::Eq(Value::Bool(true)), CheckKind::Guard)],
        meaning: "Whether the script compiled at run time still ran after the first load command",
    });
    // The variable rows: per number, per kind of store, before and after the load. The rows
    // after the load carry the mark, which tells whether the load happened.
    for (i, number) in NUMBERS31.iter().enumerate() {
        for stored in 0..2_i64 {
            for after in [false, true] {
                let mut keys = vec![
                    ("idx", KeyType::Int),
                    ("stored_by", KeyType::Int),
                    ("after_load", KeyType::Bool),
                    ("number", KeyType::Float),
                    ("variable_read", KeyType::Float),
                    ("get_variable_read", KeyType::Float),
                ];
                let mut checks: Vec<(&'static str, Check, CheckKind)> = Vec::new();
                if after {
                    keys.push(("mark", KeyType::Bool));
                    checks.push(("mark", Check::Eq(Value::Bool(false)), CheckKind::Guard));
                }
                checks.push(("number", Check::Eq(Value::Float(*number)), CheckKind::Guard));
                let read_check = if i == 13 {
                    Some(Check::NotEq(Value::Float(0.5)))
                } else if stored == 0 || number.abs() <= 16_777_216.0 {
                    Some(Check::Eq(Value::Float(*number)))
                } else {
                    // What a set statement stores above 16777216 is not predicted.
                    None
                };
                if let Some(check) = read_check {
                    checks.push(("variable_read", check, CheckKind::Hypothesis));
                }
                rows.push(RowSpec {
                    start: "play",
                    step: "var",
                    keys,
                    name: vec![
                        ("idx", Value::Int(i as i64)),
                        ("stored_by", Value::Int(stored)),
                        ("after_load", Value::Bool(after)),
                    ],
                    checks,
                    meaning: "The number stored in the int variable, read directly and through GetVariable (stored_by: 0 = let statement, 1 = set statement; mark, on the rows after the load: whether the load happened)",
                });
            }
        }
    }
    // The guard rows: per number and kind of store, the variable and the mark after the save,
    // changed to known other values before the load.
    for (i, _) in NUMBERS31.iter().enumerate() {
        for stored in 0..2_i64 {
            rows.push(RowSpec {
                start: "play",
                step: "guard",
                keys: vec![
                    ("idx", KeyType::Int),
                    ("stored_by", KeyType::Int),
                    ("mark", KeyType::Bool),
                    ("variable_read", KeyType::Float),
                ],
                name: vec![
                    ("idx", Value::Int(i as i64)),
                    ("stored_by", Value::Int(stored)),
                ],
                checks: vec![
                    ("mark", Check::Eq(Value::Bool(true)), CheckKind::Guard),
                    (
                        "variable_read",
                        Check::Eq(Value::Float(SENTINEL31)),
                        CheckKind::Guard,
                    ),
                ],
                meaning: "The variable and the mark after the save, changed to known other values and printed before the load",
            });
        }
    }
    // The bit rows: per whole number and bit, in play, in the let pass.
    for (i, _) in NUMBERS31.iter().enumerate().take(13) {
        for (bit, _) in BITS31 {
            rows.push(RowSpec {
                start: "play",
                step: "bit",
                keys: vec![
                    ("idx", KeyType::Int),
                    ("bit", KeyType::Int),
                    ("bit_from_source", KeyType::Int),
                    ("bit_from_variable", KeyType::Int),
                ],
                name: vec![("idx", Value::Int(i as i64)), ("bit", Value::Int(bit))],
                checks: vec![(
                    "bit_from_variable",
                    Check::EqKey("bit_from_source"),
                    CheckKind::Hypothesis,
                )],
                meaning: "What LogicalAnd returns for the number itself and for the variable, per bit",
            });
        }
    }

    Request {
        id: "script-int-variable-width",
        issue: 31,
        title: "whether an int variable of a script holds whole numbers up to 2 to the power 53 exactly",
        starts: vec![start],
        rows,
        notes: "The int variable lives in the script of the quest of ObserveIntWidth.esp, which xNVSE compiles at run time from quest.txt and attaches with SetScript; whether that script and its variables survive a save and a load is an open question of the specs. The boot row says whether the quest form built from the place and the object index is there. Around each save the script changes the variable and a mark of its own to known other values and prints them as a guard row; the mark on the rows after the load tells whether the load happened, and a load that did not happen is not decided. A number whose calibration row did not come back exactly is left out of the answer with its rows, and the verdict says which numbers were left out; if 16777217 fails, the readout is in single precision and the whole request is not decided. stored_by is printed as 0 for the let statement of the extender and 1 for the set statement of the original.",
    }
}

/// The request #32, script-reference-equality: three starts, the test plugin at the places
/// 01, 08 and 40, with empty plugins before it.
#[allow(clippy::too_many_lines, clippy::cast_possible_wrap)] // one request per function; row indexes are small
fn request32() -> Request {
    let refs: Vec<_> = REFS32
        .iter()
        .map(|(edid, idx)| plugin::placed_ref(*idx, BASE32, edid, true))
        .collect();
    let test_plugin = plugin::without_masters(plugin::top_groups(
        vec![plugin::activator(BASE32, "ObserveRefBase")],
        Vec::new(),
        Some((plugin::interior_cell(0x400, "ObserveRefCell"), refs)),
        Vec::new(),
    ));

    let mut starts = Vec::new();
    for (name, place, pads) in [
        ("place-01", 1_usize, 0_usize),
        ("place-08", 0x08, 7),
        ("place-40", 0x40, 63),
    ] {
        let mut plugins = pad(pads);
        plugins.push(named("ObserveRefEquality.esp", test_plugin.clone()));
        starts.push(Start {
            name,
            plugins,
            active: Vec::new(),
            scripts: vec![script("script-reference-equality/probe.txt", PROBE32)],
            needs_world: true,
            world_step: "Type coc ObserveRefCell in the console first (the console works at the main menu), so the references of the cell are loaded and %i prints their ids.".to_owned(),
            console_line: format!(
                "Call (CompileScript \"script-reference-equality/probe.txt\") \"observe32-place{place:02x}.txt\" \"{name}\""
            ),
            output_file: format!("observe32-place{place:02x}.txt"),
            extra_steps: String::new(),
        });
    }

    let mut rows = Vec::new();
    for (name, place, _) in [
        ("place-01", 1_u32, 0_usize),
        ("place-08", 0x08, 7),
        ("place-40", 0x40, 63),
    ] {
        // The calibration rows: the id of each reference and of the base form as it is in play.
        for (i, index) in REFS32
            .iter()
            .map(|(_, index)| *index)
            .chain(std::iter::once(BASE32))
            .enumerate()
        {
            rows.push(RowSpec {
                start: name,
                step: "cal",
                keys: vec![
                    ("place", KeyType::Int),
                    ("idx", KeyType::Int),
                    ("found", KeyType::Bool),
                    ("id", KeyType::Id),
                ],
                name: vec![
                    ("place", Value::Int(i64::from(place))),
                    ("idx", Value::Int(i as i64)),
                ],
                checks: vec![
                    ("found", Check::Eq(Value::Bool(true)), CheckKind::Guard),
                    (
                        "id",
                        Check::Eq(Value::Id((place << 24) | index)),
                        CheckKind::Guard,
                    ),
                ],
                meaning: if i < REFS32.len() {
                    "The id of the reference as it is in play"
                } else {
                    "The id of the base form as it is in play"
                },
            });
        }
        // The pair rows: every pair, each also paired with itself, in three forms.
        for (i, (_, idx_a)) in REFS32.iter().enumerate() {
            for (_, (_, idx_b)) in REFS32.iter().enumerate().skip(i) {
                let id_a = (place << 24) | idx_a;
                let id_b = (place << 24) | idx_b;
                for form in 0..3_i64 {
                    let equal = if form == 2 {
                        rounds_equal(id_a, (place << 24) | BASE32)
                    } else {
                        rounds_equal(id_a, id_b)
                    };
                    let exact = if form == 2 {
                        id_a == (place << 24) | BASE32
                    } else {
                        id_a == id_b
                    };
                    let mut keys = vec![
                        ("place", KeyType::Int),
                        ("first", KeyType::Id),
                        ("second", KeyType::Id),
                        ("form", KeyType::Int),
                    ];
                    let mut checks = Vec::new();
                    if form == 2 {
                        keys.push(("base", KeyType::Id));
                        checks.push((
                            "base",
                            Check::Eq(Value::Id((place << 24) | BASE32)),
                            CheckKind::Guard,
                        ));
                    }
                    keys.extend([
                        ("equal_operator", KeyType::Bool),
                        ("unequal_operator", KeyType::Bool),
                        ("get_is_reference", KeyType::Bool),
                    ]);
                    checks.extend([
                        (
                            "equal_operator",
                            Check::Eq(Value::Bool(equal)),
                            CheckKind::Hypothesis,
                        ),
                        (
                            "unequal_operator",
                            Check::Eq(Value::Bool(!equal)),
                            CheckKind::Hypothesis,
                        ),
                        (
                            "get_is_reference",
                            Check::Eq(Value::Bool(exact)),
                            CheckKind::Hypothesis,
                        ),
                    ]);
                    let meaning = match form {
                        0 => {
                            "Two ref variables out of the array of the built references, tested with the equal operator, the not-equal operator and GetIsReference"
                        }
                        1 => {
                            "A ref variable out of the array against a form built with BuildRef in the pair's own assignment"
                        }
                        _ => {
                            "A ref variable against the base form built with BuildRef, with `base` the id of that base form as it is in play"
                        }
                    };
                    rows.push(RowSpec {
                        start: name,
                        step: "pair",
                        keys,
                        name: vec![
                            ("place", Value::Int(i64::from(place))),
                            ("first", Value::Id(id_a)),
                            ("second", Value::Id(id_b)),
                            ("form", Value::Int(form)),
                        ],
                        checks,
                        meaning,
                    });
                }
            }
        }
    }

    Request {
        id: "script-reference-equality",
        issue: 32,
        title: "what the equal operator compares for two references",
        starts,
        rows,
        notes: "The comparisons stand in plain if statements in a script xNVSE compiled at run time; whether that is the original operator is [hypothesis] and part of what the first run shows. No script text names a form by its editor id: every form is built from the place of the plugin and its object index with BuildRef and tested with IsFormValid, and a form that is not there gives a calibration row with found=0. Row 00 of the table Expected (three references of the base game) is not covered by this run: which references of the base game stand next to each other is not known to this project without the game's data, and the run must not guess; that row stays open. form is printed as 0 = two variables out of the array, 1 = a variable against a form built with BuildRef in the pair's own assignment, 2 = a reference against the base form.",
    }
}

/// The request #33a, plugin-form-id-above-master-count: two starts, the test plugin at the
/// places 01 and 04.
#[allow(clippy::too_many_lines)] // one request per function
fn request33a() -> Request {
    let refs = vec![
        plugin::placed_ref(0x0100_0801, 0x0100_0800, "ObserveAboveRefCal", true),
        plugin::placed_ref(0x0200_0901, 0x0200_0900, "ObserveAboveRefHigh", true),
        plugin::placed_ref(0xFE00_0902, 0x0100_0800, "ObserveAboveRefFe", true),
    ];
    let test_plugin = plugin::with_base_master(plugin::top_groups(
        vec![
            plugin::activator(0x0100_0800, "ObserveAboveActiCal"),
            plugin::activator(0x0200_0900, "ObserveAboveActiHigh"),
        ],
        Vec::new(),
        Some((plugin::interior_cell(0x0100_0400, "ObserveAboveCell"), refs)),
        Vec::new(),
    ));

    let mut starts = Vec::new();
    for (name, place, pads) in [("place-01", 1_usize, 0_usize), ("place-04", 4, 3)] {
        let mut plugins = pad(pads);
        plugins.push(named("ObserveAboveMaster.esp", test_plugin.clone()));
        starts.push(Start {
            name,
            plugins,
            active: Vec::new(),
            scripts: vec![
                script("plugin-form-id-above-master-count/probe.txt", PROBE33A),
                script("plugin-form-id-above-master-count/afterload.txt", AFTER33A),
            ],
            needs_world: true,
            world_step: "Type coc ObserveAboveCell in the console first (the console works at the main menu), so the references of the cell are loaded.".to_owned(),
            console_line: format!(
                "Call (CompileScript \"plugin-form-id-above-master-count/probe.txt\") \"observe33a-place{place:02}.txt\""
            ),
            output_file: format!("observe33a-place{place:02}.txt"),
            extra_steps: "The run disables the placed reference 000901 at the place of the test plugin, saves and loads the game itself, and ends the game. Do not touch the keyboard while it runs.".to_owned(),
        });
    }

    let mut rows = Vec::new();
    for (name, place, _) in [("place-01", 1_u32, 0_usize), ("place-04", 4, 3)] {
        // The calibration rows. The two whose form must be found also print its id in play,
        // as a guard like in #32 and #33b: the page does not know how many digits a loaded id
        // gets, so an id printed in another way must make the run not decided, not refuted.
        // The row of the index that must not be found carries no id.
        for (idx, expected) in [(0x800_u32, true), (0x801, true), (0xAAA, false)] {
            let mut keys = vec![
                ("place", KeyType::Int),
                ("idx", KeyType::Int),
                ("found", KeyType::Bool),
            ];
            let mut checks = vec![("found", Check::Eq(Value::Bool(expected)), CheckKind::Guard)];
            if expected {
                keys.push(("id", KeyType::Id));
                checks.push((
                    "id",
                    Check::Eq(Value::Id((place << 24) | idx)),
                    CheckKind::Guard,
                ));
            }
            rows.push(RowSpec {
                start: name,
                step: "cal",
                keys,
                name: vec![
                    ("place", Value::Int(i64::from(place))),
                    ("idx", Value::Int(i64::from(idx))),
                ],
                checks,
                meaning: if expected {
                    "Whether the object index is found at the place of the test plugin, and the id the game gives the form there"
                } else {
                    "Whether the object index is found at the place of the test plugin"
                },
            });
        }
        // The object rows: every object at every place from 00 to the one after the test
        // plugin, and at FE.
        let mut asked_places = vec![0_u32];
        asked_places.extend(1..=place + 1);
        asked_places.push(0xFE);
        for (obj, _, idx, is_ref, base_idx) in OBJS33A {
            for asked in &asked_places {
                let mut checks = Vec::new();
                if *asked == place {
                    checks.push(("found", Check::Eq(Value::Bool(true)), CheckKind::Hypothesis));
                    checks.push((
                        "id",
                        Check::Eq(Value::Id((place << 24) | idx)),
                        CheckKind::Hypothesis,
                    ));
                    if is_ref {
                        checks.push((
                            "base",
                            Check::Eq(Value::Id((place << 24) | base_idx)),
                            CheckKind::Hypothesis,
                        ));
                    }
                } else if *asked != 0 {
                    checks.push((
                        "found",
                        Check::Eq(Value::Bool(false)),
                        CheckKind::Hypothesis,
                    ));
                }
                // At place 00 the base master may define the index itself: the row is
                // recorded, not judged.
                let mut keys = vec![
                    ("place", KeyType::Int),
                    ("obj", KeyType::Int),
                    ("asked", KeyType::Int),
                    ("found", KeyType::Bool),
                    ("id", KeyType::Id),
                ];
                if is_ref {
                    keys.push(("base", KeyType::Id));
                }
                rows.push(RowSpec {
                    start: name,
                    step: "obj",
                    keys,
                    name: vec![
                        ("place", Value::Int(i64::from(place))),
                        ("obj", Value::Int(i64::from(obj))),
                        ("asked", Value::Int(i64::from(*asked))),
                    ],
                    checks,
                    meaning: if is_ref {
                        "A placed reference, its id in play and the id of its base form, read on the form found at the place asked"
                    } else {
                        "An activator form and its id in play"
                    },
                });
            }
        }
        // The change row.
        rows.push(RowSpec {
            start: name,
            step: "change",
            keys: vec![
                ("place", KeyType::Int),
                ("found", KeyType::Bool),
                ("kept", KeyType::Bool),
            ],
            name: vec![("place", Value::Int(i64::from(place)))],
            checks: vec![
                ("found", Check::Eq(Value::Bool(true)), CheckKind::Guard),
                ("kept", Check::Eq(Value::Bool(true)), CheckKind::Hypothesis),
            ],
            meaning: "Whether the placed reference 000901 at the place of the test plugin is there after the load and still disabled",
        });
    }

    Request {
        id: "plugin-form-id-above-master-count",
        issue: 33,
        title: "what the game does with a form id whose top byte is above the number of masters",
        starts,
        rows,
        notes: "obj names the objects of the test plugin in the order of its page: 0 = the activator 01000800, 1 = the placed reference 01000801, 2 = the activator 02000900, 3 = the placed reference 02000901, 4 = the placed reference FE000902. asked is the place asked about, in decimal; 254 is FE. base is printed on the rows of the placed references only, read with GetBaseObject on the form found at the place asked, when that form is a reference; 00000000 when nothing is found or the form found is not a reference. The rows at place 00 are recorded, not judged, because the base master may define the same object indexes itself.",
    }
}

/// The request #33b, plugin-record-missing-from-master: four starts over one load order,
/// with different active sets.
#[allow(
    clippy::too_many_lines,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation
)]
// one request per function; the active set is numbered 0 to 3
fn request33b() -> Request {
    let pad_plugin = plugin::empty();
    let m_plugin = plugin::with_base_master(plugin::top_groups(
        Vec::new(),
        vec![plugin::misc_item(
            0x0100_0800,
            "ObserveMissingItemM",
            0,
            1.0,
        )],
        None,
        Vec::new(),
    ));
    let t_plugin = plugin::with_masters(
        &[BASE, "ObserveM.esp"],
        plugin::top_groups(
            Vec::new(),
            vec![
                plugin::misc_item(0x0100_0900, "ObserveMissingItemT", 0, 2.0),
                plugin::misc_item(0x0100_0800, "ObserveMissingItemM", 0, 3.0),
            ],
            Some((
                plugin::interior_cell(0x0200_0400, "ObserveMissingCellT"),
                vec![plugin::placed_ref(
                    0x0200_0901,
                    0x0100_0900,
                    "ObserveMissingRefT",
                    true,
                )],
            )),
            Vec::new(),
        ),
    );
    let u_plugin = plugin::with_masters(
        &[BASE, "ObserveM.esp"],
        plugin::top_groups(
            Vec::new(),
            vec![plugin::misc_item(
                0x0100_0900,
                "ObserveMissingItemU",
                0,
                4.0,
            )],
            None,
            Vec::new(),
        ),
    );

    // The load order of every start: pad, M, T, U after the base master.
    let order = || {
        vec![
            named("ObservePad.esp", pad_plugin.clone()),
            named("ObserveM.esp", m_plugin.clone()),
            named("ObserveT.esp", t_plugin.clone()),
            named("ObserveU.esp", u_plugin.clone()),
        ]
    };
    let world = "Type coc ObserveMissingCellT in the console first (the console works at the main menu), so the placed reference of T is loaded and GetBaseObject can be called on it.";
    let mut starts = Vec::new();
    for (active, name, needs_world) in [
        (0_usize, "cal-m-alone", false),
        (1, "m-t", true),
        (2, "m-t-u", true),
        (3, "m-u", false),
    ] {
        let active_set: Vec<usize> = match active {
            0 => vec![0, 1],
            1 => vec![0, 1, 2],
            2 => vec![0, 1, 2, 3],
            _ => vec![0, 1, 3],
        };
        starts.push(Start {
            name,
            plugins: order(),
            active: active_set,
            scripts: vec![script("plugin-record-missing-from-master/probe.txt", PROBE33B)],
            needs_world,
            world_step: if needs_world { world.to_owned() } else { String::new() },
            console_line: format!(
                "Call (CompileScript \"plugin-record-missing-from-master/probe.txt\") \"observe33b-{name}.txt\" \"{name}\""
            ),
            output_file: format!("observe33b-{name}.txt"),
            extra_steps: String::new(),
        });
    }

    // The weight of the item 000800 of M per active set, and of the index 000900 at the
    // place of M when it is found.
    let weight800 = [1.0_f64, 3.0, 3.0, 1.0];
    let weight900 = [0.0_f64, 2.0, 4.0, 4.0];

    let mut rows = Vec::new();
    for active in 0..4_i64 {
        let start = STARTS33B[active as usize];
        rows.push(RowSpec {
            start,
            step: "mod",
            keys: vec![("active", KeyType::Int), ("place_m", KeyType::Int)],
            name: vec![("active", Value::Int(active))],
            checks: vec![("place_m", Check::Eq(Value::Int(2)), CheckKind::Guard)],
            meaning: "The place of M in the load order, which must be 02 in every start",
        });

        // The item 000800 of M.
        rows.push(RowSpec {
            start,
            step: "item",
            keys: vec![
                ("active", KeyType::Int),
                ("asked", KeyType::Int),
                ("idx", KeyType::Int),
                ("found", KeyType::Bool),
                ("id", KeyType::Id),
                ("weight", KeyType::Float),
            ],
            name: vec![
                ("active", Value::Int(active)),
                ("asked", Value::Int(0)),
                ("idx", Value::Int(0x800)),
            ],
            checks: vec![
                ("found", Check::Eq(Value::Bool(true)), CheckKind::Guard),
                ("id", Check::Eq(Value::Id(0x0200_0800)), CheckKind::Guard),
                (
                    "weight",
                    Check::Eq(Value::Float(weight800[active as usize])),
                    CheckKind::Guard,
                ),
            ],
            meaning: "The item 000800 of M and its weight (asked: 0 = M, 1 = T, 2 = U)",
        });

        // The index 000900 at the place of M.
        let checks = if active == 0 {
            vec![("found", Check::Eq(Value::Bool(false)), CheckKind::Guard)]
        } else {
            vec![
                ("found", Check::Eq(Value::Bool(true)), CheckKind::Hypothesis),
                (
                    "id",
                    Check::Eq(Value::Id(0x0200_0900)),
                    CheckKind::Hypothesis,
                ),
                (
                    "weight",
                    Check::Eq(Value::Float(weight900[active as usize])),
                    CheckKind::Hypothesis,
                ),
            ]
        };
        rows.push(RowSpec {
            start,
            step: "item",
            keys: vec![
                ("active", KeyType::Int),
                ("asked", KeyType::Int),
                ("idx", KeyType::Int),
                ("found", KeyType::Bool),
                ("id", KeyType::Id),
                ("weight", KeyType::Float),
            ],
            name: vec![
                ("active", Value::Int(active)),
                ("asked", Value::Int(0)),
                ("idx", Value::Int(0x900)),
            ],
            checks,
            meaning: "The index 000900 at the place of M: whether a form stands there, its id and its weight",
        });

        // The index 000900 at the places of T and U, as far as they are active.
        for (asked, actives) in [(1_i64, [1_i64, 2].as_slice()), (2, [2_i64, 3].as_slice())] {
            if actives.contains(&active) {
                rows.push(RowSpec {
                    start,
                    step: "item",
                    keys: vec![
                        ("active", KeyType::Int),
                        ("asked", KeyType::Int),
                        ("idx", KeyType::Int),
                        ("found", KeyType::Bool),
                        ("id", KeyType::Id),
                        ("weight", KeyType::Float),
                    ],
                    name: vec![
                        ("active", Value::Int(active)),
                        ("asked", Value::Int(asked)),
                        ("idx", Value::Int(0x900)),
                    ],
                    checks: vec![(
                        "found",
                        Check::Eq(Value::Bool(false)),
                        CheckKind::Hypothesis,
                    )],
                    meaning: "The index 000900 at the place of T or U: whether a form stands there",
                });
            }
        }

        // The base form of the placed reference of T, when T is active.
        if active == 1 || active == 2 {
            rows.push(RowSpec {
                start,
                step: "base",
                keys: vec![
                    ("active", KeyType::Int),
                    ("found", KeyType::Bool),
                    ("base", KeyType::Id),
                ],
                name: vec![("active", Value::Int(active))],
                checks: vec![
                    ("found", Check::Eq(Value::Bool(true)), CheckKind::Guard),
                    (
                        "base",
                        Check::Eq(Value::Id(0x0200_0900)),
                        CheckKind::Hypothesis,
                    ),
                ],
                meaning: "The base form of the placed reference of T, read on the reference built at the place of T (found: whether it is there and is a reference)",
            });
        }
    }

    Request {
        id: "plugin-record-missing-from-master",
        issue: 33,
        title: "what the game does with a record that has the prefix of a master which does not define it",
        starts,
        rows,
        notes: "active is printed as 0 = M alone, 1 = M and T, 2 = M, T and U, 3 = M and U; asked as 0 = M, 1 = T, 2 = U; idx in decimal (2048 = 000800, 2304 = 000900). The load order of every start is FalloutNV.esm, ObservePad.esp, ObserveM.esp, ObserveT.esp, ObserveU.esp; the start folder says which of them are active. The starts with T active move the player into the cell of T first. No script text names a form by its editor id: the placed reference of T is built from the place of T and its object index with BuildRef and tested with IsFormValid and IsReference, and a form that is not there gives the base row with found=0.",
    }
}

/// The request #34, plugin-form-id-zero-several-masters: five starts, the calibration start
/// and the four setups, each from a fresh start of the game.
#[allow(
    clippy::too_many_lines,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation
)]
// one request per function; the setup is numbered 1 to 4
fn request34() -> Request {
    let a_plugin = plugin::without_masters(plugin::top_groups(
        Vec::new(),
        vec![
            plugin::misc_item(0x0000_0800, "ObserveZeroItemA800", 0, 10.0),
            plugin::misc_item(0x0000_0801, "ObserveZeroItemA801", 0, 11.0),
        ],
        None,
        Vec::new(),
    ));
    let b_plugin = plugin::without_masters(plugin::top_groups(
        Vec::new(),
        vec![
            plugin::misc_item(0x0000_0800, "ObserveZeroItemB800", 0, 20.0),
            plugin::misc_item(0x0000_0801, "ObserveZeroItemB801", 0, 21.0),
        ],
        None,
        Vec::new(),
    ));
    let first_overlay = plugin::with_masters(
        &["ObserveZeroA.esp", "ObserveZeroB.esp"],
        plugin::top_groups(
            Vec::new(),
            vec![
                plugin::misc_item(0x0000_0800, "ObserveZeroItemT800", 0, 30.0),
                plugin::misc_item(0x0100_0801, "ObserveZeroItemT801", 0, 31.0),
            ],
            None,
            Vec::new(),
        ),
    );
    let second_overlay = plugin::with_masters(
        &["ObserveZeroB.esp", "ObserveZeroA.esp"],
        plugin::top_groups(
            Vec::new(),
            vec![
                plugin::misc_item(0x0000_0800, "ObserveZeroItemT2800", 0, 40.0),
                plugin::misc_item(0x0100_0801, "ObserveZeroItemT2801", 0, 41.0),
            ],
            None,
            Vec::new(),
        ),
    );

    let a = || named("ObserveZeroA.esp", a_plugin.clone());
    let b = || named("ObserveZeroB.esp", b_plugin.clone());
    let t = || named("ObserveZeroT.esp", first_overlay.clone());
    let t2 = || named("ObserveZeroT2.esp", second_overlay.clone());

    let mut starts = Vec::new();
    for (name, plugins) in [
        ("cal-a-b", vec![a(), b()]),
        ("t-a-b", vec![a(), b(), t()]),
        ("t-b-a", vec![b(), a(), t()]),
        ("t2-a-b", vec![a(), b(), t2()]),
        ("t2-b-a", vec![b(), a(), t2()]),
    ] {
        starts.push(Start {
            name,
            plugins,
            active: Vec::new(),
            scripts: vec![script(
                "plugin-form-id-zero-several-masters/probe.txt",
                PROBE34,
            )],
            needs_world: false,
            world_step: String::new(),
            console_line: format!(
                "Call (CompileScript \"plugin-form-id-zero-several-masters/probe.txt\") \"observe34-{name}.txt\" \"{name}\""
            ),
            output_file: format!("observe34-{name}.txt"),
            extra_steps: String::new(),
        });
    }

    let mut rows = Vec::new();
    // The calibration rows of the start with A and B alone.
    for (asked, idx, found, weight) in [
        (0_i64, 0x800_i64, true, 10.0_f64),
        (0, 0x801, true, 11.0),
        (1, 0x800, true, 20.0),
        (1, 0x801, true, 21.0),
        (2, 0x800, false, 0.0),
        (2, 0x801, false, 0.0),
    ] {
        let mut checks = vec![("found", Check::Eq(Value::Bool(found)), CheckKind::Guard)];
        if found {
            checks.push(("weight", Check::Eq(Value::Float(weight)), CheckKind::Guard));
        }
        rows.push(RowSpec {
            start: "cal-a-b",
            step: "item",
            keys: vec![
                ("setup", KeyType::Int),
                ("asked", KeyType::Int),
                ("idx", KeyType::Int),
                ("found", KeyType::Bool),
                ("weight", KeyType::Float),
            ],
            name: vec![
                ("setup", Value::Int(0)),
                ("asked", Value::Int(asked)),
                ("idx", Value::Int(idx)),
            ],
            checks,
            meaning: "The calibration start: the weight at the place of A or B, and whether a form stands at place 00 (asked: 0 = A, 1 = B, 2 = place 00)",
        });
    }
    // The setup rows.
    for setup in 1..5_i64 {
        let (wa8, wb8, wa1, wb1) = if setup <= 2 {
            (30.0_f64, 20.0, 11.0, 31.0)
        } else {
            (10.0_f64, 40.0, 41.0, 21.0)
        };
        rows.push(RowSpec {
            start: STARTS34[setup as usize],
            step: "setup",
            keys: vec![
                ("setup", KeyType::Int),
                ("weight_a_800", KeyType::Float),
                ("weight_b_800", KeyType::Float),
                ("weight_a_801", KeyType::Float),
                ("weight_b_801", KeyType::Float),
                ("form_at_t_800", KeyType::Bool),
                ("form_at_00_800", KeyType::Bool),
                ("control_changed", KeyType::Bool),
                ("found_all", KeyType::Bool),
            ],
            name: vec![("setup", Value::Int(setup))],
            checks: vec![
                ("found_all", Check::Eq(Value::Bool(true)), CheckKind::Guard),
                (
                    "control_changed",
                    Check::Eq(Value::Bool(true)),
                    CheckKind::Guard,
                ),
                (
                    "form_at_00_800",
                    Check::Eq(Value::Bool(false)),
                    CheckKind::Hypothesis,
                ),
                (
                    "form_at_t_800",
                    Check::Eq(Value::Bool(false)),
                    CheckKind::Hypothesis,
                ),
                (
                    "weight_a_800",
                    Check::Eq(Value::Float(wa8)),
                    CheckKind::Hypothesis,
                ),
                (
                    "weight_b_800",
                    Check::Eq(Value::Float(wb8)),
                    CheckKind::Hypothesis,
                ),
                (
                    "weight_a_801",
                    Check::Eq(Value::Float(wa1)),
                    CheckKind::Hypothesis,
                ),
                (
                    "weight_b_801",
                    Check::Eq(Value::Float(wb1)),
                    CheckKind::Hypothesis,
                ),
            ],
            meaning: "One setup: the four weights, whether a form 000800 stands at the place of T or T2 and at place 00, and whether the control changed an item (setup: 1 = T with A before B, 2 = T with B before A, 3 = T2 with A before B, 4 = T2 with B before A)",
        });
    }

    Request {
        id: "plugin-form-id-zero-several-masters",
        issue: 34,
        title: "which master the game takes for the top byte 00 when a plugin has several",
        starts,
        rows,
        notes: "All forms are base forms, so every start runs at the main menu; no world is needed. setup is printed as 0 = A and B alone (the calibration start), 1 = T with A before B, 2 = T with B before A, 3 = T2 with A before B, 4 = T2 with B before A; asked as 0 = A, 1 = B, 2 = place 00; idx in decimal. A form found at place 00 in a setup refutes the hypothesis, as the page's table of proved-wrong patterns says; in the calibration start it means the indexes collide with the base master and two other indexes must be taken. If the game refuses plugins without the base master, the other form of the request (with the base master in the master lists and two item indexes X and Y of the base master) cannot be written by this tool, because X and Y must be chosen from the game's data: that is a step left to the person who runs it, and the request says so in its Inputs.",
    }
}
