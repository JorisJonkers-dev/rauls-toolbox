// SPDX-License-Identifier: GPL-3.0-only

//! [`RecordTable`]: every version of every record of a load order, and the one that counts.

use crate::{FormId, PluginSlot, RecordKind, rules};

/// One version of a record: what one plugin of the load order says about it.
///
/// The table knows nothing of files. `handle` is what the caller needs to find the body again, such as an offset in
/// the plugin file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordVersion<H> {
    /// The record.
    pub id: FormId,
    /// The plugin that holds this version. The record belongs to the plugin at `id.slot()`, which can be another.
    pub plugin: PluginSlot,
    /// The type of the record in this plugin.
    pub kind: RecordKind,
    /// Whether this version is marked deleted.
    pub deleted: bool,
    /// Where the caller finds the body.
    pub handle: H,
}

/// Every version of every record of a load order.
///
/// The versions are one sorted list, so a lookup is a binary search and the table takes as much memory as its
/// versions and nothing else. The same versions give the same table, whatever the order in which the plugins were
/// read.
///
/// Which version counts is decided in one file, `src/rules.rs`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordTable<H> {
    /// By id, then by plugin; two versions of one plugin stay in the order in which they came.
    versions: Vec<RecordVersion<H>>,
    records: usize,
}

impl<H> Default for RecordTable<H> {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl<H> RecordTable<H> {
    /// The table of these versions. The plugins may come in any order; the versions of one plugin come in the order of
    /// its file, because that decides between two records of one plugin with the same id.
    #[must_use]
    pub fn new(mut versions: Vec<RecordVersion<H>>) -> Self {
        versions.sort_by_key(|version| (version.id, version.plugin));
        let records = versions.chunk_by(|a, b| a.id == b.id).count();
        Self { versions, records }
    }

    /// The versions of a record in load order, so the plugin that made it comes first. Empty for an id that no plugin
    /// holds.
    #[must_use]
    pub fn versions(&self, id: FormId) -> &[RecordVersion<H>] {
        let from = self.versions.partition_point(|version| version.id < id);
        let rest = &self.versions[from..];
        &rest[..rest.partition_point(|version| version.id == id)]
    }

    /// The version that counts: the one of the last plugin. It can be marked deleted, and then there is no object;
    /// [`RecordTable::object`] says so.
    #[must_use]
    pub fn winner(&self, id: FormId) -> Option<&RecordVersion<H>> {
        rules::counts(self.versions(id))
    }

    /// The version that gives the object in play: the winner, or nothing when the winner is marked deleted.
    #[must_use]
    pub fn object(&self, id: FormId) -> Option<&RecordVersion<H>> {
        rules::in_play(self.versions(id))
    }

    /// Every record with its versions in load order, by id.
    pub fn records(&self) -> impl Iterator<Item = &[RecordVersion<H>]> {
        self.versions.chunk_by(|a, b| a.id == b.id)
    }

    /// The version that counts of every record, by id, those marked deleted included.
    pub fn winners(&self) -> impl Iterator<Item = &RecordVersion<H>> {
        self.records().filter_map(rules::counts)
    }

    /// The version in play of every record that is not deleted, by id: what an engine builds its forms from.
    pub fn objects(&self) -> impl Iterator<Item = &RecordVersion<H>> {
        self.records().filter_map(rules::in_play)
    }

    /// The number of records. A record that several plugins hold counts once.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.records
    }

