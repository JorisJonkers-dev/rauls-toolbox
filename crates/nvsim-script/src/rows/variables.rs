// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of the variables of a script.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::forms::script::ScriptForm;
use crate::stores::variables::{VARIABLES, Variables};
use crate::vm::Held;

/// The variables of a reference. One without a row has every variable at 0.
#[derive(Debug, Clone, PartialEq)]
pub struct VariablesRow {
    /// Its script.
    pub script: FormId,
    /// Every variable of the script in the order of its record, with its name. One that the plugin gives no name has an
    /// empty one.
    pub variables: Vec<(String, Held)>,
}

impl Projection for VariablesRow {
    type Value = Variables;
    type Row = Self;
    const STORE: StoreKey<Variables> = VARIABLES;

    fn row(_: FormId, all: &Variables, forms: Forms<'_>) -> Self {
        let form = forms.get::<ScriptForm>(all.script);
        let declared = form.map_or(&[][..], |form| &form.script().variables);
        let held = declared
            .iter()
            .map(|one| (one.name.clone(), all.get(one.index)));
        Self {
            script: all.script,
            variables: held.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stores::variables::set_variable;
    use crate::testing::{Game, change};
    use crate::vm::Why;
    use nvsim_testkit::script::{Script, scripted};
    use nvsim_testkit::{id, placed};

    #[test]
    fn a_reader_gets_every_variable_with_its_name() {
        let script = Script::new().int("count").float("speed");
        let records = [
            script.record(0x20),
            scripted(7, 0x20),
            placed(0x10, 7, [1.0; 3]),
        ];
        let game = Game::new(&[("Base.esm", &[], &records)]);
        let mut stores = game.stores();
        let mut set = |index, value| {
            let (reference, script) = (id(0, 0x10), id(0, 0x20));
            change(&mut stores, |change| {
                set_variable(change, reference, script, index, value)
            })
            .0
        };
        assert_eq!(set(2, Held::Number(0.5)), Ok(()));
        let of = Some(id(0, 0x10));
        assert_eq!(
            set(3, Held::Number(1.0)),
            Err(Why::NoVariable { of, index: 3 })
        );
        let form = id(0, 7);
        assert_eq!(set(1, Held::Form(form)), Err(Why::NoNumber(form)));
        let all = stores.get(VARIABLES).get(id(0, 0x10)).unwrap();
        let row = VariablesRow::row(id(0, 0x10), all, stores.forms());
        let variables = [("count", 0.0), ("speed", 0.5)];
        let variables = variables.map(|(name, held)| (name.to_owned(), Held::Number(held)));
        assert_eq!(
            (row.script, row.variables),
            (id(0, 0x20), variables.to_vec())
        );
    }
}
