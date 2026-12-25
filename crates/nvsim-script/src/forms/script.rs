// SPDX-License-Identifier: GPL-3.0-only

//! A script of a plugin, ready to run.

use std::sync::{Arc, LazyLock};

use nvdata_esm::container::{Limits, Node, parse_nodes, write_subrecords};
use nvdata_esm::script_units::{ReadIssues, read_record};
use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvdata_script::unit::{RefSlot, UnitOwner, VarDecl};
use nvdata_script::{Catalogue, decode, table::FunctionTable};
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use crate::vm::{NoProgram, Plan};

/// How the arguments of each function are written. A function that the catalogue does not have is read like the most of
/// them.
static TABLE: LazyLock<FunctionTable> = LazyLock::new(|| {
    let all = Catalogue::builtin().ok();
    let table = all.and_then(|all| FunctionTable::from_catalogue(&all).ok());
    table.unwrap_or_else(FunctionTable::empty)
});

/// What a plugin says about a script. It is one script with its own variables, and every reference that has it keeps
/// its own values: claim C10 of `specs/script/language-script-types-and-blocks.md`.
///
/// The source text is not kept. It is text of the game, and nothing here runs it.
#[derive(Debug, Clone, PartialEq)]
pub struct ScriptForm(Arc<Script>);

/// The parts of a [`ScriptForm`]. A run holds them while it changes the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Script {
    /// The variables in the order of the record.
    pub variables: Vec<VarDecl>,
    /// The list of references that the program names by number.
    pub references: Vec<RefSlot<FormId>>,
    /// The program, or why there is none.
    pub plan: Result<Plan, NoProgram>,
}

impl Script {
    /// The variable that the program calls by this number.
    #[must_use]
    pub fn variable(&self, index: u32) -> Option<&VarDecl> {
        self.variables
            .iter()
            .find(|variable| variable.index == index)
    }
}

impl ScriptForm {
    /// The parts of the script.
    #[must_use]
    pub const fn script(&self) -> &Arc<Script> {
        &self.0
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<ScriptForm>();
}

impl Form for ScriptForm {
    const KIND: FormKind = FormKind::new(*b"SCPT");

    /// Nothing in the record leaves the script out: one without a program still has its variables, and it is named when
    /// it should run.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let first = scripts(record, *b"SCPT").into_iter().next();
        let script = first.map(|(_, script)| script);
        Ok(Self(Arc::new(script.unwrap_or_else(|| Script {
            variables: Vec::new(),
            references: Vec::new(),
            plan: Err(NoProgram::NotCompiled),
        }))))
    }
}

/// Every script in a record of this type, in its order, with its place there.
pub(super) fn scripts(record: &FormRecord<'_>, kind: [u8; 4]) -> Vec<(UnitOwner<()>, Script)> {
    let bytes = bytes(record, kind).unwrap_or_default();
    let nodes = parse_nodes(&bytes, &Limits::default()).unwrap_or_default();
    let units = nodes.iter().flat_map(|node| match node {
        Node::Record(whole) => read_record(whole, &mut ReadIssues::default()),
        Node::Group(_) => Vec::new(),
    });
    let scripts = units.map(|unit| {
        let plan = if unit.has_compiled {
            match decode::decode(&unit.bytes, &TABLE) {
                Ok(decoded) => Ok(Plan::new(decoded.program)),
                Err(decode::DecodeError::TooLong { .. }) => {
                    Err(NoProgram::TooLong(unit.bytes.len()))
                }
            }
        } else {
            Err(NoProgram::NotCompiled)
        };
        let references = unit.refs.into_iter().map(|slot| match slot {
            RefSlot::Form(raw) => {
                let form = record.form_id(*b"SCRO", &Value::FormId(raw));
                let form = form.ok().flatten();
                form.map_or(RefSlot::Unmapped(raw.as_u32()), RefSlot::Form)
            }
            RefSlot::Local(index) => RefSlot::Local(index),
            RefSlot::Unmapped(bits) => RefSlot::Unmapped(bits),
        });
        let script = Script {
            variables: unit.variables,
            references: references.collect(),
            plan,
        };
        (place(&unit.owner), script)
    });
    scripts.collect()
}

