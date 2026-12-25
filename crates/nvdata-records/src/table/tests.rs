// SPDX-License-Identifier: GPL-3.0-only

use std::io::{self, Cursor, Read, Seek, SeekFrom};

use nvdata_esm::HeaderError;
use nvdata_esm::container::ContainerError;
use nvdata_resolve::{
    FormId, LoadOrder, PluginKey, PluginSlot, RawFormId, RecordKind, RecordVersion,
};
use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};

use super::{
    BodyError, BodyReader, Fault, Limits, LoadedTable, RecordPlace, ScannedPlugin, TableLoader,
    scan_plugin, unreadable_plugin,
};

const LIMITS: Limits = Limits::DEFAULT;

fn id(slot: u32, local: u32) -> FormId {
    FormId::from_parts(slot, local).unwrap()
}

fn weapon(form_id: u32) -> RecordSpec {
    RecordSpec::new(b"WEAP", form_id).sub(b"DATA", &[7; 10])
}

fn deleted(mut record: RecordSpec) -> RecordSpec {
    record.flags = 0x20;
    record
}

/// A plugin with these masters and these weapons, in one group.
fn plugin(masters: &[&str], records: Vec<RecordSpec>) -> Vec<u8> {
    let mut file = PluginFile::new();
    for master in masters {
        file = file.master(master);
    }
    file.group(group(*b"WEAP", records)).build()
}

fn group(label: [u8; 4], records: Vec<RecordSpec>) -> GroupSpec {
    records
        .into_iter()
        .fold(GroupSpec::top(&label), GroupSpec::record)
}

/// Loads `files`, which are the plugins of the load order in order, with these limits.
fn load_with(files: &[(&str, Vec<u8>)], limits: Limits) -> LoadedTable {
    let order = LoadOrder::from_names(files.iter().map(|(name, _)| name)).unwrap();
    let mut loader = TableLoader::new(&order, limits);
    for (name, bytes) in files {
        loader.add(scan(&order, name, bytes, &limits));
    }
    loader.finish()
}

fn load(files: &[(&str, Vec<u8>)]) -> LoadedTable {
    load_with(files, LIMITS)
}

fn scan(order: &LoadOrder, name: &str, bytes: &[u8], limits: &Limits) -> ScannedPlugin {
    let key = PluginKey::new(name).unwrap();
    scan_plugin(order, &key, Cursor::new(bytes), limits).unwrap()
}

/// The plugins that hold a record, by slot.
fn holders(loaded: &LoadedTable, id: FormId) -> Vec<u32> {
    loaded
        .table
        .versions(id)
        .iter()
        .map(|version| version.plugin.get())
        .collect()
}

fn faults(loaded: &LoadedTable) -> Vec<(&str, &Fault)> {
    loaded
        .problems
        .iter()
        .map(|problem| (problem.plugin.as_str(), &problem.fault))
        .collect()
}

fn position(bytes: &[u8], what: &[u8]) -> usize {
    bytes
        .windows(what.len())
        .position(|window| window == what)
        .unwrap()
}

#[test]
fn two_plugins_that_change_one_record_give_two_versions() {
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x10), weapon(0x11)])),
        (
            "Mod.esp",
            plugin(&["Base.esm"], vec![weapon(0x10), weapon(0x0100_0010)]),
        ),
    ]);
    assert_eq!(loaded.problems, []);
    assert_eq!(holders(&loaded, id(0, 0x10)), [0, 1]);
    assert_eq!(holders(&loaded, id(0, 0x11)), [0]);
    // The same object index as the changed record, but the plugin's own.
    assert_eq!(holders(&loaded, id(1, 0x10)), [1]);
    let winner = loaded.table.winner(id(0, 0x10)).unwrap();
    assert_eq!(winner.plugin.get(), 1);
    assert_eq!(winner.kind, RecordKind::new(*b"WEAP"));
}

#[test]
fn the_order_of_scanning_and_adding_changes_nothing() {
    let mut cut = plugin(&["Base.esm"], vec![weapon(0x10), weapon(0x0100_0010)]);
    cut.truncate(cut.len() - 5);
    let files = [
        (
            "Base.esm",
            plugin(&[], vec![weapon(0x10), weapon(0x0500_0001)]),
        ),
        ("Cut.esp", cut),
        (
            "Mod.esp",
            plugin(&["Base.esm", "Gone.esm"], vec![deleted(weapon(0x10))]),
        ),
    ];
    let order = LoadOrder::from_names(files.iter().map(|(name, _)| name)).unwrap();
    let load_in = |places: [usize; 3]| {
        let mut loader = TableLoader::new(&order, LIMITS);
        for at in places {
            loader.add(scan(&order, files[at].0, &files[at].1, &LIMITS));
        }
        loader.finish()
    };
    let expected = load_in([0, 1, 2]);
    assert_eq!(holders(&expected, id(0, 0x10)), [0, 1, 2]);
    assert_eq!(expected.problems.len(), 4);
    for places in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        assert_eq!(load_in(places), expected);
    }
}

