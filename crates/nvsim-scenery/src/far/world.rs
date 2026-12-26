// SPDX-License-Identifier: GPL-3.0-only

//! Whose far land is seen in a worldspace.

use std::sync::Arc;

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormRecord, Forms};

const NAME: [u8; 4] = *b"EDID";
const PARENT: [u8; 4] = *b"WNAM";
const TAKEN: [u8; 4] = *b"PNAM";

/// The bit of `PNAM` for the data of the far view: `[documented]`, claim C23 of `specs/records/cell-world-land.md`.
const TAKES_FAR_VIEW: u64 = 0x02;

/// What a plugin says about the far land of a worldspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarWorldForm {
    /// Its editor id, by which its files are named.
    pub name: Option<Arc<str>>,
    /// The worldspace whose far land is seen in it, when it takes that of its parent (claims C22 and C23).
    pub of_parent: Option<FormId>,
}

/// The far land that is seen in a worldspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FarWorld {
    /// The worldspace of the files: the one in question or one above it.
    pub id: FormId,
    /// Its editor id.
    pub name: Arc<str>,
}

/// Whose far land is seen in `world`: its own, or that of the parent when its record takes it from there, and so on upwards.
/// The files of the parent then stand where they stand in the parent: that both count their positions from one zero is a
/// `[hypothesis]`. There is nothing for a worldspace that no plugin has, that has no editor id, or that is above itself.
#[must_use]
pub fn far_world(forms: Forms<'_>, world: FormId) -> Option<FarWorld> {
    let mut passed = Vec::new();
    let mut id = world;
    loop {
        let form = forms.get::<FarWorldForm>(id)?;
        let Some(parent) = form.of_parent else {
            let name = form.name.clone()?;
            return Some(FarWorld { id, name });
        };
        if passed.contains(&id) {
            return None;
        }
        passed.push(id);
        id = parent;
    }
}

impl Form for FarWorldForm {
    const KIND: FormKind = FormKind::new(*b"WRLD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let name = match record.value(NAME)? {
            Some(Value::Text(name)) if !name.is_empty() => Some(name.into()),
            _ => None,
        };
        let taken = match record.value(TAKEN)? {
            Some(Value::Flags { value, .. }) => value,
            _ => 0,
        };
        let parent = record.value(PARENT)?;
        let parent = parent.filter(|_| taken & TAKES_FAR_VIEW != 0);
        let parent = parent.map(|parent| record.form_id(PARENT, &parent));
        Ok(Self {
            name,
            of_parent: parent.transpose()?.flatten(),
        })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;

    use super::*;
    use crate::testing::Game;

    fn world(form_id: u32, name: &str, parent: Option<(u32, u16)>) -> RecordSpec {
        let record = RecordSpec::new(b"WRLD", form_id).sub(b"EDID", format!("{name}\0").as_bytes());
        match parent {
            Some((parent, taken)) => record
                .sub(b"WNAM", &parent.to_le_bytes())
                .sub(b"PNAM", &taken.to_le_bytes()),
            None => record,
        }
    }

    #[test]
    fn a_worldspace_shows_its_own_far_land_or_that_of_its_parent() {
        let game = Game::new(&[
            world(1, "Mojave", None),
            world(2, "Town", Some((1, 0x02))),
            world(3, "House", Some((2, 0xFF))),
            // It has a parent, and takes everything but the far view from it.
            world(4, "Valley", Some((1, 0xFD))),
            // The bit alone, without a parent.
            world(5, "Alone", None).sub(b"PNAM", &[2, 0]),
            RecordSpec::new(b"WRLD", 6),
        ]);
        assert_eq!(game.problems, []);
        let stores = game.stores();
        let seen = |local| {
            let world = far_world(stores.forms(), id(0, local))?;
            Some((world.id.local().get(), world.name.to_string()))
        };
        let mojave = Some((1, "Mojave".to_owned()));
        assert_eq!(
            [1, 2, 3].map(seen),
            [mojave.clone(), mojave.clone(), mojave]
        );
        assert_eq!(seen(4), Some((4, "Valley".to_owned())));
        assert_eq!(seen(5), Some((5, "Alone".to_owned())));
        assert_eq!([seen(6), seen(7)], [None, None]);
    }

    #[test]
    fn worldspaces_that_are_above_each_other_have_no_far_land() {
        let game = Game::new(&[
            world(1, "One", Some((2, 2))),
            world(2, "Two", Some((1, 2))),
            world(3, "Self", Some((3, 2))),
        ]);
        let stores = game.stores();
        for local in 1..=3 {
            assert_eq!(far_world(stores.forms(), id(0, local)), None);
        }
    }
}
