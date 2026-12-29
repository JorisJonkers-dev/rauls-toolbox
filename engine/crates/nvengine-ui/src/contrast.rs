// SPDX-License-Identifier: GPL-3.0-only

//! Whether a text can be read on what is behind it.
//!
//! The measure is the contrast of the Web Content Accessibility Guidelines 2.2 of the W3C: how light a colour is, and 4.5 to 1
//! as the least for a text of any size `[documented]` (success criterion 1.4.3, and its definitions of the contrast ratio and of
//! the relative luminance).

use crate::arrange::Paint;
use crate::looks::REST;
use crate::theme::Colour;

/// The least contrast with which a text is easy to read.
pub const READABLE: f32 = 4.5;
/// What the measure adds to both sides, for the light that a screen has where it is black.
const OF_THE_SCREEN: f32 = 0.05;
/// So much of a ground with soft edges is there at the ends of its place. In the middle it is all.
pub const EVEN: f32 = 0.995;
/// So much light goes through the darkest ground. A colour that needs a darker one is drawn lighter.
const LEAST: f32 = 0.01;

/// How light a colour is, from 0 for black to 1 for white.
#[must_use]
pub fn light(Colour([red, green, blue, _]): Colour) -> f32 {
    let of = |number: u8| {
        let share = f32::from(number) / 255.0;
        if share <= 0.04045 {
            share / 12.92
        } else {
            ((share + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * of(red) + 0.7152 * of(green) + 0.0722 * of(blue)
}

/// The contrast between two of these, whichever is the lighter one.
#[must_use]
pub fn between(one: f32, other: f32) -> f32 {
    (one.max(other) + OF_THE_SCREEN) / (one.min(other) + OF_THE_SCREEN)
}

/// How much of white may be seen behind a text that is so light, so that it has [`READABLE`] on it.
#[must_use]
pub fn behind(text: f32) -> f32 {
    ((text + OF_THE_SCREEN) / READABLE - OF_THE_SCREEN).max(LEAST)
}

/// Whether a text of this lightness is read on the darkest ground there is, over white. A colour whose letters cannot
/// reach it is left out, and the one of the look stands in.
#[must_use]
pub fn on_the_darkest(text: f32) -> bool {
    between(text, LEAST) >= READABLE
}

/// A dark ground on which a text of a colour can be read, whatever is behind that ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ground {
    /// How solid it is, from 0 to 255.
    pub solid: u8,
    /// How bright a text on it is at least, in percent of its colour.
    pub least: u8,
}

impl Ground {
    /// The one for a colour. It lets through as much of what is behind it as a text of that colour bears that has no focus: over
    /// white, the lightest there is, that one still has [`READABLE`].
    #[must_use]
    pub fn of(colour: Colour) -> Self {
        let through = behind(light(colour.dimmed(REST)));
        let solid = 255.0 * (1.0 - through) / EVEN;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 255"
        )]
        let solid = solid.ceil().clamp(0.0, 255.0) as u8;
        let behind = Self { solid, least: 100 }.over_white();
        let is_read = |percent: &u8| between(light(colour.dimmed(*percent)), behind) >= READABLE;
        Self {
            solid,
            least: (REST..100).find(is_read).unwrap_or(100),
        }
    }

    /// How light it is over white, at the ends of its place.
    #[must_use]
    pub fn over_white(self) -> f32 {
        1.0 - EVEN * f32::from(self.solid) / 255.0
    }

    /// The same paint for a text on it, no dimmer than one can read. A file makes a text dim by letting through what is behind
    /// it, and on a dark ground that is the same as less light.
    #[must_use]
    pub fn readable(self, paint: Paint) -> Paint {
        let light = u16::from(paint.light) * u16::from(paint.solid) / 255;
        Paint {
            light: u8::try_from(light).unwrap_or(100).max(self.least),
            solid: u8::MAX,
            ..paint
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrange::Tint;
    use crate::looks::{DisplayColour, GameLook};
    use nvplay_contract::game::Game;

    #[test]
    fn the_measure_has_the_numbers_of_its_definition() {
        let [black, white, grey] = [0x00_00_00, 0xFF_FF_FF, 0x76_76_76].map(Colour::solid);
        assert!((between(light(black), light(white)) - 21.0).abs() < 0.001);
        // The lightest grey that has 4.5 to 1 on white.
        let of_grey = between(light(grey), light(white));
        assert!((4.5..4.6).contains(&of_grey), "{of_grey}");
    }

    #[test]
    fn a_text_of_every_colour_of_the_menus_is_read_on_its_ground_over_white() {
        let looks = [Game::NewVegas, Game::Fallout3].map(GameLook::from);
        for look in looks {
            for clear in [false, true] {
                let colour = look.of_files(DisplayColour::OfTheLook, clear, None);
                let colour = colour.colour(Tint::FirstScreen);
                let ground = Ground::of(colour);
                for (light_of_it, solid) in [(100, 255), (100, 60), (REST, 255), (20, 255)] {
                    let paint = Paint {
                        solid,
                        ..Paint::new(Tint::FirstScreen, light_of_it)
                    };
                    let paint = ground.readable(paint);
                    let text = light(colour.dimmed(paint.light));
                    let contrast = between(text, ground.over_white());
                    assert!(contrast >= READABLE, "{look:?}: {contrast} with {ground:?}");
                    assert_eq!(paint.solid, u8::MAX);
                }
                // What is behind it is still seen, and a text without the focus is still less bright.
                assert!(ground.solid < 255 && ground.least < 100, "{ground:?}");
            }
        }
    }

    #[test]
    fn a_dark_colour_is_drawn_lighter_and_its_ground_is_not_black() {
        let red = Colour::solid(0xFF_43_2A);
        let ground = Ground::of(red);
        assert!(ground.least > REST && ground.solid < 255, "{ground:?}");
        let text = light(red.dimmed(ground.least));
        assert!(between(text, ground.over_white()) >= READABLE);
    }
}
