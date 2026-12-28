// SPDX-License-Identifier: GPL-3.0-only

//! The display while playing out of made-up files: the engine puts in and places what the program of the game does.

use std::collections::BTreeMap;

use super::*;
use crate::arrange::{Cut, Decor, Picture, Tint, Within};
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
    let folder = Folder::of(std::slice::from_ref(menu));
    (of_folder(menu, &folder), folder)
}

fn of_folder(menu: &MadeUpMenu, folder: &Arc<Folder>) -> FileMenus {
    let bindings = bindings(std::slice::from_ref(menu));
    let ours = Arc::new(StandIns::default());
    let files = FileMenus::new(Game::NewVegas, folder.clone(), bindings, ours);
    files.choose(WhichFace::Files);
    files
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

/// A mod brings the points of the compass with twice the dots. Its list names only as much of them as is seen at once, and its file
/// fits that into the place (C77). So all of it is as much longer than the place as the strip is than the part.
#[test]
fn c77_the_compass_goes_on_beyond_the_part_that_a_mod_names() {
    let menu = screens::display(Hand::Right);
    let (_, folder) = of(&menu);
    let of_size = |wide: u32, high: u32| {
        let mut bytes = vec![0; 128];
        bytes[12..16].copy_from_slice(&high.to_le_bytes());
        bytes[16..20].copy_from_slice(&wide.to_le_bytes());
        bytes
    };
    folder.put("textures/made up/rope.dds", of_size(512, 32));
    let list = "made up\\rope.dds\tplates0.dds, 0, 2D, 0, 0.5, 0, 0.25, 0.0625\n";
    let there = "textures/interface/made up/plates";
    folder.put_as_a_mod(&format!("{there}.tai"), list.as_bytes().to_vec());
    folder.put_as_a_mod(&format!("{there}0.dds"), of_size(1024, 1024));
    let all = shows(&of_folder(&menu, &folder), &plays(200), [1600.0, 900.0]);
    let band = all.decor.iter().find_map(|decor| match &decor.what {
        Drawn::Band(band) => Some((decor.rect, band)),
        _ => None,
    });
    let (window, band) = band.unwrap();
    assert_eq!(window.width, 256.0);
    assert_eq!((band.whole, band.ahead), (4.0 * 256.0, 20.0));
    let [(place, Drawn::Picture(strip))] = &band.things[..] else {
        panic!("{:?}", band.things)
    };
    assert_eq!([place.width, place.height], [1024.0, 32.0]);
    let whole = Cut::Share([0.0, 0.5, 1.0, 0.0625], Within::Whole);
    assert_eq!(strip.cut, whole);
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

/// The way of a mod that lets the player move things: it puts a group into a tile of its own, and beside the piece that the program
/// makes it puts one that follows it (C45 of `specs/menus/display-while-playing.md`).
#[test]
fn a_mod_puts_a_group_into_a_tile_of_its_own_and_a_piece_beside_that_of_the_game() {
    let menu = screens::display(Hand::Right);
    let (files, folder) = of(&menu);
    let marks = |files: &FileMenus| {
        let all = shows(files, &plays(120), [1600.0, 900.0]);
        let bars = pictures(&all, ROPE).into_iter().map(|(place, _)| place);
        let mut bars = bars.filter(|place| place.top > 860.0);
        let bar = bars.next().unwrap();
        assert!(bars.next().is_none());
        at(bar)
    };
    let before = marks(&files);
    assert!((before[0] - (1706.7 - 380.0 + 330.0 - 192.0)).abs() < 1.0);
    let xml = String::from_utf8(menu.part.bytes()).unwrap();
    let copy =
        |name: &str| format!("<{name}><copy src=\"sibling(water)\" trait=\"{name}\"/></{name}>");
    let follows = format!(
        "<image name=\"of the mod\"><filename>made up\\rope.dds</filename><texatlas>interface\\made up\\plates.tai</texatlas>\
        <zoom>-1</zoom><systemcolor>&hudmain;</systemcolor>{}{}{}<x><copy src=\"sibling(water)\" trait=\"x\"/>\
        <sub src=\"screen()\" trait=\"width\"/><add>-100</add></x></image>",
        copy("y"),
        copy("width"),
        copy("height"),
    );
    let around =
        "<rect name=\"mod\"><locus>1</locus><x><copy src=\"screen()\" trait=\"width\"/></x>";
    let moved = xml.replacen(
        "<rect name=\"well\">",
        &format!("{around}<rect name=\"well\">"),
        1,
    );
    let moved = moved.replacen("<rect name=\"wind\">", "</rect><rect name=\"wind\">", 1);
    let (head, rest) = moved.split_once("<template name=\"water\">").unwrap();
    let (piece, rest) = rest.split_once("</template>").unwrap();
    let piece = piece.replacen(
        "<image name=\"water\">",
        "<image name=\"water\"><visible>0</visible>",
        1,
    );
    let moved = format!("{head}<template name=\"water\">{piece}{follows}</template>{rest}");
    folder.put_as_a_mod(menu.file, moved.into_bytes());
    let after = marks(&of_folder(&menu, &folder));
    assert!(
        (after[0] - (before[0] - 100.0)).abs() < 0.1,
        "{before:?} {after:?}"
    );
    assert_eq!(after[1..], before[1..]);
}
