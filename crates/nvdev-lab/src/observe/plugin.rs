// SPDX-License-Identifier: GPL-3.0-only

//! The small plugins the observation runs need, built with the writer of `crates/nvdata-testkit`.
//!
//! Every byte comes from a layout this repository documents: the subrecords of `MISC`, `ACTI`,
//! `QUST`, `CELL` and `REFR` from `crates/nvdata-records/layouts/fnv/*.json` (basis xEdit,
//! confidence documented), and the group nesting of an interior cell from
//! specs/esm/group-hierarchy.md (observed). No opcode, offset or field meaning is invented here.
//! The plugins are synthetic: every name, id and number in them is made up for the run, and no
//! file of the game is touched.

use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};

/// The base master every plugin that names one names: it always loads first, at place 00.
pub const BASE_MASTER: &str = "FalloutNV.esm";

/// The header flag of a placed reference that stays loaded: bit 10, "Persistent"
/// (crates/nvdata-records/layouts/fnv/refr.json).
pub const REFR_PERSISTENT: u32 = 0x0000_0400;

/// A zero-terminated string, as the `EDID` subrecords hold it.
fn zstring(text: &str) -> Vec<u8> {
    let mut bytes = text.as_bytes().to_vec();
    bytes.push(0);
    bytes
}

/// A record with its editor id, by which somebody who opens the plugin in an editor finds it. No script text names a form
/// by it: every form is built from a place and an object index with `BuildRef` and tested with `IsFormValid`.
fn named(sig: [u8; 4], form_id: u32, edid: &str) -> RecordSpec {
    RecordSpec::new(&sig, form_id).sub(b"EDID", &zstring(edid))
}

/// An empty plugin: a header record and nothing else, no masters and no master flag. Used to
/// hold a place of the load order open.
#[must_use]
pub fn empty() -> PluginFile {
    PluginFile::new()
}

/// A miscellaneous item: `EDID` and `DATA` = value (i32) then weight (f32), the layout of
/// `crates/nvdata-records/layouts/fnv/misc.json`. The weight is what the requests #33 and #34
/// read back to tell whose record is in force.
#[must_use]
pub fn misc_item(form_id: u32, edid: &str, value: i32, weight: f32) -> RecordSpec {
    let mut data = Vec::new();
    data.extend_from_slice(&value.to_le_bytes());
    data.extend_from_slice(&weight.to_le_bytes());
    named(*b"MISC", form_id, edid).sub(b"DATA", &data)
}

/// An activator: only its editor id. It serves as the base form of the placed references.
#[must_use]
pub fn activator(form_id: u32, edid: &str) -> RecordSpec {
    named(*b"ACTI", form_id, edid)
}

/// A quest: `EDID` and `DATA` = flags (u8), priority (u8), two unused bytes and the quest delay
/// (f32), the layout of `crates/nvdata-records/layouts/fnv/qust.json`. Bit 0 of the flags is
/// "Start game enabled"; the runs start the quest from their own script instead, so it is 0.
#[must_use]
pub fn quest(form_id: u32, edid: &str, quest_delay: f32) -> RecordSpec {
    let mut data = Vec::new();
    data.push(0_u8); // flags: not start-game-enabled
    data.push(0_u8); // priority
    data.extend_from_slice(&0_u16.to_le_bytes()); // unused
    data.extend_from_slice(&quest_delay.to_le_bytes());
    named(*b"QUST", form_id, edid).sub(b"DATA", &data)
}

/// An interior cell: `EDID` and `DATA` = flags (u8) with bit 0 set, "Is Interior Cell"
/// (crates/nvdata-records/layouts/fnv/cell.json).
#[must_use]
pub fn interior_cell(form_id: u32, edid: &str) -> RecordSpec {
    named(*b"CELL", form_id, edid).sub(b"DATA", &[0x01_u8])
}

/// A placed reference of a base form: `EDID`, `NAME` = the base form id (u32, little endian,
/// specs/esm/form-ids.md C18) and `DATA` = position and rotation, six f32 (the layout of
/// `crates/nvdata-records/layouts/fnv/refr.json`), all zero. The header flags hold the
/// persistent bit, without which `IsFormValid` reports the reference as not loaded when its cell
/// is not (specs/script/xnvse-debugging.md C18).
#[must_use]
pub fn placed_ref(form_id: u32, base_form_id: u32, edid: &str, persistent: bool) -> RecordSpec {
    let mut record = named(*b"REFR", form_id, edid)
        .sub(b"NAME", &base_form_id.to_le_bytes())
        .sub(b"DATA", &[0_u8; 24]);
    if persistent {
        record.flags |= REFR_PERSISTENT;
    }
    record
}