#[test]
fn the_deleted_mark_comes_from_the_header_of_the_record() {
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x10), weapon(0x11)])),
        (
            "Mod.esp",
            plugin(&["Base.esm"], vec![deleted(weapon(0x10)), weapon(0x11)]),
        ),
    ]);
    assert!(loaded.table.winner(id(0, 0x10)).unwrap().deleted);
    assert_eq!(loaded.table.object(id(0, 0x10)), None);
    assert!(loaded.table.object(id(0, 0x11)).is_some());
}

#[test]
fn placed_objects_in_nested_groups_are_records_of_their_own() {
    let placed = |form_id| RecordSpec::new(b"REFR", form_id);
    let cell = |inside: GroupSpec| {
        GroupSpec::top(b"CELL").group(
            GroupSpec::new(2, [0; 4])
                .record(RecordSpec::new(b"CELL", 0x20))
                .group(GroupSpec::new(6, [0x20, 0, 0, 0]).group(inside)),
        )
    };
    let base = PluginFile::new()
        .group(cell(
            GroupSpec::new(9, [0x20, 0, 0, 0]).record(placed(0x21)),
        ))
        .build();
    let adds = PluginFile::new()
        .master("Base.esm")
        .group(cell(
            GroupSpec::new(9, [0x20, 0, 0, 0]).record(placed(0x0100_0800)),
        ))
        .build();
    let loaded = load(&[("Base.esm", base), ("Mod.esp", adds)]);
    // Both plugins hold the cell, and each its own object in it.
    assert_eq!(holders(&loaded, id(0, 0x20)), [0, 1]);
    assert_eq!(holders(&loaded, id(0, 0x21)), [0]);
    assert_eq!(holders(&loaded, id(1, 0x800)), [1]);
}

/// The group with the children of a cell (6) or a worldspace (1), of the kind that holds them in the end.
fn children(kind: i32, of: u32) -> GroupSpec {
    GroupSpec::new(kind, of.to_le_bytes())
}

fn cell(form_id: u32) -> RecordSpec {
    RecordSpec::new(b"CELL", form_id)
}

fn reference(form_id: u32) -> RecordSpec {
    RecordSpec::new(b"REFR", form_id)
}

/// A worldspace with the cell that stands for all of it, which has a persistent reference, and one cell of its grid.
fn worldspace(world: u32, stand_in: (u32, u32), on_grid: (u32, u32)) -> GroupSpec {
    let persistent = children(8, stand_in.0).record(reference(stand_in.1));
    let temporary = children(9, on_grid.0).record(reference(on_grid.1));
    let block = GroupSpec::new(5, [0; 4])
        .record(cell(on_grid.0))
        .group(children(6, on_grid.0).group(temporary));
    GroupSpec::top(b"WRLD")
        .record(RecordSpec::new(b"WRLD", world))
        .group(
            children(1, world)
                .record(cell(stand_in.0))
                .group(children(6, stand_in.0).group(persistent))
                .group(GroupSpec::new(4, [0; 4]).group(block)),
        )
}

/// The cell and the worldspace of the version that counts.
fn parents(loaded: &LoadedTable, id: FormId) -> [Option<FormId>; 2] {
    let version = loaded.table.winner(id).unwrap();
    [loaded.cell_of(version), loaded.world_of(version)]
}

#[test]
fn a_record_is_the_child_of_the_cell_and_the_worldspace_around_it() {
    let inner = GroupSpec::new(3, [0; 4])
        .record(cell(0x20))
        .group(children(6, 0x20).group(children(9, 0x20).record(reference(0x21))))
        .record(cell(0x22));
    let inner = GroupSpec::top(b"CELL").group(GroupSpec::new(2, [0; 4]).group(inner));
    let bytes = PluginFile::new()
        .group(inner)
        .group(worldspace(0x10, (0x11, 0x12), (0x13, 0x14)))
        .build();
    let loaded = load(&[("Base.esm", bytes)]);
    assert_eq!(loaded.problems, []);
    let base = |local| Some(id(0, local));
    let of = |local| parents(&loaded, id(0, local));
    assert_eq!(of(0x21), [base(0x20), None]);
    assert_eq!(of(0x14), [base(0x13), base(0x10)]);
    // A cell lies in its worldspace and in no cell, and neither does the one after the children of another.
    assert_eq!([of(0x13), of(0x11)], [[None, base(0x10)]; 2]);
    assert_eq!([of(0x20), of(0x22), of(0x10)], [[None, None]; 3]);
}

