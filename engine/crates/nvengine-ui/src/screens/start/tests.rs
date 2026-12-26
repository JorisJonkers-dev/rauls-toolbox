// SPDX-License-Identifier: GPL-3.0-only

use super::super::MOMENT;
use super::*;
use crate::places::Direction::Down;
use crate::testing::Screen;
use crate::texts::ENGLISH;

const ALL: Can = Can {
    go_on: May::Yes,
    new_game: May::Yes,
    load: May::Yes,
    credits: May::Yes,
    added_content: May::Yes,
};

fn wish(answers: &[UiAnswer]) -> Option<Wish> {
    assert!(answers.len() < 2);
    answers.first().map(|answer| Wish::of(answer).unwrap())
}

#[test]
fn the_entries_are_in_the_order_of_the_original_below_the_name_of_the_world() {
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(menu(&ENGLISH, "Nine Bells", ALL));
    assert_eq!(
        seen,
        "# Nine Bells\n> [Go on]\n  [New game]\n  [Load]\n  [Settings]\n  [Credits]\n  [Added content]\n  [End]"
    );
    // A world without a name shows that of the engine.
    let seen = screen.show(menu(&ENGLISH, " ", ALL));
    assert!(
        seen.starts_with(&format!("# {}\n", ENGLISH.engine)),
        "{seen}"
    );
}

#[test]
fn every_entry_is_reached_and_does_what_it_says() {
    let mut screen = Screen::with_lists_of(3);
    screen.show(menu(&ENGLISH, "", ALL));
    screen.reaches_everything();
    screen.show(menu(&ENGLISH, "", ALL));
    let entries = [
        Wish::Ask(About::GoOn),
        Wish::NewGame,
        Wish::Load,
        Wish::Settings,
        Wish::Credits,
        Wish::AddedContent,
        Wish::Ask(About::End),
    ];
    for entry in entries {
        assert_eq!(wish(&screen.press()), Some(entry));
        screen.go(&[Down]);
    }
    assert_eq!(wish(&screen.back()), Some(Wish::Ask(About::End)));
}

#[test]
fn without_a_saved_game_going_on_is_there_and_says_why_it_does_nothing() {
    let can = Can {
        go_on: May::NotNow,
        ..ALL
    };
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(menu(&ENGLISH, "", can));
    assert_eq!(screen.focus(), "go-on");
    assert!(seen.contains(ENGLISH.nothing_saved), "{seen}");
    assert_eq!(screen.press(), []);
    screen.reaches_everything();
}

#[test]
fn only_an_entry_that_needs_a_saved_game_says_that_there_is_none() {
    let can = Can {
        go_on: May::NotNow,
        new_game: May::NotNow,
        load: May::NotNow,
        credits: May::NotNow,
        added_content: May::NotNow,
    };
    let mut screen = Screen::with_lists_of(99);
    screen.show(menu(&ENGLISH, "", can));
    for (entry, why) in [
        ("go-on", ENGLISH.nothing_saved),
        ("new-game", ENGLISH.not_now),
        ("load", ENGLISH.nothing_saved),
        ("credits", ENGLISH.not_now),
        ("added-content", ENGLISH.not_now),
    ] {
        while screen.focus() != entry {
            screen.go(&[Down]);
        }
        assert!(screen.sees().contains(why), "{}", screen.sees());
        assert_eq!(screen.press(), []);
    }
}

#[test]
fn going_on_and_the_end_ask_first_and_whoever_presses_twice_does_not_answer() {
    for (about, first, second) in [
        (About::GoOn, Wish::GoOn, Wish::Stay),
        (About::End, Wish::Stay, Wish::End),
    ] {
        let mut screen = Screen::with_lists_of(99);
        let new = screen.show(question(&ENGLISH, about, Duration::ZERO));
        assert_eq!(wish(&screen.press()), None);
        assert_eq!(wish(&screen.back()), Some(Wish::Stay));
        assert_eq!(screen.show(question(&ENGLISH, about, MOMENT)), new);
        screen.reaches_everything();
        assert_eq!(wish(&screen.press()), Some(first));
        screen.go(&[Down]);
        assert_eq!(wish(&screen.press()), Some(second));
    }
}

#[test]
fn only_what_was_done_in_these_menus_is_a_wish() {
    let answer = |owner: Owner, menu: MenuId, action: UiAction| UiAnswer {
        owner,
        player: crate::PlayerId(1),
        menu,
        did: Did::Used {
            node: "end".into(),
            action,
            value: None,
        },
    };
    for (wish, _) in Wish::ALL {
        let done = answer(Owner::Engine, id(), wish.action());
        assert_eq!(Wish::of(&done), Some(wish));
        let of_mod = Owner::Mod("bells".parse().unwrap());
        assert_eq!(Wish::of(&answer(of_mod, id(), wish.action())), None);
        let elsewhere = answer(Owner::Engine, "pause".into(), wish.action());
        assert_eq!(Wish::of(&elsewhere), None);
    }
}
