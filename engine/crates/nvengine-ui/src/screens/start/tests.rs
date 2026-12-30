// SPDX-License-Identifier: GPL-3.0-only

use super::super::MOMENT;
use super::*;
use crate::places::Direction::{Down, Up};
use crate::testing::Screen;
use crate::texts::ENGLISH;

const ALL: Can = Can {
    go_on: May::Yes,
    new_game: May::Yes,
    load: May::Yes,
    together: May::Yes,
    credits: May::Yes,
    added_content: May::Yes,
};

/// The first screen of this world, on which nothing is known about the saves.
fn of(name: &str, can: Can) -> UiModel {
    let start = Start {
        name,
        can,
        ..Start::default()
    };
    menu(&ENGLISH, &start)
}

fn wish(answers: &[UiAnswer]) -> Option<Wish> {
    assert!(answers.len() < 2);
    answers.first().map(|answer| Wish::of(answer).unwrap())
}

#[test]
fn the_entries_are_in_the_order_of_the_original_below_the_name_of_the_world() {
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(of("Nine Bells", ALL));
    assert_eq!(
        seen,
        "# Nine Bells\n> [Continue]\n  [New game]\n  [Load game]\n  [Multiplayer]\n  [Settings]\n  [Credits]\n  \
         [Downloadable content]\n  [Quit]"
    );
    // Without a list of that content there is no entry for it.
    let can = Can {
        added_content: May::NotBuilt,
        ..ALL
    };
    let seen = screen.show(of("Nine Bells", can));
    assert!(!seen.contains(ENGLISH.added_content), "{seen}");
    // A world without a name shows that of the engine.
    let seen = screen.show(of(" ", ALL));
    assert!(
        seen.starts_with(&format!("# {}\n", ENGLISH.engine)),
        "{seen}"
    );
}

#[test]
fn it_says_what_is_known_about_the_last_save_and_nothing_else() {
    let when = When {
        year: 2281,
        month: 10,
        day: 19,
        weekday: None,
        hour: 9,
        minute: 30,
    };
    let save = LastSave {
        name: String::new(),
        picture: Some("last save".to_owned()),
        place: "Saltwell, the square".to_owned(),
        when: Some(when),
        moon: Some(Moon {
            lit: 38,
            grows: true,
        }),
        level: Some(7),
        played: Some(Duration::from_mins(14 * 60 + 22)),
        saved: Some(SavedAt {
            days_ago: 0,
            clock: [8, 51],
        }),
    };
    let start = |save, saves| Start {
        name: "Nine Bells",
        line: "Nine bells and one rope",
        can: ALL,
        saves,
        last_save: Some(save),
        mods: Some(1),
    };
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(menu(&ENGLISH, &start(&save, Some(12))));
    assert!(
        seen.starts_with("# Nine Bells\nNine bells and one rope\n"),
        "{seen}"
    );
    assert!(seen.contains("[Load game] 12\n"), "{seen}");
    let known = "Saltwell, the square\n19 October 2281, 09:30\nMoon: 38% lit\nLevel 7  14 h 22 min played  Saved \
                 today, 08:51\n1 mod enabled";
    assert!(seen.ends_with(known), "{seen}");
    // It says whose it is, above the place.
    let named = LastSave {
        name: "Ada".to_owned(),
        ..save.clone()
    };
    let seen = screen.show(menu(&ENGLISH, &start(&named, None)));
    let known = "Ada\nSaltwell, the square\n19 October 2281, 09:30\n";
    assert!(seen.contains(known), "{seen}");
    // Somebody only knows where it is.
    let save = LastSave {
        place: "Saltwell".to_owned(),
        ..LastSave::default()
    };
    let seen = screen.show(menu(&ENGLISH, &start(&save, None)));
    assert!(
        seen.ends_with("  [Quit]\nSaltwell\n1 mod enabled"),
        "{seen}"
    );
}

#[test]
fn a_day_of_the_player_is_said_in_words() {
    let at = |days_ago| SavedAt {
        days_ago,
        clock: [23, 4],
    };
    assert_eq!(at(0).say(&ENGLISH), "Saved today, 23:04");
    assert_eq!(at(1).say(&ENGLISH), "Saved yesterday, 23:04");
    assert_eq!(at(40).say(&ENGLISH), "Saved 40 days ago");
}

#[test]
fn every_entry_is_reached_and_does_what_it_says() {
    let mut screen = Screen::with_lists_of(3);
    screen.show(of("", ALL));
    screen.reaches_everything();
    screen.show(of("", ALL));
    let entries = [
        Wish::Ask(About::GoOn),
        Wish::NewGame,
        Wish::Load,
        Wish::Together,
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
    screen.show(of("", can));
    // It begins with the first entry that does something.
    assert_eq!(screen.focus(), "new-game");
    assert_eq!(screen.go(&[Up]), "go-on");
    let seen = screen.sees();
    assert!(seen.contains(ENGLISH.nothing_saved), "{seen}");
    assert_eq!(screen.press(), []);
    screen.reaches_everything();
}

#[test]
fn going_on_has_the_focus_as_soon_as_the_saved_games_are_known() {
    let can = Can {
        go_on: May::NotNow,
        ..ALL
    };
    let begins = || {
        let mut screen = Screen::with_lists_of(99);
        screen.show(of("", can));
        screen
    };
    let mut screen = begins();
    screen.show(of("", ALL));
    assert_eq!(screen.focus(), "go-on");
    // Whoever went to another entry stays there.
    let mut screen = begins();
    screen.go(&[Down, Down]);
    let focus = screen.focus().to_owned();
    screen.show(of("", ALL));
    assert_eq!(screen.focus(), focus);
}

#[test]
fn only_an_entry_that_needs_a_saved_game_says_that_there_is_none() {
    let can = Can {
        go_on: May::NotNow,
        new_game: May::NotNow,
        load: May::NotNow,
        together: May::NotNow,
        credits: May::NotNow,
        added_content: May::NotNow,
    };
    let mut screen = Screen::with_lists_of(99);
    screen.show(of("", can));
    screen.go(&[Up; 8]);
    for (entry, why) in [
        ("go-on", ENGLISH.nothing_saved),
        ("new-game", ENGLISH.not_now),
        ("load", ENGLISH.nothing_saved),
        ("multiplayer", ENGLISH.not_now),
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