#[test]
fn a_persistent_reference_of_a_worldspace_gives_the_cell_that_stands_for_all_of_it() {
    let bytes = PluginFile::new()
        .group(worldspace(0x10, (0x11, 0x12), (0x13, 0x14)))
        .build();
    let loaded = load(&[("Base.esm", bytes)]);
    let [cell, world] = parents(&loaded, id(0, 0x12));
    assert_eq!([cell, world], [Some(id(0, 0x11)), Some(id(0, 0x10))]);
}

#[test]
fn the_plugin_of_the_version_says_which_cell_it_is() {
    let base = PluginFile::new()
        .group(worldspace(0x10, (0x11, 0x12), (0x13, 0x14)))
        .build();
    // The mod has the reference in an inner cell of its own.
    let own = GroupSpec::top(b"CELL")
        .record(cell(0x0100_0001))
        .group(children(6, 0x0100_0001).record(reference(0x14)));
    let own = PluginFile::new().master("Base.esm").group(own).build();
    let loaded = load(&[("Base.esm", base), ("Mod.esp", own)]);
    assert_eq!(loaded.problems, []);
    let moved = id(0, 0x14);
    assert_eq!(parents(&loaded, moved), [Some(id(1, 1)), None]);
    let first = &loaded.table.versions(moved)[0];
    assert_eq!(loaded.cell_of(first), Some(id(0, 0x13)));
}

#[test]
fn a_line_of_dialogue_is_the_child_of_the_topic_around_it() {
    let line = |form_id| RecordSpec::new(b"INFO", form_id);
    let topic = |form_id| RecordSpec::new(b"DIAL", form_id);
    let group = GroupSpec::top(b"DIAL")
        .record(topic(0x30))
        .group(children(7, 0x30).record(line(0x31)).record(line(0x32)))
        .record(topic(0x33))
        // It names a line and no topic.
        .group(children(7, 0x31).record(line(0x34)));
    let bytes = PluginFile::new().group(group).build();
    let loaded = load(&[("Base.esm", bytes)]);
    let of = |local| loaded.topic_of(loaded.table.winner(id(0, local)).unwrap());
    let first = Some(id(0, 0x30));
    assert_eq!([of(0x30), of(0x31), of(0x32)], [None, first, first]);
    assert_eq!([of(0x33), of(0x34)], [None; 2]);
    let [("Base.esm", Fault::LostGroups { groups: 1, .. })] = faults(&loaded)[..] else {
        panic!("{:?}", loaded.problems)
    };
}

#[test]
fn a_group_of_something_that_is_no_cell_is_counted_and_passed_over() {
    let within = |of, held| children(6, of).record(reference(held));
    let group = GroupSpec::top(b"CELL")
        .record(cell(0x20))
        // One is not there, one is a reference, one counts to a master that the plugin does not have.
        .group(within(0x99, 1))
        .group(within(1, 2))
        .group(within(0x0500_0020, 3))
        .group(children(1, 0x20).record(reference(4)))
        .group(within(0x20, 5));
    let bytes = PluginFile::new().group(group).build();
    let first = position(&bytes, &0x99_u32.to_le_bytes()) as u64 - 8;
    let loaded = load(&[("Base.esm", bytes)]);
    let lost = Fault::LostGroups {
        groups: 4,
        offset: first,
    };
    assert_eq!(faults(&loaded), [("Base.esm", &lost)]);
    for held in 1..5 {
        assert_eq!(parents(&loaded, id(0, held)), [None, None]);
    }
    assert_eq!(parents(&loaded, id(0, 5)), [Some(id(0, 0x20)), None]);
}

