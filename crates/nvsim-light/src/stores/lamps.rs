// SPDX-License-Identifier: GPL-3.0-only

//! Every lamp as it is now, and how far each one that hangs somewhere shines.
//!
//! Which of them are switched on is not here: a lamp is a placed reference, and
//! [`nvsim_world::stores::disabled`] knows that of every one.

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, Refusal, Start, Store, StoreKey};
use nvsim_world::forms::reference::find;

use super::rooms::{keep, refused};
use crate::changed::finite;
use crate::forms::placed::OwnLight;
use crate::{Changed, Lamp, LampValue};

/// What play has set of a lamp, for every place where it hangs.
pub const LAMPS: StoreKey<Changed<LampValue>> = StoreKey::new("light.lamps");

/// The radius of a reference that play has given one, in game units. It is the whole radius: claim C32.
pub const RADII: StoreKey<f32> = StoreKey::new("light.radii");

/// Adds the stores of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(LAMPS, []);
    start.store(RADII, []);
}

/// What the plugins and play together say of lamps.
#[derive(Debug, Clone, Copy)]
pub struct Lamps<'a> {
    forms: Forms<'a>,
    changed: &'a Store<Changed<LampValue>>,
    radii: &'a Store<f32>,
}

impl<'a> Lamps<'a> {
    /// The lamps of this tick. A system states what [`Lamps::access`] adds.
    #[must_use]
    pub fn of<E>(change: &'a Change<'_, E>) -> Self {
        Self {
            forms: change.forms(),
            changed: change.read(LAMPS),
            radii: change.read(RADII),
        }
    }

    /// Adds the stores that [`Lamps::of`] reads.
    #[must_use]
    pub fn access(access: Access) -> Access {
        access.reads(LAMPS).reads(RADII)
    }

    /// A lamp. Nothing when there is no object with this id that shines, or when its record is damaged.
    #[must_use]
    pub fn lamp(self, lamp: FormId) -> Option<Lamp> {
        let mut now = *self.forms.get::<Lamp>(lamp)?;
        if let Some(changed) = self.changed.get(lamp) {
            now.marks = changed.marks(now.marks);
            for (which, to) in changed.values() {
                now.set(which, to);
            }
        }
        Some(now)
    }

    /// The lamp that hangs here, with the radius that it has in this place: that of the lamp and what the reference adds to it,
    /// or what play has set. That is claim C21. Nothing for a reference to anything else.
    #[must_use]
    pub fn hanging(self, reference: FormId) -> Option<Lamp> {
        let lamp = self.lamp(find(self.forms, reference)?.base)?;
        let radius = self
            .set_radius(reference)
            .unwrap_or_else(|| from_zero(lamp.radius + self.wider(reference).unwrap_or(0.0)));
        Some(Lamp { radius, ..lamp })
    }

    /// The radius of a reference: the whole one of a lamp, and else the number of the reference alone. Nothing for one that has
    /// neither: claim C32.
    #[must_use]
    pub fn radius(self, reference: FormId) -> Option<f32> {
        let of_lamp = || self.hanging(reference).map(|lamp| lamp.radius);
        self.set_radius(reference)
            .or_else(of_lamp)
            .or_else(|| self.wider(reference))
    }

    fn set_radius(self, reference: FormId) -> Option<f32> {
        self.radii.get(reference).copied()
    }

    fn wider(self, reference: FormId) -> Option<f32> {
        self.forms.get::<OwnLight>(reference)?.wider()
    }
}

/// Whether there is a lamp with this id that could be read.
pub(crate) fn is_lamp(forms: Forms<'_>, lamp: FormId) -> bool {
    forms.get::<Lamp>(lamp).is_some()
}

/// Sets one number of a lamp, for every place where it hangs.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such lamp, or when the number is not finite. Nothing
/// is changed then.
pub fn set_lamp_value<E>(
    change: &mut Change<'_, E>,
    lamp: FormId,
    which: LampValue,
    to: f32,
) -> Result<(), Refusal> {
    need_lamp(change.forms(), lamp)?;
    let to = finite(to)?;
    keep(change, LAMPS, lamp, |changed| changed.with(which, to));
    Ok(())
}

/// Sets a mark of a lamp or takes it away, for every place where it hangs.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such lamp, or when there is no mark with this number:
/// they go from 0 to 31. Nothing is changed then.
pub fn set_lamp_mark<E>(
    change: &mut Change<'_, E>,
    lamp: FormId,
    mark: u8,
    on: bool,
) -> Result<(), Refusal> {
    need_lamp(change.forms(), lamp)?;
    if u32::from(mark) >= u32::BITS {
        return refused(format!("a lamp has no mark {mark}"));
    }
    keep(change, LAMPS, lamp, |changed| changed.with_mark(mark, on));
    Ok(())
}

/// Gives a reference this radius, whatever its lamp has: claims C20 and C32. One below 0 is 0.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] with the reason when there is no such reference, or when the number is not finite.
/// Nothing is changed then.
pub fn set_radius<E>(
    change: &mut Change<'_, E>,
    reference: FormId,
    to: f32,
) -> Result<(), Refusal> {
    if find(change.forms(), reference).is_none() {
        return refused(format!("there is no reference with the id {reference}"));
    }
    let to = from_zero(finite(to)?);
    if change.read(RADII).get(reference) != Some(&to) {
        change.write(RADII).insert(reference, to);
    }
    Ok(())
}