/// The block and the sub-block of an interior cell, from the object index of its form id written
/// as a decimal number: the last digit is the block, the digit before it the sub-block
/// (specs/esm/group-hierarchy.md, observed for New Vegas and Fallout 3).
fn block_and_subblock(form_id: u32) -> (i32, i32) {
    let index = form_id & 0x00FF_FFFF;
    let decimal = index.to_string();
    let digits: Vec<i32> = decimal.bytes().map(|byte| i32::from(byte - b'0')).collect();
    let block = digits.last().copied().unwrap_or(0);
    let subblock = digits.len().checked_sub(2).map_or(0, |at| digits[at]);
    (block, subblock)
}

/// The top groups of a plugin, in the order the master file of the game keeps its own top groups
/// in, so that no record refers to a record not yet loaded (specs/esm/group-hierarchy.md, the
/// claim on the order of top groups): `ACTI`, then `MISC`, then `CELL` with its placed
/// references, then `QUST`.
///
/// The interior cell hangs the way the group hierarchy documents it: the top group `CELL` holds
/// a block group (type 2), that a sub-block group (type 3), that the `CELL` record followed by
/// its children group (type 6), which holds the persistent children group (type 8) with the
/// placed references. The labels of the block and sub-block groups are their numbers, the labels
/// of the children groups are the form id of the cell, as the file stores it.
#[must_use]
pub fn top_groups(
    activators: Vec<RecordSpec>,
    items: Vec<RecordSpec>,
    cell: Option<(RecordSpec, Vec<RecordSpec>)>,
    quests: Vec<RecordSpec>,
) -> Vec<GroupSpec> {
    let mut groups = Vec::new();
    if !activators.is_empty() {
        let mut top = GroupSpec::top(b"ACTI");
        for record in activators {
            top = top.record(record);
        }
        groups.push(top);
    }
    if !items.is_empty() {
        let mut top = GroupSpec::top(b"MISC");
        for record in items {
            top = top.record(record);
        }
        groups.push(top);
    }
    if let Some((cell_record, refs)) = cell {
        let form_id = cell_record.form_id;
        let (block, subblock) = block_and_subblock(form_id);
        let mut persistent = GroupSpec::new(8, form_id.to_le_bytes());
        for record in refs {
            persistent = persistent.record(record);
        }
        let children = GroupSpec::new(6, form_id.to_le_bytes()).group(persistent);
        let sub = GroupSpec::new(3, subblock.to_le_bytes())
            .record(cell_record)
            .group(children);
        let block_group = GroupSpec::new(2, block.to_le_bytes()).group(sub);
        groups.push(GroupSpec::top(b"CELL").group(block_group));
    }
    if !quests.is_empty() {
        let mut top = GroupSpec::top(b"QUST");
        for record in quests {
            top = top.record(record);
        }
        groups.push(top);
    }
    groups
}

/// A plugin with the base master as its only master and these top groups.
#[must_use]
pub fn with_base_master(groups: Vec<GroupSpec>) -> PluginFile {
    let mut plugin = PluginFile::new().master(BASE_MASTER);
    for group in groups {
        plugin = plugin.group(group);
    }
    plugin
}

/// A plugin with no masters and these top groups: its own forms carry the top byte 00 in the
/// file, which is what the requests #32 and #34 need.
#[must_use]
pub fn without_masters(groups: Vec<GroupSpec>) -> PluginFile {
    let mut plugin = PluginFile::new();
    for group in groups {
        plugin = plugin.group(group);
    }
    plugin
}

/// A plugin with these masters, in this order, and these top groups.
#[must_use]
pub fn with_masters(masters: &[&str], groups: Vec<GroupSpec>) -> PluginFile {
    let mut plugin = PluginFile::new();
    for master in masters {
        plugin = plugin.master(master);
    }
    for group in groups {
        plugin = plugin.group(group);
    }
    plugin
}
