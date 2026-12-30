// SPDX-License-Identifier: GPL-3.0-only

//! The display while playing out of made-up files: the engine puts in and places what the program of the game does.

use std::collections::BTreeMap;

use super::*;
use crate::arrange::{Cut, Decor, Picture, Tint};
use crate::screens::display::{self, Display, Line};
use crate::{Limits, UiTree};

/// The display out of these files on this screen, in the units of the file.
fn shows(files: &FileMenus, shown: &Display, screen: [f32; 2]) -> Arrangement {
    let model = display::menu(&ENGLISH, shown);
    let tree = UiTree::check(&model, &Limits::OF_THE_ENGINE).unwrap();
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let (scroll, keys) = (BTreeMap::new(), crate::Keys::new());
    let asked = Asked {
        owner: &Owner::Engine,
        menu: &model.id,
        tree: &tree,
        theme: &theme,
        screen,
        focus: None,
        writing: None,
        scroll: &scroll,
        texts: &ENGLISH,
        keys: &keys,
    };
    files.arrange(&asked).unwrap()
}

fn plays(health: i64) -> Display {
    Display {
        health: Some([health, 200]),
        has_compass: true,
        has_crosshair: true,
        ..Display::default()
    }
}

fn of(menu: &MadeUpMenu) -> (FileMenus, Arc<Folder>) {
    let menus = std::slice::from_ref(menu);
    let folder = Folder::of(menus);
    let ours = Arc::new(StandIns::default());
    let files = FileMenus::new(Game::NewVegas, folder.clone(), bindings(menus), ours);
    files.choose(WhichFace::Files);
    (files, folder)
}

/// Where the rope or the plate is seen in a group of a file, and in which colour. They are parts of one picture.
fn pictures(all: &Arrangement, from: f32) -> Vec<(Rect, Tint)> {
    let of_it = |decor: &Decor| match &decor.what {
        Drawn::Picture(Picture {
            cut: Cut::Share([left, ..], _),
            tint: Some(paint),
            ..
        }) if left.to_bits() == from.to_bits() => Some((decor.rect, paint.tint)),
        _ => None,
    };
    all.decor.iter().filter_map(of_it).collect()
}

const PLATE: f32 = 0.0;
const ROPE: f32 = 0.25;

fn words(all: &Arrangement) -> Vec<(&str, Rect)> {
    let words = all.decor.iter().filter_map(|decor| match &decor.what {
        Drawn::Words(text, _) => Some((text.as_str(), decor.rect)),
        _ => None,
    });
    words.collect()
}

fn at(place: Rect) -> [f32; 4] {
    [place.left, place.top, place.width, place.height]
}

#[test]
fn the_engine_puts_in_what_the_file_only_has_a_template_for_and_says_where_it_stands() {
    // The unit of a file: the screen is 960 high, and as wide as it is.
    for (hand, health) in [
        // 120 of 200 are 192 of 320, and it fills from the right: its right end is at 330 of its group.
        (
            Hand::Right,
            [1707.0 - 380.0 + 330.0 - 192.0, 830.0 + 40.0, 192.0, 20.0],
        ),
        (Hand::Left, [40.0 + 10.0, 830.0 + 40.0, 192.0, 20.0]),
    ] {
        let (files, _) = of(&screens::display(hand));
        let all = shows(&files, &plays(120), [1600.0, 900.0]);
        assert!(all.is_of_a_file);
        let seen = pictures(&all, ROPE).into_iter().map(|(place, _)| at(place));
        let seen: Vec<_> = seen.collect();
        let is_there = |wanted: [f32; 4]| {
            let near = |seen: &[f32; 4]| seen.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1.0);
            seen.iter().any(near)
        };
        assert!(is_there(health), "{hand:?}: {seen:?}");
        // The crosshair is in the middle, and nothing can be used.
        let middle = [1706.7 / 2.0 - 32.0, 480.0 - 16.0, 64.0, 32.0];
        assert!(is_there(middle), "{seen:?}");
        assert_eq!(pictures(&all, PLATE), []);
        assert_eq!(
            words(&all)
                .iter()
                .map(|(text, _)| *text)
                .collect::<Vec<_>>(),
            ["HP"]
        );
    }
}

