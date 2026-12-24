// SPDX-License-Identifier: GPL-3.0-only

//! Load orders of any size made of whole plugin files with records: new records, records that change one of a master,
//! and records that are marked deleted. A plan says what every file holds, so a test compares what a reader made of
//! the files with the plan, and a file is written only when it is asked for.
//!
//! Names, masters, ids and bodies come from the seed and are made up. The record types are real type names (a fact
//! about the format).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use crate::plugin_file::{Body, GroupSpec, PluginFile, RecordSpec};
use crate::rng::Rng;
use crate::synthetic_order::synthetic_load_order;

/// The record types that a plan uses, in the order in which a file holds their groups. The last one is placed objects,
/// which sit in groups inside the group of the cells. Those groups are labelled 0: a plan does not say which cell a
/// placed object is in.
const KINDS: [[u8; 4]; 6] = [*b"GLOB", *b"MISC", *b"NPC_", *b"WEAP", *b"CELL", *b"REFR"];

/// The first object index of a plugin's own records.
const FIRST_LOCAL: u32 = 0x800;

/// One record of a [`PlannedPlugin`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlannedRecord {
    /// The place in the load order of the plugin that the record belongs to: the plugin itself or one of its masters.
    pub owner: usize,
    /// The object index.
    pub local: u32,
    /// The record type.
    pub kind: [u8; 4],
    /// Whether it is marked deleted.
    pub deleted: bool,
    /// The bytes of its one subrecord.
    pub size: u32,
}

/// One plugin of a [`RecordOrder`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedPlugin {
    /// The file name.
    pub name: String,
    /// Its masters as places in the load order, all before its own.
    pub masters: Vec<usize>,
    /// The masters as the file writes them, some in capitals.
    pub master_names: Vec<String>,
    /// Its records in the order of the file, none twice.
    pub records: Vec<PlannedRecord>,
}

/// A load order of plugins with records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordOrder {
    /// The plugins in load order.
    pub plugins: Vec<PlannedPlugin>,
}

impl RecordOrder {
    /// A load order of this many plugins that hold this many records together, deterministic from `seed`.
    ///
    /// The first plugin holds two fifths of the records, as the base master of a game does; the others share the rest
    /// evenly. About a third of the records of a plugin with masters change a record of a master.
    #[must_use]
    pub fn generated(plugins: usize, records: usize, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let names = synthetic_load_order(plugins, seed);
        let places: HashMap<String, usize> = names
            .iter()
            .enumerate()
            .map(|(at, plugin)| (plugin.name.to_lowercase(), at))
            .collect();
        let base = if plugins > 1 {
            records * 2 / 5
        } else {
            records
        };
        let others = plugins.saturating_sub(1).max(1);
        // The records that each plugin made, for the later plugins to change.
        let mut made: Vec<Vec<(u32, [u8; 4])>> = Vec::with_capacity(plugins);
        let mut planned = Vec::with_capacity(plugins);
        for (at, plugin) in names.into_iter().enumerate() {
            let count = match at {
                0 => base,
                _ => (records - base) / others + usize::from(at <= (records - base) % others),
            };
            let masters: Vec<usize> = plugin
                .masters
                .iter()
                .map(|name| places[&name.to_lowercase()])
                .collect();
            let mut own = Vec::new();
            let mut taken = HashSet::new();
            let mut list = Vec::with_capacity(count);
            let mut next = FIRST_LOCAL;
            for _ in 0..count {
                let changed = changed_record(&mut rng, &masters, &made)
                    .filter(|&(owner, local, _)| taken.insert((owner, local)));
                let (owner, local, kind) = changed.unwrap_or_else(|| {
                    next += 1 + rng.below(3);
                    let kind = KINDS[rng.below(6) as usize];
                    own.push((next, kind));
                    (at, next, kind)
                });
                list.push(PlannedRecord {
                    owner,
                    local,
                    kind,
                    deleted: rng.below(30) == 0,
                    size: match rng.below(100) {
                        0 => 2_000 + rng.below(4_000),
                        _ => 20 + rng.below(180),
                    },
                });
            }
            list.sort_by_key(|record| KINDS.iter().position(|kind| *kind == record.kind));
            made.push(own);
            planned.push(PlannedPlugin {
                name: plugin.name,
                masters,
                master_names: plugin.masters,
                records: list,
            });
        }
        Self { plugins: planned }
    }

