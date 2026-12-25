// SPDX-License-Identifier: GPL-3.0-only

//! The table of a load order through the public API (T1): against the plan of generated load orders, at 5,000 plugins,
//! and with plugins that are damaged at random.

use std::collections::BTreeMap;
use std::io::Cursor;

use nvdata_records::table::{BodyReader, Fault, Limits, LoadedTable, TableLoader, scan_plugin};
use nvdata_resolve::{FormId, FormKey, LoadOrder, LocalId, PluginKey, RecordKind};
use nvdata_testkit::record_order::RecordOrder;
use nvdata_testkit::rng::Rng;
use proptest::prelude::*;

/// What a version of a record should be: its plugin, its kind and whether it is deleted.
type Planned = (usize, RecordKind, bool);

fn order_of(plan: &RecordOrder) -> LoadOrder {
    LoadOrder::from_names(plan.plugins.iter().map(|plugin| &plugin.name)).unwrap()
}

fn key_of(plan: &RecordOrder, at: usize) -> PluginKey {
    PluginKey::new(&plan.plugins[at].name).unwrap()
}

/// Loads the plugins of a plan in this order of reading; `file` gives the bytes of each.
fn load(
    plan: &RecordOrder,
    reading: impl IntoIterator<Item = usize>,
    file: impl Fn(usize) -> Vec<u8>,
) -> LoadedTable {
    let order = order_of(plan);
    let limits = Limits::DEFAULT;
    let mut loader = TableLoader::new(&order, limits);
    for at in reading {
        let source = Cursor::new(file(at));
        loader.add(scan_plugin(&order, &key_of(plan, at), source, &limits).unwrap());
    }
    let mut table = loader.finish();
    // A plan does not say in which cell a reference is, so the groups around them name none.
    table
        .problems
        .retain(|problem| !matches!(problem.fault, Fault::LostGroups { .. }));
    table
}

/// The versions of every record as the plan has them, in load order.
fn planned(plan: &RecordOrder, order: &LoadOrder) -> BTreeMap<FormId, Vec<Planned>> {
    let mut records: BTreeMap<FormId, Vec<Planned>> = BTreeMap::new();
    for (at, plugin) in plan.plugins.iter().enumerate() {
        for record in &plugin.records {
            let owner = key_of(plan, record.owner);
            let key = FormKey::new(owner, LocalId::new(record.local).unwrap());
            records
                .entry(order.from_key(&key).unwrap())
                .or_default()
                .push((at, RecordKind::new(record.kind), record.deleted));
        }
    }
    records
}

fn assert_as_planned(plan: &RecordOrder, loaded: &LoadedTable) {
    let expected = planned(plan, &order_of(plan));
    assert_eq!(loaded.problems, []);
    assert_eq!(loaded.table.len(), expected.len());
    for (versions, (id, planned)) in loaded.table.records().zip(&expected) {
        assert_eq!(versions[0].id, *id);
        let found: Vec<Planned> = versions
            .iter()
            .map(|version| {
                let at = version.plugin.position().unwrap();
                (at, version.kind, version.deleted)
            })
            .collect();
        assert_eq!(found, *planned);
        assert_eq!(loaded.table.versions(*id), versions);
        assert_eq!(loaded.table.winner(*id), versions.last());
        let (_, _, deleted) = planned[planned.len() - 1];
        assert_eq!(loaded.table.object(*id).is_none(), deleted);
    }
}

#[test]
fn generated_load_orders_give_the_table_of_their_plan_in_any_order_of_reading() {
    for seed in 1..=20 {
        let plan = RecordOrder::generated(12, 900, seed);
        let file = |at| plan.file(at).build();
        let loaded = load(&plan, 0..12, file);
        assert_as_planned(&plan, &loaded);
        assert_eq!(load(&plan, (0..12).rev(), file), loaded, "seed {seed}");
        assert_eq!(load(&plan, (0..12).map(|n| n * 5 % 12), file), loaded);
    }
}

#[test]
fn five_thousand_plugins_build_a_table() {
    let plan = RecordOrder::generated(5_000, 40_000, 7);
    let loaded = load(&plan, 0..5_000, |at| plan.file(at).build());
    assert_as_planned(&plan, &loaded);
    let beyond = loaded.table.winners().filter(|v| v.plugin.get() > 255);
    assert!(beyond.count() > 10_000);
}