#[test]
fn a_cut_plugin_keeps_what_was_before_the_cut_and_the_rest_loads() {
    let whole = plugin(&[], vec![weapon(0x10), weapon(0x11)]);
    let cut = whole[..whole.len() - 3].to_vec();
    let loaded = load(&[
        ("Cut.esm", cut),
        ("Mod.esp", plugin(&["Cut.esm"], vec![weapon(0x11)])),
    ]);
    assert_eq!(holders(&loaded, id(0, 0x10)), [0]);
    assert_eq!(holders(&loaded, id(0, 0x11)), [1]);
    let told = faults(&loaded);
    // The group and the record in it both say more than there is; the record is left out, 40 bytes less 3. Nothing is
    // said of the record of Mod.esp: it may be in the part of Cut.esm that is gone.
    let [
        (
            "Cut.esm",
            Fault::Structure {
                error: group,
                skipped: 0,
            },
        ),
        (
            "Cut.esm",
            Fault::Structure {
                error: record,
                skipped: 37,
            },
        ),
    ] = told[..]
    else {
        panic!("{told:?}");
    };
    assert!(matches!(group, ContainerError::SizeOverrun { signature, .. } if signature == b"GRUP"));
    assert!(
        matches!(record, ContainerError::SizeOverrun { signature, .. } if signature == b"WEAP")
    );
}

#[test]
fn a_cut_in_a_record_header_leaves_bytes_that_are_told() {
    let whole = PluginFile::new().record(weapon(0x10)).build();
    let loaded = load(&[("Cut.esm", [&whole[..], b"WEAP\x01"].concat())]);
    assert_eq!(loaded.table.len(), 1);
    assert_eq!(
        faults(&loaded),
        [(
            "Cut.esm",
            &Fault::Structure {
                error: ContainerError::TrailingBytes {
                    offset: whole.len() as u64,
                    len: 5
                },
                skipped: 5
            }
        )]
    );
}

#[test]
fn after_a_wrong_size_the_walk_goes_on_behind_the_group() {
    let file = PluginFile::new()
        .group(group(
            *b"WEAP",
            vec![weapon(0x10), weapon(0x11), weapon(0x12)],
        ))
        .group(group(*b"ARMO", vec![RecordSpec::new(b"ARMO", 0x20)]))
        .build();
    let second = position(&file, b"WEAP") + 16 + 40;
    assert_eq!(&file[second..second + 4], b"WEAP");
    // Too small by 7: the next header would start in the middle of the body. The others end behind the group.
    for (size, no_record) in [(9_u32, true), (5_000, false), (u32::MAX, false)] {
        let mut bytes = file.clone();
        bytes[second + 4..second + 8].copy_from_slice(&size.to_le_bytes());
        let loaded = load(&[("Damaged.esm", bytes)]);
        assert_eq!(holders(&loaded, id(0, 0x10)), [0], "size {size}");
        assert_eq!(holders(&loaded, id(0, 0x20)), [0], "size {size}");
        assert_eq!(holders(&loaded, id(0, 0x12)).len(), 0, "size {size}");
        assert_eq!(loaded.problems.len(), 1, "size {size}");
        assert_eq!(
            matches!(loaded.problems[0].fault, Fault::NotARecord { .. }),
            no_record,
            "size {size}"
        );
    }
}

#[test]
fn a_group_smaller_than_its_header_leaves_out_what_holds_it() {
    let mut bytes = PluginFile::new()
        .group(group(*b"WEAP", vec![weapon(0x10)]))
        .group(group(*b"ARMO", vec![RecordSpec::new(b"ARMO", 0x20)]))
        .build();
    let at = bytes.len() - 48;
    bytes[at + 4..at + 8].copy_from_slice(&23_u32.to_le_bytes());
    let loaded = load(&[("Damaged.esm", bytes)]);
    assert_eq!(loaded.table.len(), 1);
    assert_eq!(
        loaded.problems[0].fault,
        Fault::Structure {
            error: ContainerError::GroupTooSmall {
                offset: at as u64,
                size: 23
            },
            skipped: 48
        }
    );
}

#[test]
fn a_group_that_nests_too_deep_is_left_out_and_the_next_one_is_read() {
    let nested = GroupSpec::top(b"CELL")
        .group(GroupSpec::new(2, [0; 4]).group(GroupSpec::new(3, [0; 4]).record(weapon(0x11))));
    let bytes = PluginFile::new()
        .group(nested)
        .group(group(*b"WEAP", vec![weapon(0x10)]))
        .build();
    let limits = |max_depth| Limits {
        max_depth,
        ..LIMITS
    };
    let files = [("Deep.esm", bytes)];
    assert_eq!(load_with(&files, limits(3)).table.len(), 2);
    let loaded = load_with(&files, limits(2));
    assert_eq!(holders(&loaded, id(0, 0x10)), [0]);
    assert!(matches!(
        loaded.problems[0].fault,
        Fault::Structure {
            error: ContainerError::TooDeep { limit: 2, .. },
            skipped: 64
        }
    ));
}

