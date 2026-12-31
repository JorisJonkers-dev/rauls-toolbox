// SPDX-License-Identifier: GPL-3.0-only

//! What a cell says of its light.

use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};
use nvsim_world::forms::cell::CellForm;

use crate::numbered::flags;
use crate::{Marks, RoomLight};

const OWN: [u8; 4] = *b"XCLL";
const TEMPLATE: [u8; 4] = *b"LTMP";
const FROM_TEMPLATE: [u8; 4] = *b"LNAM";
const DATA: [u8; 4] = *b"DATA";
const IMAGE_SPACE: [u8; 4] = *b"XCIM";

/// The number of the mark of a cell that behaves like the outside: claim C5.
pub const LIKE_OUTSIDE: u8 = 7;
/// The number of the first mark that says what the template gives. A script counts the marks of `DATA` and those of
/// `LNAM` in one row: claim C4 of `specs/script/jip-cell.md`.
pub const FIRST_FROM_TEMPLATE: u8 = 8;
/// The number of the last one.
pub const LAST_FROM_TEMPLATE: u8 = 16;
/// The marks that play can set, because they say something of the light: 7, and 8 to 16.
pub const SET_IN_PLAY: Marks = Marks(0x1_FF80);

/// The light of a cell, with where each value comes from: claims C1, C5 and C9.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CellLight {
    /// Whether it lies in no worldspace. The light of any other cell is that of its weather (claim C2), so what such a
    /// cell says of a light of its own is not read.
    pub is_room: bool,
    /// The light that the cell states itself, when it states one.
    pub own: Option<RoomLight>,
    /// Its template. It is not checked that there is one.
    pub template: Option<FormId>,
    /// The look of the screen in the room: claim C10 of `specs/weather/image-spaces.md`.
    pub image_space: Option<FormId>,
    /// All its marks, as a script numbers them.
    pub marks: Marks,
}

impl Form for CellLight {
    const KIND: FormKind = FormKind::new(*b"CELL");

    /// A damaged light costs the light of the cell alone: the cell itself is a form of another domain. A template whose
    /// plugin is not there is none: claim C11. A cell that is not in the world has no light either, for the same reason.
    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        CellForm::from_record(record)?;
        let marks = flags(record.value(DATA)?.as_ref()) & 0xFF;
        let mut light = Self {
            is_room: record.world().is_none(),
            marks: Marks(marks),
            ..Self::default()
        };
        if light.is_room {
            let own = record.value(OWN)?;
            light.own = own.map(|own| RoomLight::of(OWN, &own)).transpose()?;
            let named = |name| -> Result<_, FormError> {
                let named = record.value(name)?;
                Ok(named.and_then(|named| record.form_id(name, &named).ok().flatten()))
            };
            light.template = named(TEMPLATE)?;
            light.image_space = named(IMAGE_SPACE)?;
            let given = flags(record.value(FROM_TEMPLATE)?.as_ref()) & 0x1FF;
            light.marks.0 |= given << FIRST_FROM_TEMPLATE;
        }
        Ok(light)
    }
}

