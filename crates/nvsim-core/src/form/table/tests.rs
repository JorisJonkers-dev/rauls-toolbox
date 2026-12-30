// SPDX-License-Identifier: GPL-3.0-only

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use nvdata_records::table::BodyError;
use nvdata_testkit::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::record_order::RecordOrder;
use proptest::collection::vec;
use proptest::prelude::*;

use super::super::testing::{
    Chest, Lid, Plugins, Weight, chest, deleted, id, kinds, lid, load, plugin, schema,
};
use super::*;
use crate::form::Forms;

const CHST: FormKind = Chest::KIND;
const LIDS: FormKind = Lid::KIND;

fn count(table: &FormTable, id: FormId) -> Option<u32> {
    table.get::<Chest>(id).map(|chest| chest.count)
}

fn ids<F: Form>(table: &FormTable) -> Vec<FormId> {
    table.ids_of::<F>().collect()
}

/// A chest whose data is two bytes short.
fn short(form_id: u32) -> RecordSpec {
    RecordSpec::new(b"CHST", form_id).sub(b"DATA", &[1, 0])
}

fn told(problems: &[FormProblem]) -> Vec<String> {
    problems.iter().map(ToString::to_string).collect()
}

#[test]
fn a_form_is_made_from_the_winning_record() {
    let built = load(&[
        ("Base.esm", &[], &[chest(0x10, 1), chest(0x11, 2)]),
        ("Lids.esm", &[], &[lid(0x20, "oak")]),
        // Its masters are not in load order, so 00 is the plugin with the lids and 01 the one with the chests.
        (
            "Mod.esp",
            &["Lids.esm", "Base.esm"],
            &[chest(0x0100_0010, 7).sub(b"LIDF", &0x20_u32.to_le_bytes())],
        ),
    ]);
    assert_eq!(built.problems, []);
    let changed = built.table.get::<Chest>(id(0, 0x10)).unwrap();
    assert_eq!(changed.count, 7);
    // The id in the record counts in the masters of the plugin that wins, not in those of the plugin that made it.
    let oak = changed.lid.unwrap();
    assert_eq!(oak, id(1, 0x20));
    assert_eq!(built.table.get::<Lid>(oak), Some(&Lid("oak".to_owned())));
    assert_eq!(count(&built.table, id(0, 0x11)), Some(2));
}

#[test]
fn a_record_that_cannot_be_read_is_a_problem_and_the_rest_loads() {
    let built = load(&[
        ("Base.esm", &[], &[chest(0x10, 1), chest(0x11, 2)]),
        (
            "Mod.esp",
            &["Base.esm"],
            &[short(0x10), chest(0x0100_0010, 3)],
        ),
    ]);
    assert_eq!(
        told(&built.problems),
        [
            "Mod.esp: CHST Base.esm:000010 is left out: DATA does not fit its layout: count: needs 4 bytes, 2 left"
        ]
    );
    // The version that the plugin replaced does not come back.
    assert_eq!(built.table.get::<Chest>(id(0, 0x10)), None);
    assert_eq!(built.table.kind(id(0, 0x10)), None);
    assert_eq!(ids::<Chest>(&built.table), [id(0, 0x11), id(1, 0x10)]);
    assert_eq!(count(&built.table, id(1, 0x10)), Some(3));
}

#[test]
fn a_deleted_record_is_no_form_and_no_problem() {
    let built = load(&[
        ("Base.esm", &[], &[chest(0x10, 1), chest(0x11, 2)]),
        // A record that is marked deleted has no body to read.
        (
            "Gone.esp",
            &["Base.esm"],
            &[
                deleted(RecordSpec::new(b"CHST", 0x10)),
                deleted(RecordSpec::new(b"CHST", 0x11)),
            ],
        ),
        ("Back.esp", &["Base.esm"], &[chest(0x11, 5)]),
    ]);
    assert_eq!(built.problems, []);
    assert_eq!(built.table.kind(id(0, 0x10)), None);
    assert_eq!(ids::<Chest>(&built.table), [id(0, 0x11)]);
    assert_eq!(count(&built.table, id(0, 0x11)), Some(5));
}

#[test]
fn a_type_of_record_without_a_form_is_no_problem() {
    let plugins = Plugins::new(vec![
        ("Base.esm", plugin(&[], &[RecordSpec::new(b"ROPE", 0x10)])),
        ("Mod.esp", plugin(&["Base.esm"], &[chest(0x0100_0010, 1)])),
    ]);
    let built = plugins.forms(&kinds());
    assert_eq!(built.problems, []);
    assert_eq!(built.table.kind(id(0, 0x10)), None);
    assert_eq!(ids::<Chest>(&built.table), [id(1, 0x10)]);
}

