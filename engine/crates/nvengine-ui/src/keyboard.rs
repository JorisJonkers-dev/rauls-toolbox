// SPDX-License-Identifier: GPL-3.0-only

//! The keyboard on the screen, for a player who has only a controller. It is a menu like every other.

use crate::model::{Branch, MenuId, UiAction, UiModel};
use crate::parts::{Look, button, column, row, text};
use crate::texts::Texts;

/// What a key on the screen does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    /// Writes a letter.
    Letter(String),
    /// Changes between small and capital letters.
    Shift,
    /// Takes the last letter away.
    Erase,
    /// Keeps what is written.
    Done,
    /// Leaves everything as it was.
    Cancel,
}

const ROWS: [&str; 5] = [
    "1234567890",
    "qwertyuiop",
    "asdfghjkl'",
    "zxcvbnm,.?",
    "-_:/@+()&!",
];
/// The part that has the focus when the keyboard comes up.
pub const FIRST: &str = "key g";

/// The name of the keyboard.
pub fn id() -> MenuId {
    "keyboard".into()
}

/// The keyboard with what is written so far.
pub fn menu(texts: &Texts, label: &str, written: &str, capitals: bool) -> UiModel {
    let letter = |small: char| {
        let on_it = if capitals {
            small.to_ascii_uppercase()
        } else {
            small
        };
        key(&format!("key {small}"), &on_it.to_string(), "letter")
            .does(UiAction::new("letter").with("letter", on_it.to_string()))
    };
    let mut rows: Vec<_> = ROWS
        .iter()
        .map(|letters| letters.chars().map(letter))
        .collect();
    let last = [
        key("shift", texts.shift, "shift"),
        key("space", texts.space, "letter").does(UiAction::new("letter").with("letter", " ")),
        key("erase", texts.erase, "erase"),
        key("cancel", texts.cancel, "cancel"),
        key("done", texts.done, "done"),
    ];
    let mut all = vec![
        text("label", Look::Heading, label),
        text("written", Look::Written, &format!("{written}|")),
    ];
    let even =
        |(at, keys): (usize, Vec<Branch>)| row(&format!("row {at}"), keys).with("even", true);
    let letters = rows.drain(..).map(Iterator::collect::<Vec<_>>);
    all.extend(letters.chain([last.to_vec()]).enumerate().map(even));
    UiModel::new(id(), column("all", all).with("wide", true))
}

fn key(id: &str, on_it: &str, does: &str) -> Branch {
    button(id, on_it, UiAction::new(does))
}

/// The key that an action of this menu stands for.
pub fn pressed(action: &UiAction) -> Option<Key> {
    Some(match action.target.as_str() {
        "letter" => Key::Letter(action.args.text("letter")?.to_owned()),
        "shift" => Key::Shift,
        "erase" => Key::Erase,
        "done" => Key::Done,
        "cancel" => Key::Cancel,
        _ => return None,
    })
}
