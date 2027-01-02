// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::places::Direction::{self, Down, Left, Right, Up};
use crate::places::{Places, Rect};
use crate::testing::{Screen, as_text};
use crate::texts::ENGLISH;
use crate::{Limits, UiTree};

fn thing(key: &str, list: List, name: &str) -> Thing {
    Thing {
        key: key.to_owned(),
        list,
        name: name.to_owned(),
        many: 1,
        weight: None,
        value: None,
        condition: None,
        picture: None,
    }
}

/// Somebody of whom everything is known that the simulation has.
pub fn somebody() -> Known {
    let figure = |key: &str, name: &str, value| Figure {
        key: key.to_owned(),
        name: name.to_owned(),
        value,
        about: format!("What {name} is for."),
        picture: Some(format!("made up\\{key}.dds")),
    };
    Known {
        name: Some("Ann".to_owned()),
        place: Some("Old bell tower".to_owned()),
        when: Some(When {
            year: 2281,
            month: 10,
            day: 19,
            weekday: Some(0),
            hour: 8,
            minute: 5,
        }),
        health: Some([120, 200]),
        action_points: Some([65, 80]),
        weight: Some([58, 200]),
        caps: Some(34),
        resistance: Some(0),
        threshold: Some(12),
        limbs: Some([100, 75, 0, 100, 40, 100]),
        radiation: Some(150),
        radiation_resistance: Some(10),
        attributes: vec![figure("5", "Strength", 6), figure("11", "Luck", 9)],
        skills: vec![figure("32", "Barter", 21), figure("45", "Unarmed", 40)],
        things: vec![
            Thing {
                weight: Some(3.5),
                value: Some(55),
                condition: Some(80),
                picture: Some("interface\\made up\\sky.dds".to_owned()),
                ..thing("7 0", List::Weapons, "Hammer")
            },
            Thing {
                weight: Some(12.0),
                value: Some(5),
                ..thing("8 0", List::Weapons, "anvil")
            },
            thing("9 0", List::Apparel, "Hat"),
            Thing {
                many: 3,
                ..thing("10 0", List::Aid, "Clean\nwater")
            },
        ],
        quests: Vec::new(),
        map: Some(Map {
            picture: "interface\\made up\\sky.dds".to_owned(),
            at: [0.25, 0.5],
        }),
    }
}

fn shown(section: Section, known: &Known) -> Wrist<'_> {
    Wrist {
        section,
        page: None,
        focus: None,
        quest: None,
        sort: Sort::Name,
        said: None,
        known,
    }
}

/// The section with this page.
fn on(section: Section, page: &str, known: &Known) -> String {
    let page = NodeId::from(page);
    let wrist = Wrist {
        page: Some(&page),
        ..shown(section, known)
    };
    as_text(&menu(&ENGLISH, &wrist))
}

#[test]
fn the_things_are_in_five_lists_and_what_is_beside_them_is_about_the_row_with_the_focus() {
    let known = somebody();
    let focus = NodeId::from("thing 7 0");
    let mut wrist = shown(Section::Items, &known);
    wrist.focus = Some(&focus);
    let all = as_text(&menu(&ENGLISH, &wrist));
    let expected = "\
# Items
WG: 58/200  HP: 120/200  DR 0  DT 12  Caps 34
  [Weapons*]    [Apparel]    [Aid]    [Misc]    [Ammo]
  [anvil]
  [Hammer]
Weight 3.5
Value 55
CND: 80%
  [Stats]  Items    [Data]    [Sort by: Name]";
    assert_eq!(all, expected);
    // Without a focus nothing is beside them.
    let all = as_text(&menu(&ENGLISH, &shown(Section::Items, &known)));
    assert!(!all.contains("CND"), "{all}");
    for (page, says) in [
        ("page apparel", "Hat"),
        ("page aid", "Clean water (3)"),
        ("page misc", "Empty"),
        ("page ammo", "Empty"),
    ] {
        let all = on(Section::Items, page, &known);
        let row = |line: &str| line.trim().trim_matches(['[', ']']) == says;
        assert!(all.lines().any(row), "{page}: {all}");
    }
}

