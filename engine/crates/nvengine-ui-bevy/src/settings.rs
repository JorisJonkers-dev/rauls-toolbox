// SPDX-License-Identifier: GPL-3.0-only

//! What a player can choose about the menus.

use nvengine_settings::{SettingDef, SettingKey, Settings};
use nvengine_ui::screens::loading::spinner::WhichSpinner;
use nvengine_ui::tiles::WhichFace;
use nvengine_ui::{DisplayColour, Game, GameLook, Palette, Theme};

/// How large every menu is, in percent.
pub const SIZE: SettingKey<i64> = SettingKey::new("ui.size");
/// Whether the menus have colours that are further apart.
pub const CLEAR_COLOURS: SettingKey<bool> = SettingKey::new("ui.clear-colours");
/// How the menus look that this engine draws itself: as those of the game that is played, or in another way.
pub const LOOK: SettingKey<String> = SettingKey::new("ui.look");
/// The colour of the display and of the menus. The original has it on the page for the display.
pub const COLOUR: SettingKey<String> = SettingKey::new("ui.colour.display");
/// Which face the first screen, the pause and the settings have: that of the menu files of the game and its mods, or our own.
pub const MENU_FILES: SettingKey<String> = SettingKey::new("ui.menu-files");
/// Whether nothing on the screen moves by itself.
pub const LESS_MOTION: SettingKey<bool> = SettingKey::new("ui.less-motion");
/// What turns on the loading screen. [`WhichSpinner`] reads the word.
pub const SPINNER: SettingKey<String> = SettingKey::new("ui.loading-spinner");
/// Whether the loading screen says how to play.
pub const HINTS: SettingKey<bool> = SettingKey::new("ui.loading-hints");

/// How solid the display while playing is, in percent. At nothing there is none.
pub const SOLID: SettingKey<i64> = SettingKey::new("ui.display-solid");
/// Whether a soft dark shade lies behind the display.
pub const SHADE: SettingKey<bool> = SettingKey::new("ui.display-shade");
/// Whether there is a crosshair.
pub const CROSSHAIR: SettingKey<bool> = SettingKey::new("ui.crosshair");

/// The word for what the game says, and its mods.
const OF_THE_GAME: &str = "auto";
/// The word for a look that leans on the original menus of the game that is played.
const LIKE_THE_ORIGINAL: &str = "original";
const COLOURS: [(&str, DisplayColour); 4] = [
    ("amber", DisplayColour::Amber),
    ("green", DisplayColour::Green),
    ("blue", DisplayColour::Blue),
    ("white", DisplayColour::White),
];

/// The first one is the default.
const FACES: [(&str, WhichFace); 3] = [
    ("game", WhichFace::Files),
    ("mods", WhichFace::Auto),
    ("ours", WhichFace::Ours),
];

pub fn defs() -> [SettingDef; 11] {
    let looks: Vec<_> = [OF_THE_GAME]
        .into_iter()
        .chain([LIKE_THE_ORIGINAL])
        .chain(GameLook::ALL.map(|(word, _)| word))
        .collect();
    let colours: Vec<_> = [OF_THE_GAME]
        .into_iter()
        .chain(COLOURS.map(|(word, _)| word))
        .collect();
    // The words of the first schema stay options, so that a file with one of them is not left
    // aside before `face` sees it.
    let faces: Vec<_> = FACES
        .map(|(word, _)| word)
        .into_iter()
        .chain(OLD_FACES.map(|(word, _)| word))
        .collect();
    let spinners: Vec<_> = WhichSpinner::words().collect();
    [
        SettingDef::number(
            SIZE,
            "Menu size",
            "Size of all menus, in percent.",
            50..=200,
            100,
        ),
        SettingDef::switch(
            CLEAR_COLOURS,
            "High contrast",
            "White text on black, and a frame around the selected line.",
            false,
        ),
        SettingDef::choice(
            LOOK,
            "Menu style",
            "Auto follows the game that you play. Original is closer to the menus of that game, also in the settings. A menu from a mod keeps its own style.",
            &looks,
            OF_THE_GAME,
        ),
        SettingDef::choice(
            COLOUR,
            "HUD colour",
            "Colour of the HUD and of the menus. Auto follows the game.",
            &colours,
            OF_THE_GAME,
        ),
        SettingDef::choice(
            MENU_FILES,
            "Menus",
            "Game uses the menus of the game and of its mods, when their files are there. Mods uses only those of mods. Ours uses the built-in menus.",
            &faces,
            FACES[0].0,
        ),
        SettingDef::switch(
            LESS_MOTION,
            "Reduce motion",
            "Turns off fades and movement in the menus, and lightning in a storm.",
            false,
        ),
        SettingDef::choice(
            SPINNER,
            "Loading spinner",
            "What turns while a place loads. Auto is a roulette wheel in New Vegas and a radiation sign in Fallout 3.",
            &spinners,
            WhichSpinner::AUTOMATIC,
        ),
        SettingDef::switch(
            HINTS,
            "Loading screen hints",
            "Shows hints on how to play while a place loads.",
            true,
        ),
        // The first value is that of the original: `[documented]`, C27 of `specs/menus/start-pause-settings.md`.
        SettingDef::number(
            SOLID,
            "HUD opacity",
            "How solid the HUD is, in percent. At 0 it is hidden.",
            0..=100,
            80,
        ),
        SettingDef::switch(
            SHADE,
            "HUD shadow",
            "Puts a soft shadow behind the HUD, so that it can be read over bright ground.",
            false,
        )
        .graphics_addition(),
        SettingDef::switch(
            CROSSHAIR,
            "Crosshair",
            "Shows the crosshair in the middle of the screen.",
            true,
        ),
    ]
}