impl CellLight {
    /// The light of the room, when this is what its template says: claims C9 and C11. Nothing for one of which nobody says
    /// anything. Without a light of its own a room has 0 in every value that the template does not give.
    #[must_use]
    pub fn with_template(&self, template: Option<&RoomLight>) -> Option<RoomLight> {
        let given = Marks(self.marks.0 >> FIRST_FROM_TEMPLATE);
        match template {
            Some(template) if given != Marks::default() => {
                let own = self.own.unwrap_or_default();
                Some(own.with_template(template, given))
            }
            _ => self.own,
        }
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<CellLight>();
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_testkit::{CellSpec, Plugins, inner_cells, worldspace};
    use nvsim_world::forms::cell::CellForm;

    use super::*;
    use crate::testing::{Game, bytes, cell, id, light, like, room, template};

    /// A game with these inner cells and this one in a worldspace.
    fn cells(inner: Vec<RecordSpec>, outer: RecordSpec) -> Game {
        let bare = |record| CellSpec::new(record, Vec::new());
        let world = worldspace(
            RecordSpec::new(b"WRLD", 1),
            bare(RecordSpec::new(b"CELL", 2)),
            vec![bare(outer)],
        );
        let templates = GroupSpec::top(b"LGTM").record(template(0x50, &light(100)));
        let file = PluginFile::new()
            .group(templates)
            .group(inner_cells(inner.into_iter().map(bare).collect()))
            .group(world);
        Game::new(&Plugins::from_files(&[("Base.esm", file)]))
    }

    #[test]
    fn a_room_says_its_light_its_template_and_what_it_takes_from_there() {
        let strange = like(room(0x12, &light(2)), 0x50, 0xFFFF_FE01);
        let outside = RecordSpec::new(b"CELL", 0x13).sub(b"DATA", &[0x81]);
        let far = like(cell(0x20, Some([1, 1])), 0x50, 0x1FF).sub(b"XCLL", &bytes(&light(3)));
        let inner = vec![
            room(0x10, &light(1)),
            cell(0x11, None),
            strange,
            like(outside, 0, 3),
        ];
        let game = cells(inner, far);
        assert_eq!(game.told(), [""; 0]);
        let said = |local| *game.table.get::<CellLight>(id(0, local)).unwrap();
        let own = Some(light(1));
        let is_room = true;
        let bare = CellLight {
            is_room,
            marks: Marks(1),
            ..CellLight::default()
        };
        assert_eq!(said(0x10), CellLight { own, ..bare });
        assert_eq!(said(0x11), bare);
        // Bits that nobody knows are no marks.
        let strange = CellLight {
            own: Some(light(2)),
            template: Some(id(0, 0x50)),
            marks: Marks(0x101),
            ..bare
        };
        assert_eq!(said(0x12), strange);
        let outside = said(0x13);
        assert!(outside.marks.has(LIKE_OUTSIDE) && outside.template.is_none());
        assert_eq!(outside.marks, Marks(0x381));
        // The light of a cell outside is that of its weather.
        assert_eq!(said(0x20), CellLight::default());
    }

    #[test]
    fn a_room_has_its_own_values_and_those_that_its_template_gives() {
        let own = Some(light(1));
        let marks = Marks(0x101);
        let room = CellLight {
            own,
            marks,
            ..CellLight::default()
        };
        let of = light(100);
        let ambient = of.ambient;
        let both = RoomLight {
            ambient,
            ..light(1)
        };
        assert_eq!(room.with_template(Some(&of)), Some(both));
        // The template is not there, or it could not be read.
        assert_eq!(room.with_template(None), own);
        let dark = CellLight { own: None, ..room };
        let given = RoomLight {
            ambient,
            ..RoomLight::default()
        };
        assert_eq!(dark.with_template(Some(&of)), Some(given));
        assert_eq!(dark.with_template(None), None);
        // A template that gives nothing is as good as none.
        assert_eq!(CellLight::default().with_template(Some(&of)), None);
    }

    #[test]
    fn a_short_light_does_not_say_its_last_values() {
        let whole = bytes(&light(1));
        let of = |local, length: usize| cell(local, None).sub(b"XCLL", &whole[..length]);
        let nowhere = of(0x13, 40).sub(b"XCLC", &[0]);
        let game = cells(
            vec![of(0x10, 28), of(0x11, 32), of(0x12, 27), nowhere],
            cell(3, None),
        );
        let own = |local| {
            let light = game.table.get::<CellLight>(id(0, local));
            light.map(|light| light.own.unwrap())
        };
        let bare = RoomLight {
            directional_fade: None,
            clip_distance: None,
            fog_power: None,
            ..light(1)
        };
        assert_eq!(own(0x10), Some(bare));
        let directional_fade = light(1).directional_fade;
        let faded = RoomLight {
            directional_fade,
            ..bare
        };
        assert_eq!(own(0x11), Some(faded));
        // One byte less is no light, and the report names the cell.
        assert_eq!(own(0x12), None);
        assert!(game.table.get::<CellForm>(id(0, 0x12)).is_some());
        let told = game.told();
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(
            told[0].starts_with(
                "Base.esm: CELL Base.esm:000012 is left out in part: XCLL does not fit its layout"
            ),
            "{told:?}"
        );
        // A cell that is not in the world has no light either.
        assert_eq!(own(0x13), None);
        assert!(told[1].starts_with("Base.esm: CELL Base.esm:000013 is left out: "));
    }
}