#[test]
fn the_order_of_the_things_is_a_choice_of_the_player() {
    let known = somebody();
    let first = |sort| {
        let wrist = Wrist {
            sort,
            ..shown(Section::Items, &known)
        };
        let all = as_text(&menu(&ENGLISH, &wrist));
        let at = |name| all.find(name).unwrap();
        at("anvil") < at("Hammer")
    };
    // Large and small letters are one, the heaviest is first, and so is what is worth most.
    assert_eq!(Sort::ALL.map(first), [true, true, false]);
    // Each press goes on to the next one, and after the last one the first is there again.
    let after = Sort::ALL.map(|sort| {
        let mut screen = Screen::with_lists_of(12);
        let wrist = Wrist {
            sort,
            ..shown(Section::Items, &known)
        };
        screen.show(menu(&ENGLISH, &wrist));
        while !screen.focus().starts_with("section ") {
            screen.go(&[Down]);
        }
        while screen.focus() != "sort" {
            screen.go(&[Right]);
        }
        let answers = screen.press();
        answers.iter().find_map(Wish::of)
    });
    let after = after.map(|wish| match wish {
        Some(Wish::Sort(sort)) => sort,
        other => panic!("{other:?}"),
    });
    assert_eq!(after, [Sort::Weight, Sort::Value, Sort::Name]);
}

#[test]
fn the_figures_of_the_player_are_on_five_pages_and_what_nobody_knows_says_so() {
    let known = somebody();
    let status = on(Section::Stats, "page status", &known);
    let expected = "\
# Stats
HP: 120/200  AP: 65/80
  [Status*]    [Attributes]    [Skills]    [Perks]    [General]
  [CND*]    [RAD]    [EFF]
Head: 100%
Torso: 75%
Left arm: 0%
Right arm: 100%
Left leg: 40%
Right leg: 100%
Ann
Stats    [Items]    [Data]";
    assert_eq!(status, expected);
    let attributes = on(Section::Stats, "page attributes", &known);
    let expected = "\
# Stats
HP: 120/200  AP: 65/80
  [Status]    [Attributes*]    [Skills]    [Perks]    [General]
  [Strength] 6
  [Luck] 9
Stats    [Items]    [Data]";
    assert_eq!(attributes, expected);
    for page in ["page perks", "page general"] {
        let all = on(Section::Stats, page, &known);
        assert!(all.contains(ENGLISH.not_built), "{page}: {all}");
    }
    // The other pages of the first one.
    for (page, says) in [
        ("page radiation", "Radiation: 150/1000"),
        ("page effects", ENGLISH.not_built),
    ] {
        let mut screen = Screen::with_lists_of(12);
        screen.show(menu(&ENGLISH, &shown(Section::Stats, &known)));
        let mut steps = Vec::new();
        for (way, to) in [(Down, "page condition"), (Right, page)] {
            while screen.focus() != to {
                steps.push(screen.go(&[way]).to_owned());
                assert!(steps.len() < 9, "{to}: {steps:?} {}", screen.sees());
            }
        }
        assert!(screen.sees().contains(says), "{}", screen.sees());
    }
}

#[test]
fn the_map_has_the_player_on_it_and_the_rest_is_not_there_yet() {
    let known = somebody();
    let world = on(Section::Data, "page world-map", &known);
    let expected = "\
# Data
Old bell tower  10/19/2281, 08:05
  [Local map]    [World map*]    [Quests]    [Notes]    [Radio]
Old bell tower
  [Stats]    [Items]  Data";
    assert_eq!(world, expected);
    // The page of the quests is there, but empty; the others are not built yet.
    let quests = on(Section::Data, "page quests", &known);
    assert!(quests.contains(ENGLISH.wrist.nothing), "{quests}");
    for page in ["page local-map", "page notes", "page radio"] {
        let all = on(Section::Data, page, &known);
        assert!(all.contains(ENGLISH.not_built), "{page}: {all}");
    }
}

#[test]
fn nothing_is_made_up_about_somebody_of_whom_nothing_is_known() {
    let known = Known::default();
    for section in Section::ALL {
        let all = as_text(&menu(&ENGLISH, &shown(section, &known)));
        assert!(
            !all.contains(|letter: char| letter.is_ascii_digit()),
            "{all}"
        );
    }
}

