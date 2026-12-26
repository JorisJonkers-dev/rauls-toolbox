// SPDX-License-Identifier: GPL-3.0-only

//! The menu files of a made-up game, and a made-up mod that adds a button to each of them.

use std::path::Path;

use nvdata_testkit::menu::screens::{self, Hand};
use nvengine_ui::Game;
use nvengine_ui::bindings::{Binding, Bindings};
use nvengine_ui_bevy::BindingsOfMenus;

/// Writes the files into the folders of the game and of the mod, and says which tile of them is which part of a menu.
pub fn write(game: Game, of_the_game: &Path, of_the_mod: &Path) -> BindingsOfMenus {
    let hand = match game {
        Game::NewVegas => Hand::Right,
        Game::Fallout3 => Hand::Left,
    };
    let mut bindings = Bindings::default();
    for menu in screens::screens(hand) {
        put(of_the_game, menu.file, &menu.part.bytes());
        let binding = Binding::read(&menu.binding).expect("it is a binding");
        bindings = bindings.with(menu.menu.into(), binding);
    }
    for (path, bytes) in screens::pictures() {
        put(of_the_game, path, &bytes);
    }
    let button = screens::button_of_a_mod("Ring the bell");
    put(of_the_mod, screens::OF_A_MOD, &button.bytes());
    BindingsOfMenus(Some(bindings))
}

fn put(folder: &Path, path: &str, bytes: &[u8]) {
    let parts = path.split('/');
    let file = parts.fold(folder.to_owned(), |file, part| file.join(part));
    let around = file.parent().expect("it is in a folder");
    std::fs::create_dir_all(around).expect("the folder can be written");
    std::fs::write(file, bytes).expect("the folder can be written");
}
