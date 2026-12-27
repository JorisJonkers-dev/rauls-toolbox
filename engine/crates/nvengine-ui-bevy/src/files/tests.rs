// SPDX-License-Identifier: GPL-3.0-only

use bevy::app::App;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
use nvengine_ui::{Colour, DisplayColour, GameLook, PlayerId, Theme};

use super::*;
use crate::menus::{MenusPlugin, ThemeOfMenus};
use crate::{COLOUR, LOOK};

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
        .add_plugins(MenusPlugin {
            player: PlayerId(1),
        });
    app
}

#[test]
fn a_dds_file_says_how_large_its_picture_is() {
    let layout = nvdata_testkit::dds::Layout::ARGB8888;
    let file = nvdata_testkit::dds::masked_file(30, 7, 1, &layout, |_, _, _| 0);
    assert_eq!(size_of_a_dds(&file), Some([30, 7]));
    assert_eq!(size_of_a_dds(&file[..19]), None);
    assert_eq!(size_of_a_dds(&[0; 128]), None);
    let mut large = file;
    large[12..16].fill(0xFF);
    assert_eq!(size_of_a_dds(&large), None);
}

#[test]
fn a_world_that_never_had_files_says_nothing_about_a_file() {
    let mut app = app();
    app.insert_resource(GameFiles::default());
    app.update();
    assert!(app.world().resource::<Menus>().1.is_none());
    let folder = nvdata_testkit::TempDir::new("menus-of-a-game");
    std::fs::write(folder.path().join("a.txt"), "made up").unwrap();
    let layers = nvengine_assets::Layers {
        folders: vec![("Game".to_owned(), folder.path().to_owned())],
        ..nvengine_assets::Layers::default()
    };
    let files = GameFiles(Arc::new(AssetSource::mount(&layers)));
    app.insert_resource(files);
    let game = |app: &App| {
        let own = app.world().resource::<Menus>().1.as_ref();
        own.map(|own| own.game())
    };
    app.update();
    assert_eq!(game(&app), Some(Game::NewVegas));
    // The player goes on in the other game.
    app.world_mut().resource_mut::<Playing>().game = Game::Fallout3;
    app.update();
    assert_eq!(game(&app), Some(Game::Fallout3));
    // Whoever takes all files away again has menus that know of none. What was open loses what came from a file.
    app.insert_resource(GameFiles::default());
    app.update();
    assert_eq!(game(&app), Some(Game::Fallout3));
    let own = app.world().resource::<Menus>().1.clone();
    assert!(own.is_some_and(|own| own.notes().is_empty()));
}

#[test]
fn the_colours_of_the_game_count_in_its_own_look_until_the_player_chooses_one() {
    let mut app = app();
    let pink = Colour::solid(0xFF_80_C0);
    let blue = Colour::solid(0x20_80_FF);
    let own = Palette {
        wrist: blue,
        ..Palette::of_one(pink)
    };
    app.insert_resource(ColoursOfTheGame(Some(own)));
    let mut theme = |name: &str, word: &str| {
        let mut settings = app.world_mut().resource_mut::<Settings>();
        settings
            .set(name, SettingValue::Text(word.to_owned()))
            .unwrap();
        app.update();
        app.world().resource::<ThemeOfMenus>().0
    };
    let new_vegas = GameLook::NewVegas;
    assert_eq!(theme(COLOUR.name(), "auto"), new_vegas.theme_in(own, false));
    let green = new_vegas.theme(DisplayColour::Green, false);
    assert_eq!(theme(COLOUR.name(), "green"), green);
    assert_eq!(theme(COLOUR.name(), "auto").of_files.wrist, blue);
    // Those of our own menus are those of the look. The files stay those of the game that is played.
    let other = GameLook::Fallout3.theme(DisplayColour::OfTheLook, false);
    let with = |theme: Theme| Theme {
        of_files: own,
        ..theme
    };
    assert_eq!(theme(LOOK.name(), "fallout-3"), with(other));
    assert_eq!(theme(LOOK.name(), "plain"), with(Theme::CALM));
}
