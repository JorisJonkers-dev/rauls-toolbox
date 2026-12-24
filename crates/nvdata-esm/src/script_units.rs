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
//! is a count, not a sample. The units of a plugin have limits ([`UNIT_LIMITS`]), because a small file can hold
//! compressed records that unpack to a great deal; the records after a limit are counted, not read.

use std::collections::BTreeMap;

use nvdata_resolve::RawFormId;
use nvdata_script::resolve::FormDef;
use nvdata_script::unit::{
    Header, PackageEvent, RefSlot, ScriptKind, ScriptUnit, UnitOwner, VarDecl, VarType,
};
use nvdata_text::{decode_windows_1252, decode_windows_1252_z};

use crate::container::{Node, Record, visit_records, visit_subrecords};
use crate::scripts::{FaultKind, ScanLimits, Spent};

/// The limits [`read_nodes`] and [`read_record`] use: those of the compiled scripts, with twice the bytes, because a
/// unit also holds its source text, its variables and its references.
pub const UNIT_LIMITS: ScanLimits = ScanLimits {
    script_bytes: 2 * ScanLimits::DEFAULT.script_bytes,
    ..ScanLimits::DEFAULT
};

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
    /// A record that was not read, or not to its end, because the plugin passed a limit.
    OverLimit,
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
            Self::OverLimit => "over_limit",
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
/// The size of a subrecord's own header. It counts with the data for the limit on bytes, so that a unit of many tiny
/// subrecords is not free.
const SUBRECORD_HEADER_SIZE: usize = 6;
/// The size of a local variable record up to and including its type byte.
const VARIABLE_SIZE: usize = 17;

/// Where the next unit of a record belongs, tracked over its subrecords.
struct OwnerState {
    sig: [u8; 4],
    form: RawFormId,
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

impl OwnerState {
    fn new(record: &Record<'_>) -> Self {
        Self {
            sig: record.header.sig,
            form: record.header.form_id,
            stage: None,
            stage_units: 0,
            next_seen: false,
            pack_event: None,
            items: 0,
            entries: 0,
            patrol: false,
            ordinal: 0,
        }
    }

    /// Notes a subrecord that says where the units after it belong.
    fn see(&mut self, sub: [u8; 4], data: &[u8], issues: &mut ReadIssues) {
        match &sub {
            b"INDX" if &self.sig == b"QUST" => {
                self.stage = if let Some(raw) = data.get(..2) {
                    Some(i64::from(i16::from_le_bytes([raw[0], raw[1]])))
                } else {
                    issues.note(ReadIssueKind::StageShort);
                    None
                };
                self.stage_units = 0;
            }
            b"NEXT" if &self.sig == b"INFO" => self.next_seen = true,
            b"POBA" => self.pack_event = Some(PackageEvent::Begin),
            b"POEA" => self.pack_event = Some(PackageEvent::End),
            b"POCA" => self.pack_event = Some(PackageEvent::Change),
            b"ITXT" if &self.sig == b"TERM" => self.items += 1,
            b"PRKE" if &self.sig == b"PERK" => self.entries += 1,
            b"XPPA" => self.patrol = true,
            _ => {}
        }
    }

