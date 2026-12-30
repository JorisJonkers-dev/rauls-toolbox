// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::menu::screens::{self, Hand};

use super::*;
use crate::screens::wrist::Section;
use crate::screens::{display, pause, settings, start};
use crate::tiles::tests::{Folder, bindings};

/// Every part of the menus of ours that a player can use has to be named, or nobody asks for its tile.
#[test]
fn every_file_names_the_parts_of_its_menu_and_invents_no_tile() {
    for game in [Game::NewVegas, Game::Fallout3] {
        let all = Bindings::of(game);
        assert_eq!(all.menus().count(), 7);
        // Nothing in the display can be used. Every part of it has a tile, and some of what the file shows is not there yet.
        let binding = all.get(&display::id()).unwrap();
        assert_eq!(binding.file, "menus/main/hud_main_menu.xml");
        let model = survey::as_at_first(game, &display::id()).unwrap();
        for node in model.nodes.iter().skip(1) {
            let id = node.id.as_str();
            assert!(binding.parts.iter().any(|bound| bound.part == id), "{id}");
        }
        assert!(binding.absent.len() > 10);
        for section in Section::ALL {
            let binding = all.get(&section.id()).unwrap();
            assert!(binding.file.starts_with("menus/main/"));
            assert_eq!(binding.unknown(), 0, "{section:?}");
            // Whatever a player can use there has a tile, or a place that the engine gives it.
            let model = survey::as_at_first(game, &section.id()).unwrap();
            for node in model
                .nodes
                .iter()
                .skip(1)
                .filter(|node| node.action.is_some())
            {
                let id = node.id.as_str();
                let is_row = binding.lists.iter().any(|list| {
                    let mut around = model.nodes.iter().filter(|node| list.is(node.id.as_str()));
                    around.any(|node| node.children.iter().any(|child| child.as_str() == id))
                });
                let is_ours = binding.ours.iter().any(|ours| ours.part == id);
                assert!(is_row || is_ours, "{section:?}: {id}");
            }
        }
        for menu in [start::id(), pause::id(), settings::id()] {
            let binding = all.get(&menu).unwrap();
            assert_eq!(binding.file, "menus/options/start_menu.xml");
            let model = survey::as_at_first(game, &menu).unwrap();
            let lists = &binding.lists;
            for node in &model.nodes {
                let id = node.id.as_str();
                let is_named = binding.parts.iter().any(|bound| bound.part == id)
                    || lists.iter().any(|list| list.is(id));
                let is_a_row = lists.iter().any(|list| {
                    let mut around = model.nodes.iter();
                    around.any(|node| {
                        list.is(node.id.as_str())
                            && node.children.iter().any(|child| child.as_str() == id)
                    })
                });
                let is_used = node.action.is_some() && node.id != model.nodes[0].id;
                assert!(is_named || is_a_row || !is_used, "{menu} of {game:?}: {id}");
            }
            // Both games have the same tiles in this file (C52 of `specs/menus/menu-files.md`).
            assert_eq!(binding.unknown(), 0, "{menu}");
        }
    }
}

#[test]
fn a_text_that_is_no_binding_says_why() {
    let of = |text: &str| Binding::read(text).unwrap_err().to_string();
    assert!(of("").contains("file"));
    assert!(of("file = \"a\"\nmade_up = 1").contains("made_up"));
    assert!(of("file = \"a\"\naround = \"some\"").contains("some"));
    let list = "file = \"a\"\n[[list]]\npart = \"entries\"\nrows.lever = { template = \"a\" }";
    assert_eq!(of(list), "no part is a `lever`");
    let twice = "file = \"a\"\n[[part]]\npart = \"end\"\n[[list]]\npart = \"end\"";
    assert_eq!(of(twice), "the part `end` is there twice");
}

#[test]
fn the_survey_of_a_made_up_game_counts_what_is_in_its_files() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    let all = bindings(&menus);
    let of = |folder: &Folder, menu: &MenuId| {
        let game = Game::NewVegas;
        let model = survey::as_at_first(game, menu).unwrap();
        survey_of(game, &model, all.get(menu).unwrap(), folder)
    };
    let start = of(&folder, &start::id());
    let expected = Survey {
        read: true,
        pieces: 0,
        pieces_missing: 1,
        elements: start.elements,
        tiles: 25,
        targets: 7,
        with_an_id: 7,
        parts_known: 8,
        pictures: 8,
        fonts: 3,
        fonts_missing: 3,
        textures: 2,
        atlases: 1,
        ..Survey::default()
    };
    assert_eq!(start, expected);
    assert!(start.elements > 150, "{start:?}");
    let settings = of(&folder, &settings::id());
    assert_eq!((settings.refused, settings.parts_known), (None, 4));
    assert!(settings.rows > 10, "{settings:?}");

    folder.put(screens::OF_A_MOD, screens::button_of_a_mod("Ring").bytes());
    folder.put(menus[1].file, b"<menu".to_vec());
    let start = of(&folder, &start::id());
    assert_eq!((start.pieces, start.pieces_missing, start.added), (1, 0, 1));
    let pause = of(&folder, &pause::id());
    assert_eq!((pause.read, pause.refused), (false, Some("no end")));
    assert_eq!(
        pause
            .numbers()
            .iter()
            .map(|(_, number)| number)
            .sum::<usize>(),
        8
    );
}

