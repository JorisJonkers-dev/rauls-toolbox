// SPDX-License-Identifier: GPL-3.0-only

//! The films that the original games ask for, by their names. What is known of them comes from public pages.

use crate::films::FilmRequest;

/// The folder with the films, below the folder with the data of a game.
///
/// `[documented]` the tutorial "Importing custom videos into FNV/F3/Skyrim/Oblivion" of the Nexus wiki, which says so for both
/// games: <https://wiki.nexusmods.com/index.php/Importing_custom_videos_into_FNV/F3/Skyrim/Oblivion>. The page refuses automated
/// readers, so it was read as a search shows it, on 2026-12-26.
pub const FOLDER: &str = "video";

/// The film of our own that is shown at the start where nothing asks for one.
pub const OPENING: &str = "films/opening.film";

/// The setting that names the film at the start: its section and its name in the settings file of the game.
///
/// `[documented]` the step "Custom INI" of the guide of Tale of Two Wastelands, which empties it so that no film is shown:
/// <https://thebestoftimes.moddinglinked.com/essentials.html#CustomINI>. That Fallout 3 has the same setting is a
/// `[hypothesis]`.
pub const AT_THE_START: (&str, &str) = ("General", "sIntroMovie");

/// The path of a film that a setting or a script of the game names. The name is counted from the folder of the films.
#[must_use]
pub fn path(name: &str) -> String {
    let name = name.trim().trim_matches('"').replace('\\', "/");
    format!("{FOLDER}/{}", name.trim_start_matches('/'))
}

/// The film that is shown before the first menu, when [`AT_THE_START`] has this value. An empty one is the wish of the player
/// to see none. Where there is no such setting, as in a made-up world, it is the [`OPENING`].
#[must_use]
pub fn at_the_start(setting: Option<&str>) -> Option<FilmRequest> {
    match setting {
        None => Some(FilmRequest::new(OPENING)),
        Some(name) if name.trim().is_empty() => None,
        Some(name) => Some(FilmRequest::new(path(name))),
    }
}

/// The film that a script asks for with the function `PlayBink`: its name, and whether the player can end it.
///
/// Without that word the player cannot. `[documented]` the page `PlayBink` of the GECK wiki, <https://geck.uesp.net/wiki/PlayBink>, read
/// as a search shows it on 2026-12-26, because the page refuses automated readers. It names three words more, for the sound of
/// the world, for the music and for the shape of the picture. They have no effect here: every other sound is held, and a film
/// keeps its shape.
#[must_use]
pub fn of_a_script(name: &str, can_end: Option<bool>) -> FilmRequest {
    FilmRequest {
        can_end: can_end.unwrap_or(false),
        ..FilmRequest::new(path(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_the_game_is_a_path_below_the_folder_of_the_films() {
        for name in ["made up.bik", " \"made up.bik\" ", "\\made up.bik"] {
            assert_eq!(path(name), "video/made up.bik");
        }
        assert_eq!(path("mine\\one.bik"), "video/mine/one.bik");
    }

    #[test]
    fn an_empty_setting_shows_nothing_and_a_missing_one_the_opening() {
        assert_eq!(at_the_start(Some("  ")), None);
        assert_eq!(at_the_start(None).unwrap().path, OPENING);
        let film = at_the_start(Some("one.bik")).unwrap();
        assert_eq!((&*film.path, film.can_end), ("video/one.bik", true));
    }

    #[test]
    fn a_script_says_whether_the_player_can_end_its_film() {
        let can = [None, Some(false), Some(true)].map(|word| of_a_script("a.bik", word).can_end);
        assert_eq!(can, [false, false, true]);
    }
}
