// SPDX-License-Identifier: GPL-3.0-only

//! A worldspace: a grid of cells that share one set of positions.

use nvdata_land::world::WorldFields;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};

use super::land::refused;

/// What a plugin says about a worldspace. The claims are C22 to C26 of `specs/records/cell-world-land.md`.
#[derive(Debug, Clone, PartialEq)]
pub struct WorldspaceForm {
    /// The worldspace that this one takes some of its data from.
    pub parent: Option<FormId>,
    /// Whether the default heights are those of the parent.
    pub heights_of_parent: bool,
    /// The height of the land where no cell states one.
    pub land_height: Option<f32>,
    /// The height of the water in a cell that has some and states no height for it.
    pub water_height: Option<f32>,
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<WorldspaceForm>();
}

impl Form for WorldspaceForm {
    const KIND: FormKind = FormKind::new(*b"WRLD");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let mut fields = WorldFields::default();
        for part in record.subrecords() {
            fields
                .subrecord(part.sig, &part.data)
                .map_err(|error| refused(part.sig, error))?;
        }
        let parent = record.value(*b"WNAM")?;
        let parent = parent.map(|parent| record.form_id(*b"WNAM", &parent));
        let flags = fields.parent_flags.unwrap_or(0);
        Ok(Self {
            parent: parent.transpose()?.flatten(),
            heights_of_parent: flags & nvdata_land::world::TAKES_LAND_DATA != 0,
            land_height: fields.default_land_height,
            water_height: fields.default_water_height,
        })
    }
}

#[cfg(test)]
mod tests {
    use nvdata_land::write::{encode_dnam, encode_pnam, encode_wnam};
    use nvdata_testkit::plugin_file::RecordSpec;

    use super::*;
    use crate::testing::{Game, id};

    #[test]
    fn a_worldspace_names_its_parent_and_the_default_heights() {
        let world = |id| RecordSpec::new(b"WRLD", id);
        let game = Game::new(&[(
            "Base.esm",
            &[],
            &[
                world(1).sub(b"DNAM", &encode_dnam(-2048.0, 512.0)),
                world(2)
                    .sub(b"WNAM", &encode_wnam(1))
                    .sub(b"PNAM", &encode_pnam(1)),
                world(3).sub(b"DNAM", &[0; 3]),
            ],
        )]);
        let form = |local| game.table.get::<WorldspaceForm>(id(0, local)).cloned();
        let first = WorldspaceForm {
            parent: None,
            heights_of_parent: false,
            land_height: Some(-2048.0),
            water_height: Some(512.0),
        };
        assert_eq!(form(1), Some(first));
        let second = form(2).unwrap();
        assert_eq!(second.parent, Some(id(0, 1)));
        assert!(second.heights_of_parent && second.land_height.is_none());
        assert_eq!(form(3), None);
        assert_eq!(game.problems.len(), 1);
    }
}
