// SPDX-License-Identifier: GPL-3.0-only

//! A made-up village in which somebody can play: with people who talk, a quest, things to take, day and night, a first screen,
//! a pause and settings. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-app --example first_walk`. [`HELP`] has the words after `--`.

mod falls;
mod hands;
mod pictures;
mod saltwell;
mod walk;

use std::path::PathBuf;
use std::process::ExitCode;

use bevy::app::AppExit;
use bevy::window::Window;
use nvengine_app::{LetFallPlugin, play};
use nvengine_render_wgpu::{Target, adapter};
use nvengine_settings::SettingValue;
use nvengine_testkit::places::{Size, Village};
use nvengine_ui::Game;
use nvengine_ui_bevy::LOOK;

use saltwell::{Saltwell, saltwell};

const HELP: &str = "\
Without words: a window that begins with the first screen.
--look new-vegas|fallout-3|plain   the look of the menus for this run, in which no setting is kept. Without it the look is the one that
                                   you chose in the settings, and first that of New Vegas
--hour <0 to 24>                   the hour at which a new game begins, instead of nine in the morning
--pictures <folder>                pictures of a walk through the village instead of a window
--falls <folder>                   pictures of a person and a hound who fall down, instead of a window
--measure                          how long a frame takes at 1920x1080 instead of a window";

/// The looks by the words of the setting, and which game they are of.
const LOOKS: [(&str, Game); 3] = [
    ("new-vegas", Game::NewVegas),
    ("fallout-3", Game::Fallout3),
    ("plain", Game::NewVegas),
];

/// How large the village is for somebody who looks at it.
pub const LARGE: Size = Size {
    cells_around: 4,
    pixels: 512,
};

/// What the words on the command line say.
#[derive(Debug, Default, PartialEq)]
struct Words {
    look: Option<(&'static str, Game)>,
    hour: Option<f32>,
    pictures: Option<PathBuf>,
    falls: Option<PathBuf>,
    measures: bool,
}

impl Words {
    /// Nothing when they are not understood.
    fn of(mut words: impl Iterator<Item = String>) -> Option<Self> {
        let mut all = Self::default();
        while let Some(word) = words.next() {
            match word.as_str() {
                "--look" => {
                    let wanted = words.next()?;
                    all.look = Some(*LOOKS.iter().find(|(name, _)| *name == wanted)?);
                }
                "--hour" => {
                    let hour: f32 = words.next()?.parse().ok()?;
                    let hour = Some(hour).filter(|hour| (0.0..=24.0).contains(hour));
                    // The end of a day is the beginning of the next one.
                    all.hour = hour.map(|hour| hour % 24.0);
                    all.hour?;
                }
                "--pictures" => all.pictures = Some(words.next()?.into()),
                "--falls" => all.falls = Some(words.next()?.into()),
                "--measure" => all.measures = true,
                _ => return None,
            }
        }
        Some(all)
    }
}

fn main() -> ExitCode {
    let Some(words) = Words::of(std::env::args().skip(1)) else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    let Some(adapter) = adapter() else {
        eprintln!(
            "There is nothing to draw with: no graphics driver for Vulkan, DirectX 12 or Metal was found."
        );
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    // What a run of the pictures saves is nobody's.
    let name = if words.pictures.is_some() || words.falls.is_some() || words.measures {
        "nvengine-first-walk-pictures"
    } else {
        "nvengine-first-walk"
    };
    let home = std::env::temp_dir().join(name);
    if let Err(error) = std::fs::create_dir_all(&home) {
        eprintln!("The folder {} cannot be made: {error}", home.display());
        return ExitCode::FAILURE;
    }
    let village = |hour: f32| {
        let mut village = saltwell(LARGE, words.hour.unwrap_or(hour), &home);
        let pictures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
        let pictures = pictures
            .join("nvengine-ui-bevy")
            .join("assets")
            .join("pictures");
        village.play.pictures = Some(pictures);
        if let Some((look, game)) = words.look {
            village.play.game = game;
            // The look of the game is what the setting has when nobody chose another one.
            let look = if look == "plain" { look } else { "auto" };
            let chosen = SettingValue::Text(look.to_owned());
            village.play.chosen.insert(LOOK.name().to_owned(), chosen);
        } else {
            village.play.settings = Some(home.clone());
        }
        village
    };
    if let Some(folder) = &words.pictures {
        return pictures::write(folder, village);
    }
    if let Some(folder) = &words.falls {
        return falls::write(folder, &village(Village::MORNING));
    }
    if words.measures {
        pictures::measure(&village(Village::MORNING));
        return ExitCode::SUCCESS;
    }
    println!(
        "Walk with W, A, S and D, look with the mouse, run with Shift, use what is in front of you with E, and let whoever you look at fall down with K. Escape opens the pause.{} The save{} in {}.",
        if cfg!(feature = "controller") {
            ""
        } else {
            " For a controller, start it with `--features controller`."
        },
        if words.look.is_some() {
            " is"
        } else {
            " and what you choose in the settings are"
        },
        home.display()
    );
    window(&village(Village::MORNING))
}

fn window(village: &Saltwell) -> ExitCode {
    let window = Window {
        title: village.play.name.clone(),
        ..Window::default()
    };
    let mut app = play(village.play.clone(), Some(Target::Window(Box::new(window))));
    app.add_plugins(LetFallPlugin);
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_words_are_understood_or_the_help_is_shown() {
        let words = |line: &str| Words::of(line.split_whitespace().map(str::to_owned));
        assert_eq!(words(""), Some(Words::default()));
        let evening = Words {
            look: Some(LOOKS[1]),
            hour: Some(19.5),
            ..Words::default()
        };
        assert_eq!(words("--look fallout-3 --hour 19.5"), Some(evening));
        let midnight = Words {
            hour: Some(0.0),
            ..Words::default()
        };
        assert_eq!(words("--hour 24"), Some(midnight));
        for wrong in [
            "--look",
            "--look oblivion",
            "--hour 24.5",
            "--hour noon",
            "--fast",
        ] {
            assert_eq!(words(wrong), None, "{wrong}");
        }
    }
}