#[test]
fn the_kind_is_that_of_the_version_in_play() {
    let built = load(&[
        ("Base.esm", &[], &[chest(0x10, 1), chest(0x11, 1)]),
        ("Mod.esp", &["Base.esm"], &[lid(0x10, "ash")]),
    ]);
    assert_eq!(built.table.kind(id(0, 0x10)), Some(LIDS));
    assert_eq!(built.table.kind(id(0, 0x11)), Some(CHST));
    // Asked for as another kind it is not there.
    assert_eq!(built.table.get::<Chest>(id(0, 0x10)), None);
    assert!(built.table.get::<Lid>(id(0, 0x10)).is_some());
}

#[test]
fn the_ids_of_a_kind_come_in_their_order_and_not_in_that_of_the_files() {
    let built = load(&[
        ("Base.esm", &[], &[chest(0x30, 1), chest(0x20, 2)]),
        (
            "Mod.esp",
            &["Base.esm"],
            &[
                chest(0x0100_0002, 3),
                lid(0x0100_0001, "elm"),
                chest(0x20, 4),
            ],
        ),
    ]);
    let chests = [id(0, 0x20), id(0, 0x30), id(1, 2)];
    assert_eq!(ids::<Chest>(&built.table), chests);
    assert_eq!(ids::<Lid>(&built.table), [id(1, 1)]);
    assert_eq!(
        chests.map(|id| count(&built.table, id)),
        [4, 1, 3].map(Some)
    );
}

/// The cell, the worldspace and the topic that a chest is in.
#[derive(Debug, PartialEq)]
struct Home(Option<FormId>, Option<FormId>, Option<FormId>);

impl Form for Home {
    const KIND: FormKind = CHST;

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        Ok(Self(record.cell(), record.world(), record.topic()))
    }
}

#[test]
fn a_converter_gets_the_cell_the_worldspace_and_the_topic_that_the_record_is_in() {
    let children = |kind, of: u32| GroupSpec::new(kind, of.to_le_bytes());
    let cell = |id| RecordSpec::new(b"CELL", id);
    let group = GroupSpec::top(b"WRLD")
        .record(RecordSpec::new(b"WRLD", 1))
        .group(
            children(1, 1)
                .record(cell(2))
                .group(children(6, 2).record(chest(0x10, 1))),
        )
        .record(chest(0x11, 1));
    let topic = GroupSpec::top(b"DIAL")
        .record(RecordSpec::new(b"DIAL", 3))
        .group(children(7, 3).record(chest(0x12, 1)));
    let file = PluginFile::new().group(group).group(topic).build();
    let files = Plugins::new(vec![("Base.esm", file)]);
    let mut kinds = FormKinds::new();
    kinds.add::<Home>();
    let table = files.forms(&kinds).table;
    let home = |local| table.get::<Home>(id(0, local)).unwrap();
    assert_eq!(*home(0x10), Home(Some(id(0, 2)), Some(id(0, 1)), None));
    assert_eq!(*home(0x11), Home(None, None, None));
    assert_eq!(*home(0x12), Home(None, None, Some(id(0, 3))));
}

#[test]
fn two_forms_for_one_type_of_record_are_made_from_one_reading() {
    let files = Plugins::new(vec![(
        "Base.esm",
        plugin(&[], &[chest(0x10, 1), short(0x11), chest(0x12, 0)]),
    )]);
    let mut kinds = kinds();
    kinds.add::<Weight>();
    let opened = AtomicUsize::new(0);
    let open = |name: &PluginKey| {
        opened.fetch_add(1, Ordering::Relaxed);
        Ok(files.file(name))
    };
    let (table, problems) =
        FormTable::build(&kinds, &files.order, &files.loaded, &schema(), open).unwrap();
    assert_eq!(opened.into_inner(), 1);
    assert_eq!(count(&table, id(0, 0x10)), Some(1));
    assert_eq!(table.get::<Weight>(id(0, 0x10)), Some(&Weight(10)));
    // Nobody can read the second one, which is one problem. The third one has no weight and is a chest all the same.
    assert_eq!(
        told(&problems),
        [
            "Base.esm: CHST Base.esm:000011 is left out: DATA does not fit its layout: count: needs 4 bytes, 2 left",
            "Base.esm: CHST Base.esm:000012 is left out in part: DATA weighs nothing",
        ]
    );
    assert_eq!(table.get::<Weight>(id(0, 0x12)), None);
    assert_eq!(table.kind(id(0, 0x12)), Some(CHST));
    assert_eq!(table.kind(id(0, 0x11)), None);
    assert_eq!(ids::<Chest>(&table), [id(0, 0x10), id(0, 0x12)]);
    assert_eq!(ids::<Weight>(&table), [id(0, 0x10)]);
    assert_eq!(
        format!("{table:?}"),
        "{RecordKind(CHST): 2, RecordKind(CHST): 1, RecordKind(LIDS): 0}"
    );
}