#[test]
fn a_bar_has_a_whole_number_of_marks_and_one_as_long_as_there_is_any() {
    let (files, _) = of(&screens::display(Hand::Left));
    let mut wide = |health| {
        let all = shows(&files, &plays(health), [1600.0, 900.0]);
        let bar = pictures(&all, ROPE)
            .into_iter()
            .find(|(place, _)| place.left < 100.0);
        bar.map(|(place, _)| place.width)
    };
    let all = [0, 1, 5, 6, 100, 199, 200].map(&mut wide);
    let marks = [
        None,
        Some(1.0),
        Some(1.0),
        Some(2.0),
        Some(20.0),
        Some(40.0),
        Some(40.0),
    ];
    assert_eq!(all, marks.map(|marks| marks.map(|marks| 8.0 * marks)));
}

#[test]
fn a_place_that_the_file_says_stays_and_the_rest_follows_the_screen() {
    let (files, _) = of(&screens::display(Hand::Right));
    for screen in [
        [1600.0, 900.0],
        [1200.0, 900.0],
        [2100.0, 900.0],
        [1600.0, 900.0],
    ] {
        let all = shows(&files, &plays(200), screen);
        let wide = screen[0] / screen[1] * 960.0;
        let band = all.decor.iter().find_map(|decor| match &decor.what {
            Drawn::Band(band) => Some((decor.rect, band)),
            _ => None,
        });
        let (window, band) = band.unwrap();
        assert_eq!(at(window), [600.0, 840.0, 256.0, 32.0]);
        assert_eq!((band.whole, band.ahead), (256.0, 20.0));
        let bar = pictures(&all, ROPE)
            .into_iter()
            .find(|(place, _)| place.top > 860.0);
        assert!((bar.unwrap().0.right() - (wide - 50.0)).abs() < 1.0);
    }
}

#[test]
fn what_can_be_used_changes_the_crosshair_and_its_colour_when_it_belongs_to_somebody() {
    let (files, _) = of(&screens::display(Hand::Left));
    let mut line = Line {
        does: "Open".to_owned(),
        ..Line::default()
    };
    for (is_owned, tint) in [(false, Tint::Main), (true, Tint::Second)] {
        line.is_owned = is_owned;
        let display = Display {
            line: Some(line.clone()),
            ..plays(200)
        };
        let all = shows(&files, &display, [1600.0, 900.0]);
        let open = pictures(&all, PLATE);
        assert_eq!(
            open.iter().map(|(_, tint)| *tint).collect::<Vec<_>>(),
            [tint]
        );
        assert!(words(&all).iter().any(|(text, _)| *text == "Open"));
    }
    // Then nothing can be used any more, and nothing of it stays.
    let all = shows(&files, &plays(200), [1600.0, 900.0]);
    assert_eq!(pictures(&all, PLATE), []);
    assert_eq!(
        all,
        shows(
            &of(&screens::display(Hand::Left)).0,
            &plays(200),
            [1600.0, 900.0]
        )
    );
}

#[test]
fn the_file_of_a_mod_says_itself_where_things_stand_and_what_it_lacks_is_only_missing() {
    let menu = screens::display(Hand::Left);
    let (files, folder) = of(&menu);
    let xml = String::from_utf8(menu.part.bytes()).unwrap();
    // The group for health stands at the upper end there, and there is no piece for the line any more.
    let moved = xml.replacen(
        "<rect name=\"well\">",
        "<rect name=\"well\"><x>300</x><y>20</y>",
        1,
    );
    let moved = moved.replacen("<rect name=\"eye\">", "<rect name=\"other eye\">", 1);
    assert_ne!(moved, xml);
    folder.put_as_a_mod(menu.file, moved.into_bytes());
    let all = shows(&files, &plays(200), [1600.0, 900.0]);
    let bars = pictures(&all, ROPE);
    assert_eq!(
        bars.iter().map(|(place, _)| at(*place)).collect::<Vec<_>>(),
        [[310.0, 60.0, 320.0, 20.0]]
    );
}
