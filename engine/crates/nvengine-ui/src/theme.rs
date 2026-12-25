// SPDX-License-Identifier: GPL-3.0-only

//! How the menus look: sizes and colours, the same for the engine and for every mod.

/// A colour: red, green, blue and how solid it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

/// How the menus look. All sizes are for a screen that is [`Theme::SCREEN`] high, and grow with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Theme {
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
}

impl Theme {
    /// The height of the screen for which the sizes are.
    pub const SCREEN: f32 = 900.0;

    /// The colours that the engine has at first.
    pub const CALM: Self = Self {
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
        ..Self::CALM
    };
}

impl Default for Theme {
    fn default() -> Self {
        Self::CALM
    }
}
