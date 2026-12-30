// SPDX-License-Identifier: GPL-3.0-only

//! A made-up menu with a list as both games build theirs: the file leaves to the program where its rows stand, which of
//! them the frame is around and how far it is scrolled.

use nvdata_testkit::font::FontMaker;

use super::*;
use crate::Keys;
use crate::arrange::{Decor, Font};
use crate::tiles::fonts::FontFiles;

const FILE: &str = "menus/made/up.xml";

fn copy(src: &str, of_trait: &str) -> Part {
    Part::from("copy", src, of_trait)
}

/// The list: a frame, a scroll bar, and the traits that the program fills.
fn list() -> Part {
    let frame = Part::called("rect", "lb_highlight_box")
        .with("locus", "&true;")
        .works("y", [copy("parent()", "_highlight_y")])
        .works("height", [copy("parent()", "_selected_height")])
        .works("width", [copy("parent()", "width")])
        .works(
            "visible",
            [copy("parent()", "_enabled"), Part::step("gt", 0)],
        )
        .put(
            Part::called("image", "frame")
                .with("filename", "made/frame.dds")
                .works("width", [copy("parent()", "width")])
                .works("height", [copy("parent()", "height")]),
        );
    Part::called("rect", "list")
        .with("id", 4)
        .with("locus", "&true;")
        .with("clipwindow", "&true;")
        .with("x", 100)
        .with("y", 200)
        .with("width", 500)
        .with("_number_of_visible_items", 4)
        .put(frame)
        .put(
            Part::called("rect", "lb_scrollbar")
                .with("_number_of_items", 1)
                .with("_number_of_visible_items", 1),
        )
}

/// A row that says no height of its own when `high` is 0.
fn row(name: &str, high: i32) -> Part {
    let y = [
        copy("me()", "_y"),
        Part::of(
            "sub",
            [
                copy("sibling(lb_scrollbar)", "_current_value"),
                Part::from("mult", "parent()", "_scroll_delta"),
            ],
        ),
    ];
    let row = Part::called("rect", "row")
        .with("locus", "&true;")
        .with("width", 500)
        .with("height", high)
        .with("_VerticalSpacing", 20)
        .works("y", y)
        .works("visible", [copy("me()", "listindex"), Part::step("gte", 0)])
        .put(
            Part::called("text", "label")
                .with("font", 3)
                .works("string", [copy("parent()", "string")]),
        )
        .put(
            Part::called("rect", "line")
                .with("x", 250)
                .works("width", [copy("parent()", "user3"), Part::step("mult", 8)])
                .with("height", 20),
        );
    Part::called("template", name).put(row)
}

fn menu(high: i32, how: &str) -> MadeUpMenu {
    menu_with(list(), high, how)
}

fn menu_with(list: Part, high: i32, how: &str) -> MadeUpMenu {
    let part = Part::called("menu", "Made up")
        .put(list)
        .put(
            Part::called("text", "name")
                .with("alpha", 0)
                .with("string", "A name")
                .works("brightness", [copy("globals()", "_bright")]),
        )
        .put(row("plain", high))
        .put(row("line", high));
    let binding = format!(
        r##"
file = "{FILE}"
behind = ["made/none.dds", "made/frame.dds"]
pad = ["user5", "of a tile/user6", "#9/label/user7"]
[[given]]
tile = "name"
sets = {{ alpha = 200 }}
[[given]]
tile = "nowhere"
sets = {{ alpha = 200 }}
[[list]]
part = "all"
into = "#4"
box = "{how}"
rows.slider = {{ template = "line", gives = {{ user3 = 25 }}, sets = {{ text = "string", amount = "user0", most = 25, line = "line" }} }}
rows.choice = {{ template = "line", sets = {{ text = "string", value = "string", aside = "user4" }} }}
rows.field = {{ template = "plain", gives = {{ user3 = 7 }}, sets = {{ text = "string", value = "string" }} }}
rows.any = {{ template = "plain", sets = {{ text = "string", usable = "_enabled" }} }}
"##
    );
    MadeUpMenu {
        menu: "engine:made-up",
        file: FILE,
        part,
        binding,
    }
}