#[test]
fn every_page_of_every_section_is_reached_with_the_directions_alone() {
    let known = somebody();
    for section in Section::ALL {
        // A list with less room than rows scrolls.
        for lines in [2, 12] {
            let mut screen = Screen::with_lists_of(lines);
            screen.show(menu(&ENGLISH, &shown(section, &known)));
            screen.reaches_everything();
        }
        let mut screen = Screen::with_lists_of(12);
        let model = menu(&ENGLISH, &shown(section, &known));
        let pages = model.nodes.iter().find(|node| node.id == "pages".into());
        let pages = pages.unwrap().children.clone();
        screen.show(model);
        screen.go(&[Up, Up, Up, Up]);
        while screen.focus() != pages[0].as_str() {
            screen.go(&[Left]);
        }
        let mut seen = vec![screen.sees()];
        for page in &pages[1..] {
            assert_eq!(screen.go(&[Right]), page.as_str());
            seen.push(screen.sees());
        }
        seen.dedup();
        assert_eq!(seen.len(), 5, "{section:?}");
        // Below the first name one gets to the sections, whatever is between them.
        while screen.focus() != pages[0].as_str() {
            screen.go(&[Left]);
        }
        let mut steps = 0;
        while !screen.focus().starts_with("section ") {
            screen.go(&[Down]);
            steps += 1;
            assert!(steps < 20, "{section:?}: {}", screen.sees());
        }
    }
}

#[test]
fn what_the_player_does_there_is_a_wish() {
    let known = somebody();
    let mut screen = Screen::with_lists_of(12);
    screen.show(menu(&ENGLISH, &shown(Section::Items, &known)));
    let wish = |answers: Vec<UiAnswer>| {
        let mut all = answers.iter().filter_map(Wish::of);
        all.next()
    };
    while screen.focus() != "thing 7 0" {
        screen.go(&[Down]);
    }
    assert_eq!(wish(screen.press()), Some(Wish::Use("7 0".to_owned())));
    assert_eq!(thing_of(&screen.focus().into()), Some("7 0"));
    assert_eq!(thing_of(&"page aid".into()), None);
    while !screen.focus().starts_with("section ") {
        screen.go(&[Down]);
    }
    assert_eq!(screen.focus(), "section stats");
    assert_eq!(wish(screen.press()), Some(Wish::Turn(Section::Stats)));
    assert_eq!(wish(screen.back()), Some(Wish::Close));
}

#[test]
fn it_stays_on_its_page_while_what_it_shows_changes() {
    let mut known = somebody();
    let mut screen = Screen::with_lists_of(12);
    screen.show(menu(&ENGLISH, &shown(Section::Items, &known)));
    screen.turn();
    let before = screen.sees();
    assert!(before.contains("Hat"), "{before}");
    known.things.retain(|thing| thing.list != List::Weapons);
    let after = screen.show(menu(&ENGLISH, &shown(Section::Items, &known)));
    assert_eq!(after, before);
}

/// The state of the body has three pages of its own. The directions lead along their names, and the keys for pages turn the five
/// around them.
#[test]
fn the_keys_for_pages_turn_those_of_the_section() {
    let known = somebody();
    let mut screen = Screen::with_lists_of(12);
    screen.show(menu(&ENGLISH, &shown(Section::Stats, &known)));
    assert_eq!(screen.focus(), "page condition");
    assert_eq!(screen.go(&[Right]), "page radiation");
    screen.turn();
    assert!(screen.focus().starts_with("figure "), "{}", screen.focus());
}

/// The order of the pages is that of the original (C9, C18 and C24), and it ends at both ends.
#[test]
fn the_keys_for_pages_go_through_each_section_in_order_and_back() {
    let sections = [
        (
            Section::Stats,
            ["status", "attributes", "skills", "perks", "general"],
        ),
        (
            Section::Items,
            ["weapons", "apparel", "aid", "misc", "ammo"],
        ),
        (
            Section::Data,
            ["local-map", "world-map", "quests", "notes", "radio"],
        ),
    ];
    let known = somebody();
    for (section, pages) in sections {
        let pages = pages.map(|page| format!("page {page}"));
        let mut screen = Screen::with_lists_of(12);
        screen.show(menu(&ENGLISH, &shown(section, &known)));
        for page in pages[1..].iter().chain(&pages[4..]) {
            assert_eq!(screen.turns(true), page);
        }
        for page in pages[..4].iter().rev().chain(&pages[..1]) {
            assert_eq!(screen.turns(false), page);
        }
    }
}