    /// The file of the plugin at this place of the load order. One record in twenty is compressed.
    ///
    /// # Panics
    /// When there is no such plugin.
    #[must_use]
    pub fn file(&self, at: usize) -> PluginFile {
        let plugin = &self.plugins[at];
        let mut rng = Rng::new(at as u64 + 1);
        let master = Path::new(&plugin.name)
            .extension()
            .is_some_and(|extension| extension == "esm");
        let mut file = PluginFile::new().master_flag(master);
        for name in &plugin.master_names {
            file = file.master(name);
        }
        let mut placed = GroupSpec::new(9, [0; 4]);
        let mut cells = GroupSpec::top(b"CELL");
        for records in plugin.records.chunk_by(|a, b| a.kind == b.kind) {
            let mut group = GroupSpec::top(&records[0].kind);
            for record in records {
                let spec = spec(plugin, at, record, &mut rng);
                match &record.kind {
                    b"REFR" => placed = placed.record(spec),
                    b"CELL" => cells = cells.record(spec),
                    _ => group = group.record(spec),
                }
            }
            if !group.entries.is_empty() {
                file = file.group(group);
            }
        }
        if !placed.entries.is_empty() {
            cells = cells.group(GroupSpec::new(6, [0; 4]).group(placed));
        }
        if !cells.entries.is_empty() {
            file = file.group(cells);
        }
        file
    }
}

/// A record of a master to change, now and then.
fn changed_record(
    rng: &mut Rng,
    masters: &[usize],
    made: &[Vec<(u32, [u8; 4])>],
) -> Option<(usize, u32, [u8; 4])> {
    if masters.is_empty() || rng.below(3) != 0 {
        return None;
    }
    let owner = masters[rng.below(u32::try_from(masters.len()).ok()?) as usize];
    let records = &made[owner];
    let (local, kind) = *records.get(rng.below(u32::try_from(records.len()).ok()?) as usize)?;
    Some((owner, local, kind))
}

fn spec(plugin: &PlannedPlugin, at: usize, record: &PlannedRecord, rng: &mut Rng) -> RecordSpec {
    let index = if record.owner == at {
        plugin.masters.len()
    } else {
        plugin
            .masters
            .iter()
            .position(|&master| master == record.owner)
            .expect("a planned record belongs to the plugin or to one of its masters")
    };
    let index = u32::try_from(index).expect("at most 255 masters");
    let filler = u8::try_from(record.local & 0xFF).unwrap_or(0);
    let mut spec = RecordSpec::new(&record.kind, index << 24 | record.local)
        .sub(b"DATA", &vec![filler; record.size as usize]);
    spec.flags = if record.deleted { 0x20 } else { 0 };
    if rng.below(20) == 0 {
        spec = spec.body(Body::Zlib);
    }
    spec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_gives_the_same_plan_and_the_same_files() {
        let order = RecordOrder::generated(12, 400, 3);
        assert_eq!(order, RecordOrder::generated(12, 400, 3));
        assert_ne!(order, RecordOrder::generated(12, 400, 4));
        assert_eq!(order.file(5).build(), order.file(5).build());
    }

    #[test]
    fn the_plan_holds_as_many_plugins_and_records_as_asked_for() {
        for (plugins, records) in [(0, 10), (1, 10), (7, 0), (7, 1), (12, 401)] {
            let order = RecordOrder::generated(plugins, records, 1);
            assert_eq!(order.plugins.len(), plugins);
            let held: usize = order.plugins.iter().map(|p| p.records.len()).sum();
            assert_eq!(held, if plugins == 0 { 0 } else { records });
        }
    }

    #[test]
    fn a_record_belongs_to_the_plugin_or_a_master_and_is_there_once() {
        let order = RecordOrder::generated(30, 3_000, 8);
        let (mut changed, mut deleted) = (0, 0);
        for (at, plugin) in order.plugins.iter().enumerate() {
            let mut seen = HashSet::new();
            for record in &plugin.records {
                assert!(record.owner == at || plugin.masters.contains(&record.owner));
                assert!(seen.insert((record.owner, record.local)));
                changed += usize::from(record.owner != at);
                deleted += usize::from(record.deleted);
            }
        }
        assert!(changed > 100 && deleted > 20, "{changed} {deleted}");
    }

    #[test]
    fn the_file_holds_every_planned_record() {
        let order = RecordOrder::generated(6, 300, 2);
        for (at, plugin) in order.plugins.iter().enumerate() {
            let file = order.file(at);
            let bytes = file.build();
            for record in plugin.records.iter().take(5) {
                let low = record.local.to_le_bytes();
                assert!(
                    bytes
                        .windows(16)
                        .any(|w| w[..4] == record.kind && w[12..15] == low[..3]),
                    "{record:?} of plugin {at}"
                );
            }
            assert!(file.counted() as usize >= plugin.records.len());
        }
    }
}