fn ten() -> UiModel {
    let rows = (0..10).map(|number| {
        let id = format!("entry {number}");
        match number {
            7 => parts::slider(&id, "How far", 50, [0, 100, 1]).does(UiAction::new("a")),
            _ => parts::button(&id, &format!("Entry {number}"), UiAction::new("a")),
        }
    });
    UiModel::new("engine:made-up", parts::list("all", rows))
}

fn folder_with_shared(folder: &Arc<Folder>) {
    let shared = Part::called("rect", "Shared").with("_bright", 255);
    folder.put(read::SHARED, shared.bytes());
}

fn front(high: i32, how: &str, folder: &Arc<Folder>) -> Front {
    folder_with_shared(folder);
    front_of(high, how, folder)
}

/// The same without the file that has the shared values, unless somebody put one there.
fn front_of(high: i32, how: &str, folder: &Arc<Folder>) -> Front {
    front_with(menu(high, how), folder)
}

fn front_with(menu: MadeUpMenu, folder: &Arc<Folder>) -> Front {
    let mut front = front_without(menu, folder);
    front.open(&ten());
    front
}

/// The same while no menu is open.
fn front_without(menu: MadeUpMenu, folder: &Arc<Folder>) -> Front {
    let menus = [menu];
    folder.put(FILE, menus[0].part.bytes());
    let frame = &screens::pictures()[0].1;
    folder.put("textures/made/frame.dds", frame.clone());
    Front::new(Game::NewVegas, Arc::clone(folder), &menus)
}

fn rect_of(front: &Front, part: &str) -> Rect {
    front.seen().placed[&part.into()].rect
}

/// The place of the frame of the file.
fn frame(front: &Front) -> Rect {
    let mut decor = front.seen().decor.iter();
    let frame = decor.find(|decor| matches!(decor.what, Drawn::Picture(_)) && decor.depth > -10.0);
    frame.expect("a row has the focus").rect
}

#[test]
fn a_list_of_the_games_follows_its_rows_and_scrolls_with_the_focus() {
    let mut front = front(48, "some", &Arc::default());
    assert_eq!(
        front.notes(),
        ["the menu `engine:made-up` comes from menus/made/up.xml"]
    );
    let window = rect_of(&front, "all");
    // Four rows are seen, as the file says.
    assert_eq!((window.top, window.height), (200.0, 4.0 * 48.0));
    for number in 0..10 {
        let part = format!("entry {number}");
        assert_eq!(front.focus(), part);
        let place = rect_of(&front, &part);
        assert_eq!(place.height, 48.0);
        assert!(
            place.top >= window.top - 0.5 && place.bottom() <= window.bottom() + 0.5,
            "{place:?}"
        );
        let frame = frame(&front);
        assert!((frame.top - place.top).abs() < 0.5, "{frame:?} {place:?}");
        front.go(Direction::Down);
    }
    // What the program shows is seen, and the first picture that is there lies behind everything.
    let seen = front.seen();
    assert!(front.words().contains(&"A name"));
    let behind = &seen.decor[0];
    assert!(
        matches!(&behind.what, Drawn::Picture(picture) if picture.from == Source::Game("textures/made/frame.dds".to_owned()))
    );
    assert_eq!((behind.rect.left, behind.rect.width), (0.0, seen.units[0]));
}

/// A mod has the frame around a row a little below the names. That is no backdrop. The dark place of a menu lies above its
/// picture and below all else that it has.
#[test]
fn the_dark_place_covers_the_picture_of_a_menu_and_nothing_else_of_it() {
    let image = |name: &str, depth: &str, [x, y, width, height]: [i32; 4]| {
        Part::called("image", name)
            .with("filename", "made/frame.dds")
            .with("depth", depth)
            .with("x", x)
            .with("y", y)
            .with("width", width)
            .with("height", height)
    };
    let below = image("below", "-0.1", [0, 0, 499, 48]);
    let folder = Arc::default();
    folder_with_shared(&folder);
    let mut menu = menu_with(list().put(below), 48, "some");
    menu.binding = format!("veil = true\n{}", menu.binding);
    menu.part = menu
        .part
        .put(image("picture", "-2", [0, 0, 1200, 900]))
        .put(image("line", "-1", [40, 40, 333, 2]));
    let front = front_with(menu, &folder);
    let seen = front.seen();
    let deep =
        |is: &dyn Fn(&Decor) -> bool| seen.decor.iter().find(|decor| is(decor)).unwrap().depth;
    let wide = |width: f32| move |decor: &Decor| (decor.rect.width - width).abs() < 0.1;
    let [picture, line, frame] = [1200.0, 333.0, 499.0].map(|width| deep(&wide(width)));
    let veil = deep(&|decor| matches!(decor.what, Drawn::Veil(_)));
    assert!(picture < veil && veil < line && line < 0.0);
    assert!((0.0..1.0).contains(&frame), "{frame}");
}

