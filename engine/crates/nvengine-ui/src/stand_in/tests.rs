// SPDX-License-Identifier: GPL-3.0-only

//! What a menu of the engine gets as its places, on screens of all shapes and with letters of all sizes.

use std::collections::BTreeMap;
use std::time::Duration;

use super::*;
use crate::Game;
use crate::looks::DisplayColour;
use crate::model::{UiAction, UiModel};
use crate::screens::pause::{self, Company, Leaving, Saved};
use crate::screens::{in_front, settings, start};
use crate::texts::ENGLISH;
use crate::theme::Theme;
use crate::tree::{Limits, UiTree};

/// 16:9, 21:9 and 4:3, and the first two and a tiny screen with letters of twice the size.
const SCREENS: [[f32; 2]; 6] = [
    [1600.0, 900.0],
    [2100.0, 900.0],
    [1200.0, 900.0],
    [800.0, 450.0],
    [1050.0, 450.0],
    [600.0, 450.0],
];
/// The looks like the original. The modern ones are in the tests of their own file.
const LOOKS: [GameLook; 2] = [NEW_VEGAS, FALLOUT_3];
const NEW_VEGAS: GameLook = GameLook::Original(Game::NewVegas);
const FALLOUT_3: GameLook = GameLook::Original(Game::Fallout3);

fn theme(look: GameLook) -> Theme {
    look.theme(DisplayColour::OfTheLook, false)
}

fn settings_menu() -> UiModel {
    let reset = |_: &str| UiAction::new("reset");
    let actions = (reset, UiAction::new("back"));
    settings::menu(&ENGLISH, Game::NewVegas, Vec::new(), actions)
}

fn all_menus() -> [UiModel; 6] {
    let long = Duration::from_secs(9);
    let leaving = Leaving::End;
    let start = start::Start {
        name: "Nine Bells",
        ..start::Start::default()
    };
    let pause = pause::Pause {
        company: Company::Host,
        ..pause::Pause::default()
    };
    [
        start::menu(&ENGLISH, &start),
        start::question(&ENGLISH, start::About::GoOn, long),
        pause::menu(&ENGLISH, &pause),
        pause::question(&ENGLISH, leaving, Company::Host, Saved::Never, long),
        settings_menu(),
        settings::question(&ENGLISH, ["stay", "reset"].map(UiAction::new), long),
    ]
}

fn arrange(owner: &Owner, menu: &UiModel, theme: &Theme, screen: [f32; 2]) -> Option<Arrangement> {
    let tree = UiTree::check(menu, &Limits::OF_THE_ENGINE).unwrap();
    let arrangement = StandIns::default().arrange(&Asked {
        owner,
        menu: &menu.id,
        tree: &tree,
        theme,
        screen,
        focus: None,
        writing: None,
        keys: &crate::Keys::new(),
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
    })?;
    let lacks: Vec<_> = arrangement.lacks(&tree).collect();
    assert!(lacks.is_empty(), "{:?} on {screen:?}: {lacks:?}", menu.id);
    Some(arrangement)
}

#[test]
fn every_part_that_can_be_used_has_a_place_on_every_screen() {
    for (look, screen) in LOOKS
        .into_iter()
        .flat_map(|look| SCREENS.map(|screen| (look, screen)))
    {
        for menu in all_menus() {
            let all = arrange(&Owner::Engine, &menu, &theme(look), screen).unwrap();
            assert_eq!(all.units, screen);
            for (id, placed) in &all.placed {
                let rect = placed.rect;
                let here = format!("{id} of {:?} on {screen:?}: {rect:?}", menu.id);
                assert!(rect.left >= 0.0 && rect.right() <= screen[0], "{here}");
                assert!(
                    rect.top >= 0.0 && rect.bottom() <= screen[1] + 0.01,
                    "{here}"
                );
                assert!(rect.width >= 180.0 && rect.height >= 30.0, "{here}");
            }
        }
    }
}

#[test]
fn the_entries_of_the_first_screen_and_of_the_pause_are_in_the_right_third() {
    for screen in &SCREENS[..3] {
        for menu in [0, 2].map(|at| all_menus()[at].clone()) {
            let all = arrange(&Owner::Engine, &menu, &theme(NEW_VEGAS), *screen).unwrap();
            let entries = &all.placed[&"entries".into()];
            assert!(entries.rect.left >= screen[0] * 2.0 / 3.0 - 0.01);
            // They stand at the lower end, and grow upward.
            assert_eq!(entries.snug, Some(Side::End));
            assert!(entries.bare);
        }
    }
    // The title of the pause is only for who hears it.
    let pause = arrange(
        &Owner::Engine,
        &all_menus()[2],
        &theme(NEW_VEGAS),
        SCREENS[0],
    );
    assert!(!pause.unwrap().placed.contains_key(&"title".into()));
}