#[test]
fn a_weight_has_a_part_only_when_it_has_one() {
    let weights = [0.0, 0.05, 0.5, 12.0, 12.25, 250.0].map(in_one_place);
    assert_eq!(weights, ["0", "0.1", "0.5", "12", "12.2", "250"]);
}

/// A quest with a made-up name and made-up objectives.
fn quest(
    key: &str,
    name: &str,
    is_bright: bool,
    is_followed: bool,
    objectives: &[(&str, bool)],
) -> Quest {
    Quest {
        key: key.to_owned(),
        name: name.to_owned(),
        is_bright,
        is_followed,
        objectives: objectives
            .iter()
            .map(|(text, is_done)| Objective {
                text: (*text).to_owned(),
                is_done: *is_done,
            })
            .collect(),
    }
}

/// Somebody with these quests on his list.
fn with_quests(quests: Vec<Quest>) -> Known {
    Known {
        quests,
        ..somebody()
    }
}

/// The section with this page and this row with the focus.
fn on_focused(section: Section, page: &str, focus: &str, known: &Known) -> String {
    let page = NodeId::from(page);
    let focus = NodeId::from(focus);
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&focus),
        ..shown(section, known)
    };
    as_text(&menu(&ENGLISH, &wrist))
}

#[test]
fn the_page_of_the_quests_with_no_quest_one_and_thirty() {
    // No quest: the page says so in one line.
    let known = somebody();
    let all = on(Section::Data, "page quests", &known);
    assert!(all.contains(ENGLISH.wrist.nothing), "{all}");

    // One quest, with its objectives.
    let known = with_quests(vec![quest(
        "1",
        "Find the bell",
        true,
        false,
        &[("Ring the bell", false), ("Leave the tower", true)],
    )]);
    let all = on_focused(Section::Data, "page quests", "quest 1", &known);
    assert!(all.contains("[Find the bell]"), "{all}");
    assert!(all.contains("[ ] Ring the bell"), "{all}");
    assert!(all.contains("[x] Leave the tower"), "{all}");

    // Thirty quests: every one of them is a row.
    let quests = (0..30)
        .map(|at| quest(&at.to_string(), &format!("Quest {at}"), true, false, &[]))
        .collect();
    let known = with_quests(quests);
    let all = on(Section::Data, "page quests", &known);
    for at in 0..30 {
        assert!(all.contains(&format!("[Quest {at}]")), "{all}");
    }
}

#[test]
fn the_running_quests_come_first_and_the_one_that_is_followed_is_marked() {
    let known = with_quests(vec![
        quest("1", "Done quest", false, false, &[]),
        quest("2", "Running quest", true, false, &[]),
        quest("3", "Failed quest", false, true, &[]),
    ]);
    let all = on(Section::Data, "page quests", &known);
    // The running ones first, then the ones that are done or have failed, in their own order: claim C28.
    let running = all.find("Running quest").unwrap();
    let done = all.find("Done quest").unwrap();
    let failed = all.find("Failed quest").unwrap();
    assert!(running < done && done < failed, "{all}");
    // A small box marks the one that is followed: claim C28. Ours is a note.
    assert!(all.contains("[Failed quest] *"), "{all}");
    assert!(!all.contains("[Running quest] *"), "{all}");
}

#[test]
fn the_objectives_of_the_quest_with_the_focus_are_the_open_ones_first() {
    let known = with_quests(vec![quest(
        "1",
        "Find the bell",
        true,
        false,
        &[
            ("Done first", true),
            ("Open second", false),
            ("Done third", true),
            ("Open fourth", false),
        ],
    )]);
    let all = on_focused(Section::Data, "page quests", "quest 1", &known);
    // The open ones at the top, the done ones at the bottom, each in their own order: claim C28.
    let first = all.find("Open second").unwrap();
    let second = all.find("Open fourth").unwrap();
    let third = all.find("Done first").unwrap();
    let fourth = all.find("Done third").unwrap();
    assert!(first < second && second < third && third < fourth, "{all}");
    assert!(all.contains("[ ] Open second"), "{all}");
    assert!(all.contains("[x] Done first"), "{all}");

    // Another quest with the focus shows its own objectives.
    let known = with_quests(vec![
        quest(
            "1",
            "Find the bell",
            true,
            false,
            &[("Ring the bell", false)],
        ),
        quest(
            "2",
            "Leave the tower",
            true,
            false,
            &[("Open the door", false)],
        ),
    ]);
    let all = on_focused(Section::Data, "page quests", "quest 2", &known);
    assert!(all.contains("Open the door"), "{all}");
    assert!(!all.contains("Ring the bell"), "{all}");
}

