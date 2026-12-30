// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::testing::as_text;
use crate::texts::ENGLISH;
use crate::tree::{Limits, UiTree};

fn full() -> Display {
    Display {
        health: Some([120, 200]),
        action_points: Some([65, 80]),
        has_compass: true,
        has_crosshair: true,
        line: Some(Line {
            key: "E".to_owned(),
            does: "Open".to_owned(),
            name: "Cellar\ndoor".to_owned(),
            is_owned: false,
        }),
        messages: vec!["Taken: Old  bell".to_owned()],
    }
}

fn text_of(display: &Display) -> String {
    as_text(&menu(&ENGLISH, display))
}

#[test]
fn it_says_what_somebody_knows_and_nothing_else() {
    let all = "HP: 120/200\nAP: 65/80\nCompass\n+\nE)\nOpen\nCellar door\nTaken: Old bell";
    assert_eq!(text_of(&full()), all);
    assert_eq!(text_of(&Display::default()), "");
    let only = Display {
        health: Some([0, 100]),
        ..Display::default()
    };
    assert_eq!(text_of(&only), "HP: 0/100");
}

#[test]
fn a_thing_of_somebody_else_warns_in_every_word_of_its_line() {
    let mut display = full();
    display.line.as_mut().unwrap().is_owned = true;
    let warned = text_of(&display);
    let warned: Vec<_> = warned
        .lines()
        .filter(|line| line.starts_with('!'))
        .collect();
    assert_eq!(warned, ["! +", "! E)", "! Open", "! Cellar door"]);
    // Nothing can be used, so the crosshair says that too.
    display.line = None;
    let tree = UiTree::check(&menu(&ENGLISH, &display), &Limits::OF_THE_ENGINE).unwrap();
    let crosshair = tree.find(&"crosshair".into()).unwrap();
    assert!(tree.parts()[crosshair].off);
    assert_eq!(tree.find(&"use".into()), None);
}

#[test]
fn the_newest_messages_stay_and_each_is_one_line() {
    let messages = ["One", "Two\nlines", "Three", "Four"].map(str::to_owned);
    let display = Display {
        messages: messages.to_vec(),
        ..Display::default()
    };
    assert_eq!(text_of(&display), "Two lines\nThree\nFour");
}

#[test]
fn whoever_plays_cannot_be_led_into_it() {
    let tree = UiTree::check(&menu(&ENGLISH, &full()), &Limits::OF_THE_ENGINE).unwrap();
    assert!(tree.parts().iter().all(|part| !part.is_used()));
}