#[test]
fn the_body_of_every_winner_is_the_one_its_plugin_holds() {
    let plan = RecordOrder::generated(8, 500, 5);
    let files: Vec<Vec<u8>> = (0..8).map(|at| plan.file(at).build()).collect();
    let loaded = load(&plan, 0..8, |at| files[at].clone());
    let mut sizes = BTreeMap::new();
    for (at, plugin) in plan.plugins.iter().enumerate() {
        for record in &plugin.records {
            sizes.insert((at, record.owner, record.local), record.size);
        }
    }
    let mut readers: Vec<_> = files
        .iter()
        .map(|f| BodyReader::new(Cursor::new(f)))
        .collect();
    for winner in loaded.table.winners() {
        let at = winner.plugin.position().unwrap();
        let record = readers[at].record(winner).unwrap();
        let subs = record.subrecords().unwrap();
        let size = sizes[&(
            at,
            winner.id.slot().position().unwrap(),
            winner.id.local().get(),
        )];
        assert_eq!(subs[0].data.len(), size as usize);
    }
}

/// Damages a file: some bytes are changed, or it is cut, or a piece of it is there twice.
fn damage(bytes: &mut Vec<u8>, seed: u64) {
    let mut rng = Rng::new(seed);
    let length = u32::try_from(bytes.len()).unwrap();
    let place = |rng: &mut Rng| rng.below(length) as usize;
    match rng.below(4) {
        0 => bytes.truncate(place(&mut rng)),
        1 => {
            let from = place(&mut rng);
            let piece = bytes[from..].to_vec();
            let into = place(&mut rng);
            bytes.splice(into..into, piece);
        }
        _ => {
            for _ in 0..=rng.below(8) {
                let at = place(&mut rng);
                bytes[at] = u8::try_from(rng.below(256)).unwrap();
            }
        }
    }
}

proptest! {
    #[test]
    fn a_damaged_plugin_takes_nothing_from_the_others(seed in 1..u64::MAX, damaged in 0..5_usize) {
        let plan = RecordOrder::generated(5, 120, seed);
        let file = |at| {
            let mut bytes = plan.file(at).build();
            if at == damaged {
                damage(&mut bytes, seed);
            }
            bytes
        };
        let loaded = load(&plan, 0..5, file);
        prop_assert_eq!(&load(&plan, [3, 1, 4, 0, 2], file), &loaded);
        for (id, versions) in planned(&plan, &order_of(&plan)) {
            let others = versions.iter().filter(|(at, ..)| *at != damaged).count();
            let found = loaded.table.versions(id);
            let kept = found.iter().filter(|v| v.plugin.position() != Some(damaged)).count();
            prop_assert_eq!(kept, others);
        }
        let name = &plan.plugins[damaged].name;
        for problem in &loaded.problems {
            // A master that lost a record makes that record one of the plugin that changes it, and a changed type shows
            // in the plugin after it.
            let of_the_damage = matches!(problem.fault, Fault::NotInMaster { .. } | Fault::KindChanged { .. });
            prop_assert!(of_the_damage || problem.plugin.as_str() == name, "{}", problem);
        }
    }

    #[test]
    fn no_bytes_make_a_scan_panic(bytes in proptest::collection::vec(any::<u8>(), 0..400), header in any::<bool>()) {
        let order = LoadOrder::from_names(["A.esm"]).unwrap();
        let key = PluginKey::new("A.esm").unwrap();
        let mut file = Vec::new();
        if header {
            // A header record with no data, so that the walk reaches the bytes after it.
            file.extend_from_slice(b"TES4");
            file.extend_from_slice(&[0; 20]);
        }
        file.extend_from_slice(&bytes);
        let limits = Limits::DEFAULT;
        let mut loader = TableLoader::new(&order, limits);
        loader.add(scan_plugin(&order, &key, Cursor::new(&file), &limits).unwrap());
        let loaded = loader.finish();
        prop_assert!(loaded.table.version_count() * 24 <= file.len());
        let mut reader = BodyReader::new(Cursor::new(&file));
        for winner in loaded.table.winners() {
            prop_assert!(reader.record(winner).is_ok());
        }
    }
}
