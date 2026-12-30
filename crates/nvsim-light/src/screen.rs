// SPDX-License-Identifier: GPL-3.0-only

//! The look of a screen: what is done to the whole picture in a place.
//!
//! An [`ImageSpace`] says it for a place, and an [`ImageSpaceModifier`] changes it: a weather names one for each time of the
//! day. [`look_in`] puts the two together. What the numbers do to a picture is for whoever draws. The claims are those of
//! `specs/weather/image-spaces.md`.

#[cfg(test)]
mod tests;

use nvdata_resolve::FormId;
use nvsim_core::Forms;
use nvsim_world::Space;

use crate::forms::cell::CellLight;
use crate::forms::image_space::ImageSpace;
use crate::forms::image_space_modifier::ImageSpaceModifier;
use crate::forms::world_screen::WorldScreen;

/// The numbers of a look that are read. A record has some more: for grass, trees, skin, a blow and the sight at night.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Number {
    /// How fast the eye gets used to the light.
    EyeSpeed,
    /// The brightness that the eye makes of a picture.
    EyeGoal,
    /// The brightest to which the eye gets used.
    EyeMost,
    /// How wide bright spots glow.
    GlowRadius,
    /// How bright that glow is.
    GlowStrength,
    /// From which brightness on a spot glows.
    GlowFrom,
    /// By what the light of the sun and of the moon is multiplied.
    Sun,
    /// How strong the colours are.
    Saturation,
    /// The brightness that the contrast leaves as it is.
    ContrastMiddle,
    /// How far bright and dark are apart.
    Contrast,
    /// By what the picture is multiplied.
    Brightness,
}

impl Number {
    /// Every one of them, each at its place in [`Look::numbers`].
    pub const ALL: [Self; 11] = [
        Self::EyeSpeed,
        Self::EyeGoal,
        Self::EyeMost,
        Self::GlowRadius,
        Self::GlowStrength,
        Self::GlowFrom,
        Self::Sun,
        Self::Saturation,
        Self::ContrastMiddle,
        Self::Contrast,
        Self::Brightness,
    ];
}

/// How many numbers a look has.
pub const NUMBERS: usize = Number::ALL.len();

/// A colour with its share.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Cover {
    /// Red, green and blue as the numbers of a screen, with 1 for the byte 255.
    pub colour: [f32; 3],
    /// From 0, which is nothing, to 1.
    pub share: f32,
}

impl Cover {
    /// The colours by how much each of them counts, with this share.
    fn mixed(parts: impl Iterator<Item = (Self, f32)> + Clone, share: f32) -> Self {
        let whole: f32 = parts.clone().map(|(one, part)| one.share * part).sum();
        if whole <= 0.0 {
            return Self::default();
        }
        let mut colour = [0.0; 3];
        for (one, part) in parts {
            for (sum, number) in colour.iter_mut().zip(one.colour) {
                *sum += number * one.share * part / whole;
            }
        }
        Self { colour, share }
    }

    /// The colours of several at once: claim C9.
    fn of_all(parts: impl Iterator<Item = Self> + Clone) -> Self {
        let most = parts
            .clone()
            .fold(0.0, |most: f32, one| most.max(one.share));
        Self::mixed(parts.map(|one| (one, 1.0)), most)
    }
}

/// The look of a screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// By [`Number`].
    pub numbers: [f32; NUMBERS],
    /// The colour that a grey picture gets.
    pub tint: Cover,
    /// A colour that lies on the picture.
    pub fade: Cover,
}

impl Look {
    /// This number of it.
    #[must_use]
    pub const fn number(&self, number: Number) -> f32 {
        self.numbers[number as usize]
    }

    /// The same with these changes at once: claims C6 and C9. A tint of a change takes the place of the one before.
    #[must_use]
    pub fn changed(&self, changes: &[Change]) -> Self {
        let mut look = *self;
        for change in changes {
            for (number, (times, plus)) in look.numbers.iter_mut().zip(change.numbers) {
                *number = *number * times + plus;
            }
        }
        let tint = Cover::of_all(changes.iter().map(|one| one.tint));
        if tint.share > 0.0 {
            look.tint = tint;
        }
        let fade = Cover::of_all(changes.iter().map(|one| one.fade));
        if fade.share > 0.0 {
            look.fade = fade;
        }
        look
    }

    /// What lies between several looks, each with its share. Together the shares are 1.
    fn between(parts: &[(Self, f32)]) -> Self {
        let mut numbers = [0.0; NUMBERS];
        for (look, part) in parts {
            for (sum, number) in numbers.iter_mut().zip(look.numbers) {
                *sum += number * part;
            }
        }
        let cover = |of: fn(&Self) -> Cover| {
            let parts = parts.iter().map(|(look, part)| (of(look), *part));
            let share = parts.clone().map(|(one, part)| one.share * part).sum();
            Cover::mixed(parts, share)
        };
        Self {
            numbers,
            tint: cover(|look| look.tint),
            fade: cover(|look| look.fade),
        }
    }
}

/// What a modifier does to a look at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Change {
    /// By what each [`Number`] is multiplied, and what is added to it then.
    pub numbers: [(f32, f32); NUMBERS],
    /// The tint that it brings.
    pub tint: Cover,
    /// The colour that it lays on the picture.
    pub fade: Cover,
}

impl Change {
    /// The one that changes nothing.
    pub const NONE: Self = Self {
        numbers: [(1.0, 0.0); NUMBERS],
        tint: Cover {
            colour: [0.0; 3],
            share: 0.0,
        },
        fade: Cover {
            colour: [0.0; 3],
            share: 0.0,
        },
    };
}

/// The look of the screen in this space, or nothing when it names none that is there.
///
/// `of_the_weather` are the modifiers of the weather for the times of the day around now, each with its share. Together the
/// shares are 1. A time without a modifier has the look of the place.
#[must_use]
pub fn look_in(
    forms: Forms<'_>,
    space: Space,
    of_the_weather: &[(Option<FormId>, f32)],
) -> Option<Look> {
    let named = match space {
        Space::Inside(cell) => forms.get::<CellLight>(cell)?.image_space,
        Space::World(world) => WorldScreen::image_space(forms, world),
    };
    let own = forms.get::<ImageSpace>(named?)?.0;
    if of_the_weather.is_empty() {
        return Some(own);
    }
    let parts = of_the_weather.iter().map(|(modifier, part)| {
        let modifier = modifier.and_then(|id| forms.get::<ImageSpaceModifier>(id));
        let change = modifier.map_or(Change::NONE, |modifier| modifier.at(0.0));
        (own.changed(&[change]), *part)
    });
    Some(Look::between(&parts.collect::<Vec<_>>()))
}
