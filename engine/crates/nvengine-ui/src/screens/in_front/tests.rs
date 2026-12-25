// SPDX-License-Identifier: GPL-3.0-only

use nvsim_testkit::id;

use super::*;
use crate::testing::as_text;
use crate::texts::ENGLISH;
use crate::tree::{Limits, Part, UiTree};

fn bell(distance: f32) -> InFront<'static> {
    InFront {
        thing: id(0, 7),
        name: "Old bell",
        using: Using::Take,
        is_owned: false,
        distance,
        reach: 10.0,
    }
}

fn line(thing: &InFront<'_>) -> String {
    let menu = menu(&ENGLISH, Some(thing), Some(thing.thing));
    menu.map_or_default(|menu| as_text(&menu))
}

#[test]
fn it_is_one_line_with_the_action_and_the_name_or_nothing() {
    assert_eq!(line(&bell(3.0)), "Take: Old bell");
    let using = |using, name| {
        line(&InFront {
            name,
            using,
            ..bell(3.0)
        })
    };
    assert_eq!(using(Using::Talk, "Ada"), "Talk: Ada");
    assert_eq!(using(Using::Open, "Cellar\ndoor"), "Open: Cellar door");
    assert_eq!(using(Using::Use, " "), "Use");
    let long = using(Using::Use, &"bell ".repeat(900));
    assert_eq!((long.lines().count(), long.chars().count()), (1, 45));
    let owned = InFront {
        is_owned: true,
        ..bell(3.0)
    };
    assert_eq!(line(&owned), "! Take: Old bell");
    assert_eq!(menu(&ENGLISH, None, Some(id(0, 7))), None);
}

#[test]
fn it_does_not_flicker_at_the_border_of_the_reach() {
    // The player sways, and the thing is a bit nearer and a bit farther away than the border in turn.
    let mut before = None;
    let mut seen = Vec::new();
    let sways = |around: f32| (0..6).map(move |at: u8| around + 0.4 * f32::from(at % 2) - 0.2);
    let way = [sways(10.0), sways(9.0), sways(10.0), sways(9.0)];
    for distance in way.into_iter().flatten() {
        let menu = menu(&ENGLISH, Some(&bell(distance)), before);
        before = menu.is_some().then(|| id(0, 7));
        seen.push(menu.is_some());
        assert!(menu.is_none() || distance <= 10.0, "it promises too much");
    }
    seen.dedup();
    assert_eq!(seen, [false, true, false, true]);
}

#[test]
fn another_thing_has_to_come_near_by_itself() {
    let other = InFront {
        thing: id(0, 8),
        ..bell(9.5)
    };
    assert!(menu(&ENGLISH, Some(&other), Some(id(0, 8))).is_some());
    assert!(menu(&ENGLISH, Some(&other), Some(id(0, 7))).is_none());
    // A distance that is none shows nothing.
    assert!(menu(&ENGLISH, Some(&bell(f32::NAN)), None).is_none());
}

#[test]
fn nothing_in_it_can_have_the_focus() {
    let menu = menu(&ENGLISH, Some(&bell(3.0)), None).unwrap();
    let tree = UiTree::check(&menu, &Limits::OF_THE_ENGINE).unwrap();
    assert!(!tree.parts().iter().any(Part::is_used));
}
