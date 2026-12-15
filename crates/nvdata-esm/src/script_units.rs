// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! The script units a plugin embeds, read from its records.
//!
//! A unit is one compiled script with its header, variables and reference list. A record can hold several (a quest
//! stage, a dialogue line's two results, a package's events). This module finds them by their subrecords and tracks
//! which part of the record each belongs to. The types are those of `nvdata-script` ([`ScriptUnit`]) over the id as a
//! plugin file stores it ([`RawFormId`]); this is the reader crate, so the ids are named here and nowhere in
//! `nvdata-script`. A caller resolves them with a master map and [`ScriptUnit::map_forms`].
//!
//! The reader keeps counts of what it could not read ([`ReadIssues`]) and never text from a record: a short subrecord
//! is a count, not a sample.

use std::collections::BTreeMap;

use nvdata_resolve::RawFormId;
use nvdata_script::resolve::FormDef;
use nvdata_script::unit::{
    Header, PackageEvent, RefSlot, ScriptKind, ScriptUnit, UnitOwner, VarDecl, VarType,
};
use nvdata_text::{decode_windows_1252, decode_windows_1252_z};

use crate::container::{Node, Record, Subrecord, visit_records};

/// What the reader could not read in a subrecord, or around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReadIssueKind {
    /// The record's subrecords cannot be read (the container's own error).
    RecordUnreadable,
    /// A script header shorter than its fields.
    HeaderShort,
    /// A local variable record shorter than its fields.
    VariableShort,
    /// A variable name with no variable record before it, or after one that has a name.
    NameWithoutVariable,
    /// A reference record shorter than a form id.
    ReferenceShort,
    /// A quest stage index shorter than its field.
    StageShort,
}

impl ReadIssueKind {
    /// The kind's name, for reports.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::RecordUnreadable => "record_unreadable",
            Self::HeaderShort => "header_short",
            Self::VariableShort => "variable_short",
            Self::NameWithoutVariable => "name_without_variable",
            Self::ReferenceShort => "reference_short",
            Self::StageShort => "stage_short",
        }
    }
}

/// Anomalies met while reading units, counted by kind.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ReadIssues {
    counts: BTreeMap<ReadIssueKind, u64>,
}

impl ReadIssues {
    /// Notes one anomaly.
    pub fn note(&mut self, kind: ReadIssueKind) {
        *self.counts.entry(kind).or_default() += 1;
    }

    /// Adds another set of counts to this one.
    pub fn merge(&mut self, other: &Self) {
        for (kind, count) in &other.counts {
            *self.counts.entry(*kind).or_default() += count;
        }
    }

    /// How many anomalies of a kind.
    #[must_use]
    pub fn count(&self, kind: ReadIssueKind) -> u64 {
        self.counts.get(&kind).copied().unwrap_or(0)
    }

    /// The counts by kind, in the order of the kinds.
    pub fn iter(&self) -> impl Iterator<Item = (ReadIssueKind, u64)> + '_ {
        self.counts.iter().map(|(kind, count)| (*kind, *count))
    }

    /// Whether nothing was noted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.counts.is_empty()
    }
}

/// The subrecords that make up a unit besides its header.
const UNIT_SUBS: [&[u8; 4]; 7] = [
    b"SCHR", b"SCDA", b"SCTX", b"SLSD", b"SCVR", b"SCRO", b"SCRV",
];
/// The size of the script header: four unused bytes, three counters of 32 bits, a 16-bit type and 16-bit flags.
const HEADER_SIZE: usize = 20;
/// The size of a local variable record up to and including its type byte.
const VARIABLE_SIZE: usize = 17;