#[test]
fn a_plugin_with_more_records_than_the_limit_is_read_up_to_it() {
    let files = [(
        "Many.esm",
        plugin(&[], vec![weapon(0x10), weapon(0x11), weapon(0x12)]),
    )];
    let limits = |max_nodes| Limits {
        max_nodes,
        ..LIMITS
    };
    // The group counts too.
    assert_eq!(load_with(&files, limits(4)).problems, []);
    let loaded = load_with(&files, limits(3));
    assert_eq!(loaded.table.len(), 2);
    assert!(matches!(
        loaded.problems[0].fault,
        Fault::Structure {
            error: ContainerError::TooManyNodes { limit: 3 },
            skipped: 40
        }
    ));
}

#[test]
fn a_plugin_whose_header_cannot_be_read_is_left_out_and_the_rest_loads() {
    let good = plugin(&[], vec![weapon(0x10)]);
    let mut cut_master = plugin(&["Base.esm"], vec![weapon(0x10)]);
    let at = position(&cut_master, b"MAST");
    cut_master[at + 4] = 0xFF;
    let loaded = load(&[
        ("Base.esm", good),
        ("Empty.esp", Vec::new()),
        ("Text.esp", b"this is no plugin but a text".to_vec()),
        ("Header.esp", cut_master),
    ]);
    assert_eq!(loaded.table.version_count(), 1);
    assert_eq!(
        faults(&loaded),
        [
            ("Empty.esp", &Fault::Header(HeaderError::NotAPlugin)),
            ("Text.esp", &Fault::Header(HeaderError::NotAPlugin)),
            ("Header.esp", &Fault::Header(HeaderError::Truncated)),
        ]
    );
    assert!(loaded.masters(PluginSlot::new(0).unwrap()).is_some());
    assert!(loaded.masters(PluginSlot::new(1).unwrap()).is_none());
}

#[test]
fn a_header_without_its_counts_still_gives_the_masters_and_the_records() {
    let mut bytes = plugin(&["Base.esm"], vec![weapon(0x10)]);
    let at = position(&bytes, b"HEDR");
    bytes[at..at + 4].copy_from_slice(b"HEDX");
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x10)])),
        ("Mod.esp", bytes),
    ]);
    assert_eq!(loaded.problems, []);
    assert_eq!(holders(&loaded, id(0, 0x10)), [0, 1]);
}

#[test]
fn a_plugin_with_more_masters_than_an_id_can_count_is_left_out() {
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x10)])),
        ("Mod.esp", plugin(&["Base.esm"; 256], vec![weapon(0x10)])),
    ]);
    assert_eq!(holders(&loaded, id(0, 0x10)), [0]);
    assert_eq!(
        faults(&loaded),
        [("Mod.esp", &Fault::TooManyMasters { count: 256 })]
    );
}

#[test]
fn a_missing_master_costs_only_its_own_records() {
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x10)])),
        (
            "Mod.esp",
            plugin(
                &["Gone.esm", "Base.esm", "Gone.esm"],
                vec![
                    weapon(0x10),
                    weapon(0x0100_0010),
                    weapon(0x0200_0011),
                    weapon(0x0300_0010),
                ],
            ),
        ),
    ]);
    assert_eq!(holders(&loaded, id(0, 0x10)), [0, 1]);
    assert_eq!(holders(&loaded, id(1, 0x10)), [1]);
    assert_eq!(loaded.table.version_count(), 3);
    assert_eq!(
        faults(&loaded),
        [(
            "Mod.esp",
            &Fault::MissingMaster {
                master: "Gone.esm".into(),
                records: 2
            }
        )]
    );
}

#[test]
fn a_master_that_loads_later_is_told_and_wins_its_own_record() {
    let loaded = load(&[
        ("Mod.esp", plugin(&["Base.esm"], vec![weapon(0x10)])),
        ("Base.esm", plugin(&[], vec![weapon(0x10)])),
    ]);
    assert_eq!(
        faults(&loaded),
        [(
            "Mod.esp",
            &Fault::LateMaster {
                master: PluginKey::new("Base.esm").unwrap()
            }
        )]
    );
    assert_eq!(holders(&loaded, id(1, 0x10)), [0, 1]);
}

#[test]
fn an_id_above_the_masters_is_told_and_left_out() {
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x0100_0010)])),
        ("Mod.esp", plugin(&["Base.esm"], vec![weapon(0x0100_0010)])),
    ]);
    assert_eq!(loaded.table.version_count(), 1);
    assert!(matches!(
        faults(&loaded)[..],
        [("Base.esm", Fault::AboveMasters { id, masters: 0, .. })] if *id == RawFormId::new(0x0100_0010)
    ));
}