#[test]
fn a_walk_over_the_page_with_the_directions_alone_reaches_every_quest() {
    let quests = (0..30)
        .map(|at| quest(&at.to_string(), &format!("Quest {at}"), true, false, &[]))
        .collect();
    let known = with_quests(quests);
    // Few lines to a list, so that it scrolls.
    let mut screen = Screen::with_lists_of(5);
    screen.show(menu(&ENGLISH, &shown(Section::Data, &known)));
    let mut steps = 0;
    while screen.focus() != "page quests" {
        screen.go(&[Right]);
        steps += 1;
        assert!(steps < 8, "{}", screen.sees());
    }
    let mut reached = Vec::new();
    for _ in 0..30 {
        screen.go(&[Down]);
        let focus = screen.focus().to_owned();
        assert!(focus.starts_with("quest "), "{focus}");
        reached.push(focus);
    }
    reached.sort();
    reached.dedup();
    assert_eq!(reached.len(), 30, "{reached:?}");
}

#[test]
fn a_long_objective_is_read_whole_and_stands_about_its_row() {
    // Longer than the 40 letters to which a name within a line is cut.
    let long = "Ring the bell of the old tower and leave it ringing behind you when you go down into the dark";
    let known = with_quests(vec![quest(
        "1",
        "Find the bell",
        true,
        false,
        &[(long, false)],
    )]);
    // The whole text stands in the list, not one cut short.
    let all = on_focused(Section::Data, "page quests", "quest 1", &known);
    assert!(all.contains(long), "{all}");
    // With the directions alone the row is reached, and the same text stands about it.
    let page = NodeId::from("page quests");
    let focus = NodeId::from("quest 1");
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&focus),
        ..shown(Section::Data, &known)
    };
    let mut screen = Screen::with_lists_of(12);
    screen.show(menu(&ENGLISH, &wrist));
    let mut steps = 0;
    while screen.focus() != "page quests" {
        screen.go(&[Right]);
        steps += 1;
        assert!(steps < 8, "{}", screen.sees());
    }
    assert_eq!(screen.go(&[Down]), "quest 1");
    assert!(!screen.sees().ends_with(long), "{}", screen.sees());
    assert_eq!(screen.go(&[Down]), "goal 0");
    assert!(screen.sees().ends_with(long), "{}", screen.sees());
    // The same with the focus on the objective itself: the page goes on showing the objectives of the quest whose row
    // had the focus last, so that whoever shows the menu can draw it again while the player walks over them.
    let goal = NodeId::from("goal 0");
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&goal),
        quest: Some(&focus),
        ..shown(Section::Data, &known)
    };
    let all = as_text(&menu(&ENGLISH, &wrist));
    assert!(all.contains(long), "{all}");
}