/// The place of a script in its record.
pub(super) fn place<F: Copy>(owner: &UnitOwner<F>) -> UnitOwner<()> {
    let Ok(place) = owner.try_map_form(|_| Ok::<_, std::convert::Infallible>(()));
    place
}

/// The bytes in front of the data of a record: its type, the size of its data, and what [`bytes`] leaves at 0.
const HEADER: usize = 24;

/// The record again as the bytes of a plugin file, for the one reader of scripts, which takes a whole record. The id in
/// the header is left out, because the reader does not use it. What the unit says about forms is resolved by the caller.
fn bytes(record: &FormRecord<'_>, kind: [u8; 4]) -> Option<Vec<u8>> {
    let body = write_subrecords(record.subrecords()).ok()?;
    let mut bytes = vec![0; HEADER];
    bytes[..4].copy_from_slice(&kind);
    bytes[4..8].copy_from_slice(&u32::try_from(body.len()).ok()?.to_le_bytes());
    bytes.extend(body);
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Game;
    use crate::vm::rules::GAME_MODE;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::script::{On, Part, Script as Made, Var, count, scripted, set};
    use nvsim_testkit::{id, placed};

    #[test]
    fn a_script_has_its_variables_its_references_and_its_program() {
        let made = Made::new().int("count").float("target").block(
            GAME_MODE,
            [
                count("count"),
                set("count", [Part::Var(Var::Of(On::Form(0x10), 1))]),
                set("target", [Part::Ref(On::Form(0x0200_0010))]),
                set("count", [Part::Var(Var::Of(On::Held("target"), 1))]),
            ],
        );
        let long = vec![0; decode::MAX_SCRIPT_BYTES + 1];
        let records = [
            made.record(0x20),
            made.record_with(0x21, None),
            made.record_with(0x22, Some(&long)),
            RecordSpec::new(b"SCPT", 0x23),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let stores = game.stores();
        let script = |local| {
            let form = stores.forms().get::<ScriptForm>(id(0, local));
            Arc::clone(form.unwrap().script())
        };
        let whole = script(0x20);
        assert_eq!(whole.variable(1).unwrap().name, "count");
        assert_eq!(whole.variable(2).unwrap().name, "target");
        assert_eq!(whole.variable(3), None);
        // The file has no second master, so that form is not there.
        assert_eq!(
            whole.references,
            [
                RefSlot::Form(id(0, 0x10)),
                RefSlot::Unmapped(0x0200_0010),
                RefSlot::Local(2)
            ]
        );
        assert!(whole.plan.as_ref().unwrap().has(GAME_MODE));
        let without = script(0x21);
        assert_eq!(without.plan, Err(NoProgram::NotCompiled));
        assert_eq!(without.variables.len(), 2);
        assert_eq!(script(0x22).plan, Err(NoProgram::TooLong(long.len())));
        let empty = script(0x23);
        assert_eq!(
            (empty.variables.len(), &empty.plan),
            (0, &Err(NoProgram::NotCompiled))
        );
    }

    #[test]
    fn a_reference_has_the_script_of_its_object() {
        use crate::script_of;
        use crate::testing::Places;
        let records = [
            Made::new().record(0x20),
            scripted(7, 0x20),
            scripted(8, 0x21),
            nvsim_testkit::object(9),
            placed(0x10, 7, [1.0; 3]),
            placed(0x11, 8, [1.0; 3]),
            placed(0x12, 9, [1.0; 3]),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let stores = game.stores();
        let of = |local| script_of::<Places>(stores.forms(), id(0, local));
        // The object itself has it too, and a script that is not there is none.
        assert_eq!([0x10, 7].map(of), [Some(id(0, 0x20)); 2]);
        assert_eq!([0x11, 8, 0x12, 9, 0x99].map(of), [None; 5]);
    }
}
