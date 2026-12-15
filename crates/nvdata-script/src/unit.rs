// Ported-From: nvforever/nvforever-script-decode
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) the NVForever contributors; adapted for this repository (see notices/nvforever/).

//! Script units: one compiled script with its header, its variables and its reference list, as a record embeds it.
//!
//! A unit is generic over the type of a form id, `F`. The reader of records (`nvdata-esm`) gives units of the id as a
//! plugin file stores it; a caller turns them into units of a session id with [`ScriptUnit::map_forms`] and a master
//! map. This crate never names the narrow id types (ADR 0049) and never builds an id by arithmetic.

use std::fmt;

use crate::ir::RefIndex;

/// The type of a script, from the header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ScriptKind {
    /// An object script.
    Object,
    /// A quest script.
    Quest,
    /// A magic effect script.
    Effect,
    /// Any other number.
    Other(u16),
}

impl ScriptKind {
    /// The kind of a stored number.
    #[must_use]
    pub fn from_code(code: u16) -> Self {
        match code {
            0 => Self::Object,
            1 => Self::Quest,
            0x100 => Self::Effect,
            other => Self::Other(other),
        }
    }
}

/// The declared type of a local variable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VarType {
    /// A float, or a reference.
    FloatOrRef,
    /// An integer.
    Integer,
    /// A string variable of the extender's compiler.
    StringVar,
    /// An array variable of the extender's compiler.
    ArrayVar,
    /// A reference variable of the extender's compiler.
    RefVar,
    /// Any other number.
    Other(u8),
}

impl VarType {
    /// The type of a stored number.
    #[must_use]
    pub fn from_code(code: u8) -> Self {
        match code {
            0 => Self::FloatOrRef,
            1 => Self::Integer,
            2 => Self::StringVar,
            3 => Self::ArrayVar,
            4 => Self::RefVar,
            other => Self::Other(other),
        }
    }
}

/// A local variable as a unit declares it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarDecl {
    /// The index bytecode uses. Address a variable by it, never by its place in the list.
    pub index: u32,
    /// The variable's name; empty when the unit gives none.
    pub name: String,
    /// The declared type.
    pub ty: VarType,
}

/// One entry of the reference list, in order (index 1 of the bytecode is the first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefSlot<F> {
    /// A form.
    Form(F),
    /// A local variable that holds a reference, by the variable's index.
    Local(u32),
    /// A form id that no master map could resolve, as the file stores it.
    Unmapped(u32),
}

/// What kind of embedded script a quest stage or a package event is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PackageEvent {
    /// The begin event.
    Begin,
    /// The end event.
    End,
    /// The change event.
    Change,
}

/// Where a unit lives.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnitOwner<F> {
    /// A standalone script record.
    Script {
        /// The record.
        form: F,
    },
    /// An entry of a quest stage: the stage value, then the entry's place within that stage (from 0).
    QuestStage {
        /// The quest.
        form: F,
        /// The stage value.
        stage: i64,
        /// The entry's place.
        entry: u32,
    },
    /// A script of a dialogue line: the one before the separator runs at the start of the line, the one after it at
    /// the end.
    Info {
        /// The line.
        form: F,
        /// Whether it is the end script.
        end: bool,
    },
    /// An event script of a package.
    Package {
        /// The package.
        form: F,
        /// The event.
        event: PackageEvent,
    },
    /// The script of a terminal's menu item; `item` counts the items from 0.
    Terminal {
        /// The terminal.
        form: F,
        /// The item.
        item: u32,
    },
    /// The script of a perk entry; `entry` counts the entries from 0.
    Perk {
        /// The perk.
        form: F,
        /// The entry.
        entry: u32,
    },
    /// A placed reference's patrol script.
    Patrol {
        /// The reference.
        form: F,
    },
    /// Any other record that embeds a unit; `ordinal` counts its units from 0.
    Other {
        /// The record type.
        sig: [u8; 4],
        /// The record.
        form: F,
        /// The unit's place.
        ordinal: u32,
    },
}

impl<F: Copy> UnitOwner<F> {
    /// The record the unit is in.
    #[must_use]
    pub fn form(&self) -> F {
        match self {
            Self::Script { form }
            | Self::QuestStage { form, .. }
            | Self::Info { form, .. }
            | Self::Package { form, .. }
            | Self::Terminal { form, .. }
            | Self::Perk { form, .. }
            | Self::Patrol { form }
            | Self::Other { form, .. } => *form,
        }
    }

    /// The record type of the owner.
    #[must_use]
    pub fn sig(&self) -> [u8; 4] {
        match self {
            Self::Script { .. } => *b"SCPT",
            Self::QuestStage { .. } => *b"QUST",
            Self::Info { .. } => *b"INFO",
            Self::Package { .. } => *b"PACK",
            Self::Terminal { .. } => *b"TERM",
            Self::Perk { .. } => *b"PERK",
            Self::Patrol { .. } => *b"REFR",
            Self::Other { sig, .. } => *sig,
        }
    }

