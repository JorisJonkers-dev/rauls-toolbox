// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::places::Direction::{Down, Up};
use crate::testing::Screen;
use crate::texts::ENGLISH;

const ALL: Can = Can {
    save: true,
    load: true,
};

fn wish(answers: &[UiAnswer]) -> Option<Wish> {
    assert!(answers.len() < 2);
    answers.first().map(|answer| Wish::of(answer).unwrap())
}

fn minutes(minutes: u64) -> Duration {
    Duration::from_secs(60 * minutes)
}

#[test]
fn alone_the_world_rests_and_with_others_it_goes_on() {
    let mut screen = Screen::with_lists_of(99);
    assert_eq!(
        screen.show(menu(&ENGLISH, Company::Alone, ALL)),
        "# Paused\n> [Go on]\n  [Save]\n  [Load]\n  [Settings]\n  [Leave the game]\nThe world rests."
    );
    for company in [Company::Host, Company::Guest] {
        let seen = screen.show(menu(&ENGLISH, company, ALL));
        assert!(seen.ends_with("\nThe others play on."), "{seen}");
    }
}

#[test]
fn every_entry_is_reached_and_a_step_back_goes_on() {
    let mut screen = Screen::with_lists_of(3);
    screen.show(menu(&ENGLISH, Company::Host, ALL));
    screen.reaches_everything();
    screen.show(menu(&ENGLISH, Company::Alone, ALL));
    let entries = [Wish::GoOn, Wish::Save, Wish::Load, Wish::Settings];
    for entry in entries {
        assert_eq!(wish(&screen.press()), Some(entry));
        screen.go(&[Down]);
    }
    // To leave asks first.
    assert_eq!(wish(&screen.press()), Some(Wish::Ask));
    assert_eq!(wish(&screen.back()), Some(Wish::GoOn));
}

#[test]
fn what_cannot_be_done_now_keeps_its_place_and_is_passed_over() {
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(menu(&ENGLISH, Company::Alone, Can::default()));
    assert!(
        seen.contains("\n[Save] (cannot be used now)\n[Load] (cannot be used now)\n"),
        "{seen}"
    );
    let places = screen.places();
    assert_eq!(screen.press_at("save", &places), []);
    assert_eq!(screen.go(&[Down]), "settings");
    screen.reaches_everything();
    // It becomes possible while the player is there, and nothing moves.
    screen.show(menu(&ENGLISH, Company::Alone, ALL));
    assert_eq!(screen.focus(), "settings");
    let save = &"save".into();
    assert_eq!(screen.places().parts[save].top, places.parts[save].top);
    assert_eq!(screen.go(&[Up, Up]), "save");
    assert_eq!(wish(&screen.press()), Some(Wish::Save));
}

#[test]
fn the_question_says_what_is_not_saved_and_who_plays_on() {
    let seen = |company, saved| {
        let menu = question(&ENGLISH, company, saved, MOMENT);
        Screen::with_lists_of(99).show(menu)
    };
    assert_eq!(
        seen(Company::Alone, Saved::Never),
        "# Leave the game?\nNothing is saved yet. All that you did is lost.\n> [Stay]\n  [Leave the game]"
    );
    assert_eq!(
        seen(Company::Host, Saved::All),
        "# Leave the game?\nAll that you did is saved.\n! You are the host, so the game ends for the others too.\n\
         > [Stay]\n  [Leave the game]"
    );
    let guest = seen(Company::Guest, Saved::Until(minutes(12)));
    let lost = "The last save was 12 min ago. What you did since then is lost.";
    assert!(guest.contains(lost), "{guest}");
    assert!(guest.contains("The others play on without you."), "{guest}");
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
    let after = |open_for| question(&ENGLISH, Company::Alone, Saved::Never, open_for);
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
    assert_eq!(wish(&screen.press()), Some(Wish::Leave));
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