    /// The owner of the unit that starts here.
    fn next_owner(&mut self) -> UnitOwner<RawFormId> {
        let form = self.form;
        let owner = match &self.sig {
            b"SCPT" => UnitOwner::Script { form },
            b"QUST" if self.stage.is_some() => {
                let owner = UnitOwner::QuestStage {
                    form,
                    stage: self.stage.unwrap_or_default(),
                    entry: self.stage_units,
                };
                self.stage_units += 1;
                owner
            }
            b"INFO" => UnitOwner::Info {
                form,
                end: self.next_seen,
            },
            b"PACK" if self.pack_event.is_some() => UnitOwner::Package {
                form,
                event: self.pack_event.unwrap_or(PackageEvent::Begin),
            },
            b"TERM" if self.items > 0 => UnitOwner::Terminal {
                form,
                item: self.items - 1,
            },
            b"PERK" if self.entries > 0 => UnitOwner::Perk {
                form,
                entry: self.entries - 1,
            },
            b"REFR" if self.patrol => UnitOwner::Patrol { form },
            _ => UnitOwner::Other {
                sig: self.sig,
                form,
                ordinal: self.ordinal,
            },
        };
        self.ordinal += 1;
        owner
    }
}

/// Reads every unit embedded in one record, within [`UNIT_LIMITS`].
#[must_use]
pub fn read_record(record: &Record<'_>, issues: &mut ReadIssues) -> Vec<ScriptUnit<RawFormId>> {
    let mut out = Vec::new();
    let mut spent = Spent::new(&UNIT_LIMITS);
    if read_units(record, &mut spent, issues, &mut |unit| out.push(unit)).is_err() {
        issues.note(ReadIssueKind::OverLimit);
    }
    out
}

// Port of NVForever 0.9.2 (ca22c0a419c7c0a4e4fc5c9c6425c0e14b217836), crates/fnv-script/src/unit.rs: read_record
/// Gives every unit embedded in one record to `visit`. The error is the limit of the plugin that ended the reading;
/// the units before it were given, and the one it was met in was not.
fn read_units(
    record: &Record<'_>,
    spent: &mut Spent<'_>,
    issues: &mut ReadIssues,
    visit: &mut dyn FnMut(ScriptUnit<RawFormId>),
) -> Result<(), FaultKind> {
    if record.is_compressed() {
        match spent.inflate(u32_at(&record.raw, 0).map_or(0, u64::from)) {
            Ok(()) => {}
            Err(FaultKind::RecordTooLarge) => {
                issues.note(ReadIssueKind::RecordUnreadable);
                return Ok(());
            }
            Err(limit) => return Err(limit),
        }
    }
    let Ok(payload) = record.payload() else {
        issues.note(ReadIssueKind::RecordUnreadable);
        return Ok(());
    };
    // Few records hold a script, so the record is looked through before anything of it is copied. This also finds a
    // record that cannot be read to its end, which gives no unit at all.
    let mut has_unit = false;
    if visit_subrecords(&payload, |sub, _| has_unit |= sub == b"SCHR").is_err() {
        issues.note(ReadIssueKind::RecordUnreadable);
        return Ok(());
    }
    if !has_unit {
        return Ok(());
    }
    let mut owners = OwnerState::new(record);
    let mut unit: Option<ScriptUnit<RawFormId>> = None;
    let mut within = Ok(());
    let walked = visit_subrecords(&payload, |sub, data| {
        if within.is_err() {
            return;
        }
        // A unit is the header and the script subrecords that follow it.
        let starts = sub == b"SCHR";
        if (starts || !UNIT_SUBS.contains(&sub))
            && let Some(done) = unit.take()
        {
            visit(done);
        }
        if starts {
            within = spent.script();
        }
        if starts || unit.is_some() {
            within = within.and_then(|()| spent.script_bytes(SUBRECORD_HEADER_SIZE + data.len()));
        }
        if within.is_err() {
            unit = None;
        } else if starts {
            let open = unit.insert(ScriptUnit {
                owner: owners.next_owner(),
                kind: ScriptKind::Other(0xFFFF),
                header: Header::default(),
                variables: Vec::new(),
                refs: Vec::new(),
                has_compiled: false,
                bytes: Vec::new(),
                source: None,
            });
            read_header(data, open, issues);
        } else if let Some(open) = &mut unit {
            read_part(*sub, data, open, issues);
        } else {
            owners.see(*sub, data, issues);
        }
    });
    debug_assert!(walked.is_ok(), "the first walk reached the end");
    if let Some(done) = unit {
        visit(done);
    }
    within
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

fn read_part(sub: [u8; 4], data: &[u8], unit: &mut ScriptUnit<RawFormId>, issues: &mut ReadIssues) {
    match &sub {
        b"SCDA" => {
            unit.has_compiled = true;
            unit.bytes = data.to_vec();
        }
        b"SCTX" => unit.source = Some(decode_windows_1252(data)),
        b"SLSD" => {
            if data.len() < VARIABLE_SIZE {
                issues.note(ReadIssueKind::VariableShort);
            } else {
                unit.variables.push(VarDecl {
                    index: u32_at(data, 0).unwrap_or(0),
                    name: String::new(),
                    ty: VarType::from_code(data[16]),
                });
            }
        }
        b"SCVR" => {
            let name = decode_windows_1252_z(data);
            match unit.variables.last_mut() {
                Some(var) if var.name.is_empty() => var.name = name,
                _ => issues.note(ReadIssueKind::NameWithoutVariable),
            }
        }
        b"SCRO" => match u32_at(data, 0) {
            Some(bits) => unit.refs.push(RefSlot::Form(RawFormId::new(bits))),
            None => issues.note(ReadIssueKind::ReferenceShort),
        },
        b"SCRV" => match u32_at(data, 0) {
            Some(index) => unit.refs.push(RefSlot::Local(index)),
            None => issues.note(ReadIssueKind::ReferenceShort),
        },
        _ => {}
    }
}

/// Reads every unit of every record of a plugin, in file order, within [`UNIT_LIMITS`]. [`visit_units`] gives the
/// same units without keeping them.
#[must_use]
pub fn read_nodes(nodes: &[Node<'_>], issues: &mut ReadIssues) -> Vec<ScriptUnit<RawFormId>> {
    let mut out = Vec::new();
    visit_units(nodes, &UNIT_LIMITS, issues, |unit| out.push(unit));
    out
}

/// Gives every unit of every record of a plugin to `visit`, one at a time and in file order. At most one inflated
/// record and one unit are held at a time.
///
/// When the plugin passes a limit, the reading ends there: the record it happened in and every record after it are
/// counted as [`ReadIssueKind::OverLimit`].
pub fn visit_units(
    nodes: &[Node<'_>],
    limits: &ScanLimits,
    issues: &mut ReadIssues,
    mut visit: impl FnMut(ScriptUnit<RawFormId>),
) {
    let mut spent = Spent::new(limits);
    let mut over = false;
    visit_records(nodes, &mut |record, _| {
        over = over || read_units(record, &mut spent, issues, &mut visit).is_err();
        if over {
            issues.note(ReadIssueKind::OverLimit);
        }
    });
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