/// The file works the height of the list out from how many rows there are and how high they are, and both come from the program.
#[test]
fn a_list_with_room_for_all_its_rows_begins_at_its_top() {
    let height = [
        copy("me()", "_number_of_visible_items"),
        Part::from("mult", "me()", "_scroll_delta"),
    ];
    let list = list().with("_scroll_delta", 10).works("height", height);
    let folder = Arc::default();
    folder_with_shared(&folder);
    let mut front = front_without(menu_with(list, 48, "all"), &folder);
    let rows = (0..7).map(|number| {
        let row = parts::button(&format!("entry {number}"), "An entry", UiAction::new("a"));
        // The focus begins at the first one that can be used.
        if number < 6 {
            row.locked("Not now.")
        } else {
            row
        }
    });
    front.open(&UiModel::new("engine:made-up", parts::list("all", rows)));
    assert_eq!(front.focus(), "entry 6");
    let window = rect_of(&front, "all");
    assert_eq!((window.top, window.height), (200.0, 7.0 * 48.0));
    assert_eq!(rect_of(&front, "entry 0").top, window.top);
}

/// The window has room for four rows and a half.
#[test]
fn a_list_of_the_games_shows_only_whole_rows() {
    let folder = Arc::default();
    folder_with_shared(&folder);
    let menu = menu_with(list().with("height", 4 * 48 + 24), 48, "some");
    let mut front = front_with(menu, &folder);
    let window = |front: &Front| rect_of(front, "all");
    assert_eq!(window(&front).height, 4.0 * 48.0);
    for way in [Direction::Down, Direction::Up] {
        for _ in 0..10 {
            let place = rect_of(&front, &front.focus());
            let from = place.top - window(&front).top;
            let row = (from / 48.0).round();
            assert!((from - row * 48.0).abs() < 0.5, "{from}");
            assert!((0.0..4.0).contains(&row), "{row}");
            // A text of a row that is not seen as a whole is not there at all.
            let mut decor = front.seen().decor.iter();
            let is_cut = decor.any(|decor| {
                matches!(&decor.what, Drawn::Words(text, _) if text.starts_with("Entry"))
                    && decor.rect.top > window(&front).bottom() - 1.0
                    && decor.clip.is_none_or(|clip| clip.bottom() > decor.rect.top)
            });
            assert!(!is_cut);
            front.go(way);
        }
    }
}

/// The list of things in both games says how high it is and not how many rows that are. The lower arrow stands at its end, where
/// only a part of a row would have room, and is not cut off with that.
#[test]
fn a_list_without_a_number_of_rows_shows_its_arrows_when_not_all_have_room() {
    let arrows = Part::called("image", "arrows")
        .with("filename", "made/frame.dds")
        .with("width", 321)
        .with("height", 20)
        .works("y", [copy("parent()", "height"), Part::step("sub", 20)])
        .works(
            "visible",
            [
                copy("sibling(lb_scrollbar)", "_number_of_items"),
                Part::from("gt", "sibling(lb_scrollbar)", "_number_of_visible_items"),
            ],
        );
    for (rows, shows) in [(4, true), (10, false)] {
        let folder = Arc::default();
        folder_with_shared(&folder);
        let list = list()
            .put(arrows.clone())
            .with("_number_of_visible_items", 0)
            .with("height", rows * 48 + 24);
        let front = front_with(menu_with(list, 48, "some"), &folder);
        let mut decor = front.seen().decor.iter();
        let is_there = decor.any(|decor| (decor.rect.width - 321.0).abs() < 0.1);
        assert_eq!(is_there, shows, "{rows}");
    }
}

