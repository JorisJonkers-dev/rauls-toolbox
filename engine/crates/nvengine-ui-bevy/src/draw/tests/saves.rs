// SPDX-License-Identifier: GPL-3.0-only

//! The pages with the characters and their saves, as Bevy lays them out: with names of any length and more saves than there is room
//! for, nothing is cut off and nothing lies on something else.

use nvengine_ui::screens::load::{self, Character, Made, Save};
use nvengine_ui::screens::pause::Saved;
use nvengine_ui::screens::start::{LastSave, SavedAt};
use nvengine_ui::{ENGLISH, When};

use super::arranged::{is_over, spelled};
use super::*;
use crate::engine_menus::Playing;

/// The largest letters with which a panel of the older look has room for the longest names. With larger ones it ends before them.
const LONG_NAMES: i64 = 100;

/// The sizes that most screens have, one that is wide and one that is not, and how large the player wants the letters.
const SCREENS: [([u32; 2], i64); 7] = [
    ([1280, 720], 100),
    ([1920, 1080], 100),
    ([2560, 1440], 100),
    ([2520, 1080], 100),
    ([1440, 1080], 100),
    ([1600, 900], 130),
    ([1440, 1080], 160),
];

/// A character with this many saves, with names of so many letters.
fn with_names_of(letters: usize, saves: u32) -> Character {
    let when = When {
        year: 2281,
        month: 9,
        day: 28,
        weekday: Some(3),
        hour: 20,
        minute: 48,
    };
    let save = |number: u32| Save {
        key: format!("ada/save-{number}"),
        // Every second one has a name that the player gave it.
        title: spelled(
            "Before the storm over the dry sea ",
            letters * (number as usize % 2),
        ),
        made: Made::Auto(number),
        is_damaged: number == 5,
        others: vec![spelled("Ben Harrow ", letters); number as usize % 4],
        about: LastSave {
            place: spelled("Saltwell, the square ", letters),
            when: Some(when),
            level: Some(50),
            played: Some(Duration::from_mins(9_999)),
            saved: Some(SavedAt {
                days_ago: number % 3,
                clock: [20, 48],
            }),
            ..LastSave::default()
        },
    };
    Character {
        key: "ada".to_owned(),
        name: spelled("Wilhelmina of the Saltwell bells ", letters),
        is_played: false,
        saves: (0..saves).map(save).collect(),
    }
}

/// So many like this one.
fn others(of: &Character) -> Vec<Character> {
    let other = |number: u32| Character {
        key: number.to_string(),
        ..of.clone()
    };
    (0..30).map(other).collect()
}

/// Every page and every question of one character, and whether it is a page.
fn pages(of: &Character) -> Vec<(bool, UiModel)> {
    let long = nvengine_ui::screens::MOMENT;
    let texts = &ENGLISH;
    let lost = Some(Saved::Until(Duration::from_mins(1_499)));
    let save = &of.saves[1];
    // A field takes no more letters than these.
    let written: String = of.name.chars().take(40).collect();
    let written = written.trim().to_owned();
    vec![
        (true, load::characters(texts, &others(of))),
        (true, load::saves(texts, of)),
        (false, load::save(texts, of, save, lost, long)),
        (false, load::save(texts, of, &of.saves[5], lost, long)),
        (false, load::delete_save(texts, save, long)),
        (false, load::delete_character(texts, of, long)),
        (false, load::name(texts, save, &written, long)),
        (false, load::new_character(texts, &written, long)),
    ]
}

fn open(size: [u32; 2], percent: i64, look: &str, of: &Character, menu: UiModel) -> Laid {
    let mut laid = Laid::empty(size);
    laid.set(LOOK.name(), SettingValue::Text(look.to_owned()));
    laid.set(SIZE.name(), SettingValue::Integer(percent));
    laid.app.insert_resource(Playing {
        // A page of nobody closes.
        characters: others(of).into(),
        ..Playing::default()
    });
    let open = UiRequest::Open(PLAYER, menu);
    laid.menus().handle(&Owner::Engine, open).unwrap();
    laid.menus().use_device(Device::Pad);
    laid.settle();
    laid
}

#[test]
fn no_text_of_the_saves_is_cut_off_or_lies_on_another() {
    let mut wrong = Vec::new();
    for (size, percent) in SCREENS {
        for (letters, saves) in [(9, 8), (60, 30)] {
            let of = with_names_of(letters, saves);
            for look in ["auto", "original"] {
                if look == "original" && letters > 9 && percent > LONG_NAMES {
                    continue;
                }
                for (is_page, menu) in pages(&of) {
                    let name = menu.id.clone();
                    let here = format!("{name} {look} {size:?} at {percent} with {letters}");
                    let mut laid = open(size, percent, look, &of, menu);
                    wrong.extend(laid.what_is_in_the_way(&here));
                    if is_page {
                        // The panel says something else about every row, and the list goes on below.
                        for _ in 0..6 {
                            laid.go(&[Direction::Down]);
                            wrong.extend(laid.what_is_in_the_way(&here));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}: {wrong:#?}", wrong.len());
}

impl Laid {
    /// Every text that is cut off, every two that lie on each other, and how many lines are not seen.
    fn what_is_in_the_way(&mut self, here: &str) -> Vec<String> {
        let texts = self.texts();
        assert!(texts.len() > 2, "{here}: {texts:?}");
        let cut = texts.iter().filter(|text| !text.is_whole);
        let mut wrong: Vec<_> = cut.map(|text| format!("{here}: cut {text:?}")).collect();
        for (at, one) in texts.iter().enumerate() {
            let others = texts[at + 1..].iter().filter(|other| is_over(one, other));
            wrong.extend(others.map(|other| format!("{here}: {one:?} and {other:?}")));
        }
        let flat = self.flat();
        wrong.extend((flat > 0).then(|| format!("{here}: {flat} lines are not seen")));
        wrong
    }

    /// How many boxes shall have a height and have none on the screen.
    fn flat(&mut self) -> usize {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Node, &ComputedNode, &InheritedVisibility)>();
        let all = all.iter(world).filter(|(node, computed, seen)| {
            let has_height = matches!(node.height, bevy::ui::Val::Px(height) if height > 0.0);
            seen.get() && has_height && computed.size().x > 0.0 && computed.size().y < 1.0
        });
        all.count()
    }
}
