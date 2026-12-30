// SPDX-License-Identifier: GPL-3.0-only

//! How the menus look: sizes and colours, the same for the engine and for every mod.

use crate::arrange::{Font, Letters, Paint, Side, Tint};
use crate::looks::GameLook;

/// A colour: red, green, blue and how solid it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Colour(pub [u8; 4]);

impl Colour {
    /// A solid colour from its number, such as `0x0F_14_1A`.
    #[must_use]
    pub const fn solid(number: u32) -> Self {
        let [_, red, green, blue] = number.to_be_bytes();
        Self([red, green, blue, 255])
    }

    /// The same colour, this solid.
    #[must_use]
    pub const fn at(self, solid: u8) -> Self {
        let [red, green, blue, _] = self.0;
        Self([red, green, blue, solid])
    }

    /// The same colour with so many percent of its brightness.
    #[must_use]
    pub fn dimmed(self, percent: u8) -> Self {
        self.towards(0, 100 - percent.min(100))
    }

    /// The same colour, so many percent of the way to white.
    #[must_use]
    pub fn lighter(self, percent: u8) -> Self {
        self.towards(255, percent.min(100))
    }

    fn towards(self, end: u8, percent: u8) -> Self {
        let [red, green, blue, solid] = self.0;
        let part = |from: u8| {
            let (from, end, percent) = (u32::from(from), u32::from(end), u32::from(percent));
            let mixed = (from * (100 - percent) + end * percent + 50) / 100;
            u8::try_from(mixed).expect("it is between two of them")
        };
        Self([part(red), part(green), part(blue), solid])
    }
}

/// The five colours of the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// That of the display while playing, and of most menus.
    pub main: Colour,
    /// The second one of the display.
    pub second: Colour,
    /// That of computers.
    pub computer: Colour,
    /// That of the wrist computer.
    pub wrist: Colour,
    /// That of the first screen and of the pause.
    pub first_screen: Colour,
}

impl Palette {
    /// The same colour for everything.
    #[must_use]
    pub const fn of_one(colour: Colour) -> Self {
        Self {
            main: colour,
            second: colour,
            computer: colour,
            wrist: colour,
            first_screen: colour,
        }
    }

    /// The colour of a tint.
    #[must_use]
    pub const fn colour(&self, tint: Tint) -> Colour {
        match tint {
            Tint::Main => self.main,
            Tint::Second => self.second,
            Tint::Computer => self.computer,
            Tint::Wrist => self.wrist,
            Tint::FirstScreen => self.first_screen,
            Tint::Own(colour) => colour,
        }
    }

    /// The colour of a paint.
    #[must_use]
    pub fn paint(&self, paint: Paint) -> Colour {
        let solid = |colour: Colour| {
            let solid = u16::from(colour.0[3]) * u16::from(paint.solid) / 255;
            u8::try_from(solid).unwrap_or(u8::MAX)
        };
        let colour = self.colour(paint.tint);
        colour.dimmed(paint.light).at(solid(colour))
    }
}

/// The colours of a photograph at the shares [`TONE_AT`] of its light, from black to white.
pub type Tones = [Colour; 5];

/// How light a part of a photograph is that gets each of the [`Tones`]. What is between two of them gets what is between the
/// two colours.
pub const TONE_AT: [f32; 5] = [0.0, 0.30, 0.58, 0.82, 1.0];

