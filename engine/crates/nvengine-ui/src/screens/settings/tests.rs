// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;

use super::*;
use crate::arrange::Faces;
use crate::looks::DisplayColour;
use crate::model::Owner;
use crate::parts::switch;
use crate::places::Direction::Down;
use crate::testing::{Screen, as_text};
use crate::texts::ENGLISH;
use crate::tree::{Limits, UiTree};

fn setting(name: &str) -> Setting {
    let part = switch(name, name, true).does(UiAction::new("set"));
    Setting {
        name: name.to_owned(),
        parts: vec![part],
    }
}

fn of(played: Game, settings: &[&str]) -> UiModel {
    let settings = settings.iter().map(|name| setting(name)).collect();
    let reset = |page: &str| UiAction::new("reset").with("page", page);
    menu(&ENGLISH, played, settings, (reset, UiAction::new("back")))
}

fn tree(menu: &UiModel) -> UiTree {
    UiTree::check(menu, &Limits::OF_THE_ENGINE).unwrap()
}

/// The names of the pages, each with the names of its settings. The row below them gives them their defaults.
fn pages(menu: &UiModel) -> Vec<(String, Vec<String>)> {
    let tree = tree(menu);
    let parts = tree.parts();
    let pages = (0..parts.len()).filter(|&at| matches!(parts[at].kind, Kind::Page { .. }));
    let rows = |page: usize| {
        let list = &parts[parts[page].children[0]];
        let rows = list.children.iter().map(|&row| parts[row].id.to_string());
        let mut rows: Vec<_> = rows.collect();
        let defaults = rows.pop().unwrap();
        assert!(defaults.starts_with("reset "), "{defaults}");
        rows
    };
    pages
        .map(|page| (parts[page].kind.text().to_owned(), rows(page)))
        .collect()
}

#[test]
fn the_pages_of_the_original_come_first_and_the_page_for_play_is_that_of_the_game() {
    let new_vegas = pages(&of(Game::NewVegas, &[]));
    let names: Vec<_> = new_vegas.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        ["Gameplay", "Display", "Audio", "Interface", "Controls"]
    );
    assert_eq!(
        new_vegas[0].1,
        [
            "game.kill-camera",
            "game.needs",
            "game.difficulty",
            "save.on-rest",
            "save.on-wait",
            "save.on-travel",
            "game.aim-along-sights",
        ]
    );
    let fallout_3 = pages(&of(Game::Fallout3, &[]));
    assert_eq!(fallout_3[0].1[0], "game.difficulty");
    assert_eq!(fallout_3[0].1.len(), 4);
    assert_eq!(fallout_3[1..], new_vegas[1..]);
}

#[test]
fn an_option_that_the_engine_does_not_have_is_there_and_says_so() {
    let mut screen = Screen::with_lists_of(99);
    let seen = screen.show(of(Game::NewVegas, &["audio.volume"]));
    // It has no value: none is in force.
    assert!(
        seen.contains("  [Difficulty] Not available yet (cannot be used now)\n"),
        "{seen}"
    );
    assert!(!seen.contains(ENGLISH.normal), "{seen}");
    // Nothing on this page can be changed or put back, so it begins with its first row, which says why nothing happens.
    assert_eq!(screen.focus(), "game.kill-camera");
    assert_eq!(screen.press(), []);
    assert!(screen.sees().contains(ENGLISH.not_built));
    assert_eq!(screen.go(&[Down, Down]), "game.difficulty");
    assert_eq!(
        screen.says(),
        "Difficulty, Not available yet, button, cannot be used now. Not available yet."
    );
    // The one that the engine has is at its place, and nothing says that it could not be used.
    screen.turn();
    screen.turn();
    assert_eq!(screen.focus(), "audio.volume");
    assert_eq!(screen.says(), "Master volume, switch, On.");
}

#[test]
fn an_option_that_the_engine_does_not_have_says_what_it_is_in_the_game() {
    for (played, colour) in [(Game::NewVegas, "Amber"), (Game::Fallout3, "Green")] {
        let tree = tree(&of(played, &[]));
        let fact = |id: &str| tree.parts()[tree.find(&id.into()).unwrap()].facts.clone();
        let says = |is: &str| vec![[ENGLISH.fact_at_first.to_owned(), is.to_owned()]];
        assert_eq!(fact("ui.colour.wrist"), says(colour));
        assert_eq!(fact("ui.display-solid"), says("80"));
        assert_eq!(fact("ui.crosshair"), says("On"));
        assert_eq!(fact("game.difficulty"), says("Normal"));
    }
}

