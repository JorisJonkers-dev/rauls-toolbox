// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::places::Direction::{Down, Left, Right, Up};
use crate::testing::{Screen, as_text};
use crate::texts::ENGLISH;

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
    for page in ["page local-map", "page quests", "page notes", "page radio"] {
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