/// Where the next unit of a record belongs, tracked over its subrecords.
#[derive(Default)]
struct OwnerState {
    stage: Option<i64>,
    stage_units: u32,
    next_seen: bool,
    pack_event: Option<PackageEvent>,
    items: u32,
    entries: u32,
    patrol: bool,
    ordinal: u32,
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/unit.rs: read_record
/// Reads every unit embedded in one record.
#[must_use]
pub fn read_record(record: &Record<'_>, issues: &mut ReadIssues) -> Vec<ScriptUnit<RawFormId>> {
    let sig = record.header.sig;
    let Ok(subs) = record.subrecords() else {
        issues.note(ReadIssueKind::RecordUnreadable);
        return Vec::new();
    };
    if !subs.iter().any(|sub| &sub.sig == b"SCHR") {
        return Vec::new();
    }
    let form = record.header.form_id;
    let mut state = OwnerState::default();
    let mut out = Vec::new();
    let mut i = 0;
    while i < subs.len() {
        let sub = &subs[i];
        match &sub.sig {
            b"INDX" if &sig == b"QUST" => {
                state.stage = if let Some(raw) = sub.data.get(..2) {
                    Some(i64::from(i16::from_le_bytes([raw[0], raw[1]])))
                } else {
                    issues.note(ReadIssueKind::StageShort);
                    None
                };
                state.stage_units = 0;
            }
            b"NEXT" if &sig == b"INFO" => state.next_seen = true,
            b"POBA" => state.pack_event = Some(PackageEvent::Begin),
            b"POEA" => state.pack_event = Some(PackageEvent::End),
            b"POCA" => state.pack_event = Some(PackageEvent::Change),
            b"ITXT" if &sig == b"TERM" => state.items += 1,
            b"PRKE" if &sig == b"PERK" => state.entries += 1,
            b"XPPA" => state.patrol = true,
            _ => {}
        }
        if &sub.sig != b"SCHR" {
            i += 1;
            continue;
        }
        // A unit: the header and the script subrecords that follow it.
        let owner = match &sig {
            b"SCPT" => UnitOwner::Script { form },
            b"QUST" if state.stage.is_some() => {
                let owner = UnitOwner::QuestStage {
                    form,
                    stage: state.stage.unwrap_or_default(),
                    entry: state.stage_units,
                };
                state.stage_units += 1;
                owner
            }
            b"INFO" => UnitOwner::Info {
                form,
                end: state.next_seen,
            },
            b"PACK" if state.pack_event.is_some() => UnitOwner::Package {
                form,
                event: state.pack_event.unwrap_or(PackageEvent::Begin),
            },
            b"TERM" if state.items > 0 => UnitOwner::Terminal {
                form,
                item: state.items - 1,
            },
            b"PERK" if state.entries > 0 => UnitOwner::Perk {
                form,
                entry: state.entries - 1,
            },
            b"REFR" if state.patrol => UnitOwner::Patrol { form },
            _ => UnitOwner::Other {
                sig,
                form,
                ordinal: state.ordinal,
            },
        };
        state.ordinal += 1;
        let mut unit = ScriptUnit {
            owner,
            kind: ScriptKind::Other(0xFFFF),
            header: Header::default(),
            variables: Vec::new(),
            refs: Vec::new(),
            has_compiled: false,
            bytes: Vec::new(),
            source: None,
        };
        read_header(&sub.data, &mut unit, issues);
        i += 1;
        while i < subs.len() && UNIT_SUBS.contains(&&subs[i].sig) && &subs[i].sig != b"SCHR" {
            read_part(&subs[i], &mut unit, issues);
            i += 1;
        }
        out.push(unit);
    }
    out
}

fn read_header(data: &[u8], unit: &mut ScriptUnit<RawFormId>, issues: &mut ReadIssues) {
    if data.len() < HEADER_SIZE {
        issues.note(ReadIssueKind::HeaderShort);
        return;
    }
    unit.header = Header {
        ref_count: u32_at(data, 4).unwrap_or(0),
        compiled_size: u32_at(data, 8).unwrap_or(0),
        variable_count: u32_at(data, 12).unwrap_or(0),
        flags: u16_at(data, 18).unwrap_or(0),
    };
    unit.kind = ScriptKind::from_code(u16_at(data, 16).unwrap_or(0xFFFF));
}

fn read_part(sub: &Subrecord, unit: &mut ScriptUnit<RawFormId>, issues: &mut ReadIssues) {
    match &sub.sig {
        b"SCDA" => {
            unit.has_compiled = true;
            unit.bytes.clone_from(&sub.data);
        }
        b"SCTX" => unit.source = Some(decode_windows_1252(&sub.data)),
        b"SLSD" => {
            if sub.data.len() < VARIABLE_SIZE {
                issues.note(ReadIssueKind::VariableShort);
            } else {
                unit.variables.push(VarDecl {
                    index: u32_at(&sub.data, 0).unwrap_or(0),
                    name: String::new(),
                    ty: VarType::from_code(sub.data[16]),
                });
            }
        }
        b"SCVR" => {
            let name = decode_windows_1252_z(&sub.data);
            match unit.variables.last_mut() {
                Some(var) if var.name.is_empty() => var.name = name,
                _ => issues.note(ReadIssueKind::NameWithoutVariable),
            }
        }
        b"SCRO" => match u32_at(&sub.data, 0) {
            Some(bits) => unit.refs.push(RefSlot::Form(RawFormId::new(bits))),
            None => issues.note(ReadIssueKind::ReferenceShort),
        },
        b"SCRV" => match u32_at(&sub.data, 0) {
            Some(index) => unit.refs.push(RefSlot::Local(index)),
            None => issues.note(ReadIssueKind::ReferenceShort),
        },
        _ => {}
    }
}

/// Reads every unit of every record of a plugin, in file order.
#[must_use]
pub fn read_nodes(nodes: &[Node<'_>], issues: &mut ReadIssues) -> Vec<ScriptUnit<RawFormId>> {
    let mut out = Vec::new();
    visit_records(nodes, &mut |record, _| {
        out.extend(read_record(record, issues));
    });
    out
}

/// The offset in an actor's base data of its template flags, and the bit that makes it take its template's script.
const ACTOR_TEMPLATE_FLAGS_AT: usize = 22;
const ACTOR_TEMPLATE_SCRIPT_BIT: u16 = 1 << 9;

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/resolve.rs: ScriptIndex::build
/// What decides which script a form runs, read from its record, with ids as the file stores them: its own script, its
/// base form, and for an actor its template and whether it takes the template's script. `plugin` is the place of the
/// record's plugin in the load order. A caller maps the ids with [`FormDef::map`] and adds the result to a
/// `ScriptIndex`.
#[must_use]
pub fn read_form_def(record: &Record<'_>, plugin: usize) -> FormDef<RawFormId> {
    let sig = record.header.sig;
    let actor = matches!(&sig, b"NPC_" | b"CREA");
    let mut def = FormDef {
        plugin,
        sig,
        script: None,
        base: None,
        template: None,
        template_script: false,
    };
    let id_of = |data: &[u8]| u32_at(data, 0).map(RawFormId::new);
    // An unreadable record has no script and no base: the visit's error is the container's own, counted by callers
    // that care.
    let _ = record.visit_subrecords(|sub_sig, data| match sub_sig {
        b"ACBS" if actor => {
            def.template_script = u16_at(data, ACTOR_TEMPLATE_FLAGS_AT)
                .is_some_and(|flags| flags & ACTOR_TEMPLATE_SCRIPT_BIT != 0);
        }
        b"SCRI" if def.script.is_none() => def.script = id_of(data),
        b"NAME" if def.base.is_none() => def.base = id_of(data),
        b"TPLT" if actor && def.template.is_none() => def.template = id_of(data),
        _ => {}
    });
    def
}

#[cfg(test)]
mod tests;