/// This number, or 0 for one below it. Not `max`, which can give either of the two zeros, so that two machines could differ.
fn from_zero(number: f32) -> f32 {
    if number > 0.0 { number } else { 0.0 }
}

fn need_lamp(forms: Forms<'_>, lamp: FormId) -> Result<(), Refusal> {
    if is_lamp(forms, lamp) {
        return Ok(());
    }
    refused(format!("there is no lamp with the id {lamp}"))
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::Plugins;

    use super::*;
    use crate::testing::{Acts, Game, at, id, lamp, placed, shines};
    use crate::{LampMark, Marks, Part};

    const LAMP: u32 = 0x40;
    const HERE: u32 = 0x10;
    const THERE: u32 = 0x11;
    const STONE: u32 = 0x12;

    fn of(local: u32) -> FormId {
        id(0, local)
    }

    /// One lamp that hangs in two places and goes less far in the second one, and a stone.
    fn game() -> Game {
        let hangs = |local, base| placed(local, base, [0.0; 3]);
        let records = [
            lamp(LAMP, &shines(512.0)),
            hangs(HERE, LAMP),
            hangs(THERE, LAMP).sub(b"XRDS", &(-48.5_f32).to_le_bytes()),
            hangs(STONE, 0x7),
        ];
        Game::new(&Plugins::new(&[("Base.esm", &[], &records)]))
    }

    #[test]
    fn a_lamp_shines_as_its_plugin_and_play_say_wherever_it_hangs() {
        let game = game();
        assert_eq!(game.told(), [""; 0]);
        at(&mut game.stores(), 1, |change| {
            let nearer = shines(463.5);
            let hanging = |change: &Acts<'_>, local| Lamps::of(change).hanging(of(local));
            assert_eq!(hanging(change, HERE), Some(shines(512.0)));
            assert_eq!(hanging(change, THERE), Some(nearer));
            assert_eq!(hanging(change, STONE), None);

            set_lamp_value(change, of(LAMP), LampValue::Radius, 100.5).unwrap();
            set_lamp_value(change, of(LAMP), LampValue::Colour(Part::Blue), 0.0).unwrap();
            set_lamp_mark(change, of(LAMP), 5, true).unwrap();
            set_lamp_mark(change, of(LAMP), 0, false).unwrap();
            let now = Lamp {
                colour: [250, 200, 0],
                marks: Marks(0x20),
                ..shines(100.0)
            };
            assert!(LampMark::OffAtStart.is_in(now.marks));
            assert_eq!(Lamps::of(change).lamp(of(LAMP)), Some(now));
            assert_eq!(hanging(change, HERE), Some(now));
            let radius = 51.5;
            assert_eq!(hanging(change, THERE), Some(Lamp { radius, ..now }));
            // Less than nothing is nothing.
            set_lamp_value(change, of(LAMP), LampValue::Radius, 48.0).unwrap();
            let radius = 0.0;
            assert_eq!(hanging(change, THERE), Some(Lamp { radius, ..now }));
        });
    }

    #[test]
    fn a_reference_has_the_radius_that_play_gave_it_or_its_plugin_or_its_lamp() {
        let game = game();
        at(&mut game.stores(), 1, |change| {
            let radius = |change: &Acts<'_>| {
                [HERE, THERE, STONE].map(|local| Lamps::of(change).radius(of(local)))
            };
            assert_eq!(radius(change), [Some(512.0), Some(463.5), None]);
            for (local, to) in [(HERE, 7.5), (THERE, -1.0), (STONE, 3.0)] {
                set_radius(change, of(local), to).unwrap();
            }
            assert_eq!(radius(change), [7.5, 0.0, 3.0].map(Some));
            // There is one zero.
            set_radius(change, of(HERE), -0.0).unwrap();
            let zero = change.read(RADII).get(of(HERE)).copied();
            assert_eq!(zero.map(f32::to_bits), Some(0));
            // It says nothing of whether the stone shines.
            assert_eq!(Lamps::of(change).hanging(of(STONE)), None);
        });
    }

    #[test]
    fn what_is_not_there_is_refused_and_nothing_is_changed() {
        let game = game();
        let mut stores = game.stores();
        let told = at(&mut stores, 1, |change| {
            [
                set_lamp_value(change, of(HERE), LampValue::Fade, 1.0),
                set_lamp_value(change, of(LAMP), LampValue::Fade, f32::NAN),
                set_lamp_mark(change, of(HERE), 1, true),
                set_lamp_mark(change, of(LAMP), 32, true),
                set_radius(change, of(LAMP), 1.0),
                set_radius(change, of(HERE), f32::INFINITY),
            ]
            .map(|done| done.unwrap_err().to_string())
        });
        let no_lamp = format!("there is no lamp with the id {}", of(HERE));
        let expected = [
            no_lamp.clone(),
            "NaN is no number of a light".to_owned(),
            no_lamp,
            "a lamp has no mark 32".to_owned(),
            format!("there is no reference with the id {}", of(LAMP)),
            "inf is no number of a light".to_owned(),
        ];
        assert_eq!(told, expected);
        assert!(stores.get(LAMPS).is_empty() && stores.get(RADII).is_empty());
    }
}
