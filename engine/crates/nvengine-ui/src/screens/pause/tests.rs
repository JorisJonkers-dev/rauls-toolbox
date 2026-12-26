// SPDX-License-Identifier: GPL-3.0-only

use super::super::MOMENT;
use super::*;
use crate::places::Direction::{Down, Up};
use crate::testing::Screen;
use crate::texts::ENGLISH;

const ALL: Can = Can {
    save: May::Yes,
    load: May::Yes,
    help: May::Yes,
    together: May::Yes,
    added_content: May::Yes,
};

/// The pause of whoever plays with these, with nothing beside the entries.
fn of(company: Company, can: Can) -> UiModel {
    let pause = Pause {
        company,
        can,
        saved: Saved::All,
        ..Pause::default()
    };
    menu(&ENGLISH, &pause)
}

fn wish(answers: &[UiAnswer]) -> Option<Wish> {
    assert!(answers.len() < 2);
    answers.first().map(|answer| Wish::of(answer).unwrap())
}

fn minutes(minutes: u64) -> Duration {
    Duration::from_secs(60 * minutes)
}

#[test]
fn the_entries_are_in_the_order_of_the_original_and_with_others_it_says_that_they_play_on() {
    let entries = "  [Save game]\n  [Load game]\n  [Multiplayer]\n  [Settings]\n  [Help]\n  \
                   [Downloadable content]\n  [Quit to main menu]\n  [Quit to desktop]\nAll progress is saved.";
    let mut screen = Screen::with_lists_of(99);
    let alone = screen.show(of(Company::Alone, ALL));
    assert_eq!(alone, format!("# Paused\n> [Resume]\n{entries}"));
    for company in [Company::Host, Company::Guest] {
        let seen = screen.show(of(company, ALL));
        let others = ENGLISH.others_play_on;
        assert_eq!(seen, format!("# Paused\n{others}\n> [Resume]\n{entries}"));
    }
}

#[test]
fn beside_the_entries_is_what_somebody_knows_and_nothing_else() {
    let quest = Quest {
        name: "The silent bell".to_owned(),
        goals: vec![
            ("Climb the tower".to_owned(), true),
            ("Find a rope".to_owned(), false),
        ],
    };
    let all = Here {
        place: Some("Saltwell".to_owned()),
        when: Some(When {
            year: 2281,
            month: 10,
            day: 19,
            weekday: Some(3),
            hour: 9,
            minute: 30,
        }),
        moon: Some(Moon {
            lit: 38,
            grows: true,
        }),
        weather: Some("clear".to_owned()),
        quest: Some(quest),
        health: Some([186, 220]),
        action_points: Some([71, 85]),
        level: Some((7, [1_340, 2_050])),
    };
    let shown = |here: &Here| {
        let pause = Pause {
            saves: Some(12),
            players: Some(2),
            company: Company::Host,
            can: ALL,
            saved: Saved::Until(minutes(4)),
            here,
        };
        Screen::with_lists_of(99).show(menu(&ENGLISH, &pause))
    };
    let seen = shown(&all);
    assert!(seen.contains("[Load game] 12\n"), "{seen}");
    assert!(seen.contains("[Multiplayer] 2 online\n"), "{seen}");
    let known = "Saltwell\nWednesday 19 October 2281, clear\n09:30\nMoon: 38% lit\nCurrent quest\nThe silent bell\n\
                 [x] Climb the tower\n[ ] Find a rope\nHealth: 186/220  Action points: 71/85  Level 7: 1340/2050\n\
                 Last saved 4 min ago";
    assert!(seen.ends_with(known), "{seen}");
    // The weather alone is the line below the place.
    let some = Here {
        weather: all.weather,
        health: all.health,
        ..Here::default()
    };
    let seen = shown(&some);
    assert!(
        seen.ends_with("[Quit to desktop]\nclear\nHealth: 186/220\nLast saved 4 min ago"),
        "{seen}"
    );
}

#[test]
fn every_entry_is_reached_and_a_step_back_goes_on() {
    let mut screen = Screen::with_lists_of(3);
    screen.show(of(Company::Host, ALL));
    screen.reaches_everything();
    screen.show(of(Company::Alone, ALL));
    // Leaving asks first.
    let entries = [
        Wish::GoOn,
        Wish::Save,
        Wish::Load,
        Wish::Together,
        Wish::Settings,
        Wish::Help,
        Wish::AddedContent,
        Wish::Ask(Leaving::ToFirstScreen),
        Wish::Ask(Leaving::End),
    ];
    for entry in entries {
        assert_eq!(wish(&screen.press()), Some(entry));
        screen.go(&[Down]);
    }
    assert_eq!(wish(&screen.back()), Some(Wish::GoOn));
}

