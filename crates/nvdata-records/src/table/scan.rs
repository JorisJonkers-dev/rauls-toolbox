// SPDX-License-Identifier: GPL-3.0-only

//! The walk over one plugin file that keeps where its records are.

use std::io::{self, BufReader, Read, Seek, SeekFrom};

use nvdata_esm::container::{ContainerError, GRUP, RecordHeader, record_flags};
use nvdata_esm::{Encoding, HeaderError, RECORD_HEADER_SIZE, Rules, read_header_from};
use nvdata_resolve::{
    Error, FormId, LoadOrder, MasterMap, PluginKey, PluginSlot, RawFormId, RecordKind,
    RecordVersion,
};

use super::problem::Faults;
use super::{ChildGroup, Children, Fault, Limits, RecordPlace};

/// The types of group that hold the children of a worldspace, a cell and a topic; the label of each is the id of that
/// record.
/// `[observed]`: claim C8 of `specs/esm/container.md`.
const WORLD_CHILDREN: u32 = 1;
const CELL_CHILDREN: u32 = 6;
const TOPIC_CHILDREN: u32 = 7;

/// The size of a record header as an offset.
const HEADER: u64 = RECORD_HEADER_SIZE as u64;

/// A header without `HEDR` is read, because nothing here needs that field. A header with a cut field is refused: a
/// master that is lost with it would give every id after it another meaning.
const HEADER_RULES: Rules = Rules {
    require_hedr: false,
    refuse_cut_field: true,
};

/// What [`scan_plugin`] found in one plugin, for [`TableLoader::add`](super::TableLoader::add).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedPlugin {
    pub(super) slot: PluginSlot,
    /// Nothing when the header could not be read.
    masters: Option<MasterMap>,
    /// In the order of the file.
    pub(super) versions: Vec<RecordVersion<RecordPlace>>,
    /// The records with the id 0, in the order of the file.
    pub(super) nameless: Vec<RecordVersion<RecordPlace>>,
    /// The groups that say whose child a record is.
    pub(super) children: Children,
    /// How many of them name a cell, a worldspace or a topic that cannot be there, and where the first is.
    pub(super) lost_groups: Option<(usize, u64)>,
    /// The versions and the nameless records that the walk found.
    pub(super) found: usize,
    /// Whether every byte of the file was understood, so that a record that is not here is not in the plugin.
    pub(super) whole: bool,
    left_out: bool,
    pub(super) faults: Faults,
}

impl ScannedPlugin {
    fn new(slot: PluginSlot, limits: &Limits) -> Self {
        Self {
            slot,
            masters: None,
            versions: Vec::new(),
            nameless: Vec::new(),
            children: Children::default(),
            lost_groups: None,
            found: 0,
            whole: false,
            left_out: false,
            faults: Faults::new(limits.max_problems),
        }
    }

    /// Gives back the memory of the versions, because the load order has no room for them.
    pub(super) fn leave_out(&mut self) {
        self.versions = Vec::new();
        self.nameless = Vec::new();
        self.children = Children::default();
        self.lost_groups = None;
        self.whole = false;
        self.left_out = true;
    }

    /// Counts a group of children whose cell, worldspace or topic is not there.
    pub(super) fn lose_group(&mut self, offset: u64) {
        let (groups, first) = self.lost_groups.unwrap_or((0, offset));
        self.lost_groups = Some((groups + 1, first.min(offset)));
    }

    /// The master list, and what was wrong.
    pub(super) fn finish(mut self, limit: usize) -> (Option<MasterMap>, Vec<Fault>) {
        if self.left_out {
            self.faults.push_first(Fault::TooManyVersions {
                limit,
                found: self.found,
            });
        }
        (self.masters, self.faults.into_vec())
    }
}

/// A plugin whose file could not be opened: it is left out, and the problem says why.
///
/// # Errors
/// [`Error::UnknownPlugin`] when the plugin is not in the load order.
pub fn unreadable_plugin(
    order: &LoadOrder,
    plugin: &PluginKey,
    error: io::ErrorKind,
    limits: &Limits,
) -> Result<ScannedPlugin, Error> {
    let mut scanned = ScannedPlugin::new(slot_of(order, plugin)?, limits);
    scanned.faults.push(Fault::Read { offset: 0, error });
    Ok(scanned)
}