#[test]
fn the_survey_says_what_a_file_has_and_nobody_can_say_yet() {
    let menu = screens::display(Hand::Right);
    let folder = Folder::of(std::slice::from_ref(&menu));
    let model = survey::as_at_first(Game::NewVegas, &display::id()).unwrap();
    let binding = Binding::read(&menu.binding).unwrap();
    let survey = survey_of(Game::NewVegas, &model, &binding, folder.as_ref());
    assert_eq!(survey.absent, ["how loud the bell is"]);
    assert_eq!((survey.refused, survey.given_in_vain), (None, 0));
}

#[test]
fn the_survey_opens_every_section_of_the_wrist_computer() {
    for hand in [Hand::Left, Hand::Right] {
        let menus = screens::wrist(hand);
        let folder = Folder::of(&menus);
        let all = bindings(&menus);
        for section in Section::ALL {
            let id = section.id();
            let model = survey::as_at_first(Game::NewVegas, &id).unwrap();
            let binding = all.get(&id).unwrap();
            let survey = survey_of(Game::NewVegas, &model, binding, folder.as_ref());
            assert_eq!(survey.refused, None, "{section:?}");
            assert!(survey.parts_known > 0, "{section:?}: {survey:?}");
        }
    }
}

#[test]
fn the_survey_finds_parts_that_are_nowhere_or_over_each_other() {
    let mut menu = screens::start(Hand::Right);
    menu.binding = menu.binding.replace("#103", "#102").replace("#105", "#999");
    let mut part = menu.part.clone();
    // One entry goes far away, and the row after it follows it there.
    let text = part
        .xml()
        .replacen("<id>106</id>", "<id>106</id>\n<x>9000</x>", 1);
    part = part.with("made_up", 1);
    let _ = part;
    let folder = Folder::of(&[menu.clone()]);
    folder.put(menu.file, text.into_bytes());
    let model = survey::as_at_first(Game::NewVegas, &start::id()).unwrap();
    // Two of the three have no tile. A path can begin one step below the menu, and leaves nothing out after that.
    for tile in ["entry", "entries/nobody/entry", "#998"] {
        let given = format!("\n[[given]]\ntile = \"{tile}\"\nsets = {{ alpha = 0 }}\n");
        menu.binding.push_str(&given);
    }
    let binding = Binding::read(&menu.binding).unwrap();
    let found = survey_of(Game::NewVegas, &model, &binding, folder.as_ref());
    assert_eq!(found.parts_without_a_tile, 1, "{found:?}");
    assert_eq!(found.needed_without_a_tile, 1);
    assert_eq!(found.given_in_vain, 2);
    assert_eq!(found.parts_over_each_other, 1);
    assert_eq!(found.parts_outside, 1);
    assert_eq!(found.refused, Some("a part has no tile"));
}

#[test]
fn a_folder_without_the_file_and_one_with_another_menu_in_it_are_refused() {
    let folder = Folder::default();
    for game in [Game::NewVegas, Game::Fallout3] {
        let found = survey(game, &start::id(), &folder).unwrap();
        assert_eq!(found.refused, Some("file missing"));
        assert_eq!((found.parts_known, found.parts_unknown), (2, 0));
        assert!(survey(game, &"made up".into(), &folder).is_none());
    }
    let menu = screens::start(Hand::Right);
    folder.put("menus/options/start_menu.xml", menu.part.bytes());
    let found = survey(Game::NewVegas, &start::id(), &folder).unwrap();
    assert_eq!(
        (found.refused, found.targets),
        (Some("a part has no tile"), 7)
    );
}

#[test]
fn a_page_of_the_wrist_computer_without_contents_says_so_at_one_place_and_in_one_font() {
    let mut places = Vec::new();
    for section in [Section::Stats, Section::Data] {
        let all = Bindings::of(Game::NewVegas);
        let ours = &all.get(&section.id()).unwrap().ours;
        let empty = ours.iter().filter(|ours| ours.part.starts_with("none "));
        places.extend(empty.map(|ours| (ours.across, ours.down, ours.width, ours.font)));
    }
    assert_eq!(places.len(), 7);
    assert!(places.iter().all(|place| *place == places[0]), "{places:?}");
}
