// SPDX-License-Identifier: GPL-3.0-only

//! Addon nodes: models with particles that other models fasten by a number.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

const NUMBER: [u8; 4] = *b"DATA";
const MODEL: [u8; 4] = *b"MODL";
const NUMBERS: [u8; 4] = *b"DNAM";

/// Adds the form of addon nodes. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<AddonForm>();
}

/// What a plugin says about an addon node. The fields are `[documented]` (fopdoc, ADDN).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonForm {
    /// Its index.
    pub number: Option<i32>,
    /// The file of its model, below the folder of the models.
    pub model: Option<Arc<str>>,
    /// The most particles of all addon nodes of this kind together. `[hypothesis]`: the field is called the cap of the master
    /// particle system, and no page says what it counts. Nothing when the record has none.
    pub limit: Option<u16>,
}

/// The addon node that a model fastens with this number.
///
/// That the number of a node in a model is the index of a record is a `[hypothesis]`: claim C46 of `specs/nif/particles.md`,
/// the request `addon-node-index`. When two records have one index, the one with the lowest id counts.
#[must_use]
pub fn addon(forms: Forms<'_>, number: u32) -> Option<(FormId, &AddonForm)> {
    let number = i32::try_from(number).ok()?;
    let mut all = forms.ids_of::<AddonForm>();
    all.find_map(|id| {
        let form = forms.get::<AddonForm>(id)?;
        (form.number == Some(number)).then_some((id, form))
    })
}

impl Form for AddonForm {
    const KIND: FormKind = FormKind::new(*b"ADDN");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let number = match record.value(NUMBER)? {
            Some(Value::Signed(number)) => i32::try_from(number).ok(),
            _ => None,
        };
        let model = match record.value(MODEL)? {
            Some(Value::Text(path)) if !path.is_empty() => Some(path.into()),
            _ => None,
        };
        let limit = match record.value(NUMBERS)? {
            Some(numbers) => match numbers.field("master_particle_system_cap") {
                Some(Value::Unsigned(limit)) => u16::try_from(*limit).ok(),
                _ => None,
            },
            None => None,
        };
        Ok(Self {
            number,
            model,
            limit,
        })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::*;
    use crate::testing::Game;

    fn node(form_id: u32, number: i32, model: &str, limit: u16) -> RecordSpec {
        let [low, high] = limit.to_le_bytes();
        RecordSpec::new(b"ADDN", form_id)
            .sub(b"MODL", format!("{model}\0").as_bytes())
            .sub(b"DATA", &number.to_le_bytes())
            .sub(b"DNAM", &[low, high, 0, 0])
    }

    #[test]
    fn a_model_finds_its_addon_node_by_the_number() {
        let game = Game::new(&[
            node(1, 12, "effects\\made\\steam.nif", 300),
            node(2, 12, "effects\\made\\other.nif", 1),
            node(3, -1, "", 0),
            RecordSpec::new(b"ADDN", 4),
        ]);
        assert_eq!(game.problems, []);
        let stores = game.stores();
        let (id, form) = addon(stores.forms(), 12).unwrap();
        assert_eq!(id.local().get(), 1);
        assert_eq!(form.model.as_deref(), Some("effects\\made\\steam.nif"));
        assert_eq!(form.limit, Some(300));
        for number in [0, 13, u32::MAX] {
            assert_eq!(addon(stores.forms(), number), None);
        }
        let empty = stores.forms().get::<AddonForm>(nvsim_testkit::id(0, 4));
        let nothing = AddonForm {
            number: None,
            model: None,
            limit: None,
        };
        assert_eq!(empty, Some(&nothing));
    }
}
