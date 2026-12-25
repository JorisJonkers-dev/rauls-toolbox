// SPDX-License-Identifier: GPL-3.0-only

//! From the plugin files of a load order to one [`RecordTable`] with every version of every record.
//!
//! Three steps, so that the caller opens the files and chooses the threads:
//!
//! 1. [`scan_plugin`] walks one file: the header record, then the 24 bytes in front of every record and group. It
//!    keeps where a record is and reads no body. Plugins can be scanned in any order and on any thread.
//! 2. [`TableLoader`] takes the scans and [`TableLoader::finish`] gives a [`LoadedTable`].
//! 3. [`BodyReader`] reads the body of one version when somebody asks for it.
//!
//! Plugin files are untrusted. A damaged one gives [`Problem`]s that name the plugin, the place and the record, and
//! everything that could be read is still in the table: after a size that cannot be right the walk goes on behind the
//! group that holds it. No input makes this module panic, and [`Limits`] bound what it keeps.
//!
//! The same files give the same table and the same problems, whatever the order in which they are scanned and added.
//!
//! Which version of a record counts is not decided here but in `nvdata-resolve` (`src/rules.rs` of that crate). The
//! layout of the file is in `specs/esm/container.md`.

mod body;
mod problem;
mod scan;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use nvdata_resolve::{
    FormId, LoadOrder, MasterMap, PluginSlot, RecordKind, RecordTable, RecordVersion,
};

pub use body::{BodyError, BodyReader};
use problem::Faults;
pub use problem::{Fault, Problem};
pub use scan::{ScannedPlugin, scan_plugin, unreadable_plugin};

/// The limits on building a table. Plugin files are untrusted input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// The deepest nesting of groups in a plugin; a top group is at depth 1. A deeper group is skipped.
    pub max_depth: usize,
    /// The most records and groups read from one plugin. The walk stops there.
    pub max_nodes: usize,
    /// The most versions kept for the whole load order. The plugin that passes it and every plugin after it are left
    /// out: that way the answer does not depend on the order in which the plugins are added.
    pub max_versions: usize,
    /// The most problems told of one plugin; the ones after that are counted.
    pub max_problems: usize,
}

impl Limits {
    /// The limits to use unless a test needs others: a version takes 32 bytes, so a table stays below 512 MiB.
    pub const DEFAULT: Self = Self {
        max_depth: nvdata_esm::container::MAX_GROUP_DEPTH,
        max_nodes: nvdata_esm::container::MAX_NODES,
        max_versions: 16_000_000,
        max_problems: 100,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Where a record is in the file of its plugin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordPlace {
    /// The offset of the record header.
    pub offset: u64,
}

/// Where in a plugin the children of one cell, one worldspace or one topic are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChildGroup {
    /// The offset of the group.
    offset: u64,
    /// The offset behind its last child.
    end: u64,
    /// The cell, the worldspace or the topic.
    of: FormId,
}

/// The groups of one plugin that say whose child a record is, each list in the order of the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Children {
    cells: Vec<ChildGroup>,
    worlds: Vec<ChildGroup>,
    topics: Vec<ChildGroup>,
}

/// The parent of what is at this offset. Such groups do not lie in one another, so it is the last one that begins before
/// it. In a damaged plugin in which they do, what comes after the inner one has no parent.
fn parent(groups: &[ChildGroup], offset: u64) -> Option<FormId> {
    let begun = groups.partition_point(|group| group.offset < offset);
    let last = groups[..begun].last()?;
    (offset < last.end).then_some(last.of)
}

/// Collects the scans of the plugins of one load order.
#[derive(Debug)]
pub struct TableLoader<'o> {
    order: &'o LoadOrder,
    limits: Limits,
    plugins: BTreeMap<PluginSlot, ScannedPlugin>,
    /// The versions found in all of them, those that were left out again included.
    found: usize,
}

impl<'o> TableLoader<'o> {
    /// A loader for this load order.
    #[must_use]
    pub const fn new(order: &'o LoadOrder, limits: Limits) -> Self {
        Self {
            order,
            limits,
            plugins: BTreeMap::new(),
            found: 0,
        }
    }