#[test]
fn a_walk_over_the_objectives_with_the_directions_alone_reaches_every_one() {
    // More objectives than the list shows, so that it scrolls.
    let objectives: Vec<_> = (0..12)
        .map(|at| (format!("Objective {at}"), false))
        .collect();
    let objectives: Vec<(&str, bool)> = objectives
        .iter()
        .map(|(text, done)| (text.as_str(), *done))
        .collect();
    let known = with_quests(vec![quest("1", "Find the bell", true, false, &objectives)]);
    let page = NodeId::from("page quests");
    let focus = NodeId::from("quest 1");
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&focus),
        ..shown(Section::Data, &known)
    };
    let mut screen = Screen::with_lists_of(5);
    screen.show(menu(&ENGLISH, &wrist));
    let mut steps = 0;
    while screen.focus() != "page quests" {
        screen.go(&[Right]);
        steps += 1;
        assert!(steps < 8, "{}", screen.sees());
    }
    assert_eq!(screen.go(&[Down]), "quest 1");
    let mut reached = Vec::new();
    for _ in 0..40 {
        screen.go(&[Down]);
        let focus = screen.focus().to_owned();
        if !focus.starts_with("goal ") {
            break;
        }
        // Nobody uses a part without seeing it.
        assert!(screen.sees().contains("> "), "{focus} is out of view");
        if !reached.contains(&focus) {
            reached.push(focus);
        }
        if reached.len() == 12 {
            break;
        }
    }
    reached.sort();
    assert_eq!(reached.len(), 12, "{reached:?}");
    // The same with the focus on one of the objectives: the list still belongs to the same quest and shows every one.
    let goal = NodeId::from("goal 5");
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&goal),
        quest: Some(&focus),
        ..shown(Section::Data, &known)
    };
    let all = as_text(&menu(&ENGLISH, &wrist));
    for at in 0..12 {
        assert!(all.contains(&format!("Objective {at}")), "{all}");
    }
    // With no quest remembered nothing shows, as when no quest has the focus.
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&goal),
        ..shown(Section::Data, &known)
    };
    let all = as_text(&menu(&ENGLISH, &wrist));
    assert!(!all.contains("Objective 0"), "{all}");
}

#[test]
fn pressing_a_quest_is_the_wish_to_follow_it() {
    let known = with_quests(vec![quest("7", "Find the bell", true, false, &[])]);
    let mut screen = Screen::with_lists_of(12);
    screen.show(menu(&ENGLISH, &shown(Section::Data, &known)));
    let mut steps = 0;
    while screen.focus() != "page quests" {
        screen.go(&[Right]);
        steps += 1;
        assert!(steps < 8, "{}", screen.sees());
    }
    screen.go(&[Down]);
    assert_eq!(screen.focus(), "quest 7");
    let wish = screen.press().iter().find_map(Wish::of);
    assert_eq!(wish, Some(Wish::Follow("7".to_owned())));
    assert_eq!(quest_of(&screen.focus().into()), Some("7"));
    assert_eq!(quest_of(&"page quests".into()), None);
}

/// Four quests, each with two objectives of its own, all open.
fn four_quests() -> Known {
    let quests = (1..=4)
        .map(|at| {
            let objectives = [
                (format!("First of {at}"), false),
                (format!("Second of {at}"), false),
            ];
            let objectives: Vec<(&str, bool)> = objectives
                .iter()
                .map(|(text, done)| (text.as_str(), *done))
                .collect();
            quest(
                &at.to_string(),
                &format!("Quest {at}"),
                true,
                false,
                &objectives,
            )
        })
        .collect();
    with_quests(quests)
}

/// Opens the page of the quests with the focus on the row of this quest, so that its objectives are
/// in the menu, and walks to the last row of the quests and down into the objectives.
fn into_the_objectives(screen: &mut Screen, owner: u8, known: &Known) {
    let page = NodeId::from("page quests");
    let row = NodeId::from(format!("quest {owner}"));
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&row),
        ..shown(Section::Data, known)
    };
    screen.show(menu(&ENGLISH, &wrist));
    let mut steps = 0;
    while screen.focus() != "page quests" {
        screen.go(&[Right]);
        steps += 1;
        assert!(steps < 8, "{}", screen.sees());
    }
    while screen.focus() != "quest 4" {
        let next = screen.go(&[Down]);
        assert!(next.starts_with("quest "), "{next}");
    }
    let top = screen.go(&[Down]);
    assert!(top.starts_with("goal "), "{top}");
    assert!(
        screen.sees().contains(&format!("First of {owner}")),
        "{}",
        screen.sees()
    );
}

/// The way back to the left from an objective leads to the row of the quest that it belongs to,
/// wherever that row stands: first, in the middle, or last.
#[test]
fn the_way_back_to_the_left_leads_to_the_row_of_the_quest() {
    for owner in [1, 2, 4] {
        let known = four_quests();
        let mut screen = Screen::with_lists_of(12);
        into_the_objectives(&mut screen, owner, &known);
        let second = screen.go(&[Down]);
        assert!(second.starts_with("goal "), "{second}");
        assert_eq!(
            screen.go(&[Left]),
            format!("quest {owner}"),
            "owner {owner}"
        );
    }
}