#[test]
fn the_rows_of_the_settings_are_in_the_left_two_thirds_and_end_above_the_sentence() {
    for screen in SCREENS {
        let all = arrange(&Owner::Engine, &settings_menu(), &theme(FALLOUT_3), screen);
        let all = all.unwrap();
        let place = |id: &str| all.placed[&id.into()].rect;
        let rows = place("list play");
        let pages = place("pages");
        assert!(rows.right() < pages.left, "{screen:?}");
        assert!(rows.right() <= screen[0] * 2.0 / 3.0 || screen[1] < 900.0);
        assert!(rows.bottom() <= all.about.unwrap().rect.top, "{screen:?}");
        assert!(rows.top >= place("title").top + 30.0);
        // The way back and the defaults have a line each, below the pages.
        assert!(pages.bottom() < place("back").top);
    }
}

#[test]
fn a_question_is_a_box_of_a_third_of_the_screen_with_everything_around_it() {
    for menu in [1, 3, 5].map(|at| all_menus()[at].clone()) {
        let all = arrange(&Owner::Engine, &menu, &theme(NEW_VEGAS), SCREENS[0]).unwrap();
        let placed = &all.placed[&"all".into()];
        assert!((placed.rect.width - 1600.0 / 3.0).abs() < 1.0);
        assert!((placed.rect.left + placed.rect.width / 2.0 - 800.0).abs() < 1.0);
        assert!(!placed.bare);
        assert_eq!(placed.snug, Some(Side::Middle));
        assert_eq!(all.around, Around::Everything);
    }
}

#[test]
fn the_picture_changes_in_one_look_and_stays_in_the_other() {
    let menu = &all_menus()[0];
    let turns = |look| {
        let all = arrange(&Owner::Engine, menu, &theme(look), SCREENS[0]).unwrap();
        let mut decor = all.decor.iter();
        let of_many = decor.find_map(|decor| match &decor.what {
            Drawn::Turns(pictures, ..) => Some(pictures.len()),
            Drawn::Picture(_) => Some(1),
            _ => None,
        });
        of_many.unwrap()
    };
    assert_eq!(turns(NEW_VEGAS), 1);
    assert!(turns(FALLOUT_3) > 1);
}

#[test]
fn a_menu_without_places_of_its_own_is_a_box_whoever_has_its_name() {
    let mut menu = all_menus()[2].clone();
    let of_mod = Owner::Mod("bells".parse().unwrap());
    for owner in [Owner::Engine, of_mod] {
        if owner == Owner::Engine {
            menu.id = "other".into();
        } else {
            menu.id = pause::id();
        }
        for screen in SCREENS {
            let all = arrange(&owner, &menu, &theme(NEW_VEGAS), screen).unwrap();
            assert_eq!(all.placed.len(), 1);
            assert!(!all.placed[&"all".into()].bare);
        }
    }
}

#[test]
fn what_can_be_used_is_a_line_at_the_lower_end_without_a_box_and_nothing_gets_darker() {
    let bell = |is_owned| in_front::InFront {
        thing: nvsim_testkit::id(0, 7),
        name: "Old bell",
        using: in_front::Using::Take,
        is_owned,
        distance: 1.0,
        reach: 10.0,
    };
    for (look, screen) in LOOKS
        .into_iter()
        .flat_map(|look| SCREENS.map(|screen| (look, screen)))
    {
        let theme = theme(look);
        for (is_owned, tint) in [(false, Tint::Main), (true, Tint::Own(theme.warning))] {
            let menu = in_front::menu(&ENGLISH, Some(&bell(is_owned)), None).unwrap();
            let all = arrange(&Owner::Engine, &menu, &theme, screen).unwrap();
            assert_eq!(all.decor, []);
            let (_, placed) = all.placed.first_key_value().unwrap();
            assert!(placed.bare, "it has no box");
            assert_eq!(placed.letters.unwrap().paint.tint, tint);
            assert!(placed.rect.top > screen[1] / 2.0 && placed.rect.bottom() < screen[1]);
            assert_eq!(placed.snug, Some(Side::End));
        }
    }
}

#[test]
fn the_plain_look_has_no_places() {
    for menu in all_menus() {
        let owner = Owner::Engine;
        assert_eq!(arrange(&owner, &menu, &Theme::CALM, SCREENS[0]), None);
        assert_eq!(arrange(&owner, &menu, &Theme::CLEAR, SCREENS[0]), None);
    }
}