#[test]
fn our_settings_come_after_those_of_the_original_on_the_page_of_their_first_word() {
    let ours = [
        "ui.size",
        "sky.stars",
        "view.field-of-view",
        "audio.interface-volume",
        "input.bind.jump",
        "input.dead-zone",
        "session.name",
        "mod.bells.loud",
        "mod.bells.night",
        "sim.speed",
        "view.inverted",
        "bell.other",
    ];
    let pages = pages(&of(Game::NewVegas, &ours));
    let names: Vec<_> = pages.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Gameplay",
            "Display",
            "Audio",
            "Interface",
            "Controls",
            "Multiplayer",
            "Advanced",
            "Mod: bells"
        ]
    );
    let end_of = |page: usize, rows: usize| {
        let all = &pages[page].1;
        all[all.len() - rows..].to_vec()
    };
    assert_eq!(end_of(0, 2), ["additions play", "sim.speed"]);
    assert_eq!(
        end_of(1, 3),
        ["additions display", "view.field-of-view", "sky.stars"]
    );
    assert_eq!(end_of(2, 2), ["additions sound", "audio.interface-volume"]);
    assert_eq!(end_of(3, 2), ["additions interface", "ui.size"]);
    // The keys are of the original, and so is a setting that is one of its options.
    assert_eq!(
        pages[4].1,
        [
            "view.mouse-speed",
            "view.inverted",
            "input.bind.jump",
            "additions controls",
            "input.dead-zone"
        ]
    );
    // A page that is all ours says it by its name.
    assert_eq!(pages[5].1, ["session.name"]);
    assert_eq!(pages[6].1, ["bell.other"]);
    assert_eq!(pages[7].1, ["mod.bells.loud", "mod.bells.night"]);
}

#[test]
fn everything_is_reached_and_every_page_goes_back_to_its_defaults() {
    let mut screen = Screen::with_lists_of(4);
    let menu = of(Game::NewVegas, &["ui.size", "mod.bells.loud"]);
    screen.show(menu.clone());
    screen.reaches_everything();
    let tree = tree(&menu);
    for page in ["play", "interface", "mod.bells"] {
        let part = tree.find(&format!("reset {page}").as_str().into()).unwrap();
        let action = tree.parts()[part].action.as_ref().unwrap();
        assert_eq!(action.args.text("page"), Some(page));
    }
}

#[test]
fn the_first_option_that_can_be_changed_has_the_focus_and_a_step_back_leads_out() {
    let mut screen = Screen::with_lists_of(99);
    screen.show(of(Game::NewVegas, &["save.on-rest", "audio.music"]));
    assert_eq!(screen.focus(), "save.on-rest");
    screen.turn();
    screen.turn();
    assert_eq!(screen.focus(), "audio.music");
    let mut screen = Screen::with_lists_of(99);
    screen.show(of(Game::NewVegas, &["save.on-rest"]));
    screen.go(&[Down]);
    assert_eq!(screen.back().len(), 1, "nobody turned a page yet");
}

#[test]
fn a_step_back_leads_to_the_name_of_the_page_and_then_out() {
    let mut screen = Screen::with_lists_of(99);
    screen.show(of(Game::NewVegas, &["save.on-rest"]));
    screen.turn();
    assert_eq!(screen.go(&[Down]), "reset display");
    assert_eq!(screen.back(), []);
    assert_eq!(screen.focus(), "page display");
    let answers = screen.back();
    assert_eq!(answers.len(), 1, "it closes, and the owner hears it");
}

#[test]
fn letters_of_four_bytes_in_the_name_of_a_mod_do_not_take_the_page_away() {
    // The first is as long as a name can be without a cut, and the others are longer.
    for letters in [
        "\u{1f514}".repeat(10),
        "\u{1f514}".repeat(60),
        "\u{436}".repeat(90),
    ] {
        let name = format!("mod.{letters}.loud");
        let short = name_of_part(&name);
        assert!(short.len() <= 50, "{short}: {}", short.len());
        let mut screen = Screen::with_lists_of(99);
        let part = switch(&short, "Loud", true).does(UiAction::new("set"));
        let parts = vec![part];
        let reset = |_: &str| UiAction::new("reset");
        let actions = (reset, UiAction::new("back"));
        let menu = menu(
            &ENGLISH,
            Game::NewVegas,
            vec![Setting { name, parts }],
            actions,
        );
        // It has the way to every row, so no name of a part is too long.
        screen.show(menu);
        screen.reaches_everything();
    }
}

