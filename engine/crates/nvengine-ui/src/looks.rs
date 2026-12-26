// SPDX-License-Identifier: GPL-3.0-only

//! The looks of the menus: that of each of the two games, and a plain one.
//!
//! All that depends on the game in a menu is here, and the other files ask this one. It is not in the table of
//! `nvplay-contract`, because a look is a choice of the player in either game and is only named after one.
//!
//! Every number here is a choice of this project and none is from a file of a game. What is known in public is that the
//! interface has five colours (`[documented]`, claim C30 of `specs/menus/menu-files.md`), and that a loading text of New
//! Vegas is 255, 180, 53 in an example of the GECK wiki (`[documented]`, "Colours and letters" in
//! `docs/design/menus-like-the-original.md`). That New Vegas is amber all over and Fallout 3 green is a `[hypothesis]`
//! until request `menu-default-colours` is answered. With the files of a player the colours come from them.

use nvplay_contract::game::Game;

use crate::arrange::{Font, Tint};
use crate::model::MenuId;
use crate::screens::{pause, settings, start};
use crate::theme::{Colour, Palette, Theme};

/// The game that counts as long as nobody says which one is played, as in a launch plan that does not say it.
pub const UNSAID: Game = Game::NewVegas;

/// The role of the picture behind the first screen of New Vegas. What draws knows which picture has a role.
pub const PICTURE_OF_NEW_VEGAS: &str = "first screen new-vegas";
/// The roles of those of Fallout 3, where one gives way to the next, in this order.
pub const PICTURES_OF_FALLOUT_3: [&str; 4] = [
    "first screen fallout-3 1",
    "first screen fallout-3 2",
    "first screen fallout-3 3",
    "first screen fallout-3 4",
];

/// The options on the page for play of a game, by the settings that they are, in its order. That of New Vegas is
/// `[documented]`, C25 of `specs/menus/start-pause-settings.md`, and so is the difficulty of Fallout 3, C26. That its manual
/// means the three saves with the switches that it does not name is a `[hypothesis]`.
#[must_use]
pub const fn page_for_play(game: Game) -> &'static [&'static str] {
    match game {
        Game::NewVegas => &[
            "game.kill-camera",
            "game.needs",
            "game.difficulty",
            "save.on-rest",
            "save.on-wait",
            "save.on-travel",
            "game.aim-along-sights",
        ],
        Game::Fallout3 => &[
            "game.difficulty",
            "save.on-rest",
            "save.on-wait",
            "save.on-travel",
        ],
    }
}

/// The files under `src/bindings/` of a game, by the menu.
macro_rules! files {
    ($game:literal) => {
        [
            (
                start::id(),
                include_str!(concat!("bindings/", $game, "/start.toml")),
            ),
            (
                pause::id(),
                include_str!(concat!("bindings/", $game, "/pause.toml")),
            ),
            (
                settings::id(),
                include_str!(concat!("bindings/", $game, "/settings.toml")),
            ),
        ]
    };
}

/// Which part of a menu is which tile of a menu file of this game, as the text of our file about it.
pub(crate) fn binding_files(game: Game) -> [(MenuId, &'static str); 3] {
    match game {
        Game::NewVegas => files!("new-vegas"),
        Game::Fallout3 => files!("fallout-3"),
    }
}

/// How the menus look that this engine draws itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GameLook {
    /// As in Fallout: New Vegas.
    NewVegas,
    /// As in Fallout 3.
    Fallout3,
    /// A dark card in the middle of the screen.
    #[default]
    Plain,
}

impl From<Game> for GameLook {
    fn from(game: Game) -> Self {
        match game {
            Game::NewVegas => Self::NewVegas,
            Game::Fallout3 => Self::Fallout3,
        }
    }
}

/// The colour of the display and of the menus, as the player chose it. The original has a few fixed ones:
/// `[hypothesis]`, claim C32 of `specs/menus/start-pause-settings.md`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DisplayColour {
    /// The one of the look.
    #[default]
    OfTheLook,
    /// Like the light of an old lamp.
    Amber,
    /// Like the letters of an old screen.
    Green,
    /// Light blue.
    Blue,
    /// White.
    White,
}

impl DisplayColour {
    const fn colour(self) -> Colour {
        match self {
            Self::OfTheLook | Self::Amber => Colour::solid(0xFF_B4_35),
            Self::Green => Colour::solid(0x5C_F2_8E),
            Self::Blue => Colour::solid(0x7F_CB_FF),
            Self::White => Colour::solid(0xF4_F4_EC),
        }
    }
}

/// How bright a line is that can be used and has no focus, in percent of its tint. The one with the focus is at the full one
/// and more, and nothing else marks it: `[hypothesis]`, claim C7 of `specs/menus/start-pause-settings.md`.
pub const REST: u8 = 74;

/// The sizes of the look of a game, and everything in it that has no colour.
const BARE: Theme = Theme {
    title: 46.0,
    heading: 25.0,
    plain: 26.0,
    quiet: 21.0,
    gap: 8.0,
    row: 38.0,
    round: 0.0,
    narrow: 560.0,
    wide: 1100.0,
    high: 760.0,
    levels: [84, 62],
    bare: true,
    framed: false,
    font: Font::Display,
    title_font: Font::Heading,
    ..Theme::CALM
};