#[test]
fn records_with_the_id_0_are_kept_apart() {
    let setting = RecordSpec::new(b"GMST", 0);
    let loaded = load(&[
        (
            "Base.esm",
            plugin(&[], vec![setting.clone(), setting.clone()]),
        ),
        ("Mod.esp", plugin(&["Base.esm"], vec![setting])),
    ]);
    assert!(loaded.table.is_empty());
    assert_eq!(loaded.problems, []);
    let from: Vec<u32> = loaded.nameless.iter().map(|v| v.plugin.get()).collect();
    assert_eq!(from, [0, 0, 1]);
}

#[test]
fn a_record_twice_in_one_plugin_is_told_and_the_later_one_counts() {
    let bytes = plugin(&[], vec![weapon(0x10), deleted(weapon(0x10))]);
    let later = bytes.len() as u64 - 40;
    let loaded = load(&[("Base.esm", bytes)]);
    assert_eq!(
        loaded.table.winner(id(0, 0x10)).unwrap().handle,
        RecordPlace { offset: later }
    );
    assert_eq!(
        faults(&loaded),
        [(
            "Base.esm",
            &Fault::Twice {
                record: "Base.esm:000010".parse().unwrap(),
                offset: later
            }
        )]
    );
}

#[test]
fn a_record_that_changes_its_type_is_told_of_the_plugin_that_changes_it() {
    let loaded = load(&[
        ("Base.esm", plugin(&[], vec![weapon(0x10)])),
        (
            "Mod.esp",
            plugin(&["Base.esm"], vec![RecordSpec::new(b"ARMO", 0x10)]),
        ),
    ]);
    assert_eq!(holders(&loaded, id(0, 0x10)), [0, 1]);
    assert_eq!(
        faults(&loaded),
        [(
            "Mod.esp",
            &Fault::KindChanged {
                record: "Base.esm:000010".parse().unwrap(),
                before: RecordKind::new(*b"WEAP"),
                after: RecordKind::new(*b"ARMO"),
            }
        )]
    );
}

#[test]
fn records_that_the_master_does_not_define_are_kept_and_told_once() {
    let base = plugin(&[], vec![weapon(0x10)]);
    let uses = plugin(&["Base.esm"], vec![weapon(0x30), weapon(0x20)]);
    let later = plugin(&["Base.esm"], vec![weapon(0x20)]);
    let files = |base| {
        [
            ("Base.esm", base),
            ("First.esp", uses.clone()),
            ("Later.esp", later.clone()),
        ]
    };
    let loaded = load(&files(base.clone()));
    assert_eq!(holders(&loaded, id(0, 0x20)), [1, 2]);
    assert_eq!(
        faults(&loaded),
        [(
            "First.esp",
            &Fault::NotInMaster {
                records: 2,
                first: "Base.esm:000020".parse().unwrap()
            }
        )]
    );
    // A master that was not read to its end may define them.
    let cut = base[..base.len() - 1].to_vec();
    let loaded = load(&files(cut));
    assert!(faults(&loaded).iter().all(|(name, _)| *name == "Base.esm"));
}

#[test]
fn a_load_order_over_the_limit_leaves_out_the_same_plugins_in_any_order() {
    let names = ["A.esm", "B.esm", "C.esm", "D.esm"];
    let counts = [2, 1, 3, 1];
    let order = LoadOrder::from_names(names).unwrap();
    let limits = Limits {
        max_versions: 4,
        ..LIMITS
    };
    let load_in = |places: [usize; 4]| {
        let mut loader = TableLoader::new(&order, limits);
        for at in places {
            let records = (0..counts[at]).map(|n| weapon(0x10 + n)).collect();
            loader.add(scan(&order, names[at], &plugin(&[], records), &limits));
            let held = loader.plugins.values().map(|plugin| plugin.versions.len());
            assert!(held.sum::<usize>() <= limits.max_versions);
        }
        loader.finish()
    };
    let expected = load_in([0, 1, 2, 3]);
    // C.esm passes the limit. D.esm would fit, but whether it is read before C.esm must not matter.
    assert_eq!(expected.table.version_count(), 3);
    let limit = |found| Fault::TooManyVersions { limit: 4, found };
    assert_eq!(
        faults(&expected),
        [("C.esm", &limit(3)), ("D.esm", &limit(1))]
    );
    for places in [[3, 2, 1, 0], [2, 3, 0, 1], [3, 0, 2, 1], [1, 3, 2, 0]] {
        assert_eq!(load_in(places), expected);
    }
}