/// Finds the records of one plugin: reads the header record and the 24 bytes in front of every record and group, and
/// skips the bodies. `source` is the file; it is read through a buffer of its own.
///
/// A fault of the file is a problem in the result and no error. What was read before it is kept, and after a size that
/// cannot be right the walk goes on behind the group that holds it. The master names are read as Windows-1252, as the
/// plugins of the game store them.
///
/// # Errors
/// [`Error::UnknownPlugin`] when the plugin is not in the load order.
pub fn scan_plugin<R: Read + Seek>(
    order: &LoadOrder,
    plugin: &PluginKey,
    source: R,
    limits: &Limits,
) -> Result<ScannedPlugin, Error> {
    let mut walk = Walk {
        file: BufReader::with_capacity(1 << 16, source),
        length: 0,
        at: 0,
        plugin: ScannedPlugin::new(slot_of(order, plugin)?, limits),
        limits,
        missing: Vec::new(),
    };
    if let Err(error) = walk.run(order, plugin) {
        walk.plugin.whole = false;
        walk.fault(Fault::Read {
            offset: walk.at,
            error: error.kind(),
        });
    }
    Ok(walk.plugin)
}

fn slot_of(order: &LoadOrder, plugin: &PluginKey) -> Result<PluginSlot, Error> {
    order.slot_of(plugin).ok_or_else(|| Error::UnknownPlugin {
        plugin: plugin.to_string(),
    })
}

/// The 24 bytes in front of a record.
pub(super) fn record_header(bytes: &[u8; RECORD_HEADER_SIZE]) -> RecordHeader {
    let word = |at: usize| u32::from_le_bytes([0, 1, 2, 3].map(|n| bytes[at + n]));
    let half = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    RecordHeader {
        sig: [0, 1, 2, 3].map(|n| bytes[n]),
        data_size: word(4),
        flags: word(8),
        form_id: RawFormId::new(word(12)),
        vc_info: word(16),
        form_version: half(20),
        vc_info2: half(22),
    }
}

/// Whether four bytes can be a record type: capitals, digits and the underscore. `[hypothesis]`: every type that the
/// public pages on the format list is made of these. Without this check the bytes after a wrong size would become
/// records, and one of them could win over a record of another plugin.
fn is_record_type(signature: [u8; 4]) -> bool {
    signature
        .iter()
        .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || *byte == b'_')
}

struct Walk<'l, R> {
    file: BufReader<R>,
    length: u64,
    /// Where the next byte of `file` is.
    at: u64,
    plugin: ScannedPlugin,
    limits: &'l Limits,
    /// The masters that the load order lacks, each with the number of records left out because of it.
    missing: Vec<(String, usize)>,
}