    /// Takes the scan of one plugin, made against the same load order. A second scan of a plugin is ignored: the first
    /// may have pushed others over the limit, and what was left out does not come back.
    pub fn add(&mut self, plugin: ScannedPlugin) {
        let Entry::Vacant(place) = self.plugins.entry(plugin.slot) else {
            return;
        };
        self.found += plugin.found;
        place.insert(plugin);
        if self.found > self.limits.max_versions {
            self.leave_out_the_last();
        }
    }

    /// Drops the versions of every plugin from the one on that passes the limit, in load order. A plugin keeps the
    /// number of versions it had, so the answer is the same for every order of adding.
    fn leave_out_the_last(&mut self) {
        let mut sum = 0;
        for plugin in self.plugins.values_mut() {
            sum += plugin.found;
            if sum > self.limits.max_versions {
                plugin.leave_out();
            }
        }
    }

    /// The table of everything that was added. A plugin of the load order that nobody added is a problem
    /// ([`Fault::NotRead`]).
    #[must_use]
    pub fn finish(mut self) -> LoadedTable {
        let held = self.plugins.values().map(|plugin| plugin.versions.len());
        let mut versions = Vec::with_capacity(held.sum());
        let mut nameless = Vec::new();
        for plugin in self.plugins.values_mut() {
            versions.extend(std::mem::take(&mut plugin.versions));
            nameless.extend(std::mem::take(&mut plugin.nameless));
        }
        let table = RecordTable::new(versions);
        self.check(&table);
        self.check_parents(&table);

        let mut masters = Vec::with_capacity(self.order.len());
        let mut children = Vec::with_capacity(self.order.len());
        let mut problems = Vec::new();
        for key in self.order.iter() {
            let mut scanned = self
                .order
                .slot_of(key)
                .and_then(|slot| self.plugins.remove(&slot));
            let groups = scanned.as_mut().map(|plugin| &mut plugin.children);
            children.push(groups.map_or_else(Children::default, std::mem::take));
            let (map, faults) = match scanned {
                Some(plugin) => plugin.finish(self.limits.max_versions),
                None => (None, vec![Fault::NotRead]),
            };
            masters.push(map);
            problems.extend(faults.into_iter().map(|fault| Problem {
                plugin: key.clone(),
                fault,
            }));
        }
        LoadedTable {
            table,
            nameless,
            problems,
            masters,
            children,
        }
    }

    /// Lets go of the groups whose cell, worldspace or topic is no such record, and counts them.
    fn check_parents(&mut self, table: &RecordTable<RecordPlace>) {
        let is = |id, kind: &[u8; 4]| {
            let version = table.winner(id);
            version.is_some_and(|version| version.kind == RecordKind::new(*kind))
        };
        for plugin in self.plugins.values_mut() {
            let mut lost = Vec::new();
            let Children {
                cells,
                worlds,
                topics,
            } = &mut plugin.children;
            for (groups, kind) in [(cells, b"CELL"), (worlds, b"WRLD"), (topics, b"DIAL")] {
                groups.retain(|group| {
                    let there = is(group.of, kind);
                    if !there {
                        lost.push(group.offset);
                    }
                    there
                });
            }
            for offset in lost {
                plugin.lose_group(offset);
            }
            if let Some((groups, offset)) = plugin.lost_groups {
                plugin.faults.push(Fault::LostGroups { groups, offset });
            }
        }
    }

