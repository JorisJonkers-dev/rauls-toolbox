// SPDX-License-Identifier: GPL-3.0-only

//! The looks of the menus: a modern one in the colours of each of the two games, one like the original, and a plain one.
//!
//! In the modern one letters are nearly white on nearly black. The colour of the game is only where it says something: what is
//! chosen, what is other than at first, and how full something is.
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
use crate::screens::loading::hints::Only;
use crate::screens::loading::spinner::Spinner;
use crate::screens::wrist::Section;
use crate::screens::{display, pause, settings, start};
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

/// The roles of the pictures while something is loaded: in the look of New Vegas, and in that of Fallout 3.
pub const WHILE_LOADING: [&str; 2] = ["loading new-vegas", "loading fallout-3"];

/// What turns while something is loaded, when the player leaves it to the game.
#[must_use]
pub const fn spinner_of(game: Game) -> Spinner {
    match game {
        Game::NewVegas => Spinner::Wheel,
        Game::Fallout3 => Spinner::Radiation,
    }
}

/// A hint that is only true in New Vegas.
pub(crate) const ONLY_IN_NEW_VEGAS: Only = Only::In(Game::NewVegas);
/// A hint that is only true in Fallout 3.
pub(crate) const ONLY_IN_FALLOUT_3: Only = Only::In(Game::Fallout3);

/// Who has to be named beside the picture of a role. Nothing: its licence does not ask for that, as in the public domain.
#[must_use]
pub fn credit_of(role: &str) -> Option<&'static str> {
    (role == WHILE_LOADING[1]).then_some("Photo: G. Edward Johnson, CC BY 4.0, changed")
}

/// The role of the picture beside a page of the settings. The page of a mod has that of the last one.
#[must_use]
pub fn beside_the_settings(page: &str) -> &'static str {
    let role = BESIDE_THE_SETTINGS.iter().find(|(name, _)| *name == page);
    role.map_or("settings of a mod", |(_, role)| role)
}

/// The pages with their roles.
const BESIDE_THE_SETTINGS: [(&str, &str); 7] = [
    ("play", "settings play"),
    ("display", "settings display"),
    ("sound", "settings sound"),
    ("interface", "settings interface"),
    ("controls", "settings controls"),
    ("session", "settings session"),
    ("engine", "settings engine"),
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
            (display::id(), include_str!("bindings/display/display.toml")),
            (
                Section::Stats.id(),
                include_str!("bindings/wrist/stats.toml"),
            ),
            (
                Section::Items.id(),
                include_str!("bindings/wrist/items.toml"),
            ),
            (Section::Data.id(), include_str!("bindings/wrist/data.toml")),
        ]
    };
}