/// The words of the first schema of the settings file, which one can still say: `auto` meant what `mods` means now, and
/// `files` what `game` means now.
const OLD_FACES: [(&str, WhichFace); 2] = [("auto", WhichFace::Auto), ("files", WhichFace::Files)];

/// The face that this word means. A word that nobody knows means the first one above.
pub fn face(word: &str) -> WhichFace {
    let face = FACES
        .iter()
        .chain(OLD_FACES.iter())
        .find(|(one, _)| *one == word);
    face.map_or(FACES[0].1, |(_, face)| *face)
}

/// The theme that the player chose, while this game is played. The settings files of that game can say its colours.
pub fn theme(settings: &Settings, game: Game, colours: Option<Palette>) -> Theme {
    let word = settings.get(LOOK);
    let look = GameLook::ALL.iter().find(|(one, _)| *one == word);
    let look = match look {
        Some((_, look)) => *look,
        None if word == LIKE_THE_ORIGINAL => GameLook::Original(game),
        None => game.into(),
    };
    let word = settings.get(COLOUR);
    let colour = COLOURS.iter().find(|(one, _)| *one == word);
    let colour = colour.map(|(_, colour)| *colour);
    let clear = settings.get(CLEAR_COLOURS);
    let is_of_the_game = look == game.into() || look == GameLook::Original(game);
    let own = colours.filter(|_| colour.is_none() && is_of_the_game);
    let chosen = colour.unwrap_or(DisplayColour::OfTheLook);
    Theme {
        of_files: GameLook::from(game).of_files(chosen, clear, colours),
        percent: u16::try_from(settings.get(SIZE)).unwrap_or(100),
        still: settings.get(LESS_MOTION),
        ..own.map_or_else(
            || look.theme(chosen, clear),
            |own| look.theme_in(own, clear),
        )
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::TempDir;
    use nvengine_settings::SettingsFile;

    use super::*;

    #[test]
    fn the_words_of_the_first_schema_still_mean_the_same_faces() {
        assert_eq!(face("auto"), WhichFace::Auto);
        assert_eq!(face("files"), WhichFace::Files);
        // The words of this schema, and what an unknown word means.
        assert_eq!(face("game"), WhichFace::Files);
        assert_eq!(face("mods"), WhichFace::Auto);
        assert_eq!(face("ours"), WhichFace::Ours);
        assert_eq!(face("nobody"), WhichFace::Files);
    }

    #[test]
    fn a_file_with_a_word_of_the_first_schema_still_means_the_same_face() {
        // The whole way from the file of the player: a value that does not fit the setting is
        // left aside before `face` sees it, so the old words have to be options of the setting.
        for (word, want) in [("auto", WhichFace::Auto), ("files", WhichFace::Files)] {
            let folder = TempDir::new("menu-files-old-word");
            let file = SettingsFile::new(folder.path());
            let text = format!("schema_version = 1\n\"ui.menu-files\" = \"{word}\"\n");
            std::fs::write(file.path(), text).unwrap();
            let mut settings = Settings::default();
            for def in defs() {
                settings.declare(def).unwrap();
            }
            file.read(&mut settings).unwrap();
            assert_eq!(face(&settings.get(MENU_FILES)), want, "{word}");
            assert_eq!(settings.left_aside(), Vec::new(), "{word}");
        }
    }
}