impl<R: Read + Seek> Walk<'_, R> {
    fn run(&mut self, order: &LoadOrder, key: &PluginKey) -> io::Result<()> {
        self.length = self.file.seek(SeekFrom::End(0))?;
        self.file.rewind()?;
        let header = match read_header_from(&mut self.file, self.length, HEADER_RULES) {
            Ok(header) => header,
            Err(error) => {
                let fault = error
                    .get_ref()
                    .and_then(|inner| inner.downcast_ref::<HeaderError>())
                    .copied();
                let Some(fault) = fault else {
                    return Err(error);
                };
                self.fault(Fault::Header(fault));
                return Ok(());
            }
        };
        self.at = self.file.stream_position()?;
        let names = header.master_names(Encoding::Windows1252);
        let Ok(masters) = MasterMap::with_missing(order, key, &names) else {
            // The plugin is in the load order, so the number of masters is the only thing that can be wrong.
            self.fault(Fault::TooManyMasters { count: names.len() });
            return Ok(());
        };
        for slot in masters.masters() {
            if slot >= self.plugin.slot
                && let Some(master) = order.key_of(slot)
            {
                self.fault(Fault::LateMaster {
                    master: master.clone(),
                });
            }
        }
        for name in masters.missing() {
            if self.missing.iter().all(|(known, _)| known != name) {
                self.missing.push((name.to_owned(), 0));
            }
        }
        self.plugin.whole = true;
        let done = self.records(&masters);
        for (master, records) in std::mem::take(&mut self.missing) {
            self.fault(Fault::MissingMaster { master, records });
        }
        self.plugin.versions.shrink_to_fit();
        self.plugin.nameless.shrink_to_fit();
        let children = &mut self.plugin.children;
        children.cells.shrink_to_fit();
        children.worlds.shrink_to_fit();
        children.topics.shrink_to_fit();
        self.plugin.found = self.plugin.versions.len() + self.plugin.nameless.len();
        self.plugin.masters = Some(masters);
        done
    }

    /// Reads the records and groups after the header record. `ends` holds the end of every group around the place that
    /// is read, inside the end of the file.
    fn records(&mut self, masters: &MasterMap) -> io::Result<()> {
        let mut ends = vec![self.length];
        let mut nodes = 0_usize;
        while let Some(&end) = ends.last() {
            let left = end.saturating_sub(self.at);
            if left == 0 {
                ends.pop();
                continue;
            }
            let offset = self.at;
            if left < HEADER {
                let len = usize::try_from(left).unwrap_or(usize::MAX);
                self.leave_out(ContainerError::TrailingBytes { offset, len }, offset, end)?;
                continue;
            }
            if nodes == self.limits.max_nodes {
                let error = ContainerError::TooManyNodes { limit: nodes };
                return self.leave_out(error, offset, self.length);
            }
            nodes += 1;
            let mut bytes = [0; RECORD_HEADER_SIZE];
            self.file.read_exact(&mut bytes)?;
            self.at += HEADER;
            let header = record_header(&bytes);
            let size = header.data_size;
            let overrun = ContainerError::SizeOverrun {
                offset,
                signature: header.sig,
                size,
            };
            if header.sig == GRUP {
                let inside = offset + u64::from(size);
                let limit = self.limits.max_depth;
                if u64::from(size) < HEADER {
                    let error = ContainerError::GroupTooSmall { offset, size };
                    self.leave_out(error, offset, end)?;
                } else if ends.len() > limit {
                    let error = ContainerError::TooDeep { offset, limit };
                    self.leave_out(error, offset, inside.min(end))?;
                } else {
                    if inside > end {
                        // As in a file that was cut: what is there is still read, up to the end of what holds it.
                        self.leave_out(overrun, self.at, self.at)?;
                    }
                    self.children(masters, &header, offset, inside.min(end));
                    ends.push(inside.min(end));
                }
            } else if !is_record_type(header.sig) {
                self.plugin.whole = false;
                self.fault(Fault::NotARecord {
                    offset,
                    found: RecordKind::new(header.sig),
                    skipped: end - offset,
                });
                self.skip_to(end)?;
            } else if self.at + u64::from(size) > end {
                self.leave_out(overrun, offset, end)?;
            } else {
                self.record(masters, &header, offset);
                self.skip_to(self.at + u64::from(size))?;
            }
        }
        Ok(())
    }

    /// Keeps where a group is when it holds the children of a cell, a worldspace or a topic.
    fn children(&mut self, masters: &MasterMap, header: &RecordHeader, offset: u64, end: u64) {
        // In the header of a group the label is where a record has its flags, and the type where it has its id.
        let groups = match header.form_id.as_u32() {
            WORLD_CHILDREN => &mut self.plugin.children.worlds,
            CELL_CHILDREN => &mut self.plugin.children.cells,
            TOPIC_CHILDREN => &mut self.plugin.children.topics,
            _ => return,
        };
        match masters.resolve(RawFormId::new(header.flags)) {
            Ok(of) => groups.push(ChildGroup { offset, end, of }),
            Err(_) => self.plugin.lose_group(offset),
        }
    }

    fn record(&mut self, masters: &MasterMap, header: &RecordHeader, offset: u64) {
        let kind = RecordKind::new(header.sig);
        let raw = header.form_id;
        let version = |id: FormId, plugin: PluginSlot| RecordVersion {
            id,
            plugin,
            kind,
            deleted: header.flags & record_flags::DELETED != 0,
            handle: RecordPlace { offset },
        };
        let slot = self.plugin.slot;
        if raw.as_u32() == 0 {
            let id = FormId::new(slot, raw.local());
            self.plugin.nameless.push(version(id, slot));
            return;
        }
        match masters.resolve(raw) {
            Ok(id) => self.plugin.versions.push(version(id, slot)),
            Err(Error::MissingMaster { master, .. }) => {
                if let Some((_, records)) =
                    self.missing.iter_mut().find(|(name, _)| *name == master)
                {
                    *records += 1;
                }
            }
            Err(_) => self.fault(Fault::AboveMasters {
                kind,
                id: raw,
                offset,
                masters: masters.master_count(),
            }),
        }
    }

    fn fault(&mut self, fault: Fault) {
        self.plugin.faults.push(fault);
    }

    /// Tells a fault of the structure, leaves out the bytes between `from` and `next`, and goes on at `next`.
    fn leave_out(&mut self, error: ContainerError, from: u64, next: u64) -> io::Result<()> {
        self.plugin.whole = false;
        self.fault(Fault::Structure {
            error,
            skipped: next - from,
        });
        self.skip_to(next)
    }

    fn skip_to(&mut self, next: u64) -> io::Result<()> {
        let bytes = i64::try_from(next - self.at).map_err(io::Error::other)?;
        self.file.seek_relative(bytes)?;
        self.at = next;
        Ok(())
    }
}