#[test]
fn a_form_twice_and_two_that_play_can_change_are_refused_before_anything_is_read() {
    let refused = |add: fn(&mut FormKinds)| {
        let plugins = Plugins::new(vec![("Base.esm", plugin(&[], &[chest(0x10, 1)]))]);
        let mut kinds = kinds();
        add(&mut kinds);
        let open = |_: &PluginKey| -> io::Result<io::Cursor<&[u8]>> { panic!("nothing is read") };
        let built = FormTable::build(&kinds, &plugins.order, &plugins.loaded, &schema(), open);
        built.unwrap_err().to_string()
    };
    assert_eq!(
        refused(FormKinds::add::<Lid>),
        "`nvsim_core::form::testing::Lid` is added twice for LIDS records"
    );
    assert_eq!(
        refused(FormKinds::add_changeable::<Weight>),
        "both `nvsim_core::form::testing::Chest` and `nvsim_core::form::testing::Weight` are made from CHST records, \
         and play can change only one of them"
    );
}

#[test]
#[should_panic(
    expected = "the forms made from CHST records are `nvsim_core::form::testing::Chest` \
                           and not `nvsim_core::form::testing::Weight`"
)]
fn asking_with_another_type_for_the_same_records_is_a_fault() {
    let _ = load(&[]).table.get::<Weight>(id(0, 0x10));
}

#[test]
fn a_file_that_does_not_open_is_one_problem_and_the_rest_loads() {
    let plugins = Plugins::new(vec![
        ("Base.esm", plugin(&[], &[chest(0x10, 1), chest(0x11, 2)])),
        (
            "Mod.esp",
            plugin(
                &["Base.esm"],
                &[
                    chest(0x10, 3),
                    chest(0x0100_0010, 4),
                    RecordSpec::new(b"ROPE", 0x0100_0011),
                ],
            ),
        ),
    ]);
    let open = |plugin: &PluginKey| match plugin.as_str() {
        "Mod.esp" => Err(io::ErrorKind::PermissionDenied.into()),
        _ => Ok(plugins.file(plugin)),
    };
    let (table, problems) =
        FormTable::build(&kinds(), &plugins.order, &plugins.loaded, &schema(), open).unwrap();
    assert_eq!(
        told(&problems),
        ["Mod.esp: the file does not open (permission denied); records left out because of it: 2"]
    );
    assert_eq!(ids::<Chest>(&table), [id(0, 0x11)]);
}

#[test]
fn every_file_with_a_record_that_counts_is_opened_once_in_a_small_game() {
    let plugins = Plugins::new(vec![
        ("Base.esm", plugin(&[], &[chest(0x10, 1), chest(0x11, 2)])),
        ("Rope.esp", plugin(&[], &[RecordSpec::new(b"ROPE", 0x10)])),
        ("Lost.esp", plugin(&["Base.esm"], &[chest(0x10, 3)])),
        // The lowest id of all is in the last plugin.
        (
            "Mod.esp",
            plugin(&["Base.esm"], &[chest(0x10, 4), chest(0x0100_0010, 5)]),
        ),
    ]);
    let opened = Mutex::new(Vec::new());
    let open = |plugin: &PluginKey| {
        opened.lock().unwrap().push(plugin.to_string());
        Ok(plugins.file(plugin))
    };
    let (table, problems) =
        FormTable::build(&kinds(), &plugins.order, &plugins.loaded, &schema(), open).unwrap();
    assert_eq!(problems, []);
    assert_eq!(opened.into_inner().unwrap(), ["Base.esm", "Mod.esp"]);
    assert_eq!(table.ids_of::<Chest>().len(), 3);
}