    /// The same owner with another id type.
    ///
    /// # Errors
    ///
    /// Returns what `to` returns when it cannot map the id.
    pub fn try_map_form<G, E>(
        &self,
        to: impl FnOnce(F) -> Result<G, E>,
    ) -> Result<UnitOwner<G>, E> {
        Ok(match self {
            Self::Script { form } => UnitOwner::Script { form: to(*form)? },
            Self::QuestStage { form, stage, entry } => UnitOwner::QuestStage {
                form: to(*form)?,
                stage: *stage,
                entry: *entry,
            },
            Self::Info { form, end } => UnitOwner::Info {
                form: to(*form)?,
                end: *end,
            },
            Self::Package { form, event } => UnitOwner::Package {
                form: to(*form)?,
                event: *event,
            },
            Self::Terminal { form, item } => UnitOwner::Terminal {
                form: to(*form)?,
                item: *item,
            },
            Self::Perk { form, entry } => UnitOwner::Perk {
                form: to(*form)?,
                entry: *entry,
            },
            Self::Patrol { form } => UnitOwner::Patrol { form: to(*form)? },
            Self::Other { sig, form, ordinal } => UnitOwner::Other {
                sig: *sig,
                form: to(*form)?,
                ordinal: *ordinal,
            },
        })
    }
}

impl<F: Copy + fmt::UpperHex> UnitOwner<F> {
    /// A stable text form, such as `QUST 00104C1C stage 10 entry 0`. The id prints as the type prints it in
    /// upper-case hexadecimal.
    #[must_use]
    pub fn label(&self) -> String {
        let sig: String = self.sig().iter().map(|&b| char::from(b)).collect();
        let head = format!("{sig} {:X}", self.form());
        match self {
            Self::Script { .. } => head,
            Self::QuestStage { stage, entry, .. } => format!("{head} stage {stage} entry {entry}"),
            Self::Info { end, .. } => format!("{head} {}", if *end { "end" } else { "begin" }),
            Self::Package { event, .. } => format!(
                "{head} {}",
                match event {
                    PackageEvent::Begin => "begin",
                    PackageEvent::End => "end",
                    PackageEvent::Change => "change",
                }
            ),
            Self::Terminal { item, .. } => format!("{head} item {item}"),
            Self::Perk { entry, .. } => format!("{head} entry {entry}"),
            Self::Patrol { .. } => format!("{head} patrol"),
            Self::Other { ordinal, .. } => format!("{head} unit {ordinal}"),
        }
    }
}

/// The counters of the script header, kept for checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Header {
    /// The number of reference list entries the header declares.
    pub ref_count: u32,
    /// The number of compiled bytes the header declares.
    pub compiled_size: u32,
    /// The number of variables the header declares.
    pub variable_count: u32,
    /// The flags.
    pub flags: u16,
}

/// One compiled script with everything it needs to be decoded.
#[derive(Clone, PartialEq, Eq)]
pub struct ScriptUnit<F> {
    /// Where the unit lives.
    pub owner: UnitOwner<F>,
    /// The script's type.
    pub kind: ScriptKind,
    /// The header's counters.
    pub header: Header,
    /// The local variables in record order.
    pub variables: Vec<VarDecl>,
    /// The reference list; bytecode indices are 1-based into it.
    pub refs: Vec<RefSlot<F>>,
    /// Whether the unit has compiled bytes.
    pub has_compiled: bool,
    /// The compiled bytes; empty without them.
    pub bytes: Vec<u8>,
    /// The source text as the record stores it, read as Windows-1252, if the record has it. It is game text: a
    /// caller never prints it or writes it down.
    pub source: Option<String>,
}

impl<F> fmt::Debug for ScriptUnit<F> {
    /// Prints counts only: neither the compiled bytes nor the source text.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScriptUnit")
            .field("kind", &self.kind)
            .field("header", &self.header)
            .field("variables", &self.variables.len())
            .field("refs", &self.refs.len())
            .field("bytes", &self.bytes.len())
            .field("has_source", &self.source.is_some())
            .finish_non_exhaustive()
    }
}

impl<F: Copy> ScriptUnit<F> {
    /// The reference list entry for a 1-based bytecode index.
    #[must_use]
    pub fn slot(&self, index: RefIndex) -> Option<RefSlot<F>> {
        usize::from(index.0)
            .checked_sub(1)
            .and_then(|at| self.refs.get(at))
            .copied()
    }

    /// The first variable declared with this index.
    #[must_use]
    pub fn var(&self, index: u32) -> Option<&VarDecl> {
        self.variables.iter().find(|var| var.index == index)
    }

    /// The same unit with another id type. `to` turns an id into the new type or, when it cannot, gives the id's bits
    /// back; such an entry of the reference list becomes [`RefSlot::Unmapped`].
    ///
    /// # Errors
    ///
    /// Returns the bits of the owner's id when `to` cannot map it.
    pub fn map_forms<G>(
        &self,
        mut to: impl FnMut(F) -> Result<G, u32>,
    ) -> Result<ScriptUnit<G>, u32> {
        let owner = self.owner.try_map_form(&mut to)?;
        let refs = self
            .refs
            .iter()
            .map(|slot| match *slot {
                RefSlot::Form(form) => to(form).map_or_else(RefSlot::Unmapped, RefSlot::Form),
                RefSlot::Local(index) => RefSlot::Local(index),
                RefSlot::Unmapped(bits) => RefSlot::Unmapped(bits),
            })
            .collect();
        Ok(ScriptUnit {
            owner,
            kind: self.kind,
            header: self.header,
            variables: self.variables.clone(),
            refs,
            has_compiled: self.has_compiled,
            bytes: self.bytes.clone(),
            source: self.source.clone(),
        })
    }
}

#[cfg(test)]
mod tests;