    /// Finds what only the whole table shows: an id twice in one plugin, a record that changes its type, and a record
    /// that a master does not define although the id says so.
    fn check(&mut self, table: &RecordTable<RecordPlace>) {
        let mut foreign: BTreeMap<(PluginSlot, PluginSlot), (usize, FormId)> = BTreeMap::new();
        for versions in table.records() {
            for pair in versions.windows(2) {
                let [before, after] = pair else { continue };
                let same = before.plugin == after.plugin;
                if !same && before.kind == after.kind {
                    continue;
                }
                let (order, id) = (self.order, after.id);
                self.tell(after.plugin, |faults| {
                    let Ok(record) = order.to_key(id) else { return };
                    if same {
                        faults.push(Fault::Twice {
                            record: record.clone(),
                            offset: after.handle.offset,
                        });
                    }
                    if before.kind != after.kind {
                        faults.push(Fault::KindChanged {
                            record,
                            before: before.kind,
                            after: after.kind,
                        });
                    }
                });
            }
            if let Some(first) = versions.first()
                && let owner = first.id.slot()
                && versions.iter().all(|version| version.plugin != owner)
                && self.plugins.get(&owner).is_some_and(|owner| owner.whole)
            {
                foreign
                    .entry((first.plugin, owner))
                    .or_insert((0, first.id))
                    .0 += 1;
            }
        }
        for ((plugin, _), (records, first)) in foreign {
            let order = self.order;
            self.tell(plugin, |faults| {
                if let Ok(first) = order.to_key(first) {
                    faults.push(Fault::NotInMaster { records, first });
                }
            });
        }
    }

    fn tell(&mut self, plugin: PluginSlot, tell: impl FnOnce(&mut Faults)) {
        if let Some(plugin) = self.plugins.get_mut(&plugin) {
            tell(&mut plugin.faults);
        }
    }
}

/// The records of a load order and what was wrong with its plugins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedTable {
    /// Every version of every record.
    pub table: RecordTable<RecordPlace>,
    /// The records with the id 0, in load order and then in the order of the file. The number 0 names no record, so
    /// they are no versions of each other and nothing here says which one counts. The `id` of each is the number 0 in
    /// its own plugin. For Oblivion a page says that many game settings are stored like that (claim C12 of
    /// `specs/esm/form-ids.md`).
    pub nameless: Vec<RecordVersion<RecordPlace>>,
    /// What was wrong, in load order and for one plugin in the order of its file; that all its records were left out
    /// ([`Fault::TooManyVersions`]) comes first.
    pub problems: Vec<Problem>,
    /// By position in the load order.
    masters: Vec<Option<MasterMap>>,
    /// By position in the load order.
    children: Vec<Children>,
}

impl LoadedTable {
    /// The master list of a plugin, to resolve the ids inside the bodies of its records. Nothing for a plugin whose
    /// header could not be read.
    #[must_use]
    pub fn masters(&self, plugin: PluginSlot) -> Option<&MasterMap> {
        self.masters.get(plugin.position()?)?.as_ref()
    }

    /// The cell whose child this version of a record is: the group in which its plugin has it says so, and the record
    /// itself does not. Ask with the version that counts, because a plugin can have the record in another cell than the
    /// one before it. Nothing for a record that is in no such group, such as a cell itself, and for one in a group whose
    /// cell is no record of the load order ([`Fault::LostGroups`]).
    ///
    /// **It is not where a persistent reference of a worldspace stands.** All of those are children of one cell that
    /// stands for the whole worldspace, so only the position of such a reference says where it is. `[documented]` for
    /// Oblivion: claims C8 and C9 of `specs/esm/group-hierarchy.md`.
    #[must_use]
    pub fn cell_of(&self, version: &RecordVersion<RecordPlace>) -> Option<FormId> {
        parent(&self.children_in(version)?.cells, version.handle.offset)
    }

    /// The worldspace whose child this version of a record is, like [`LoadedTable::cell_of`]. A cell of a worldspace and
    /// everything in it are its children. Nothing for an inner cell and for what is in one.
    #[must_use]
    pub fn world_of(&self, version: &RecordVersion<RecordPlace>) -> Option<FormId> {
        parent(&self.children_in(version)?.worlds, version.handle.offset)
    }

    /// The topic whose child this version of a line of dialogue is, like [`LoadedTable::cell_of`]. `[documented]` for
    /// Oblivion: claim C3 of `specs/esm/group-hierarchy.md`.
    #[must_use]
    pub fn topic_of(&self, version: &RecordVersion<RecordPlace>) -> Option<FormId> {
        parent(&self.children_in(version)?.topics, version.handle.offset)
    }

    fn children_in(&self, version: &RecordVersion<RecordPlace>) -> Option<&Children> {
        self.children.get(version.plugin.position()?)
    }
}

#[cfg(test)]
mod tests;