/// The frame is larger than its picture, which has 256 by 32 dots.
#[test]
fn the_last_dots_of_a_picture_go_on_to_the_end_of_its_place() {
    let front = front(48, "some", &Arc::default());
    let row = rect_of(&front, "entry 0");
    let pictures = front.seen().decor.iter().filter_map(|decor| {
        let Drawn::Picture(picture) = &decor.what else {
            return None;
        };
        (decor.depth > -10.0).then_some((decor.rect, picture.cut))
    });
    let pictures: Vec<_> = pictures.collect();
    let places: Vec<_> = pictures.iter().map(|(rect, _)| *rect).collect();
    let at = |left, top, width, height| Rect {
        left: row.left + left,
        top: row.top + top,
        width,
        height,
    };
    // The first one is the picture itself, which stops where its dots do.
    let expected = [
        at(0.0, 0.0, 500.0, 48.0),
        at(256.0, 0.0, 244.0, 32.0),
        at(0.0, 32.0, 256.0, 16.0),
        at(256.0, 32.0, 244.0, 16.0),
    ];
    assert_eq!(places, expected);
    // What goes on is less than one dot of the picture, right at its edge.
    let Cut::Share([left, _, width, height], _) = pictures[1].1 else {
        panic!("it is no part of the picture: {:?}", pictures[1]);
    };
    assert!(left > 255.0 / 256.0 && left + width < 1.0 && width > 0.0);
    assert_eq!(height, 1.0);
}

/// Several pages have their rows in one list of the file, which says no height.
#[test]
fn a_list_is_as_high_as_the_rows_of_the_page_that_is_shown() {
    let mut front = front(48, "some", &Arc::default());
    let few = (0..2).map(|number| {
        let id = format!("few {number}");
        parts::button(&id, "Few", UiAction::new("a"))
    });
    front.open(&UiModel::new("engine:made-up", parts::list("all", few)));
    assert_eq!(rect_of(&front, "all").height, 2.0 * 48.0);
    front.open(&ten());
    assert_eq!(rect_of(&front, "all").height, 4.0 * 48.0);
}

#[test]
fn a_choice_has_room_for_its_widest_value_and_the_keys_for_a_step_have_their_names() {
    let folder = Arc::default();
    folder_with_shared(&folder);
    let mut front = front_with(menu(48, "all"), &folder);
    let tones = ["low", "as loud as the bells of a town"].map(str::to_owned);
    let rows = [
        parts::choice("tone", "Tone", &tones, "low"),
        parts::field("ring", "Ring", "key:Enter pad:South").noted("Enter, Pad A"),
        parts::field("ringer", "Ringer", "Ada: a ringer"),
    ];
    let rows = rows.map(|row| row.does(UiAction::new("set")));
    front.open(&UiModel::new("engine:made-up", parts::list("all", rows)));
    let words = front.words();
    assert!(words.contains(&"Enter, Pad A"), "{words:?}");
    assert!(words.contains(&"Ada: a ringer"), "{words:?}");
    let mut state = front.own.state();
    let face = state.faces.get_mut(&"engine:made-up".into()).unwrap();
    let mut tree = face.tree().clone();
    let lists = tree.children(tree.menu());
    let rows: Vec<_> = lists.flat_map(|list| tree.children(list)).collect();
    let aside = rows.into_iter().filter_map(|row| tree.value(row, "user4"));
    let aside = aside.map(|aside| aside.number());
    let aside: Vec<f32> = aside.filter(|aside| *aside > 0.0).collect();
    let widest = |text: &str| {
        let seen = tree
            .back_to_front()
            .into_iter()
            .filter_map(|tile| tree.seen(tile));
        let mut words = seen.filter_map(|seen| match &seen.what {
            nvsim_menu::What::Words(words) if words.text.as_ref() == text => Some(words.clone()),
            _ => None,
        });
        let words = nvsim_menu::Words {
            text: tones[1].as_str().into(),
            ..words.next().unwrap()
        };
        letters::extent(&words, None)[0]
    };
    assert_eq!(aside.len(), 1);
    assert!(aside[0] > widest("low") / 2.0, "{aside:?}");
}