#[test]
fn the_defaults_of_a_page_come_after_a_question_that_keeps_all_first() {
    let actions = || [UiAction::new("stay"), UiAction::new("reset")];
    let wants = |answers: Vec<crate::UiAnswer>| {
        let targets = answers.into_iter().map(|answer| match answer.did {
            crate::Did::Used { action, .. } | crate::Did::PutBack { action, .. } => action.target,
            crate::Did::Closed => "closed".to_owned(),
        });
        targets.collect::<Vec<_>>()
    };
    let mut screen = Screen::with_lists_of(99);
    screen.show(question(&ENGLISH, actions(), Duration::ZERO));
    // Whoever presses twice does not answer it, and a step back counts at once.
    assert_eq!(wants(screen.press()), [""; 0]);
    assert_eq!(wants(screen.back()), ["stay"]);
    screen.show(question(&ENGLISH, actions(), crate::screens::MOMENT));
    screen.reaches_everything();
    assert_eq!(wants(screen.press()), ["stay"]);
    screen.go(&[Down]);
    assert_eq!(wants(screen.press()), ["reset"]);
}

#[test]
fn it_says_how_many_options_are_not_as_at_first() {
    let of = |changed: &[bool]| {
        let part = |(at, is_changed): (usize, &bool)| {
            let name = format!("ui.bell-{at}");
            let part = switch(&name, "Bell", true).does(UiAction::new("set"));
            let part = if *is_changed { part.changed() } else { part };
            Setting {
                name,
                parts: vec![part],
            }
        };
        let settings = changed.iter().enumerate().map(part).collect();
        let reset = |_: &str| UiAction::new("reset");
        let actions = (reset, UiAction::new("back"));
        as_text(&menu(&ENGLISH, Game::NewVegas, settings, actions))
    };
    assert!(!of(&[false, false]).contains("changed"));
    assert!(of(&[false, true]).ends_with(ENGLISH.one_differs));
    assert!(of(&[true, true, false]).ends_with("2 settings changed"));
}

#[test]
fn a_long_name_of_a_mod_is_the_name_of_a_part_all_the_same() {
    let name = format!("mod.{}.loud", "a".repeat(200));
    let short = name_of_part(&name);
    assert!(short.len() < 50, "{short}");
    assert_ne!(short, name_of_part(&format!("{name}er")));
    assert_eq!(name_of_part("ui.size"), "ui.size");
    assert_eq!(page_of(&name).len(), 204);
    let part = switch(&short, "Loud", true);
    let settings = vec![Setting {
        name,
        parts: vec![part],
    }];
    let reset = |_: &str| UiAction::new("reset");
    let menu = menu(
        &ENGLISH,
        Game::Fallout3,
        settings,
        (reset, UiAction::new("back")),
    );
    assert!(as_text(&menu).contains("Mod: aaa"));
}

#[test]
fn what_one_sees_of_the_world_has_a_preview_and_nothing_else_does() {
    for name in [
        "graphics.god-rays",
        "sky.stars",
        "far.land",
        "world.cells-around",
        "view.field-of-view",
    ] {
        assert!(is_seen(name), "{name}");
    }
    for name in [
        "ui.size",
        "audio.volume",
        "far.memory",
        "view.mouse-speed",
        "game.needs",
        "preview split",
    ] {
        assert!(!is_seen(name), "{name}");
    }
}

/// The place of the preview in our own look on a screen of this size.
fn place_of_the_preview(screen: [f32; 2]) -> Option<Rect> {
    let menu = of(Game::NewVegas, &["graphics.god-rays"]);
    let tree = tree(&menu);
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let all = StandIns::default().arrange(&Asked {
        owner: &Owner::Engine,
        menu: &menu.id,
        tree: &tree,
        theme: &theme,
        screen,
        focus: None,
        writing: None,
        keys: &crate::Keys::new(),
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
    });
    all?.preview
}

#[test]
fn the_preview_has_the_shape_of_a_screen_and_is_left_out_where_there_is_no_room() {
    for screen in [
        [1280.0, 720.0],
        [1600.0, 900.0],
        [2560.0, 1440.0],
        [3440.0, 1440.0],
    ] {
        // A theme has as many units from the top to the bottom on every screen.
        let screen: [f32; 2] =
            [screen[0] / screen[1], 1.0].map(|side: f32| side * crate::Theme::SCREEN);
        let place = place_of_the_preview(screen).unwrap();
        assert!(
            (place.width / place.height - 16.0 / 9.0).abs() < 0.01,
            "{place:?}"
        );
        assert!(place.right() <= screen[0] && place.bottom() < screen[1]);
    }
    assert_eq!(place_of_the_preview([400.0, 300.0]), None);
}
