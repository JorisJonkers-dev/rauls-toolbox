// SPDX-License-Identifier: GPL-3.0-only

use super::super::MOMENT;
use super::super::start::SavedAt;
use super::*;
use crate::moment::When;
use crate::places::Direction::{Down, Up};
use crate::testing::Screen;
use crate::texts::ENGLISH;

fn save_of(key: &str, made: Made, days_ago: u32) -> Save {
    Save {
        key: key.to_owned(),
        made,
        about: LastSave {
            picture: Some(format!("picture {key}")),
            place: "Saltwell".to_owned(),
            when: Some(When {
                year: 2281,
                month: 10,
                day: 19,
                weekday: None,
                hour: 9,
                minute: 30,
            }),
            level: Some(7),
            played: Some(Duration::from_mins(102)),
            saved: Some(SavedAt {
                days_ago,
                clock: [23, 14],
            }),
            ..LastSave::default()
        },
        ..Save::default()
    }
}

fn ada() -> Character {
    let damaged = Save {
        key: "a/save-3".to_owned(),
        made: Made::ByHand(3),
        is_damaged: true,
        ..Save::default()
    };
    let named = Save {
        title: "  The well\nat noon ".to_owned(),
        others: vec!["Ben".to_owned(), "Cleo".to_owned()],
        ..save_of("a/save-2", Made::ByHand(2), 1)
    };
    Character {
        key: "a".to_owned(),
        name: "Ada".to_owned(),
        is_played: true,
        saves: vec![damaged, named, save_of("a/quick-1", Made::Quick(1), 12)],
    }
}

fn nobody() -> Character {
    Character {
        saves: vec![save_of("newest", Made::Unknown, 3)],
        ..Character::default()
    }
}

fn wish(answers: &[UiAnswer]) -> Option<Wish> {
    assert!(answers.len() < 2);
    answers.first().map(|answer| Wish::of(answer).unwrap())
}

/// The keys of what was chosen, for each of these entries from the first one down.
fn wishes(screen: &mut Screen, many: usize) -> Vec<Wish> {
    (0..many)
        .map(|_| {
            let one = wish(&screen.press()).unwrap();
            screen.go(&[Down]);
            one
        })
        .collect()
}

/// Everything that the panel says about a row.
fn told(menu: &UiModel, row: &str) -> String {
    let row = menu.nodes.iter().find(|node| node.id.as_str() == row);
    format!("{:?}", row.unwrap().kind.values)
}

#[test]
fn the_characters_come_first_and_each_opens_its_saves() {
    let mut screen = Screen::with_lists_of(99);
    let all = [ada(), nobody()];
    let menu = characters(&ENGLISH, &all);
    let seen = screen.show(menu.clone());
    let expected = "# Load game\n> [Ada] Playing now\n  [Unknown character] 3 days ago\n  [Back]";
    assert!(seen.starts_with(expected), "{seen}");
    // The damaged save is the newest, and what is known is that of the one before it.
    let told = told(&menu, "character a");
    for word in ["Saltwell", "Last played", "Yesterday, 23:14", "1 h 42 min"] {
        assert!(told.contains(word), "{word}: {told}");
    }
    let open = |key: &str| Wish::Open(key.to_owned());
    assert_eq!(wishes(&mut screen, 3), [open("a"), open(""), Wish::Back]);
    assert_eq!(wish(&screen.back()), Some(Wish::Back));
}

#[test]
fn the_saves_of_one_have_their_names_and_a_damaged_one_says_so() {
    let mut screen = Screen::with_lists_of(99);
    let menu = saves(&ENGLISH, &ada());
    let seen = screen.show(menu.clone());
    let expected = "# Ada\n> [Save 3] Damaged\n  [The well at noon] Yesterday, 23:14\n  [Quicksave 1] 12 days ago\n  \
                    [Delete character]\n  [Back]";
    assert!(seen.starts_with(expected), "{seen}");
    let choose = |key: &str| Wish::Choose(key.to_owned());
    let expected = [
        choose("a/save-3"),
        choose("a/save-2"),
        choose("a/quick-1"),
        Wish::AskDeleteCharacter("a".to_owned()),
    ];
    assert_eq!(wishes(&mut screen, 4), expected);
    // Its own name does not hide which one it is, nor who was there.
    let told = told(&menu, &row_of("save", "a/save-2"));
    for word in ["Save 2", "Ben, Cleo", "19 October 2281, 09:30"] {
        assert!(told.contains(word), "{word}: {told}");
    }
    let seen = Screen::with_lists_of(99).show(saves(&ENGLISH, &nobody()));
    assert!(
        seen.starts_with("# Unknown character\n> [newest] 3 days ago"),
        "{seen}"
    );
}