/// Which part of a menu is which tile of a menu file of this game, as the text of our file about it.
pub(crate) fn binding_files(game: Game) -> [(MenuId, &'static str); 7] {
    match game {
        Game::NewVegas => files!("new-vegas"),
        Game::Fallout3 => files!("fallout-3"),
    }
}

/// How the menus look that this engine draws itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GameLook {
    /// The modern one in the colours for Fallout: New Vegas.
    NewVegas,
    /// The same one in the colours for Fallout 3.
    Fallout3,
    /// Everything in one colour and at the places of this game, as in the original.
    Original(Game),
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
    /// The colour in the look like the original, where everything has it.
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

/// The sizes of the look like the original, and everything in it that has no colour.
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

/// The colours of the modern look with one of the colours of the display.
struct Colours {
    /// What is chosen, what is other than at first, and how full something is.
    accent: u32,
    /// The letters on it.
    on_accent: u32,
    ink: u32,
    ground: u32,
    /// Behind the row with the focus.
    focus: u32,
    line: u32,
    track: u32,
    letters: u32,
    quiet: u32,
    faint: u32,
    tones: [u32; 5],
}

impl DisplayColour {
    const fn colours(self) -> Colours {
        match self {
            Self::OfTheLook | Self::Amber => Colours {
                accent: 0xFF_B4_54,
                on_accent: 0x1A_12_06,
                ink: 0x0D_0B_09,
                ground: 0x14_11_0D,
                focus: 0x2A_26_21,
                line: 0x44_39_2B,
                track: 0x36_33_2F,
                letters: 0xF6_EF_E6,
                quiet: 0xBD_B1_A2,
                faint: 0x9A_8F_81,
                tones: [0x08_07_06, 0x2B_1D_12, 0x9A_64_30, 0xED_B8_78, 0xFF_F3_E0],
            },
            Self::Green => Colours {
                accent: 0x7B_E0_AE,
                on_accent: 0x06_15_0E,
                ink: 0x08_0C_0B,
                ground: 0x0D_13_11,
                focus: 0x21_28_25,
                line: 0x2D_3F_37,
                track: 0x2F_36_33,
                letters: 0xED_F5_F1,
                quiet: 0xA6_B8_AF,
                faint: 0x84_95_8C,
                tones: [0x05_08_07, 0x12_24_1F, 0x4B_7D_69, 0xB4_D9_C4, 0xF1_FB_F5],
            },
            Self::Blue => Colours {
                accent: 0x8E_C9_FF,
                on_accent: 0x06_10_1A,
                ink: 0x08_0A_0D,
                ground: 0x0D_11_15,
                focus: 0x21_25_2A,
                line: 0x2B_37_44,
                track: 0x2F_33_38,
                letters: 0xED_F2_F7,
                quiet: 0xA8_B4_C0,
                faint: 0x86_91_9C,
                tones: [0x06_07_09, 0x14_1F_2B, 0x4C_72_93, 0xB3_CF_E4, 0xF2_F8_FD],
            },
            Self::White => Colours {
                accent: 0xF4_F1_EA,
                on_accent: 0x12_11_10,
                ink: 0x0A_0A_0A,
                ground: 0x11_11_10,
                focus: 0x26_26_25,
                line: 0x3C_3B_39,
                track: 0x34_34_33,
                letters: 0xF4_F2_EE,
                quiet: 0xB6_B3_AD,
                faint: 0x93_90_8A,
                tones: [0x07_07_07, 0x20_1F_1E, 0x79_76_70, 0xCF_CC_C5, 0xFA_F8_F4],
            },
        }
    }
}

/// So much of a [`Theme`] as a length in the drawings of the menus, which are for a screen that is 1080 high.
#[must_use]
pub const fn drawn(length: f32) -> f32 {
    length * Theme::SCREEN / 1080.0
}

/// The sizes of the modern look, and everything in it that has no colour.
const MODERN: Theme = Theme {
    title: drawn(62.0),
    heading: drawn(21.0),
    plain: drawn(24.0),
    quiet: drawn(21.0),
    gap: drawn(12.0),
    row: drawn(62.0),
    round: drawn(4.0),
    narrow: drawn(640.0),
    wide: drawn(1280.0),
    high: drawn(900.0),
    levels: [100, 100],
    bare: false,
    framed: false,
    modern: true,
    font: Font::Display,
    title_font: Font::Heading,
    strong: Font::Strong,
    filled: Font::Strong,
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
            Self::NewVegas | Self::Plain | Self::Original(Game::NewVegas) => DisplayColour::Amber,
            Self::Fallout3 | Self::Original(Game::Fallout3) => DisplayColour::Green,
        }
    }

    /// The colours of the game itself, as long as the player chose none there. `[documented]` for the display, claim C42 of
    /// `specs/menus/menu-files.md`; the others are `[observed]` in the settings file that the game comes with (observation
    /// menu-default-colours).
    #[must_use]
    pub const fn original_palette(self) -> Palette {
        let main = match self.colour() {
            DisplayColour::Green => Colour::solid(0x1A_FF_80),
            _ => Colour::solid(0xFF_B6_42),
        };
        let own = Palette {
            second: Colour::solid(0xFF_43_2A),
            computer: Colour::solid(0x21_E7_79),
            ..Palette::of_one(main)
        };
        if self.first_screen_is_as_the_display() {
            own
        } else {
            Palette {
                first_screen: Colour::solid(0xC7_FF_A5),
                ..own
            }
        }
    }

    /// Whether the first screen and the pause have the colour of the display. Those of Fallout 3 are nearly white, as the
    /// settings file of that game says. The one of New Vegas says the same, but its first screen is amber `[hypothesis]`: that
    /// is how the public descriptions of the game show it.
    #[must_use]
    pub const fn first_screen_is_as_the_display(self) -> bool {
        !matches!(self, Self::Fallout3 | Self::Original(Game::Fallout3))
    }

    /// The roles of the pictures behind the first screen. When there are several, one gives way to the next: `[hypothesis]`, C8
    /// of `specs/menus/start-pause-settings.md`.
    #[must_use]
    pub const fn first_screen(self) -> &'static [&'static str] {
        match self {
            Self::NewVegas | Self::Plain | Self::Original(Game::NewVegas) => {
                &[PICTURE_OF_NEW_VEGAS]
            }
            Self::Fallout3 | Self::Original(Game::Fallout3) => &PICTURES_OF_FALLOUT_3,
        }
    }

    /// The role of the picture while something is loaded.
    #[must_use]
    pub const fn while_loading(self) -> &'static str {
        match self.colour() {
            DisplayColour::Green => WHILE_LOADING[1],
            _ => WHILE_LOADING[0],
        }
    }

    /// The colours of a menu out of a file of the game: the one that the player chose here, or those that the settings files of
    /// the game say, or those that the game has by itself.
    #[must_use]
    pub fn of_files(self, colour: DisplayColour, clear: bool, said: Option<Palette>) -> Palette {
        match colour {
            _ if clear => Palette::of_one(Colour::solid(0xFF_FF_FF)),
            DisplayColour::OfTheLook => said.unwrap_or_else(|| self.original_palette()),
            chosen => Palette::of_one(chosen.colour()),
        }
    }

    /// How everything looks. With `clear` the letters are white on black, and the part with the focus has a frame.
    #[must_use]
    pub fn theme(self, colour: DisplayColour, clear: bool) -> Theme {
        let of_files = self.of_files(colour, clear, None);
        let colour = match colour {
            DisplayColour::OfTheLook => self.colour(),
            chosen => chosen,
        };
        match self {
            Self::NewVegas | Self::Fallout3 => Theme {
                of_files,
                ..Self::modern(self, &colour.colours(), clear)
            },
            Self::Original(_) | Self::Plain => {
                self.theme_in(Palette::of_one(colour.colour()), clear)
            }
        }
    }

    fn modern(self, colours: &Colours, clear: bool) -> Theme {
        let black = Colour::solid(0x00_00_00);
        let white = Colour::solid(0xFF_FF_FF);
        let own = Theme {
            look: self,
            veil: black.at(225),
            ink: Colour::solid(colours.ink),
            ground: Colour::solid(colours.ground).at(252),
            part: Colour::solid(colours.focus),
            focus: Colour::solid(colours.focus),
            accent: Colour::solid(colours.accent),
            on_accent: Colour::solid(colours.on_accent),
            line: Colour::solid(colours.line),
            track: Colour::solid(colours.track),
            letters: Colour::solid(colours.letters),
            bright: Colour::solid(colours.letters),
            quiet_letters: Colour::solid(colours.quiet),
            faint: Colour::solid(colours.faint),
            warning: Colour::solid(0xFF_9B_7A),
            tones: Some(colours.tones.map(Colour::solid)),
            palette: Palette::of_one(Colour::solid(colours.accent)),
            ..MODERN
        };
        if !clear {
            return own;
        }
        Theme {
            veil: black.at(245),
            ink: black,
            ground: black,
            part: black,
            focus: black,
            accent: white,
            on_accent: black,
            line: Colour::solid(0x9A_9A_9A),
            track: Colour::solid(0x55_55_55),
            letters: white,
            bright: white,
            quiet_letters: Colour::solid(0xDA_DA_DA),
            faint: Colour::solid(0xB4_B4_B4),
            palette: Palette::of_one(white),
            framed: true,
            ..own
        }
    }

    /// The same in these colours, such as those that the player chose in the original game. The modern look keeps its own, and
    /// only a menu out of a file gets these there ([`Theme::of_files`]).
    #[must_use]
    pub fn theme_in(self, palette: Palette, clear: bool) -> Theme {
        if self == Self::Plain {
            return if clear { Theme::CLEAR } else { Theme::CALM };
        }
        if let Self::NewVegas | Self::Fallout3 = self {
            let theme = self.theme(DisplayColour::OfTheLook, clear);
            return Theme {
                of_files: if clear { theme.of_files } else { palette },
                ..theme
            };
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
            of_files: palette,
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
        for look in [
            GameLook::NewVegas,
            GameLook::Fallout3,
            GameLook::Original(Game::NewVegas),
            GameLook::Original(Game::Fallout3),
            GameLook::Plain,
        ] {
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
        for look in [Game::NewVegas, Game::Fallout3].map(GameLook::Original) {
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