#[test]
fn a_second_scan_of_a_plugin_is_ignored_and_pushes_nobody_out() {
    let order = LoadOrder::from_names(["A.esm", "B.esm"]).unwrap();
    let limits = Limits {
        max_versions: 4,
        ..LIMITS
    };
    let mut all = TableLoader::new(&order, limits);
    for (name, count) in [("A.esm", 2), ("A.esm", 1), ("A.esm", 4), ("B.esm", 2)] {
        let records = (0..count).map(|n| weapon(0x10 + n)).collect();
        all.add(scan(&order, name, &plugin(&[], records), &limits));
    }
    let loaded = all.finish();
    assert_eq!(loaded.table.version_count(), 4);
    assert_eq!(loaded.problems, []);
}

#[test]
fn the_problems_of_one_plugin_have_a_limit_and_the_rest_is_counted() {
    let records = (0..50).map(|n| weapon(0x0900_0010 + n)).collect();
    let limits = Limits {
        max_problems: 3,
        ..LIMITS
    };
    let loaded = load_with(
        &[
            ("Bad.esm", plugin(&[], records)),
            ("Good.esm", plugin(&[], vec![weapon(0x0900_0010)])),
        ],
        limits,
    );
    let told = faults(&loaded);
    assert_eq!(told.len(), 5);
    assert_eq!(told[3], ("Bad.esm", &Fault::More { count: 47 }));
    assert_eq!(told[4].0, "Good.esm");
}

#[test]
fn that_all_records_were_left_out_does_not_drown_among_the_other_problems() {
    let limits = Limits {
        max_versions: 2,
        max_problems: 3,
        ..LIMITS
    };
    let good = (0..5).map(|n| weapon(0x10 + n));
    let above = (0..5).map(|n| weapon(0x0900_0010 + n));
    let records = good.chain(above).collect();
    let loaded = load_with(&[("Bad.esm", plugin(&[], records))], limits);
    let told = faults(&loaded);
    assert_eq!(told.len(), 4);
    assert_eq!(told[0].1, &Fault::TooManyVersions { limit: 2, found: 5 });
    assert_eq!(told[3].1, &Fault::More { count: 3 });
}

#[test]
fn a_plugin_that_nobody_read_or_could_open_is_a_problem() {
    let order = LoadOrder::from_names(["A.esm", "B.esm"]).unwrap();
    let mut all = TableLoader::new(&order, LIMITS);
    let key = PluginKey::new("b.esm").unwrap();
    let error = io::ErrorKind::PermissionDenied;
    all.add(unreadable_plugin(&order, &key, error, &LIMITS).unwrap());
    let loaded = all.finish();
    assert_eq!(
        faults(&loaded),
        [
            ("A.esm", &Fault::NotRead),
            ("B.esm", &Fault::Read { offset: 0, error })
        ]
    );
    let stranger = PluginKey::new("C.esm").unwrap();
    assert!(unreadable_plugin(&order, &stranger, error, &LIMITS).is_err());
    assert!(scan_plugin(&order, &stranger, Cursor::new(b""), &LIMITS).is_err());
}

/// A file that counts what is read from it and fails at a place.
struct Counted<'a> {
    file: Cursor<&'a [u8]>,
    read: &'a std::cell::Cell<usize>,
    fails_at: u64,
}

impl Read for Counted<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.file.position() >= self.fails_at {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let count = self.file.read(buffer)?;
        self.read.set(self.read.get() + count);
        Ok(count)
    }
}

impl Seek for Counted<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.file.seek(to)
    }
}

#[test]
fn bodies_are_skipped_and_an_error_of_the_disk_keeps_what_was_read() {
    let big = |form_id| RecordSpec::new(b"WEAP", form_id).sub(b"DATA", &vec![1; 1_000_000]);
    let bytes = plugin(&[], vec![big(0x10), big(0x11), big(0x12)]);
    let order = LoadOrder::from_names(["A.esm"]).unwrap();
    let key = PluginKey::new("A.esm").unwrap();
    let read = std::cell::Cell::new(0);
    let scan_until = |fails_at| {
        let file = Counted {
            file: Cursor::new(&bytes),
            read: &read,
            fails_at,
        };
        let mut loader = TableLoader::new(&order, LIMITS);
        loader.add(scan_plugin(&order, &key, file, &LIMITS).unwrap());
        loader.finish()
    };
    let loaded = scan_until(u64::MAX);
    assert_eq!((loaded.table.len(), loaded.problems.len()), (3, 0));
    assert!(read.get() < 300_000, "{} bytes were read", read.get());

    let loaded = scan_until(1_500_000);
    assert_eq!(loaded.table.len(), 2);
    assert!(matches!(
        faults(&loaded)[..],
        [("A.esm", Fault::Read { error: io::ErrorKind::TimedOut, offset })] if *offset > 2_000_000
    ));
}