/// A slider of the games is a line without a number.
#[test]
fn the_number_of_a_slider_stands_at_the_end_of_its_row_where_the_binding_has_room() {
    let folder = Arc::default();
    folder_with_shared(&folder);
    let mut menu = menu(48, "all");
    menu.binding = menu
        .binding
        .replace("line = \"line\"", "line = \"line\", number = 60");
    let front = front_with(menu, &folder);
    let row = rect_of(&front, "entry 7");
    let words = |said: &str| {
        let mut decor = front.seen().decor.iter();
        let words =
            decor.find(|decor| matches!(&decor.what, Drawn::Words(text, _) if text == said));
        words.expect("it is written").rect
    };
    let (name, number) = (words("How far"), words("50"));
    assert_eq!(
        (number.left, number.right()),
        (row.right() - 60.0, row.right() - 6.0)
    );
    assert_eq!((number.top, number.height), (name.top, name.height));
}

/// The file has its own look for it, and dimmed twice nobody could read it.
#[test]
fn an_entry_that_cannot_be_used_is_made_dim_by_the_file_or_by_the_engine_and_not_by_both() {
    for (says_it, solid) in [(true, u8::MAX), (false, 114)] {
        let folder = Arc::default();
        folder_with_shared(&folder);
        let mut menu = menu(48, "all");
        if !says_it {
            menu.binding = menu.binding.replace(", usable = \"_enabled\"", "");
        }
        let mut front = front_with(menu, &folder);
        let rows = [
            parts::button("on", "On", UiAction::new("a")),
            parts::button("off", "Off", UiAction::new("a")).off(),
        ];
        front.open(&UiModel::new("engine:made-up", parts::list("all", rows)));
        let mut decor = front.seen().decor.iter();
        let off = decor.find_map(|decor| match &decor.what {
            Drawn::Words(text, letters) if text == "Off" => Some(letters.paint.solid),
            _ => None,
        });
        assert_eq!(off, Some(solid));
    }
}

/// In the files of both games the arrow on the left is there below 2, and the one on the right above 0.
#[test]
fn the_arrows_of_a_row_say_which_way_its_value_can_still_go() {
    let arrow = |says: &str, there: Part| {
        let visible = [copy("parent()", "user2"), there];
        Part::called("text", says)
            .with("string", says)
            .works("visible", visible)
    };
    let row = Part::called("rect", "row")
        .with("locus", "&true;")
        .with("width", 500)
        .with("height", 48)
        .works("y", [copy("me()", "_y")])
        .put(arrow("less", Part::step("lt", 2)))
        .put(arrow("more", Part::step("gt", 0)));
    let mut menu = menu(48, "all");
    menu.part = menu.part.put(Part::called("template", "arrows").put(row));
    menu.binding
        .push_str("rows.switch = { template = \"arrows\", sets = { ways = \"user2\" } }\n");
    menu.binding = menu.binding.replace(
        "template = \"line\", gives = { user3 = 25 }, sets = { text = \"string\",",
        "template = \"arrows\", sets = { ways = \"user2\",",
    );
    let folder = Arc::default();
    folder_with_shared(&folder);
    let mut front = front_with(menu, &folder);
    let does = || UiAction::new("a");
    for (row, less, more) in [
        (parts::slider("row", "How far", 0, [0, 100, 1]), false, true),
        (parts::slider("row", "How far", 9, [0, 100, 1]), true, true),
        (
            parts::slider("row", "How far", 100, [0, 100, 1]),
            true,
            false,
        ),
        (parts::switch("row", "Whether", false), false, true),
        (parts::switch("row", "Whether", true), true, false),
    ] {
        front.open(&UiModel::new(
            "engine:made-up",
            parts::list("all", [row.does(does())]),
        ));
        let words = front.words();
        assert_eq!(
            ["less", "more"].map(|arrow| words.contains(&arrow)),
            [less, more]
        );
    }
}

