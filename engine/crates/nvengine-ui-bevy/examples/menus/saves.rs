// SPDX-License-Identifier: GPL-3.0-only

//! Three made-up characters with their saves, and what the pages do with them. Nothing here is on a disk.

use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::message::MessageReader;
use bevy::ecs::system::ResMut;
use nvengine_ui::screens::load::{Character, Made, Save, Wish};
use nvengine_ui::screens::start::{self, LastSave, SavedAt};
use nvengine_ui::{Owner, UiRequest, When};
use nvengine_ui_bevy::{Answered, Menus, Playing, close_load};

/// The roles of the pictures of the saves.
pub const PICTURES: [&str; 5] = ["last save", "save 1", "save 2", "save 3", "save 4"];

/// How a save came to be, where, how many days ago and at what time, and how many minutes were played.
type Row = (Made, &'static str, u32, [u8; 2], u64);

/// A save on this day of the game, with this picture.
fn save(of: &str, row: Row, day: When, level: u32, picture: usize) -> Save {
    let (made, place, days_ago, clock, minutes) = row;
    Save {
        key: format!("{of}/{made:?}"),
        about: LastSave {
            name: String::new(),
            picture: PICTURES.get(picture).map(|role| (*role).to_owned()),
            place: place.to_owned(),
            when: Some(day),
            moon: None,
            level: Some(level),
            played: Some(Duration::from_mins(minutes)),
            saved: Some(SavedAt { days_ago, clock }),
        },
        made,
        ..Save::default()
    }
}

/// Another day of the same month.
const fn at(month: When, day: u8, hour: u8) -> When {
    When { day, hour, ..month }
}

/// The saves of who plays now.
fn of_ada(month: When) -> Vec<Save> {
    let at = |day, hour| at(month, day, hour);
    let ada = |row, when, level, picture| save("ada", row, when, level, picture);
    let mut saves = vec![
        ada(
            (
                Made::Quick(2),
                "Saltwell, the bell tower",
                0,
                [21, 48],
                1122,
            ),
            at(19, 9),
            14,
            0,
        ),
        ada(
            (
                Made::ByHand(12),
                "Saltwell, the bell tower",
                0,
                [21, 30],
                1105,
            ),
            at(19, 7),
            14,
            1,
        ),
        ada(
            (Made::Auto(1), "Nine Mile House", 0, [20, 52], 1071),
            at(18, 22),
            14,
            2,
        ),
        ada(
            (Made::ByHand(11), "Nine Mile House", 1, [23, 14], 1046),
            at(18, 16),
            13,
            2,
        ),
        ada(
            (Made::Quick(1), "The dry road", 1, [22, 5], 981),
            at(17, 12),
            13,
            3,
        ),
        ada(
            (Made::Auto(3), "Orchard Gate", 3, [19, 40], 902),
            at(15, 8),
            12,
            4,
        ),
        ada(
            (Made::Auto(2), "Orchard Gate", 3, [18, 2], 840),
            at(14, 20),
            12,
            4,
        ),
        ada(
            (Made::ByHand(10), "Orchard Gate", 9, [16, 33], 611),
            at(9, 11),
            9,
            4,
        ),
    ];
    "Before the storm".clone_into(&mut saves[3].title);
    saves[1].others = vec!["Ben Harrow".to_owned(), "Lise".to_owned()];
    saves
}

/// The saves of another one. The second of them is damaged.
fn of_ben(month: When) -> Vec<Save> {
    let at = |day, hour| at(month, day, hour);
    let ben = |row, when, level, picture| save("ben", row, when, level, picture);
    let damaged = Save {
        key: "ben/damaged".to_owned(),
        made: Made::ByHand(5),
        is_damaged: true,
        about: LastSave {
            saved: Some(SavedAt {
                days_ago: 4,
                clock: [0, 12],
            }),
            ..LastSave::default()
        },
        ..Save::default()
    };
    vec![
        ben(
            (Made::ByHand(6), "Low Ferry", 2, [20, 21], 402),
            at(3, 18),
            7,
            3,
        ),
        damaged,
        ben(
            (Made::ByHand(4), "Low Ferry", 12, [21, 9], 377),
            at(2, 6),
            6,
            3,
        ),
    ]
}

/// Somebody who plays now, another one, and a save from before there were characters.
pub fn characters(day: When) -> Vec<Character> {
    let one = |key: &str, name: &str, saves| Character {
        key: key.to_owned(),
        name: name.to_owned(),
        is_played: key == "ada",
        saves,
    };
    let mut old = save("old", (Made::Unknown, "", 61, [17, 45], 0), day, 1, 9);
    "newest".clone_into(&mut old.key);
    old.about = LastSave {
        saved: old.about.saved,
        ..LastSave::default()
    };
    vec![
        one("ada", "Ada Brook", of_ada(day)),
        one("ben", "Ben Harrow", of_ben(day)),
        one("", "", vec![old]),
    ]
}

/// Whoever begins or loads a game is in the village. There is only that one here. A name that he writes and a save that he deletes are
/// other ones until the program ends.
pub fn follow(
    mut answers: MessageReader<'_, '_, Answered>,
    mut menus: ResMut<'_, Menus>,
    mut playing: ResMut<'_, Playing>,
) {
    for Answered(answer) in answers.read() {
        let mut goes = start::Wish::of(answer) == Some(start::Wish::GoOn);
        let mut all = playing.characters.to_vec();
        match Wish::of(answer) {
            Some(Wish::Load(_) | Wish::Begin(_)) => goes = true,
            Some(Wish::Name(key, title)) => {
                let mut saves = all.iter_mut().flat_map(|character| &mut character.saves);
                if let Some(save) = saves.find(|save| save.key == key) {
                    save.title = title;
                }
            }
            Some(Wish::Delete(key)) => {
                for character in &mut all {
                    character.saves.retain(|save| save.key != key);
                }
                all.retain(|character| !character.saves.is_empty());
            }
            Some(Wish::DeleteCharacter(key)) => all.retain(|character| character.key != key),
            _ => {}
        }
        if *playing.characters != *all {
            playing.characters = Arc::from(all);
        }
        if !goes {
            continue;
        }
        close_load(&mut menus);
        for menu in [start::id(), nvengine_ui::screens::pause::id()] {
            if menus.0.has(&Owner::Engine, &menu) {
                let closed = menus.0.handle(&Owner::Engine, UiRequest::Close(menu));
                closed.expect("it is open");
            }
        }
    }
}
