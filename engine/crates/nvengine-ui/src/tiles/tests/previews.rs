// SPDX-License-Identifier: GPL-3.0-only

//! The preview of an option of the picture in the settings out of a file, which has no place for it.

use super::*;
use crate::Keys;
use crate::screens::settings::{AFTER, APPLY, BEFORE, Preview, WHOLE};

const OPTION: &str = "render.god-rays";
const SPLIT: &str = "preview split";

/// The settings with an option of the picture. With a preview the option has facts, and with something tried there is a button to
/// keep it.
fn settings_with(is_drawn: bool, is_tried: bool) -> UiModel {
    let row = |name: &str| Setting {
        name: name.to_owned(),
        parts: vec![
            parts::slider(name, name, 40, [0, 100, 5])
                .does(UiAction::new("set"))
                .known(&[["Now", "20"], ["Time", "2 ms"]]),
        ],
    };
    let preview = is_drawn.then(|| Preview {
        split: (50, UiAction::new("split")),
        enlarged: 3,
        whole: UiAction::new("whole"),
    });
    let apply = is_tried.then(|| UiAction::new("apply"));
    settings::menu_with_preview(
        &ENGLISH,
        Game::NewVegas,
        vec![row(OPTION), row("audio.volume")],
        (preview, apply),
        (UiAction::new, UiAction::new("back")),
    )
}

fn front(hand: Hand) -> Front {
    let menus = screens::screens(hand);
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.host.use_keys(Keys {
        preview: "F".to_owned(),
        apply: "E".to_owned(),
        ..Keys::new()
    });
    front.open(&settings_with(false, false));
    front.goes_to_the_names();
    for (part, is_page) in [("page display", true), (OPTION, false)] {
        for _ in 0..30 {
            if front.focus() == part {
                break;
            }
            front.go(Direction::Down);
        }
        assert_eq!(front.focus(), part);
        if is_page {
            front.press();
        }
    }
    front
}

fn pictures(front: &Front) -> [bool; 2] {
    let decor = front.seen().decor.iter();
    let roles: Vec<_> = decor
        .filter_map(|decor| match &decor.what {
            Drawn::Picture(picture) => match &picture.from {
                Source::Free(role) => Some(role.as_str()),
                Source::Game(_) => None,
            },
            _ => None,
        })
        .collect();
    [BEFORE, AFTER].map(|role| roles.contains(&role))
}

fn meet(one: Rect, other: Rect) -> bool {
    one.left < other.right()
        && other.left < one.right()
        && one.top < other.bottom()
        && other.top < one.bottom()
}

#[test]
fn a_preview_stands_beside_the_options_of_a_file() {
    for hand in [Hand::Right, Hand::Left] {
        let mut front = front(hand);
        // Whoever draws it has to know its size before.
        let place = front
            .seen()
            .preview
            .expect("there is room beside the options");
        assert_eq!(pictures(&front), [false; 2]);
        front.put(&settings_with(true, true));
        front.draw();
        let seen = front.seen();
        assert_eq!(seen.preview, Some(place), "it stays where it was");
        assert_eq!(pictures(&front), [true; 2]);
        assert_eq!(seen.placed[&SPLIT.into()].rect, place);
        let words = front.words();
        for word in [
            "E) Apply",
            "F) Full screen",
            "Now: 20",
            "Time: 2 ms",
            "Before",
            "After",
        ] {
            assert!(words.contains(&word), "{word} is not in {words:?}");
        }
        // Nothing of the file is below it, and the buttons are beside each other below it.
        let of_the_file = seen
            .placed
            .iter()
            .filter(|(id, _)| !id.as_str().starts_with("preview"));
        for (id, other) in of_the_file.filter(|(_, other)| other.clip.is_none()) {
            assert!(!meet(other.rect, place), "{id}");
        }
        let [whole, apply] = [WHOLE, APPLY].map(|id| seen.placed[&id.into()].rect);
        assert!(whole.top > place.bottom() && !meet(whole, apply));
        // A picture that is shown larger says so.
        assert!(seen.placed.contains_key(&settings::ENLARGED.into()));
    }
}

#[test]
fn the_directions_lead_to_the_preview_of_a_file_and_its_buttons() {
    let mut front = front(Hand::Left);
    front.put(&settings_with(true, true));
    front.draw();
    // The rows of the options take left and right for themselves, so it goes here and there.
    let mut reached = BTreeSet::new();
    let mut number = 7_u32;
    for _ in 0..1000 {
        number = number.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let ways = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];
        reached.insert(front.go(ways[(number >> 16) as usize % 4]));
    }
    for part in [SPLIT, WHOLE, APPLY] {
        assert!(reached.contains(part), "{part} is not in {reached:?}");
    }
}

#[test]
fn the_key_of_apply_works_wherever_the_focus_is() {
    let mut front = front(Hand::Left);
    front.put(&settings_with(true, true));
    front.draw();
    // The second one is an option of the game that this engine does not have yet.
    for part in [OPTION, "graphics.brightness"] {
        if front.focus() != part {
            front.go(Direction::Up);
        }
        assert_eq!(front.focus(), part);
        front.host.answers();
        front.host.use_button(&APPLY.into());
        let answers = front.host.answers();
        let is_applied = |answer: &UiAnswer| matches!(&answer.did, crate::Did::Used { action, .. } if action.target == "apply");
        assert!(answers.iter().any(is_applied), "{part}: {answers:?}");
    }
}

#[test]
fn what_is_tried_can_be_applied_beside_an_option_without_a_preview() {
    let mut front = front(Hand::Right);
    front.put(&settings_with(false, true));
    front.draw();
    assert_eq!(pictures(&front), [false; 2]);
    let words = front.words();
    assert!(words.contains(&"E) Apply"), "{words:?}");
    assert!(!words.contains(&"F) Full screen"), "{words:?}");
}