/// A picture for a button is only seen by somebody who has one.
#[test]
fn a_controller_in_the_hand_is_a_value_of_the_menu_and_of_all_that_menus_share() {
    let folder = Arc::default();
    folder_with_shared(&folder);
    let hint = |name: &str, copied: Part| {
        Part::called("text", name)
            .with("string", name)
            .works("visible", [copied])
    };
    let list = list();
    let mut menu = menu_with(list, 48, "some");
    menu.part = menu
        .part
        .put(hint("of the menu", copy("parent()", "user5")))
        .put(hint("of all", copy("globals()", "_Has360Controller")))
        .put(hint("of a tile", copy("me()", "user6")))
        .put(
            Part::called("rect", "with an id")
                .with("id", 9)
                .put(hint("label", copy("me()", "user7"))),
        );
    let mut front = front_with(menu, &folder);
    let hints = |front: &Front| {
        let words = front.words();
        ["of the menu", "of all", "of a tile", "label"].map(|hint| words.contains(&hint))
    };
    assert_eq!(hints(&front), [false; 4]);
    for pad in [true, false] {
        front.host.use_keys(Keys {
            pad,
            ..Keys::default()
        });
        front.draw();
        assert_eq!(hints(&front), [pad; 4]);
    }
}

#[test]
fn the_line_of_a_slider_is_where_the_file_has_it_and_its_row_is_not_drawn_twice() {
    let front = front(48, "all", &Arc::default());
    let window = rect_of(&front, "all");
    assert_eq!(window.height, 480.0);
    let seen = front.seen();
    let slider = &seen.placed[&"entry 7".into()];
    assert!(slider.hollow);
    let line = seen.lines[&"entry 7".into()];
    assert_eq!((line.left, line.width), (350.0, 200.0));
    assert_eq!(line.top, slider.rect.top);
    assert_eq!(seen.lines.len(), 1);
}

#[test]
fn a_row_that_says_no_height_is_as_high_as_its_letters_and_the_room_around_them() {
    let folder = Arc::default();
    let maker = FontMaker::new("made_up");
    let paths = FontFiles::default();
    let (_, table) = paths.iter().find(|(number, _)| *number == 3).unwrap();
    let sheet = nvdata_font::Font::read(&maker.table())
        .unwrap()
        .sheet(table);
    let folder: Arc<Folder> = folder;
    folder.put(table, maker.table());
    folder.put(&sheet, screens::pictures()[0].1.clone());
    let front = front(0, "all", &folder);
    assert_eq!(rect_of(&front, "entry 1").height, maker.height + 20.0);
    let step = rect_of(&front, "entry 1").top - rect_of(&front, "entry 0").top;
    assert_eq!(step, maker.height + 20.0);
    let seen = front.seen();
    let read = seen.fonts.get(3).expect("a text is written in it");
    assert_eq!(read.sheet(), sheet);
    let sizes = seen.decor.iter().filter_map(|decor| match &decor.what {
        Drawn::Words(text, letters) if text.starts_with("Entry") => {
            Some((letters.font, letters.size))
        }
        _ => None,
    });
    let sizes: Vec<_> = sizes.collect();
    assert_eq!(sizes[0], (Font::Game(3), maker.height));
}

#[test]
fn the_values_that_all_menus_share_come_from_their_own_file() {
    let folder: Arc<Folder> = Arc::default();
    let light = |front: &Front| {
        let mut decor = front.seen().decor.iter();
        decor.find_map(|decor| match &decor.what {
            Drawn::Words(text, letters) if text == "A name" => Some(letters.paint.light),
            _ => None,
        })
    };
    // Without that file nothing would have a colour, so the menu is ours.
    let without = front_of(48, "all", &folder);
    let why = "the values that all menus share are not there: file missing";
    let line = format!("the menu `engine:made-up` is our own and not {FILE}: {why}");
    assert_eq!(without.notes(), [line]);
    let shared = Part::called("rect", "Shared").with("_bright", 128);
    folder.put(read::SHARED, shared.bytes());
    assert_eq!(light(&front_of(48, "all", &folder)), Some(50));
}
