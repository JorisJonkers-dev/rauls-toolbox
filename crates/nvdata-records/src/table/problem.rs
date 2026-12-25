// SPDX-License-Identifier: GPL-3.0-only

//! What can be wrong with a plugin while a table is built, in words for a player.

use std::fmt;
use std::io;

use nvdata_esm::HeaderError;
use nvdata_esm::container::ContainerError;
use nvdata_resolve::{FormKey, PluginKey, RawFormId, RecordKind};

/// Something that is wrong with a plugin of the load order. The rest of the load order is in the table all the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// The plugin.
    pub plugin: PluginKey,
    /// What is wrong.
    pub fault: Fault,
}

/// What is wrong with a plugin, and what is left out because of it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Fault {
    /// Nobody read the plugin. It is left out.
    NotRead,
    /// The header record cannot be read. The plugin is left out, because its ids mean nothing without the master list.
    Header(HeaderError),
    /// The header names more masters than an id can count. The plugin is left out.
    TooManyMasters {
        /// How many it names.
        count: usize,
    },
    /// The load order holds more versions than the limit, counted up to this plugin. The plugin is left out.
    TooManyVersions {
        /// The limit.
        limit: usize,
        /// The versions that this plugin holds.
        found: usize,
    },
    /// The file could not be read from here on. The rest of the file is left out.
    Read {
        /// Where.
        offset: u64,
        /// The kind of error.
        error: io::ErrorKind,
    },
    /// The records and groups do not fit into each other, as in a cut file.
    Structure {
        /// What does not fit, with its offset.
        error: ContainerError,
        /// The bytes that are left out because of it.
        skipped: u64,
    },
    /// Where a record should start are four bytes that are no record type, as after a wrong size.
    NotARecord {
        /// Where.
        offset: u64,
        /// The four bytes.
        found: RecordKind,
        /// The bytes that are left out because of it.
        skipped: u64,
    },
    /// The plugin names a master that is not in the load order. Its records of that master are left out.
    MissingMaster {
        /// The master as the plugin names it.
        master: String,
        /// The records that are left out.
        records: usize,
    },
    /// The plugin names a master that does not load before it. Nothing is left out.
    LateMaster {
        /// The master.
        master: PluginKey,
    },
    /// The id of a record counts to a master that the plugin does not have. The record is left out.
    ///
    /// What the game does with it is not known (request `plugin-form-id-above-master-count` in
    /// `specs/observations/`).
    AboveMasters {
        /// The record's type.
        kind: RecordKind,
        /// The id as the file stores it.
        id: RawFormId,
        /// Where the record is.
        offset: u64,
        /// How many masters the plugin has.
        masters: usize,
    },
    /// The plugin holds a record a second time. Both are in the table and the later one counts.
    Twice {
        /// The record.
        record: FormKey,
        /// Where the later one is.
        offset: u64,
    },
    /// The plugin gives a record another type than the version before it. Both are in the table.
    KindChanged {
        /// The record.
        record: FormKey,
        /// The type in the version before it.
        before: RecordKind,
        /// The type in this plugin.
        after: RecordKind,
    },
    /// The plugin is the first to hold records with the ids of a master, and the master does not hold them. They are
    /// in the table.
    ///
    /// What the game does with them is not known (request `plugin-record-missing-from-master` in
    /// `specs/observations/`).
    NotInMaster {
        /// How many records.
        records: usize,
        /// The first of them; it names the master.
        first: FormKey,
    },
    /// Groups with the children of a cell, a worldspace or a topic name one that is no such record in the load order. What
    /// they hold is in the table, and nothing says to which one it belongs.
    LostGroups {
        /// How many groups.
        groups: usize,
        /// Where the first is.
        offset: u64,
    },
    /// More problems of this plugin that are not told one by one.
    More {
        /// How many.
        count: usize,
    },
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.plugin, self.fault)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let left_out = |f: &mut fmt::Formatter<'_>, bytes: u64| match bytes {
            0 => Ok(()),
            1 => f.write_str("; 1 byte is left out"),
            _ => write!(f, "; {bytes} bytes are left out"),
        };
        match self {
            Self::NotRead => f.write_str("the plugin was not read and is left out"),
            Self::Header(error) => write!(f, "{error}; the plugin is left out"),
            Self::TooManyMasters { count } => write!(
                f,
                "the header names {count} masters and a plugin can have 255; the plugin is left out"
            ),
            Self::TooManyVersions { limit, found } => write!(
                f,
                "with its {found} records the load order holds more than {limit}; the plugin is left out"
            ),
            Self::Read { offset, error } => write!(
                f,
                "the file cannot be read at 0x{offset:x} ({error}); the rest of it is left out"
            ),
            Self::Structure { error, skipped } => {
                write!(f, "{error}")?;
                left_out(f, *skipped)
            }
            Self::NotARecord {
                offset,
                found,
                skipped,
            } => {
                write!(f, "no record starts at 0x{offset:x}, the bytes are {found}")?;
                left_out(f, *skipped)
            }
            Self::MissingMaster { master, records } => write!(
                f,
                "the master {master:?} is not in the load order; records left out because of it: {records}"
            ),
            Self::LateMaster { master } => {
                write!(f, "the master {master} does not load before the plugin")
            }
            Self::AboveMasters {
                kind,
                id,
                offset,
                masters,
            } => write!(
                f,
                "{kind} {id} at 0x{offset:x} counts to master {} and the plugin has {masters}; the record is left out",
                usize::from(id.master_index()) + 1
            ),
            Self::Twice { record, offset } => write!(
                f,
                "the record {record} is in the plugin twice; the one at 0x{offset:x} counts"
            ),
            Self::KindChanged {
                record,
                before,
                after,
            } => write!(
                f,
                "the record {record} is {before} in an earlier plugin and {after} here"
            ),
            Self::NotInMaster { records, first } => write!(
                f,
                "the plugin uses ids of {} that this master does not define: {records}, the first is {first}",
                first.plugin
            ),
            Self::LostGroups { groups, offset } => write!(
                f,
                "groups that belong to a cell, a worldspace or a topic that is not there: {groups}, the first at 0x{offset:x}; what they hold is loaded alone"
            ),
            Self::More { count } => write!(f, "{count} more problems"),
        }
    }
}

/// The faults of one plugin, up to a limit; the ones after that are counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Faults {
    told: Vec<Fault>,
    limit: usize,
    more: usize,
}

impl Faults {
    pub(super) const fn new(limit: usize) -> Self {
        Self {
            told: Vec::new(),
            limit,
            more: 0,
        }
    }

    pub(super) fn push(&mut self, fault: Fault) {
        if self.told.len() < self.limit {
            self.told.push(fault);
        } else {
            self.more += 1;
        }
    }

    /// Adds a fault that must not drown among the others: it comes first, and takes the place of the last one when the
    /// list is full.
    pub(super) fn push_first(&mut self, fault: Fault) {
        if self.told.len() >= self.limit && self.told.pop().is_some() {
            self.more += 1;
        }
        self.told.insert(0, fault);
    }

    pub(super) fn into_vec(mut self) -> Vec<Fault> {
        if self.more > 0 {
            self.told.push(Fault::More { count: self.more });
        }
        self.told
    }
}