/// How the menus look. All sizes are for a screen that is [`Theme::SCREEN`] high, and grow with it.
#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // each is a switch of its own
pub struct Theme {
    /// The look that it is of. The stand-ins of this engine follow it.
    pub look: GameLook,
    /// How large everything is, in percent. The player chooses it.
    pub percent: u16,
    /// The size of the letters in the name of the menu.
    pub title: f32,
    /// The size of the letters in the name of a group.
    pub heading: f32,
    /// The size of most letters.
    pub plain: f32,
    /// The size of the letters beside the point.
    pub quiet: f32,
    /// The room between two parts.
    pub gap: f32,
    /// How high a part is that can be used.
    pub row: f32,
    /// How round the corners are.
    pub round: f32,
    /// How wide a menu is.
    pub narrow: f32,
    /// How wide a menu is that asks for more room.
    pub wide: f32,
    /// How high a menu with pages is.
    pub high: f32,
    /// What lies over the world while a menu is open.
    pub veil: Colour,
    /// Behind a menu.
    pub ground: Colour,
    /// Behind a part that can be used.
    pub part: Colour,
    /// Behind the part that has the focus.
    pub focus: Colour,
    /// The line around the part that has the focus, and what is full, on or chosen.
    pub accent: Colour,
    /// The letters.
    pub letters: Colour,
    /// The letters beside the point, and of what cannot be used.
    pub quiet_letters: Colour,
    /// The letters that say that something is wrong.
    pub warning: Colour,
    /// The letters of the part that has the focus.
    pub bright: Colour,
    /// The letters of what cannot be used now.
    pub faint: Colour,
    /// The colours that an arrangement names.
    pub palette: Palette,
    /// Those that a menu out of a file of the game names: the colours of the game itself, or the one that the player chose.
    pub of_files: Palette,
    /// How bright the letters beside the point are and those of what cannot be used, in percent of the others. It counts
    /// where an arrangement gives a part its letters.
    pub levels: [u8; 2],
    /// Whether a part that can be used is a line of text, and not a box.
    pub bare: bool,
    /// Whether the part that has the focus has a line around it.
    pub framed: bool,
    /// Whether it is the modern look of this project: the entry with the focus is full of `accent`, and everything else is
    /// nearly white on nearly black.
    pub modern: bool,
    /// The letters on something that is full of `accent`.
    pub on_accent: Colour,
    /// The thin line around a box, between what is in it, and around the name of a key.
    pub line: Colour,
    /// What is not full of a line that says how much there is, and a switch that is off.
    pub track: Colour,
    /// The darkest colour, which lies behind everything.
    pub ink: Colour,
    /// The tones of a photograph, from its darkest part to its lightest. Nothing: they are those of the first screen's colour.
    pub tones: Option<Tones>,
    /// Most letters.
    pub font: Font,
    /// Those of names of menus and of groups.
    pub title_font: Font,
    /// Those of entries and of values.
    pub strong: Font,
    /// At which side of its place a line of text stands.
    pub set: Side,
    /// The most lines of the text on a part. With 0 there are as many as it needs.
    pub lines: u16,
    /// Whether nothing on the screen moves by itself.
    pub still: bool,
    /// Whether it is the modern look in the letters, the colour and the lines of the game whose files the player has
    /// ([`Outfit`](crate::Outfit)).
    pub worn: bool,
    /// The letters on something that is full of `accent`.
    pub filled: Font,
    /// How large letters are for their size in the drawings of the menus. A font of a game counts how high a line is, and one
    /// of ours how high its letters are.
    pub letter: f32,
}

impl Theme {
    /// The height of the screen for which the sizes are.
    pub const SCREEN: f32 = 900.0;

    /// The colours that the engine has at first.
    pub const CALM: Self = Self {
        look: GameLook::Plain,
        percent: 100,
        title: 42.0,
        heading: 25.0,
        plain: 23.0,
        quiet: 19.0,
        gap: 10.0,
        row: 54.0,
        round: 10.0,
        narrow: 460.0,
        wide: 1040.0,
        high: 720.0,
        veil: Colour::solid(0x0A_0D_12).at(165),
        ground: Colour::solid(0x17_1C_24).at(245),
        part: Colour::solid(0x27_30_3C),
        focus: Colour::solid(0x2B_41_54),
        accent: Colour::solid(0x7C_C4_E8),
        letters: Colour::solid(0xED_F1_F5),
        quiet_letters: Colour::solid(0xA3_AF_BD),
        warning: Colour::solid(0xF2_A0_8A),
        bright: Colour::solid(0xED_F1_F5),
        faint: Colour::solid(0xA3_AF_BD),
        palette: Palette::of_one(Colour::solid(0xED_F1_F5)),
        of_files: Palette::of_one(Colour::solid(0xED_F1_F5)),
        levels: [70, 70],
        bare: false,
        framed: true,
        modern: false,
        on_accent: Colour::solid(0x17_1C_24),
        line: Colour::solid(0x7C_C4_E8),
        track: Colour::solid(0x27_30_3C),
        ink: Colour::solid(0x0A_0D_12),
        tones: None,
        font: Font::Plain,
        title_font: Font::Plain,
        strong: Font::Plain,
        set: Side::Start,
        lines: 0,
        still: false,
        worn: false,
        filled: Font::Plain,
        letter: 1.0,
    };

