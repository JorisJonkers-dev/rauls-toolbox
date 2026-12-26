// SPDX-License-Identifier: GPL-3.0-only

//! What a lamp is. Many references hang the same one in many places.

use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, HashState, StateHash};

use crate::numbered::{Fields, Numbered, flags, float, hash_colour, part};
use crate::{Marks, Part};

const DATA: [u8; 4] = *b"DATA";
const FADE: [u8; 4] = *b"FNAM";

/// How a lamp shines: claims C12 to C17. How bright it is at a distance and how it flickers is for whoever draws.
///
/// Its time, its value, its weight, its model and its sound are not here. They belong to whoever carries it, draws it and
/// plays it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    /// How far it shines, in game units.
    pub radius: f32,
    /// Its colour: red, green and blue.
    pub colour: [u8; 3],
    /// Its marks, by the numbers of [`LampMark`](crate::LampMark).
    pub marks: Marks,
    /// How its light falls off between the lamp and the radius.
    pub falloff_exponent: f32,
    /// The angle of the cone of a spot.
    pub field_of_view: f32,
    /// What its light is multiplied with.
    pub fade: f32,
}

/// One number of a [`Lamp`]. A script reads and sets each by itself: claim C26.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LampValue {
    /// [`Lamp::radius`].
    Radius,
    /// A part of [`Lamp::colour`].
    Colour(Part),
    /// [`Lamp::falloff_exponent`].
    FalloffExponent,
    /// [`Lamp::field_of_view`].
    FieldOfView,
    /// [`Lamp::fade`].
    Fade,
}

impl Numbered for LampValue {
    const ALL: &'static [Self] = &[
        Self::Radius,
        Self::Colour(Part::Red),
        Self::Colour(Part::Green),
        Self::Colour(Part::Blue),
        Self::FalloffExponent,
        Self::FieldOfView,
        Self::Fade,
    ];
}

impl Lamp {
    /// One of its numbers.
    #[must_use]
    pub fn get(&self, which: LampValue) -> f64 {
        match which {
            LampValue::Radius => self.radius.into(),
            LampValue::Colour(part) => self.colour[part as usize].into(),
            LampValue::FalloffExponent => self.falloff_exponent.into(),
            LampValue::FieldOfView => self.field_of_view.into(),
            LampValue::Fade => self.fade.into(),
        }
    }

    /// Sets one of its numbers. The parts of the colour and the radius are whole numbers from 0 on, so the fraction is
    /// dropped, and what is too small or too large becomes the nearest number that fits: claim C29.
    pub fn set(&mut self, which: LampValue, to: f32) {
        match which {
            // Not `max`, which can give either of the two zeros, so that two machines could differ.
            LampValue::Radius => self.radius = if to > 0.0 { to.trunc() } else { 0.0 },
            LampValue::Colour(at) => self.colour[at as usize] = part(to),
            LampValue::FalloffExponent => self.falloff_exponent = to,
            LampValue::FieldOfView => self.field_of_view = to,
            LampValue::Fade => self.fade = to,
        }
    }
}

impl Form for Lamp {
    const KIND: FormKind = FormKind::new(*b"LIGH");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let data = record.need(DATA)?;
        let fields = Fields {
            subrecord: DATA,
            value: &data,
        };
        let fade = record.value(FADE)?;
        // A float has room for every radius up to 16 million exactly, and no world is that large.
        #[allow(clippy::cast_precision_loss)]
        let radius = fields.whole::<u32>("radius")? as f32;
        Ok(Self {
            radius,
            colour: fields.colour("color")?,
            marks: Marks(flags(data.field("flags"))),
            falloff_exponent: fields.need_float("falloff_exponent")?,
            field_of_view: fields.need_float("fov")?,
            // One that states none is multiplied with nothing: claim C15.
            fade: fade.map_or(Ok(1.0), |fade| float(FADE, &fade))?,
        })
    }
}

impl HashState for Lamp {
    fn hash_state(&self, hash: &mut StateHash) {
        let Self {
            radius,
            colour,
            marks,
            falloff_exponent,
            field_of_view,
            fade,
        } = self;
        hash.put(radius);
        hash_colour(*colour, hash);
        hash.put(marks);
        hash.put(falloff_exponent);
        hash.put(field_of_view);
        hash.put(fade);
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Lamp>();
}

#[cfg(test)]
mod tests {
    use nvdata_records::Game as Layouts;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::Plugins;

    use super::*;
    use crate::testing::{Game, id, lamp, shines};

    #[test]
    fn a_lamp_says_how_it_shines_in_both_games_and_a_damaged_one_is_named() {
        let mut no_fade = lamp(0x41, &shines(64.0));
        no_fade.subs.pop();
        let endless = Lamp {
            falloff_exponent: f32::INFINITY,
            ..shines(9.0)
        };
        let records = [
            lamp(0x40, &shines(512.0)),
            no_fade,
            lamp(0x42, &endless),
            RecordSpec::new(b"LIGH", 0x43).sub(b"DATA", &[0; 31]),
        ];
        for layouts in [Layouts::FalloutNewVegas, Layouts::Fallout3] {
            let game = Game::of(&Plugins::new(&[("Base.esm", &[], &records)]), layouts);
            let said = |local| game.table.get::<Lamp>(id(0, local)).copied();
            assert_eq!(said(0x40), Some(shines(512.0)));
            let fade = 1.0;
            assert_eq!(
                said(0x41),
                Some(Lamp {
                    fade,
                    ..shines(64.0)
                })
            );
            assert_eq!([said(0x42), said(0x43)], [None; 2]);
            let told = game.told();
            assert_eq!(told.len(), 2, "{told:?}");
            let of = |local| format!("Base.esm: LIGH Base.esm:{local} is left out in part: DATA");
            assert_eq!(
                told[0],
                of("000042") + " has inf where a number is",
                "{told:?}"
            );
            assert!(told[1].starts_with(&(of("000043") + " does not fit its layout")));
        }
    }

    #[test]
    fn a_number_that_is_set_is_there_and_no_other_changes() {
        for which in LampValue::ALL {
            let mut lamp = shines(512.0);
            lamp.set(*which, 77.0);
            for other in LampValue::ALL {
                let before = shines(512.0).get(*other);
                let expected = if other == which { 77.0 } else { before };
                assert_eq!(lamp.get(*other).to_bits(), expected.to_bits(), "{which:?}");
            }
        }
        let mut lamp = shines(512.0);
        lamp.set(LampValue::Radius, -3.5);
        assert_eq!(lamp.radius.to_bits(), 0_f32.to_bits());
        lamp.set(LampValue::Radius, -0.0);
        assert_eq!(lamp.radius.to_bits(), 0_f32.to_bits());
        lamp.set(LampValue::Radius, 100.9);
        lamp.set(LampValue::Fade, 2.5);
        assert_eq!([lamp.radius, lamp.fade], [100.0, 2.5]);
    }
}