    /// Whether there is no record.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.records == 0
    }

    /// The number of versions of all records together.
    #[must_use]
    pub const fn version_count(&self) -> usize {
        self.versions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEAP: RecordKind = RecordKind::new(*b"WEAP");

    fn id(slot: u32, local: u32) -> FormId {
        FormId::from_parts(slot, local).unwrap()
    }

    fn version(id: FormId, plugin: u32, handle: u32) -> RecordVersion<u32> {
        RecordVersion {
            id,
            plugin: PluginSlot::new(plugin).unwrap(),
            kind: WEAP,
            deleted: false,
            handle,
        }
    }

    fn deleted(id: FormId, plugin: u32, handle: u32) -> RecordVersion<u32> {
        RecordVersion {
            deleted: true,
            ..version(id, plugin, handle)
        }
    }

    fn handles(versions: &[RecordVersion<u32>]) -> Vec<u32> {
        versions.iter().map(|version| version.handle).collect()
    }

    #[test]
    fn the_winner_follows_the_load_order() {
        let sword = id(0, 0x10);
        // Read in an order that is not the load order.
        let table = RecordTable::new(vec![
            version(sword, 7, 70),
            version(sword, 0, 1),
            version(sword, 300, 3000),
            version(sword, 3, 30),
        ]);
        assert_eq!(handles(table.versions(sword)), [1, 30, 70, 3000]);
        assert_eq!(table.winner(sword).unwrap().handle, 3000);
        assert_eq!(table.object(sword), table.winner(sword));
    }

    #[test]
    fn a_record_that_no_plugin_holds_has_no_version() {
        let table = RecordTable::new(vec![version(id(0, 1), 0, 1), version(id(0, 3), 0, 3)]);
        for stranger in [id(0, 0), id(0, 2), id(0, 4), id(9, 1)] {
            assert_eq!(table.versions(stranger), []);
            assert_eq!(table.winner(stranger), None);
            assert_eq!(table.object(stranger), None);
        }
        let empty = RecordTable::<u32>::default();
        assert!(empty.is_empty());
        assert_eq!(empty.winner(id(0, 1)), None);
    }

    #[test]
    fn a_deleted_version_that_comes_last_wins_and_hides_the_object() {
        let table = RecordTable::new(vec![version(id(0, 1), 0, 1), deleted(id(0, 1), 1, 2)]);
        assert_eq!(table.winner(id(0, 1)).unwrap().handle, 2);
        assert_eq!(table.object(id(0, 1)), None);
        assert_eq!(table.objects().count(), 0);
        assert_eq!(table.winners().count(), 1);
    }

    #[test]
    fn a_version_after_the_deleted_one_brings_the_object_back() {
        let table = RecordTable::new(vec![
            version(id(0, 1), 0, 1),
            deleted(id(0, 1), 1, 2),
            version(id(0, 1), 2, 3),
        ]);
        assert_eq!(table.object(id(0, 1)).unwrap().handle, 3);
        assert_eq!(handles(table.versions(id(0, 1))), [1, 2, 3]);
    }

    #[test]
    fn of_two_records_of_one_plugin_with_one_id_the_later_in_the_file_counts() {
        let table = RecordTable::new(vec![
            version(id(0, 1), 4, 100),
            version(id(0, 1), 4, 200),
            version(id(0, 1), 0, 1),
        ]);
        assert_eq!(handles(table.versions(id(0, 1))), [1, 100, 200]);
        assert_eq!(table.winner(id(0, 1)).unwrap().handle, 200);
    }

    #[test]
    fn the_records_come_by_id_each_once() {
        let table = RecordTable::new(vec![
            version(id(256, 1), 256, 5),
            version(id(0, 2), 1, 3),
            deleted(id(0, 1), 1, 2),
            version(id(0, 2), 0, 1),
        ]);
        let ids: Vec<FormId> = table.records().map(|versions| versions[0].id).collect();
        assert_eq!(ids, [id(0, 1), id(0, 2), id(256, 1)]);
        assert_eq!((table.len(), table.version_count()), (3, 4));
        assert!(!table.is_empty());
        let winners: Vec<u32> = table.winners().map(|version| version.handle).collect();
        assert_eq!(winners, [2, 3, 5]);
        let objects: Vec<u32> = table.objects().map(|version| version.handle).collect();
        assert_eq!(objects, [3, 5]);
    }

    #[test]
    fn a_version_with_an_offset_takes_32_bytes() {
        assert_eq!(size_of::<RecordVersion<u64>>(), 32);
    }
}