#[test]
fn what_cannot_be_done_now_keeps_its_place_and_says_why() {
    let mut screen = Screen::with_lists_of(99);
    let can = Can {
        save: May::NotNow,
        load: May::NotNow,
        ..Can::default()
    };
    screen.show(of(Company::Alone, can));
    let places = screen.places();
    assert_eq!(screen.press_at("save", &places), []);
    for (entry, why) in [
        ("save", ENGLISH.cannot_save_now),
        ("load", ENGLISH.nothing_saved),
        ("help", ENGLISH.not_built),
    ] {
        while screen.focus() != entry {
            screen.go(&[Down]);
        }
        assert_eq!(screen.press(), []);
        assert!(screen.sees().contains(why), "{}", screen.sees());
    }
    screen.reaches_everything();
    // It becomes possible while the player is there, and nothing moves.
    screen.show(of(Company::Alone, ALL));
    assert_eq!(screen.focus(), "help");
    let save = &"save".into();
    assert_eq!(screen.places().parts[save].top, places.parts[save].top);
    assert_eq!(screen.go(&[Up, Up, Up, Up]), "save");
    assert_eq!(wish(&screen.press()), Some(Wish::Save));
}

#[test]
fn help_and_added_content_say_why_they_do_nothing_now() {
    let can = Can {
        help: May::NotNow,
        added_content: May::NotNow,
        ..ALL
    };
    let mut screen = Screen::with_lists_of(99);
    screen.show(of(Company::Alone, can));
    for entry in ["help", "added-content"] {
        while screen.focus() != entry {
            screen.go(&[Down]);
        }
        assert!(screen.sees().contains(ENGLISH.not_now), "{}", screen.sees());
        assert_eq!(screen.press(), []);
    }
}

#[test]
fn the_question_says_what_is_not_saved_and_who_plays_on() {
    let seen = |company, saved| {
        let menu = question(&ENGLISH, Leaving::End, company, saved, MOMENT);
        Screen::with_lists_of(99).show(menu)
    };
    assert_eq!(
        seen(Company::Alone, Saved::Never),
        "# Quit to desktop?\nYou have not saved yet. Unsaved progress will be lost.\n> [Cancel]\n  [Quit]"
    );
    assert_eq!(
        seen(Company::Host, Saved::All),
        "# Quit to desktop?\nAll progress is saved.\n! You are the host. Quitting ends the session for everyone.\n\
         > [Cancel]\n  [Quit]"
    );
    let guest = seen(Company::Guest, Saved::Until(minutes(12)));
    let lost = "Last saved 12 min ago. Unsaved progress will be lost.";
    assert!(guest.contains(lost), "{guest}");
    assert!(guest.contains("The other players keep playing."), "{guest}");
}

#[test]
fn a_time_is_said_as_people_say_it() {
    let said = [
        (Duration::ZERO, "less than a minute"),
        (Duration::from_secs(59), "less than a minute"),
        (minutes(1), "1 min"),
        (minutes(59), "59 min"),
        (minutes(60), "1 h 0 min"),
        (minutes(125), "2 h 5 min"),
        (Duration::MAX, "5124095576030431 h 0 min"),
    ];
    for (time, text) in said {
        assert_eq!(how_long(&ENGLISH, time), text);
    }
}

#[test]
fn whoever_presses_twice_does_not_answer_the_question() {
    let mut screen = Screen::with_lists_of(99);
    let to_first = Leaving::ToFirstScreen;
    let after = |open_for| question(&ENGLISH, to_first, Company::Alone, Saved::Never, open_for);
    let new = screen.show(after(Duration::ZERO));
    assert_eq!(screen.focus(), "stay");
    assert_eq!(wish(&screen.press()), None);
    let places = screen.places();
    assert_eq!(screen.press_at("leave", &places), []);
    // The way back counts at once.
    assert_eq!(wish(&screen.back()), Some(Wish::Stay));
    // It looks the same when the answers count, and to leave takes a step to it.
    screen.go(&[Up]);
    assert_eq!(screen.show(after(MOMENT)), new);
    screen.reaches_everything();
    assert_eq!(wish(&screen.press()), Some(Wish::Stay));
    assert_eq!(screen.go(&[Down]), "leave");
    assert_eq!(wish(&screen.press()), Some(Wish::Leave(to_first)));
}

#[test]
fn only_what_was_done_in_these_menus_is_a_wish() {
    let answer = |owner: Owner, menu: MenuId, action: UiAction| UiAnswer {
        owner,
        player: crate::PlayerId(1),
        menu,
        did: Did::Used {
            node: "leave".into(),
            action,
            value: None,
        },
    };
    for (wish, _) in Wish::ALL {
        let done = answer(Owner::Engine, id(), wish.action());
        assert_eq!(Wish::of(&done), Some(wish));
        // A menu of a mod can have the same name and the same actions.
        let owner = Owner::Mod("bells".parse().unwrap());
        assert_eq!(Wish::of(&answer(owner, id(), wish.action())), None);
        let elsewhere = answer(Owner::Engine, "settings".into(), wish.action());
        assert_eq!(Wish::of(&elsewhere), None);
    }
    let other = answer(Owner::Engine, id(), UiAction::new("pause.other"));
    assert_eq!(Wish::of(&other), None);
}