#[test]
fn the_problems_of_a_plugin_come_in_the_order_of_its_file_up_to_a_limit() {
    let wrong = |count| -> Vec<RecordSpec> { (1..=count).rev().map(short).collect() };
    let built = load(&[
        ("Many.esm", &[], &wrong(103)),
        ("Full.esp", &[], &wrong(100)),
    ]);
    let records: Vec<String> = built
        .problems
        .iter()
        .map(|problem| match &problem.fault {
            FormFault::Record { record, .. } => record.to_string(),
            other => format!("{}: {other}", problem.plugin),
        })
        .collect();
    // The second plugin has a limit of its own, and nothing is left to count.
    let first = |plugin, last: u32| {
        let ids = (last - 99..=last).rev();
        ids.map(move |local| format!("{plugin}:{local:06X}"))
    };
    let told: Vec<String> = first("Many.esm", 103)
        .chain(["Many.esm: 3 more records are left out or left out in part".to_owned()])
        .chain(first("Full.esp", 100))
        .collect();
    assert_eq!(records, told);
    assert_eq!(ids::<Chest>(&built.table), []);
}

#[test]
fn a_body_that_cannot_be_read_is_the_problem_of_its_record() {
    let cut = RecordSpec::new(b"CHST", 0x0100_0011).sub(b"DATA", &[9; 10]);
    let mut plugins = Plugins::new(vec![
        ("Base.esm", plugin(&[], &[chest(0x10, 1), chest(0x11, 2)])),
        (
            "Mod.esp",
            plugin(
                &["Base.esm"],
                &[cut, chest(0x0100_0012, 3).body(Body::Zlib)],
            ),
        ),
    ]);
    // After the table was built, one file says that a subrecord is longer than its record, and another holds a lid
    // where a chest was.
    let at = |bytes: &[u8], what: &[u8]| {
        let mut windows = bytes.windows(what.len());
        windows.position(|window| window == what).unwrap()
    };
    let size = at(&plugins.files[1], b"DATA\x0A\0") + 4;
    plugins.files[1][size] = 11;
    let name = at(&plugins.files[0], b"CHST\x0A\0\0\0");
    plugins.files[0][name..name + 4].copy_from_slice(b"LIDS");
    let built = plugins.forms(&kinds());

    let faults: Vec<_> = built
        .problems
        .iter()
        .map(|problem| &problem.fault)
        .collect();
    assert!(
        matches!(
            &faults[..],
            [
                FormFault::Record {
                    error: FormError::Body(BodyError::Changed),
                    ..
                },
                FormFault::Record {
                    error: FormError::Container(_),
                    ..
                }
            ]
        ),
        "{faults:?}"
    );
    assert_eq!(ids::<Chest>(&built.table), [id(0, 0x11), id(1, 0x12)]);
    assert_eq!(count(&built.table, id(1, 0x12)), Some(3));
}

#[test]
#[should_panic(expected = "the record table has a plugin at 01 and the load order has none")]
fn a_table_of_another_load_order_is_a_fault() {
    let mut plugins = Plugins::new(vec![
        ("Base.esm", plugin(&[], &[])),
        ("Mod.esp", plugin(&[], &[chest(0x10, 1)])),
    ]);
    plugins.order = LoadOrder::from_names(["Base.esm"]).unwrap();
    let _ = plugins.forms(&kinds());
}

/// Any record of the generated load orders: the length of its one subrecord.
struct Length<const KIND: usize>(usize);

/// Two of the types that the generated load orders use, one of them deep inside groups.
const PLANNED: [[u8; 4]; 2] = [*b"MISC", *b"REFR"];

impl<const KIND: usize> Form for Length<KIND> {
    const KIND: FormKind = FormKind::new(PLANNED[KIND]);

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        Ok(Self(record.subrecords()[0].data.len()))
    }
}