/// Up from the first objective leads back to the row of the quest that it belongs to, and never to
/// another quest.
#[test]
fn up_from_the_first_objective_leads_back_to_the_row_of_the_quest() {
    for owner in [1, 2, 4] {
        let known = four_quests();
        let mut screen = Screen::with_lists_of(12);
        into_the_objectives(&mut screen, owner, &known);
        assert_eq!(screen.go(&[Up]), format!("quest {owner}"), "owner {owner}");
    }
}

/// Puts a part at this place in the hands of the one who asks where the parts are.
fn put(places: &mut Places, id: &NodeId, left: f32, top: f32, wide: f32, high: f32) {
    places.parts.insert(
        id.clone(),
        Rect {
            left,
            top,
            width: wide,
            height: high,
        },
    );
}

/// The way back leads to the row of the owner in every arrangement: the two lists side by side from
/// the same top, and below one another. One objective of the owner is done, so that the first row of
/// its list is not `goal 0`.
#[test]
fn the_way_back_leads_to_the_owner_in_every_arrangement() {
    let known = with_quests(vec![
        quest("1", "Quest 1", true, false, &[("One of 1", false)]),
        quest("2", "Quest 2", true, false, &[("One of 2", false)]),
        quest(
            "3",
            "Quest 3",
            true,
            false,
            &[
                ("Done of 3", true),
                ("First of 3", false),
                ("Second of 3", false),
            ],
        ),
        quest("4", "Quest 4", true, false, &[("One of 4", false)]),
    ]);
    let page = NodeId::from("page quests");
    let row = NodeId::from("quest 3");
    let wrist = Wrist {
        page: Some(&page),
        focus: Some(&row),
        ..shown(Section::Data, &known)
    };
    let tree = UiTree::check(&menu(&ENGLISH, &wrist), &Limits::OF_THE_ENGINE).unwrap();
    let at = |id: &str| tree.find(&NodeId::from(id)).unwrap();
    let quests_list = tree.find(&NodeId::from("list quests")).unwrap();
    // The list of the objectives, whichever quest it shows.
    let objectives_list = tree
        .parts()
        .iter()
        .find(|part| part.id.as_str().starts_with("list objectives"))
        .map(|part| part.id.clone())
        .unwrap();
    let rows = ["quest 1", "quest 2", "quest 3", "quest 4"].map(&at);
    // The rows of the list of the objectives, in their order there: the open ones first, the done
    // one last.
    let goals = ["goal 1", "goal 2", "goal 0"].map(at);
    for side_by_side in [true, false] {
        let mut places = Places::new();
        let (left, top) = if side_by_side {
            (160.0, 0.0)
        } else {
            (0.0, 460.0)
        };
        let down = |at: usize| 100.0 * f32::from(u16::try_from(at).unwrap());
        put(
            &mut places,
            &tree.parts()[quests_list].id,
            0.0,
            0.0,
            100.0,
            400.0,
        );
        put(&mut places, &objectives_list, left, top, 100.0, 300.0);
        for (at, row) in rows.iter().enumerate() {
            put(
                &mut places,
                &tree.parts()[*row].id,
                0.0,
                down(at),
                100.0,
                100.0,
            );
        }
        for (at, goal) in goals.iter().enumerate() {
            put(
                &mut places,
                &tree.parts()[*goal].id,
                left,
                top + down(at),
                100.0,
                100.0,
            );
        }
        let next = |from: usize, way: Direction| {
            places
                .next(&tree, from, way)
                .map(|part| tree.parts()[part].id.as_str())
        };
        // To the left, from every objective, back to the row of the owner.
        for goal in goals {
            assert_eq!(next(goal, Left), Some("quest 3"), "{side_by_side}");
        }
        // Up from the first row of the list goes back to the owner as well.
        assert_eq!(next(goals[0], Up), Some("quest 3"), "{side_by_side}");
        // Within the list the ways stay as they are.
        assert_eq!(next(goals[0], Down), Some("goal 2"), "{side_by_side}");
        assert_eq!(next(goals[1], Up), Some("goal 1"), "{side_by_side}");
        assert_eq!(next(goals[1], Down), Some("goal 0"), "{side_by_side}");
        assert_eq!(next(goals[2], Up), Some("goal 2"), "{side_by_side}");
    }
}