    /// Colours that are further apart, for whoever sees the calm ones badly.
    pub const CLEAR: Self = Self {
        veil: Colour::solid(0x00_00_00).at(210),
        ground: Colour::solid(0x00_00_00),
        part: Colour::solid(0x1C_1C_1C),
        focus: Colour::solid(0x00_3A_66),
        accent: Colour::solid(0xFF_D9_4A),
        letters: Colour::solid(0xFF_FF_FF),
        quiet_letters: Colour::solid(0xDA_DA_DA),
        warning: Colour::solid(0xFF_B0_9A),
        bright: Colour::solid(0xFF_FF_FF),
        faint: Colour::solid(0xDA_DA_DA),
        palette: Palette::of_one(Colour::solid(0xFF_FF_FF)),
        of_files: Palette::of_one(Colour::solid(0xFF_FF_FF)),
        levels: [85, 85],
        ..Self::CALM
    };

    /// The same theme for a part that an arrangement gives these letters. How much higher a part is than its letters stays.
    #[must_use]
    pub fn written(self, letters: &Letters) -> Self {
        let paint = letters.paint;
        if self.modern {
            let colour = self.palette.paint(paint);
            // Beside words of the game a name in letters of ours would look like of another menu.
            let strong = match (letters.font, self.strong) {
                (Font::Game(_), Font::Plain | Font::Strong | Font::Display) => letters.font,
                (_, strong) => strong,
            };
            return Self {
                letters: colour,
                bright: if self.worn { self.bright } else { colour },
                plain: letters.size,
                font: letters.font,
                strong,
                set: letters.set,
                lines: letters.lines,
                ..self
            };
        }
        let at = |percent: u8| {
            let light = u16::from(paint.light) * u16::from(percent) / 100;
            let light = u8::try_from(light).unwrap_or(100);
            self.palette.paint(Paint { light, ..paint })
        };
        let [quiet, faint] = self.levels;
        let full = self.palette.paint(Paint {
            light: 100,
            ..paint
        });
        Self {
            letters: at(100),
            quiet_letters: at(quiet),
            faint: at(faint),
            bright: full.lighter(Self::BRIGHTER),
            accent: full,
            row: self.row * letters.size / self.plain,
            plain: letters.size,
            font: letters.font,
            set: letters.set,
            lines: letters.lines,
            ..self
        }
    }

    /// How far the letters with the focus are on the way from their tint to white, in percent.
    pub(crate) const BRIGHTER: u8 = 45;
}

impl Default for Theme {
    fn default() -> Self {
        Self::CALM
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_gets_darker_and_lighter_and_keeps_how_solid_it_is() {
        let colour = Colour([200, 100, 0, 77]);
        assert_eq!(colour.dimmed(100), colour);
        assert_eq!(colour.dimmed(50), Colour([100, 50, 0, 77]));
        assert_eq!(colour.dimmed(0), Colour([0, 0, 0, 77]));
        assert_eq!(colour.lighter(0), colour);
        assert_eq!(colour.lighter(100), Colour([255, 255, 255, 77]));
        // More than all of it is all of it.
        assert_eq!(colour.dimmed(200), colour);
    }

    #[test]
    fn a_tint_is_the_colour_that_was_chosen_for_it() {
        let own = Colour::solid(0x01_02_03);
        let palette = Palette {
            first_screen: Colour::solid(0xFF_80_00),
            ..Palette::of_one(Colour::solid(0x00_FF_00))
        };
        let half = Paint {
            solid: 128,
            ..Paint::new(Tint::FirstScreen, 50)
        };
        assert_eq!(palette.paint(half), Colour([128, 64, 0, 128]));
        assert_eq!(palette.colour(Tint::Wrist), Colour::solid(0x00_FF_00));
        assert_eq!(palette.colour(Tint::Own(own)), own);
    }

    #[test]
    fn letters_of_an_arrangement_are_dark_bright_and_brighter() {
        let palette = Palette::of_one(Colour([200, 100, 0, 255]));
        let theme = Theme {
            palette,
            levels: [80, 40],
            ..Theme::CALM
        };
        let letters = Letters {
            font: Font::Display,
            size: 2.0 * theme.plain,
            paint: Paint::new(Tint::Main, 50),
            set: Side::End,
            lines: 1,
        };
        let written = theme.written(&letters);
        assert_eq!(written.letters, Colour([100, 50, 0, 255]));
        assert_eq!(written.quiet_letters, Colour([80, 40, 0, 255]));
        assert_eq!(written.faint, Colour([40, 20, 0, 255]));
        assert_eq!(written.bright, palette.main.lighter(Theme::BRIGHTER));
        assert!((written.row - 2.0 * theme.row).abs() < 0.01);
        assert_eq!((written.set, written.lines), (Side::End, 1));
    }
}