#[test]
fn every_record_in_play_of_generated_load_orders_has_its_form() {
    let plan = RecordOrder::generated(300, 6_000, 4);
    let files = plan.plugins.iter().enumerate();
    let plugins = Plugins::new(
        files
            .map(|(at, plugin)| (plugin.name.as_str(), plan.file(at).build()))
            .collect(),
    );
    let mut kinds = FormKinds::new();
    kinds.add::<Length<0>>();
    kinds.add::<Length<1>>();
    let built = plugins.forms(&kinds);
    assert_eq!(built.problems, []);

    let forms = Forms::new(&built.table);
    let mut held = [0, 0];
    for version in plugins.loaded.table.objects() {
        let at = version.plugin.position().unwrap();
        let planned = plan.plugins[at].records.iter().find(|record| {
            plugins.order.key_of(version.id.slot()).unwrap().as_str()
                == plan.plugins[record.owner].name
                && record.local == version.id.local().get()
        });
        let size = planned.unwrap().size as usize;
        let length = match version.kind.signature() {
            [b'M', ..] => {
                held[0] += 1;
                forms.get::<Length<0>>(version.id).map(|form| form.0)
            }
            [b'R', ..] => {
                held[1] += 1;
                forms.get::<Length<1>>(version.id).map(|form| form.0)
            }
            _ => {
                assert_eq!(forms.kind(version.id), None);
                continue;
            }
        };
        assert_eq!(length, Some(size), "{}", version.id);
        assert_eq!(forms.kind(version.id), Some(version.kind));
    }
    assert!(held[0] > 500 && held[1] > 500, "{held:?}");
    let ids: [Vec<FormId>; 2] = [
        forms.ids_of::<Length<0>>().collect(),
        forms.ids_of::<Length<1>>().collect(),
    ];
    for (count, ids) in held.into_iter().zip(ids) {
        assert_eq!(ids.len(), count);
        assert!(ids.is_sorted());
    }
}

#[test]
fn a_form_takes_24_bytes_besides_its_own() {
    let built = load(&[(
        "Base.esm",
        &[],
        &[chest(1, 1), chest(2, 2), chest(3, 3), chest(4, 4)],
    )]);
    assert_eq!(size_of::<FormId>() + size_of::<(FormId, FormKind)>(), 24);
    let column = &built.table.columns[&CHST][0];
    let forms: &Vec<Chest> = column.forms.downcast_ref().unwrap();
    assert_eq!(
        [
            column.ids.capacity(),
            forms.capacity(),
            built.table.records.capacity()
        ],
        [4, 4, 4]
    );
}

#[test]
fn a_table_can_be_shared_between_threads_and_shows_what_it_holds() {
    fn shared<T: Send + Sync>(_: &T) {}
    let built = load(&[("Base.esm", &[], &[chest(1, 1), chest(2, 2)])]);
    shared(&built.table);
    assert_eq!(
        format!("{:?}", built.table),
        "{RecordKind(CHST): 2, RecordKind(LIDS): 0}"
    );
}

/// The table and the problems of these plugins, read by so many threads in pieces of so many records. The file `Gone.esp` does
/// not open.
fn built(plugins: &Plugins, how: [usize; 2]) -> (FormTable, Vec<FormProblem>) {
    let mut kinds = kinds();
    kinds.add::<Weight>();
    let open = |plugin: &PluginKey| match plugin.as_str() {
        "Gone.esp" => Err(io::ErrorKind::PermissionDenied.into()),
        _ => Ok(plugins.file(plugin)),
    };
    let Plugins { order, loaded, .. } = plugins;
    FormTable::build_with(how, &kinds, order, loaded, &schema(), open).unwrap()
}

/// Everything that a table and its problems say.
fn all((table, problems): &(FormTable, Vec<FormProblem>)) -> [Vec<String>; 2] {
    let records = table.records.iter().map(|(id, kind)| {
        let [chest, weight] = [
            table.get::<Chest>(*id).map(|it| it.count),
            table.get(*id).map(|Weight(it)| *it),
        ];
        let lid = table.get::<Lid>(*id);
        format!("{id} {kind}: {chest:?} {weight:?} {lid:?}")
    });
    let counts = format!("{table:?}");
    [records.chain([counts]).collect(), told(problems)]
}