#[test]
fn before_a_save_is_loaded_the_player_hears_what_he_loses() {
    let of = ada();
    let [damaged, named, _] = &of.saves[..] else {
        unreachable!()
    };
    let shown = |save_: &Save, saved, open_for| {
        let mut screen = Screen::with_lists_of(99);
        let seen = screen.show(save(&ENGLISH, &of, save_, saved, open_for));
        (screen, seen)
    };
    let twelve = Saved::Until(Duration::from_mins(12));
    let (mut screen, seen) = shown(named, Some(twelve), MOMENT);
    let expected = "# The well at noon\nAda \u{b7} Yesterday, 23:14\nLast saved 12 min ago. Unsaved progress will be \
                    lost.\n> [Load]\n  [Rename]\n  [Delete]\n  [Cancel]";
    assert_eq!(seen, expected);
    let key = || "a/save-2".to_owned();
    let expected = [
        Wish::Load(key()),
        Wish::AskName(key()),
        Wish::AskDelete(key()),
        Wish::Back,
    ];
    assert_eq!(wishes(&mut screen, 4), expected);
    // A key for one of them says the same.
    for wish in expected {
        assert_eq!(Wish::of(&wish.answer(PlayerId(0))), Some(wish));
    }

    // No game runs, so there is nothing to lose. Whoever presses twice loads nothing.
    let (mut screen, seen) = shown(named, None, Duration::ZERO);
    assert!(!seen.contains("lost"), "{seen}");
    assert_eq!(wish(&screen.press()), None);
    assert_eq!(wish(&screen.back()), Some(Wish::Back));
    // A damaged one can only go.
    let (_, seen) = shown(damaged, None, MOMENT);
    let expected = "# Save 3\n! This save is damaged and can't be loaded.\n> [Delete]\n  [Cancel]";
    assert_eq!(seen, expected);
}

#[test]
fn nothing_is_deleted_without_a_question_that_says_how_much_it_is() {
    let of = ada();
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(delete_character(&ENGLISH, &of, MOMENT));
    assert!(
        seen.starts_with("# Delete Ada?\n3 saves will be deleted.\n"),
        "{seen}"
    );
    assert!(seen.ends_with("> [Cancel]\n  [Delete]"), "{seen}");
    let all = [Wish::Back, Wish::DeleteCharacter("a".to_owned())];
    assert_eq!(wishes(&mut screen, 2), all);
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(delete_save(&ENGLISH, &of.saves[2], MOMENT));
    assert!(seen.starts_with("# Delete Quicksave 1?\n"), "{seen}");
    let all = [Wish::Back, Wish::Delete("a/quick-1".to_owned())];
    assert_eq!(wishes(&mut screen, 2), all);
}

#[test]
fn a_name_is_written_and_whoever_does_not_care_presses_once() {
    let mut screen = Screen::with_lists_of(99);
    let first = next_name(&ENGLISH, 1);
    let seen = screen.show(new_character(&ENGLISH, &first, MOMENT));
    assert!(
        seen.contains("Character 2") && seen.contains("> [Start]"),
        "{seen}"
    );
    let begins = Wish::Begin("Character 2".to_owned());
    assert_eq!(wish(&screen.press()), Some(begins));
    screen.go(&[Up]);
    assert_eq!(wish(&screen.press()), None);
    screen.write(" the Elder ");
    let written = "Character 2 the Elder ";
    assert_eq!(
        wish(&screen.press()),
        Some(Wish::Written(written.to_owned()))
    );
    // The owner shows it again with what stands there now.
    screen.show(new_character(&ENGLISH, written, MOMENT));
    screen.go(&[Down]);
    let begins = Wish::Begin("Character 2 the Elder".to_owned());
    assert_eq!(wish(&screen.press()), Some(begins));

    let mut screen = Screen::with_lists_of(99);
    screen.show(name(&ENGLISH, &ada().saves[1], "Noon", MOMENT));
    let named = Wish::Name("a/save-2".to_owned(), "Noon".to_owned());
    assert_eq!(wish(&screen.press()), Some(named));
}

#[test]
fn a_key_of_any_length_has_a_row_with_its_picture() {
    let long = format!("0123456789abcdef/{}", "x".repeat(64));
    let of = Character {
        saves: vec![
            save_of(&long, Made::Unknown, 0),
            save_of("short", Made::Unknown, 0),
        ],
        ..ada()
    };
    let menu = saves(&ENGLISH, &of);
    let mut screen = Screen::with_lists_of(99);
    screen.show(menu.clone());
    assert_eq!(wish(&screen.press()), Some(Wish::Choose(long.clone())));
    for save in &of.saves {
        let row = row_of("save", &save.key);
        let picture = menu
            .nodes
            .iter()
            .find(|node| node.id.as_str() == picture_of(&row));
        let role = picture.unwrap().kind.values.text("role");
        assert_eq!(role, Some(&*format!("picture {}", save.key)));
    }
}