fn body_of(bytes: &[u8], version: &RecordVersion<RecordPlace>) -> Vec<u8> {
    let record = BodyReader::new(Cursor::new(bytes)).record(version).unwrap();
    record.payload().unwrap().into_owned()
}

#[test]
fn a_body_is_read_when_it_is_asked_for_in_any_order() {
    let named = |form_id, name: &[u8]| RecordSpec::new(b"WEAP", form_id).sub(b"EDID", name);
    let bytes = plugin(
        &[],
        vec![
            named(0x10, b"One\0"),
            named(0x11, &[b'2'; 200_000]).body(Body::Zlib),
            named(0x12, b"Three\0"),
        ],
    );
    let loaded = load(&[("Base.esm", bytes.clone())]);
    let mut reader = BodyReader::new(Cursor::new(&bytes));
    for local in [0x12, 0x10, 0x11, 0x12, 0x12] {
        let version = loaded.table.winner(id(0, local)).unwrap();
        let record = reader.record(version).unwrap();
        assert_eq!(record.header.form_id.local().get(), local);
        assert_eq!(record.offset, version.handle.offset);
        let subs = record.subrecords().unwrap();
        assert_eq!(
            subs[0].data.len(),
            match local {
                0x10 => 4,
                0x11 => 200_000,
                _ => 6,
            }
        );
    }
}

#[test]
fn a_file_that_changed_under_the_table_is_found_out() {
    let bytes = plugin(&[], vec![weapon(0x10)]);
    let loaded = load(&[("Base.esm", bytes.clone())]);
    let version = loaded.table.winner(id(0, 0x10)).unwrap();
    assert_eq!(body_of(&bytes, version).len(), 16);
    let changed = [
        plugin(&[], vec![RecordSpec::new(b"ARMO", 0x10)]),
        plugin(&[], vec![weapon(0x11)]),
        plugin(&[], vec![deleted(weapon(0x10))]),
        // The header is still there and the body is cut.
        bytes[..bytes.len() - 1].to_vec(),
    ];
    for other in changed {
        let mut reader = BodyReader::new(Cursor::new(&other));
        assert_eq!(reader.record(version), Err(BodyError::Changed));
    }
    let mut reader = BodyReader::new(Cursor::new(&bytes[..10]));
    assert_eq!(
        reader.record(version),
        Err(BodyError::Read(io::ErrorKind::UnexpectedEof))
    );
}

#[test]
fn a_body_over_the_limit_is_refused_and_the_next_one_reads() {
    let bytes = plugin(
        &[],
        vec![
            RecordSpec::new(b"WEAP", 0x10).sub(b"DATA", &[0; 100]),
            weapon(0x11),
        ],
    );
    let loaded = load(&[("Base.esm", bytes.clone())]);
    let mut reader = BodyReader::with_limit(Cursor::new(&bytes), 105);
    let mut read = |local| reader.record(loaded.table.winner(id(0, local)).unwrap());
    assert_eq!(
        read(0x10),
        Err(BodyError::TooLarge {
            size: 106,
            limit: 105
        })
    );
    assert!(read(0x11).is_ok());
}

#[test]
fn a_problem_says_which_plugin_which_record_and_what_is_left_out() {
    let mut damaged = plugin(
        &["Gone.esm"],
        vec![weapon(0x0300_0010), weapon(0x10), weapon(0x0100_0011)],
    );
    damaged.truncate(damaged.len() - 1);
    let loaded = load(&[("Mod.esp", damaged), ("Text.esp", b"no".to_vec())]);
    let text: Vec<String> = loaded.problems.iter().map(ToString::to_string).collect();
    assert_eq!(
        text,
        [
            "Mod.esp: structure error at 0x54: GRUP declares 144 bytes, more than its container holds",
            "Mod.esp: WEAP 03000010 at 0x6c counts to master 4 and the plugin has 1; the record is left out",
            "Mod.esp: structure error at 0xbc: WEAP declares 16 bytes, more than its container holds; 39 bytes are left out",
            "Mod.esp: the master \"Gone.esm\" is not in the load order; records left out because of it: 1",
            "Text.esp: the file does not start with a plugin header record; the plugin is left out",
        ]
    );
}