#[test]
fn the_table_and_the_problems_do_not_depend_on_the_threads_or_the_pieces() {
    // Every second record is wrong, and in the last plugin some are wrong in part.
    let many = (1..=300).map(|local| match local % 2 {
        0 => short(local),
        _ => chest(local, local),
    });
    let own = |local: u32| chest(0x0100_0000 + local, local % 3);
    let changed = (1..=50).map(|local| lid(local, "oak"));
    let mut plugins = Plugins::new(vec![
        ("Many.esm", plugin(&[], &many.collect::<Vec<_>>())),
        (
            "Gone.esp",
            plugin(&[], &[1, 2, 3, 4, 5].map(|local| chest(local, 1))),
        ),
        (
            "Cut.esp",
            plugin(
                &[],
                &(1..=40).map(|local| chest(local, 1)).collect::<Vec<_>>(),
            ),
        ),
        (
            "Last.esp",
            plugin(
                &["Many.esm"],
                &changed.chain((1..=30).map(own)).collect::<Vec<_>>(),
            ),
        ),
    ]);
    // Somebody has cut it off since it was looked at.
    let half = plugins.files[2].len() / 2;
    plugins.files[2].truncate(half);

    let alone = all(&built(&plugins, [1, usize::MAX]));
    let [_, problems] = &alone;
    let of = |plugin: &str| problems.iter().filter(|it| it.starts_with(plugin)).count();
    // The records that the last plugin replaced are not wrong any more: 125 are, of which 100 are told.
    assert_eq!(["Many.esm", "Gone.esp", "Last.esp"].map(of), [101, 1, 10]);
    assert!((15..25).contains(&of("Cut.esp")), "{problems:#?}");
    for threads in [1, 2, 3, 16] {
        for piece in [1, 7, 64_000] {
            let same = all(&built(&plugins, [threads, piece])) == alone;
            assert!(same, "{threads} threads with {piece} records in a piece");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn any_plugins_give_one_table_for_one_thread_and_for_many(
        files in vec(vec((1_u32..40, 0_u32..5), 0..30), 1..5),
        threads in 2_usize..9,
        piece in 1_usize..20,
    ) {
        const NAMES: [&str; 4] = ["Base.esm", "Gone.esp", "Next.esp", "Last.esp"];
        let record = |&(local, what): &(u32, u32)| match what {
            0 => short(local),
            1 => lid(local, "elm"),
            2 => deleted(chest(local, 1)),
            count => chest(local, count - 3),
        };
        let files = NAMES.into_iter().zip(&files).map(|(name, records)| {
            // Every plugin but the first one changes the records of the first one.
            let masters: &[&str] = if name == NAMES[0] { &[] } else { &NAMES[..1] };
            (name, plugin(masters, &records.iter().map(record).collect::<Vec<_>>()))
        });
        let plugins = Plugins::new(files.collect());
        prop_assert_eq!(all(&built(&plugins, [threads, piece])), all(&built(&plugins, [1, usize::MAX])));
    }
}

#[test]
fn while_one_thread_is_slow_two_pieces_of_every_other_one_wait_and_no_more() {
    let fast: Vec<_> = (1..=60).map(|local| chest(local, 1)).collect();
    let plugins = Plugins::new(vec![
        ("Slow.esm", plugin(&[], &[chest(0x10, 1)])),
        ("Fast.esp", plugin(&[], &fast)),
    ]);
    let (opened, waited) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let open = |plugin: &PluginKey| {
        if plugin.as_str() == "Fast.esp" {
            opened.fetch_add(1, Ordering::SeqCst);
        } else {
            let begins = Instant::now();
            while opened.load(Ordering::SeqCst) < 6 && begins.elapsed() < Duration::from_secs(20) {
                std::thread::sleep(Duration::from_millis(1));
            }
            // They would go on now if they did.
            std::thread::sleep(Duration::from_millis(50));
            waited.store(opened.load(Ordering::SeqCst), Ordering::SeqCst);
        }
        Ok(plugins.file(plugin))
    };
    let Plugins { order, loaded, .. } = &plugins;
    // Each piece is one record, so a file is opened once for each.
    let (table, problems) =
        FormTable::build_with([4, 1], &kinds(), order, loaded, &schema(), open).unwrap();
    assert_eq!(waited.into_inner(), 3 * 2);
    assert_eq!((table.ids_of::<Chest>().len(), problems), (61, vec![]));
}

/// A form with a fault in its code.
#[derive(Debug)]
struct Faulty;

impl Form for Faulty {
    const KIND: FormKind = CHST;

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        assert_ne!(record.id(), id(0, 7), "made to fail");
        Ok(Self)
    }
}

#[test]
#[should_panic(expected = "a scoped thread panicked")]
fn a_fault_in_one_thread_ends_the_others_too() {
    let records: Vec<_> = (1..=60).map(|local| chest(local, 1)).collect();
    let plugins = Plugins::new(vec![("Base.esm", plugin(&[], &records))]);
    let mut kinds = FormKinds::new();
    kinds.add::<Faulty>();
    let Plugins { order, loaded, .. } = &plugins;
    let open = |plugin: &PluginKey| Ok(plugins.file(plugin));
    let _ = FormTable::build_with([4, 1], &kinds, order, loaded, &schema(), open);
}