impl GameLook {
    /// Every look, with its word in a setting.
    pub const ALL: [(&'static str, Self); 3] = [
        ("new-vegas", Self::NewVegas),
        ("fallout-3", Self::Fallout3),
        ("plain", Self::Plain),
    ];

    /// The colour of the look, as long as the player chose none. The plain one has several, and counts here as that of New
    /// Vegas.
    #[must_use]
    pub const fn colour(self) -> DisplayColour {
        match self {
            Self::NewVegas | Self::Plain => DisplayColour::Amber,
            Self::Fallout3 => DisplayColour::Green,
        }
    }

    /// The roles of the pictures behind the first screen. When there are several, one gives way to the next: `[hypothesis]`, C8
    /// of `specs/menus/start-pause-settings.md`.
    #[must_use]
    pub const fn first_screen(self) -> &'static [&'static str] {
        match self {
            Self::NewVegas | Self::Plain => &[PICTURE_OF_NEW_VEGAS],
            Self::Fallout3 => &PICTURES_OF_FALLOUT_3,
        }
    }

    /// How everything looks. With `clear` the letters are white on black, and the part with the focus has a frame.
    #[must_use]
    pub fn theme(self, colour: DisplayColour, clear: bool) -> Theme {
        let colour = match colour {
            DisplayColour::OfTheLook => self.colour(),
            chosen => chosen,
        };
        self.theme_in(Palette::of_one(colour.colour()), clear)
    }

    /// The same in these colours, such as those that the player chose in the original game.
    #[must_use]
    pub fn theme_in(self, palette: Palette, clear: bool) -> Theme {
        if self == Self::Plain {
            return if clear { Theme::CLEAR } else { Theme::CALM };
        }
        let palette = if clear {
            Palette::of_one(Colour::solid(0xFF_FF_FF))
        } else {
            palette
        };
        let main = palette.colour(Tint::Main);
        let veil = if clear { 225 } else { 190 };
        let black = Colour::solid(0x00_00_00);
        Theme {
            look: self,
            veil: black.at(veil),
            ground: main.dimmed(if clear { 0 } else { 6 }),
            part: main.dimmed(14),
            focus: main.dimmed(26),
            accent: main,
            letters: main.dimmed(if clear { 100 } else { REST + 8 }),
            quiet_letters: main.dimmed(if clear { 85 } else { 62 }),
            faint: main.dimmed(if clear { 62 } else { 46 }),
            bright: main.lighter(Theme::BRIGHTER),
            warning: Colour::solid(0xFF_9B_7A),
            palette,
            levels: if clear { [92, 78] } else { BARE.levels },
            framed: clear,
            ..BARE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far apart two colours are for the eye, from 1 to 21, by the formula of the WCAG 2.
    fn apart(one: Colour, other: Colour) -> f32 {
        let light = |Colour([red, green, blue, _]): Colour| {
            let part = |part: u8| {
                let part = f32::from(part) / 255.0;
                if part <= 0.040_45 {
                    part / 12.92
                } else {
                    ((part + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * part(red) + 0.7152 * part(green) + 0.0722 * part(blue)
        };
        let (one, other) = (light(one), light(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    const COLOURS: [DisplayColour; 5] = [
        DisplayColour::OfTheLook,
        DisplayColour::Amber,
        DisplayColour::Green,
        DisplayColour::Blue,
        DisplayColour::White,
    ];

    #[test]
    fn letters_can_be_read_in_every_look_and_colour() {
        for look in [GameLook::NewVegas, GameLook::Fallout3, GameLook::Plain] {
            for (colour, clear) in COLOURS
                .into_iter()
                .flat_map(|one| [(one, false), (one, true)])
            {
                let theme = look.theme(colour, clear);
                let here = format!("{look:?} {colour:?} {clear}");
                let letters = apart(theme.letters, theme.ground);
                assert!(
                    letters >= if clear { 12.0 } else { 7.0 },
                    "{here}: {letters}"
                );
                let faint = apart(theme.faint, theme.ground);
                assert!(faint >= if clear { 6.0 } else { 2.5 }, "{here}: {faint}");
                assert!(apart(theme.warning, theme.ground) >= 7.0, "{here}");
            }
        }
    }

    #[test]
    fn the_line_with_the_focus_is_brighter_than_the_others() {
        for look in [GameLook::NewVegas, GameLook::Fallout3] {
            for colour in COLOURS {
                let theme = look.theme(colour, false);
                let black = Colour::solid(0x00_00_00);
                let all = [
                    theme.bright,
                    theme.letters,
                    theme.quiet_letters,
                    theme.faint,
                ];
                let light = all.map(|letters| apart(letters, black));
                assert!(
                    light.is_sorted_by(|one, next| *one > 1.2 * next),
                    "{colour:?}: {light:?}"
                );
                assert!(!theme.framed);
            }
        }
    }

    #[test]
    fn clear_colours_are_white_on_black_with_a_frame_whatever_was_chosen() {
        let white = Colour::solid(0xFF_FF_FF);
        for look in [GameLook::NewVegas, GameLook::Fallout3] {
            for colour in COLOURS {
                let theme = look.theme(colour, true);
                assert_eq!(theme.palette, Palette::of_one(white));
                assert_eq!(theme.ground, Colour::solid(0x00_00_00));
                assert!(theme.framed);
            }
        }
    }

    #[test]
    fn the_colour_of_the_player_counts_in_both_looks() {
        let main = |look: GameLook, colour| look.theme(colour, false).palette.main;
        assert_ne!(
            main(GameLook::NewVegas, DisplayColour::OfTheLook),
            main(GameLook::Fallout3, DisplayColour::OfTheLook)
        );
        for colour in &COLOURS[1..] {
            let [one, other] =
                [GameLook::NewVegas, GameLook::Fallout3].map(|look| main(look, *colour));
            assert_eq!(one, other);
        }
    }
}
