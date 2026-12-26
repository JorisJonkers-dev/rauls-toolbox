// SPDX-License-Identifier: GPL-3.0-only

//! What a player can choose about the menus.

use nvengine_settings::{SettingDef, SettingKey, Settings};
use nvengine_ui::{DisplayColour, Game, GameLook, Theme};

/// How large every menu is, in percent.
pub const SIZE: SettingKey<i64> = SettingKey::new("ui.size");
/// Whether the menus have colours that are further apart.
pub const CLEAR_COLOURS: SettingKey<bool> = SettingKey::new("ui.clear-colours");
/// How the menus look that this engine draws itself: as those of the game that is played, or in another way.
pub const LOOK: SettingKey<String> = SettingKey::new("ui.look");
/// The colour of the display and of the menus. The original has it on the page for the display.
pub const COLOUR: SettingKey<String> = SettingKey::new("ui.colour.display");
/// Whether nothing on the screen moves by itself.
pub const LESS_MOTION: SettingKey<bool> = SettingKey::new("ui.less-motion");

/// The word for what the game says.
const OF_THE_GAME: &str = "auto";
const COLOURS: [(&str, DisplayColour); 4] = [
    ("amber", DisplayColour::Amber),
    ("green", DisplayColour::Green),
    ("blue", DisplayColour::Blue),
    ("white", DisplayColour::White),
];

pub fn defs() -> [SettingDef; 5] {
    let looks: Vec<_> = [OF_THE_GAME]
        .into_iter()
        .chain(GameLook::ALL.map(|(word, _)| word))
        .collect();
    let colours: Vec<_> = [OF_THE_GAME]
        .into_iter()
        .chain(COLOURS.map(|(word, _)| word))
        .collect();
    [
        SettingDef::number(
            SIZE,
            "Size of the menus",
            "How large the letters and the parts of every menu are, in percent.",
            50..=200,
            100,
        ),
        SettingDef::switch(
            CLEAR_COLOURS,
            "Clear colours",
            "White letters on black, and a frame around the line that you are on.",
            false,
        ),
        SettingDef::choice(
            LOOK,
            "Look of the menus",
            "Auto is that of the game that you play. The menu files of a game keep the look that they have.",
            &looks,
            OF_THE_GAME,
        ),
        SettingDef::choice(
            COLOUR,
            "Colour of the display",
            "The colour of the menus and of what you see while you play. Auto is that of the game.",
            &colours,
            OF_THE_GAME,
        ),
        SettingDef::switch(
            LESS_MOTION,
            "Less motion",
            "Nothing fades, and nothing on the screen moves by itself.",
            false,
        ),
    ]
}

/// The theme that the player chose, while this game is played.
pub fn theme(settings: &Settings, game: Game) -> Theme {
    let word = settings.get(LOOK);
    let look = GameLook::ALL.iter().find(|(one, _)| *one == word);
    let look = look.map_or_else(|| game.into(), |(_, look)| *look);
    let word = settings.get(COLOUR);
    let colour = COLOURS.iter().find(|(one, _)| *one == word);
    let colour = colour.map_or(DisplayColour::OfTheLook, |(_, colour)| *colour);
    Theme {
        percent: u16::try_from(settings.get(SIZE)).unwrap_or(100),
        still: settings.get(LESS_MOTION),
        ..look.theme(colour, settings.get(CLEAR_COLOURS))
    }
}
