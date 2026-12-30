// SPDX-License-Identifier: GPL-3.0-only

//! One test for each claim C6 to C24 of `specs/menus/menu-files.md`, and for those from C45 to C50, that says how a menu behaves, on made-up files.
//! The reader has its own tests in `nvdata-menu`; here a file is read and worked out as the engine does it.

use std::collections::BTreeMap;

use nvdata_menu::{Limits, MenuDoc, NoIncludes};
use nvdata_testkit::menu::{Part, list_of};
use nvsim_menu::{
    Justify, Picture, Rect, Settled, Setup, TileId, TileTree, Tint, TreeProblem, Value, What, Word,
    Zoom,
};

fn tree_with(menu: &Part, files: &[(&str, &str)]) -> TileTree {
    let mut files: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(name, text)| ((*name).to_owned(), text.as_bytes().to_vec()))
        .collect();
    let doc = MenuDoc::read("made up.xml", &menu.bytes(), &mut files, &Limits::default())
        .expect("a menu");
    assert!(doc.notes().is_empty(), "{:?}", doc.notes());
    let mut tree = TileTree::build(&doc, &Setup::default()).expect("tiles");
    tree.settle();
    tree
}

fn tree(menu: &Part) -> TileTree {
    tree_with(menu, &[])
}

/// The tiles of a menu with the values that all menus share.
fn tree_that_shares(menu: &Part, shared: &str) -> TileTree {
    let none = &mut NoIncludes;
    let doc = MenuDoc::read("made up.xml", &menu.bytes(), none, &Limits::default());
    let shared = MenuDoc::read_piece("shared", shared.as_bytes(), none, &Limits::default());
    let (doc, shared) = (doc.expect("a menu"), shared.expect("a piece"));
    TileTree::build_with(&doc, Some(&shared), &Setup::default()).expect("tiles")
}

fn menu() -> Part {
    Part::called("menu", "Menu")
}

fn rect(name: &str) -> Part {
    Part::called("rect", name)
}

fn tile(tree: &TileTree, path: &str) -> TileId {
    tree.find(path).expect(path)
}

fn number(tree: &mut TileTree, path: &str) -> f32 {
    tree.read(path).expect(path).number()
}

fn place(tree: &TileTree, path: &str) -> [f32; 4] {
    let rect = tree.seen(tile(tree, path)).expect(path).rect;
    [rect.x, rect.y, rect.width, rect.height]
}

fn what(tree: &TileTree, path: &str) -> What {
    tree.seen(tile(tree, path)).expect(path).what.clone()
}

#[test]
fn c6_the_last_value_counts_and_what_is_not_given_is_nothing() {
    let mut tree = tree(
        &menu()
            .with("_a", 1)
            .with("_a", "made up")
            .works("_a", [Part::step("copy", 5)])
            .with("_word", "&center;")
            .works("_sum", [Part::from("add", "me()", "_nobody")])
            .put(Part::called("text", "text")),
    );
    assert_eq!(tree.read("Menu/_a"), Some(5.0.into()));
    assert_eq!(
        tree.read("Menu/_word"),
        Some(Value::Word(Word::Other("center".into(), None)))
    );
    assert_eq!(number(&mut tree, "Menu/_sum"), 0.0);
    // Nobody gave it, so it is worth 0 and is still not there for a script.
    assert_eq!(tree.read("Menu/_nobody"), None);
    let What::Words(words) = what(&tree, "Menu/text") else {
        panic!("no text")
    };
    assert_eq!(&*words.text, "");
}

#[test]
fn c6_a_text_that_copies_what_nobody_gave_shows_nothing() {
    let copies = |name: &str, of: &str| {
        Part::called("text", name).works("string", [Part::from("copy", "io()", of)])
    };
    let mut tree = tree(
        &menu()
            .works("_far", [Part::from("copy", "sibling(nobody)", "_said")])
            .with("_none", 0)
            .works(
                "_sum",
                [Part::from("copy", "io()", "_absent"), Part::step("add", 3)],
            )
            .put(copies("absent", "_absent"))
            .put(copies("far", "_far"))
            .put(copies("zero", "_none")),
    );
    let mut says = |name: &str| {
        tree.read(&format!("Menu/{name}/string"))
            .expect("there")
            .text()
    };
    assert_eq!(
        [says("absent"), says("far"), says("zero")].map(|text| text.to_string()),
        ["", "", "0"]
    );
    // Where a number is asked for it is 0.
    assert_eq!(
        [
            number(&mut tree, "Menu/_sum"),
            number(&mut tree, "Menu/_far")
        ],
        [3.0, 0.0]
    );
}

#[test]
fn c7_whatever_uses_a_value_follows_it_at_once() {
    let mut tree = tree(
        &menu()
            .with("_a", 1)
            .works("_b", [Part::from("copy", "me()", "_a")])
            .works(
                "_c",
                [Part::from("copy", "me()", "_b"), Part::step("add", 1)],
            ),
    );
    assert_eq!(number(&mut tree, "Menu/_c"), 2.0);
    // In the same run of a script, without a frame between.
    assert!(tree.write("Menu/_a", 10.0.into()));
    assert_eq!(number(&mut tree, "Menu/_c"), 11.0);
}

#[test]
fn c8_a_trait_of_the_files_own_is_only_read() {
    let mut tree = tree(
        &menu().put(
            rect("a")
                .with("_width", 50)
                .works(
                    "_twice",
                    [Part::from("copy", "me()", "_width"), Part::step("mul", 2)],
                )
                .works("height", [Part::from("copy", "me()", "_twice")]),
        ),
    );
    assert_eq!(place(&tree, "Menu/a"), [0.0, 0.0, 0.0, 100.0]);
    tree.write("Menu/a/_unused", 1.0.into());
    assert_eq!(tree.settle().changed, []);
}

#[test]
fn c9_locus_says_where_the_tiles_in_a_tile_count_from() {
    let mut tree = tree(
        &menu().put(
            rect("outer")
                .with("x", 100)
                .with("y", 10)
                .with("locus", "&true;")
                .put(
                    rect("plain").with("x", 20).put(
                        rect("inner")
                            .with("x", 3)
                            .with("width", 7)
                            .with("height", 8),
                    ),
                ),
        ),
    );
    assert_eq!(place(&tree, "Menu/outer/plain"), [120.0, 10.0, 0.0, 0.0]);
    // The one in the middle has no locus, so its own place does not count for what is in it.
    assert_eq!(
        place(&tree, "Menu/outer/plain/inner"),
        [103.0, 10.0, 7.0, 8.0]
    );
    tree.write("Menu/outer/x", 200.0.into());
    assert_eq!(tree.settle().changed.len(), 3);
    assert_eq!(place(&tree, "Menu/outer/plain/inner")[0], 203.0);
    tree.write("Menu/outer/locus", false.into());
    tree.settle();
    assert_eq!(place(&tree, "Menu/outer/plain/inner"), [3.0, 0.0, 7.0, 8.0]);
}

#[test]
fn c10_a_hidden_tile_hides_what_is_in_it_and_takes_no_pointer() {
    let mut tree = tree(
        &menu().put(
            rect("outer").put(
                Part::called("hotrect", "inner")
                    .with("target", "&true;")
                    .with("id", 5)
                    .with("width", 10)
                    .with("height", 10)
                    .with("alpha", 100),
            ),
        ),
    );
    let inner = tile(&tree, "Menu/outer/inner");
    assert_eq!(tree.at(5.0, 5.0), Some(inner));
    assert_eq!(tree.seen(inner).map(|seen| seen.alpha), Some(100));
    assert_eq!(tree.seen(tree.menu()).map(|seen| seen.alpha), Some(255));

    tree.write("Menu/outer/visible", 0.0.into());
    assert_eq!(tree.settle().changed.len(), 2);
    assert_eq!(tree.seen(inner), None);
    assert_eq!(tree.at(5.0, 5.0), None);
    assert_eq!(tree.click(inner), None);
    // A script can still use it.
    assert!(tree.write("Menu/outer/inner/alpha", 255.0.into()));
    tree.write("Menu/outer/visible", 1.0.into());
    tree.settle();
    assert_eq!(tree.seen(inner).map(|seen| seen.alpha), Some(255));
}

#[test]
fn c11_depth_says_what_lies_above_and_a_window_cuts_what_is_in_it() {
    let mut tree = tree(
        &menu()
            .put(rect("high").with("depth", 5).put(rect("in high")))
            .put(rect("low").with("depth", 2))
            .put(rect("late").with("depth", 2))
            .put(
                rect("window")
                    .with("clipwindow", "&true;")
                    .with("width", 50)
                    .with("height", 50)
                    .put(
                        rect("cut")
                            .with("clips", "&true;")
                            .with("target", "&true;")
                            .with("width", 100)
                            .with("height", 20),
                    )
                    .put(rect("whole").with("width", 100)),
            ),
    );
    let order = |tree: &TileTree| {
        let names = tree.back_to_front().into_iter();
        names
            .map(|tile| tree.name(tile).unwrap_or_default().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        order(&tree),
        [
            "Menu", "window", "cut", "whole", "low", "late", "high", "in high"
        ]
    );
    tree.write("Menu/low/depth", 9.0.into());
    assert!(tree.settle().order);
    assert_eq!(order(&tree).last().map(String::as_str), Some("low"));

    let window = Rect {
        width: 50.0,
        height: 50.0,
        ..Rect::default()
    };
    let cut = tile(&tree, "Menu/window/cut");
    assert_eq!(tree.seen(cut).and_then(|seen| seen.cut), Some(window));
    let whole = tile(&tree, "Menu/window/whole");
    assert_eq!(tree.seen(whole).and_then(|seen| seen.cut), None);
    assert_eq!(tree.at(40.0, 10.0), Some(cut));
    assert_eq!(tree.at(60.0, 10.0), None);
}

#[test]
fn c12_a_tile_takes_the_colour_of_the_interface_from_the_tile_around_it() {
    let mut tree = tree(
        &menu().put(
            rect("frame")
                .with("systemcolor", "&main;")
                .put(Part::called("text", "text"))
                .put(
                    Part::called("image", "own")
                        .with("red", 10)
                        .with("blue", 300),
                ),
        ),
    );
    let tint = |tree: &TileTree, path| tree.seen(tile(tree, path)).expect("seen").tint.clone();
    let main = Tint::System(Value::Word(Word::Other("main".into(), None)));
    assert_eq!(tint(&tree, "Menu/frame/text"), main);
    assert_eq!(tint(&tree, "Menu/frame/own"), Tint::Own([10, 255, 255]));
    tree.write("Menu/frame/text/systemcolor", 3.0.into());
    tree.settle();
    assert_eq!(
        tint(&tree, "Menu/frame/text"),
        Tint::System(Value::Number(3.0))
    );
    assert_eq!(tint(&tree, "Menu"), Tint::Own([255, 255, 255]));
}

#[test]
fn c76_an_element_that_copies_no_colour_keeps_that_of_the_interface() {
    let line = ["red", "green", "blue"]
        .into_iter()
        .fold(Part::called("image", "line"), |line, name| {
            line.works(name, [Part::from("copy", "parent()", name)])
        });
    let mut tree = tree(
        &menu().put(
            rect("frame")
                .with("systemcolor", "&main;")
                .put(rect("box").put(line)),
        ),
    );
    let tint = |tree: &TileTree| {
        tree.seen(tile(tree, "Menu/frame/box/line"))
            .expect("seen")
            .tint
            .clone()
    };
    let main = Tint::System(Value::Word(Word::Other("main".into(), None)));
    assert_eq!(tint(&tree), main);
    tree.write("Menu/frame/box/green", 40.0.into());
    tree.settle();
    assert_eq!(tint(&tree), Tint::Own([255, 40, 255]));
}

#[test]
fn c13_the_pointer_and_a_click_set_a_trait_of_a_target() {
    let target = |name: &str| {
        rect(name)
            .with("target", "&true;")
            .with("width", 10)
            .with("height", 10)
    };
    let mut tree = tree(
        &menu()
            .put(target("a").with("id", 7).with("clicksound", 3))
            .put(target("b").with("x", 20).with("clicksound", 4))
            .put(
                rect("c")
                    .with("id", 8)
                    .with("width", 500)
                    .with("height", 500),
            ),
    );
    let (a, b, c) = (
        tile(&tree, "Menu/a"),
        tile(&tree, "Menu/b"),
        tile(&tree, "Menu/c"),
    );
    // The last one lies above and is no target, so the pointer goes through it.
    let there = tree.at(25.0, 5.0);
    tree.point(there);
    assert_eq!(tree.pointed(), Some(b));
    assert_eq!(number(&mut tree, "Menu/b/mouseover"), 1.0);
    tree.point(tree.at(5.0, 5.0));
    assert_eq!(number(&mut tree, "Menu/a/mouseover"), 1.0);
    assert_eq!(number(&mut tree, "Menu/b/mouseover"), 0.0);
    tree.point(Some(c));
    assert_eq!(
        (tree.pointed(), tree.read("Menu/c/mouseover")),
        (None, None)
    );

    let click = tree.click(a).expect("a target");
    assert_eq!((click.id, click.sound), (Some(7.0.into()), Some(3.0)));
    assert_eq!(number(&mut tree, "Menu/a/clicked"), 1.0);
    tree.settle();
    assert_eq!(number(&mut tree, "Menu/a/clicked"), 1.0);
    tree.next_frame();
    assert_eq!(number(&mut tree, "Menu/a/clicked"), 0.0);
    // Without an id nothing is set and nothing is heard, and a script may still listen.
    let click = tree.click(b).expect("a target");
    assert_eq!((click.id, click.sound), (None, None));
    assert_eq!(tree.read("Menu/b/clicked"), None);
    assert_eq!(tree.click(c), None);
}

#[test]
fn c14_a_picture_says_what_is_drawn_and_hears_how_large_it_is() {
    let mut tree = tree(
        &menu()
            .put(
                Part::called("image", "a")
                    .with("filename", "made/up.dds")
                    .with("texatlas", "made/up.tai")
                    .with("zoom", 50)
                    .with("tile", "&true;")
                    .with("cropx", 4)
                    .with("cropy", 5)
                    .works(
                        "width",
                        [
                            Part::from("copy", "me()", "filewidth"),
                            Part::step("add", 1),
                        ],
                    ),
            )
            .put(Part::called("image", "plain")),
    );
    let picture = Picture {
        file: "made/up.dds".into(),
        atlas: "made/up.tai".into(),
        zoom: Zoom::Percent(50.0),
        repeat: true,
        from: [4.0, 5.0],
    };
    assert_eq!(what(&tree, "Menu/a"), What::Picture(picture));
    let What::Picture(plain) = what(&tree, "Menu/plain") else {
        panic!("no picture")
    };
    assert_eq!((plain.zoom, plain.repeat), (Zoom::Unsaid, false));

    // Without a zoom it is the size of the texture, and the same size again is no change.
    let plain = tile(&tree, "Menu/plain");
    assert!(tree.picture_size(plain, 200.0, 80.0));
    assert_eq!(number(&mut tree, "Menu/plain/filewidth"), 200.0);
    tree.settle();
    assert!(tree.picture_size(plain, 200.0, 80.0));
    assert_eq!(tree.settle(), Settled::default());
    let What::Picture(plain) = what(&tree, "Menu/plain") else {
        panic!("no picture")
    };
    assert_eq!(plain.zoom, Zoom::Unsaid);

    let a = tile(&tree, "Menu/a");
    assert!(tree.picture_size(a, 200.0, 80.0));
    assert_eq!(number(&mut tree, "Menu/a/filewidth"), 100.0);
    assert_eq!(number(&mut tree, "Menu/a/fileheight"), 40.0);
    assert_eq!(number(&mut tree, "Menu/a/width"), 101.0);
    tree.write("Menu/a/zoom", 200.0.into());
    assert_eq!(number(&mut tree, "Menu/a/width"), 401.0);
    tree.write("Menu/a/zoom", (-1.0).into());
    assert_eq!(number(&mut tree, "Menu/a/width"), 1.0);
    tree.settle();
    let What::Picture(fitted) = what(&tree, "Menu/a") else {
        panic!("no picture")
    };
    assert_eq!(fitted.zoom, Zoom::Fit);
}

#[test]
fn c15_a_text_has_a_font_a_side_and_a_width() {
    let text = |name: &str| Part::called("text", name).with("string", "made up");
    let tree = tree(
        &menu()
            .put(
                text("a")
                    .with("font", 3)
                    .with("justify", "&right;")
                    .with("wrapwidth", 120)
                    .with("wraplines", 2)
                    .with("red", 1)
                    .with("green", 2)
                    .with("blue", 3),
            )
            .put(text("b").with("font", 77).with("justify", "&center;"))
            .put(text("c").with("string", "007")),
    );
    let words = |path| match what(&tree, path) {
        What::Words(words) => words,
        other => panic!("{other:?}"),
    };
    let a = words("Menu/a");
    assert_eq!(
        (&*a.text, a.font, a.justify),
        ("made up", 3, Justify::Right)
    );
    assert_eq!((a.wrap, a.lines), (Some(120.0), Some(2)));
    let seen = tree.seen(tile(&tree, "Menu/a")).expect("seen");
    assert_eq!(seen.tint, Tint::Own([1, 2, 3]));
    // A number that is no font means font 1, and so does none.
    let b = words("Menu/b");
    assert_eq!((b.font, b.justify), (1, Justify::Center));
    let c = words("Menu/c");
    assert_eq!((&*c.text, c.font, c.justify), ("007", 1, Justify::Left));
    assert_eq!((c.wrap, c.lines), (None, None));
}

#[test]
fn c16_a_trait_that_the_program_does_not_know_is_kept() {
    // The three traits for text in pages have no description yet. Whatever they are, scripts reach them.
    let mut tree = tree(&menu().put(Part::called("text", "a").with("somepage", 4)));
    assert_eq!(tree.read("Menu/a/somepage"), Some(4.0.into()));
    assert!(tree.write("Menu/a/somepage", 5.0.into()));
    assert_eq!(number(&mut tree, "Menu/a/somepage"), 5.0);
}

#[test]
fn c17_a_menu_with_a_class_that_nobody_knows_opens() {
    let mut tree = tree(
        &menu()
            .with("class", 4711)
            .with("stackingtype", "&alone;")
            .with("menufade", 0.25)
            .put(rect("a")),
    );
    let traits = tree.menu_traits();
    assert_eq!(traits.class, 4711.0.into());
    assert_eq!(&*traits.stacking.text(), "alone");
    assert_eq!(traits.fade, 0.25);
    assert_eq!(tree.back_to_front().len(), 2);
}

#[test]
fn c18_a_tile_is_found_by_its_id_and_has_places_with_numbers() {
    let mut tree = tree(
        &menu()
            .put(rect("a").with("id", 1).with("user3", 5))
            .put(rect("b").put(rect("c").with("id", 2)))
            .put(rect("none"))
            .put(rect("word").with("id", "&made_up;")),
    );
    assert_eq!(tree.by_id(2.0), tree.find("Menu/b/c"));
    assert_eq!(tree.by_id(0.0), None);
    assert_eq!(tree.find("Menu#1"), tree.find("Menu/a"));
    let a = tile(&tree, "Menu/a");
    assert_eq!(tree.value(a, "user3"), Some(5.0.into()));
    assert!(tree.set(a, "user4", "made up".into()));
    assert_eq!(tree.read("Menu#1/user4"), Some("made up".into()));
}

#[test]
fn c19_steps_are_done_one_after_the_other_and_those_in_a_step_first() {
    let mut tree = tree(
        &menu()
            .works(
                "_a",
                [
                    Part::step("copy", 10),
                    Part::step("add", 5),
                    Part::step("mul", 2),
                ],
            )
            .works(
                "_b",
                [
                    Part::step("copy", 100),
                    Part::of(
                        "sub",
                        [
                            Part::from("copy", "me()", "_a"),
                            Part::of("add", [Part::step("add", 1), Part::step("mul", 4)]),
                        ],
                    ),
                ],
            ),
    );
    assert_eq!(number(&mut tree, "Menu/_a"), 30.0);
    assert_eq!(number(&mut tree, "Menu/_b"), 66.0);
}

#[test]
fn c75_a_step_that_rounds_and_comes_first_rounds_its_own_content() {
    let whole = |name: &str| Part::of(name, [Part::step("copy", 13), Part::step("div", 5)]);
    let mut tree = tree(
        &menu()
            .works("_down", [whole("floor")])
            .works("_up", [whole("ceil")])
            .works(
                "_line",
                [
                    Part::step("copy", 2),
                    Part::of("mul", [whole("floor"), Part::step("max", 1)]),
                ],
            )
            // Behind a value it rounds that one, whatever its content is.
            .works(
                "_value",
                [Part::step("copy", 7.25), Part::step("floor", 0.5)],
            )
            .works("_empty", [Part::step("floor", 0)]),
    );
    let mut is = |name: &str| number(&mut tree, &format!("Menu/{name}"));
    assert_eq!([is("_down"), is("_up"), is("_line")], [2.0, 3.0, 4.0]);
    assert_eq!([is("_value"), is("_empty")], [7.0, 0.0]);
}

#[test]
fn c20_a_source_names_a_tile_in_seven_ways() {
    let reads = |name: &str, src: &str| Part::of(name, [Part::from("copy", src, "_v")]);
    let mut tree = tree(
        &menu()
            .with("_v", 1)
            .put(rect("before").with("_v", 2))
            .put(
                rect("me")
                    .with("_v", 3)
                    .put(reads("_by_name", "far"))
                    .put(reads("_me", "me()"))
                    .put(reads("_parent", "parent()"))
                    .put(reads("_before", "sibling()"))
                    .put(reads("_beside", "sibling(far)"))
                    .put(reads("_child", "child(deep)"))
                    .works("_io", [Part::from("copy", "io()", "_set")])
                    .works("_screen", [Part::from("copy", "screen()", "width")])
                    .put(rect("deep").with("_v", 4))
                    .put(rect("box").put(rect("deep").with("_v", 5))),
            )
            .put(rect("far").with("_v", 6)),
    );
    let mut read = |name: &str| number(&mut tree, &format!("Menu/me/{name}"));
    assert_eq!(read("_by_name"), 6.0);
    assert_eq!(read("_me"), 3.0);
    assert_eq!(read("_parent"), 1.0);
    assert_eq!(read("_before"), 2.0);
    assert_eq!(read("_beside"), 6.0);
    // Of two with one name the last one in the file, at any depth.
    assert_eq!(read("_child"), 5.0);
    assert_eq!(read("_screen"), 1280.0);
    assert_eq!(read("_io"), 0.0);
    // The file need not declare what a script sets.
    tree.set_io("_set", 7.0.into());
    assert_eq!(number(&mut tree, "Menu/me/_io"), 7.0);
    tree.set_screen(1920.0, 960.0);
    assert_eq!(number(&mut tree, "Menu/me/_screen"), 1920.0);
}

#[test]
fn c45_the_files_of_the_games_name_a_tile_in_three_more_ways() {
    let reads = |name: &str, src: &str, of: &str| Part::of(name, [Part::from("copy", src, of)]);
    let menu = menu().with("_v", 1).put(
        rect("outer").with("_v", 2).put(
            rect("middle").with("_v", 3).put(
                rect("me")
                    .put(reads("_grand", "grandparent()", "_v"))
                    .put(reads("_own", "io()", "_v"))
                    .put(reads("_shared", "globals()", "_thick"))
                    .put(reads("_word", "strings()", "_thick")),
            ),
        ),
    );
    let mut alone = tree(&menu);
    assert_eq!(number(&mut alone, "Menu/outer/middle/me/_shared"), 0.0);
    let mut tree = tree_that_shares(&menu, "<rect name=\"Shared\"><_thick>4</_thick></rect>");
    let mut read = |name: &str| number(&mut tree, &format!("Menu/outer/middle/me/{name}"));
    assert_eq!(read("_grand"), 2.0);
    // What the menu itself has counts for more than what no script set.
    assert_eq!(read("_own"), 1.0);
    assert_eq!((read("_shared"), read("_word")), (4.0, 4.0));
    // Around the tiles at the top is the screen.
    assert_eq!(read("_grand"), 2.0);
}

#[test]
fn c46_the_files_of_the_games_have_five_more_operators() {
    let mut menu = menu();
    for (name, operator, of) in [
        ("_mult", "mult", 2.5),
        ("_floor", "floor", 0.0),
        ("_ceil", "ceil", 0.0),
        ("_round", "round", 0.0),
        ("_abs", "abs", 0.0),
    ] {
        let steps = [Part::step("copy", -7.75), Part::step(operator, of)];
        menu = menu.works(name, steps);
    }
    let mut tree = tree(&menu);
    let mut read = |name: &str| number(&mut tree, &format!("Menu/{name}"));
    assert_eq!(read("_mult"), -19.375);
    assert_eq!((read("_floor"), read("_ceil")), (-8.0, -7.0));
    assert_eq!((read("_round"), read("_abs")), (-8.0, 7.75));
}

#[test]
fn c47_a_tile_says_how_bright_its_colour_is() {
    let text = |name: &str| Part::called("text", name).with("string", "a");
    let tree = tree(
        &menu()
            .put(text("full"))
            .put(text("half").with("brightness", 128)),
    );
    let light = |path: &str| tree.seen(tile(&tree, path)).expect(path).light;
    assert_eq!((light("Menu/full"), light("Menu/half")), (255, 128));
}

#[test]
fn c48_the_screen_has_more_than_its_size() {
    let reads = Part::of("_edge", [Part::from("copy", "screen()", "cropx")]);
    let mut tree = tree(&menu().put(reads));
    assert_eq!(number(&mut tree, "Menu/_edge"), 0.0);
    assert!(tree.set_of_the_screen("cropx", 15.0.into()));
    assert_eq!(number(&mut tree, "Menu/_edge"), 15.0);
}

#[test]
fn c50_two_sides_of_which_one_is_left_out_are_added_up() {
    let side = |is_left: u8| {
        let of = |word: &str, step: &str| {
            Part::of(
                "add",
                [Part::step("copy", word), Part::from(step, "me()", "_left")],
            )
        };
        let text = Part::called("text", "label")
            .with("string", "a")
            .with("_left", f32::from(is_left));
        let menu = menu().put(text.works(
            "justify",
            [of("&center;", "onlyif"), of("&right;", "onlyifnot")],
        ));
        let doc = MenuDoc::read("a", &menu.bytes(), &mut NoIncludes, &Limits::default());
        let words = [("left", 1.0), ("center", 2.0), ("right", 4.0)];
        let setup = Setup {
            words: words.map(|(word, number)| (word.to_owned(), number)).into(),
            ..Setup::default()
        };
        let mut tree = TileTree::build(&doc.expect("a menu"), &setup).expect("tiles");
        tree.settle();
        match what(&tree, "Menu/label") {
            What::Words(words) => words.justify,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!((side(1), side(0)), (Justify::Center, Justify::Right));
}

#[test]
fn c21_every_operator_is_there() {
    let mut menu = menu().with("_on", "&true;");
    for (name, steps) in [
        ("_min", vec![Part::step("copy", 7), Part::step("min", 3)]),
        ("_max", vec![Part::step("copy", 7), Part::step("max", 30)]),
        ("_div", vec![Part::step("copy", 7), Part::step("div", 2)]),
        ("_mod", vec![Part::step("copy", 7), Part::step("mod", 4)]),
        (
            "_if",
            vec![Part::step("copy", 7), Part::from("onlyif", "me()", "_on")],
        ),
        (
            "_if_not",
            vec![
                Part::step("copy", 7),
                Part::from("onlyifnot", "me()", "_on"),
            ],
        ),
        ("_rand", vec![Part::step("rand", 10)]),
    ] {
        menu = menu.works(name, steps);
    }
    let mut tree = tree(&menu);
    for (name, is) in [
        ("_min", 3.0),
        ("_max", 30.0),
        ("_div", 3.5),
        ("_mod", 3.0),
        ("_if", 7.0),
        ("_if_not", 0.0),
    ] {
        assert_eq!(number(&mut tree, &format!("Menu/{name}")), is, "{name}");
    }
    let chance = number(&mut tree, "Menu/_rand");
    assert!((0.0..10.0).contains(&chance), "{chance}");
}

#[test]
fn c22_and_c54_a_comparison_gives_true_for_1_or_false_for_0() {
    let mut tree = tree(
        &menu()
            .with("_a", 5)
            .works(
                "_yes",
                [Part::from("copy", "me()", "_a"), Part::step("gt", 4)],
            )
            .works(
                "_no",
                [Part::from("copy", "me()", "_a"), Part::step("lt", 4)],
            )
            .works(
                "_both",
                [
                    Part::from("copy", "me()", "_yes"),
                    Part::from("and", "me()", "_no"),
                ],
            )
            .put(rect("shown").works("visible", [Part::from("copy", "Menu", "_no")])),
    );
    assert_eq!(tree.read("Menu/_yes"), Some(true.into()));
    assert_eq!(number(&mut tree, "Menu/_yes"), 1.0);
    assert_eq!(number(&mut tree, "Menu/_no"), 0.0);
    assert_eq!(number(&mut tree, "Menu/_both"), 0.0);
    assert_eq!(tree.seen(tile(&tree, "Menu/shown")), None);
}

#[test]
fn c23_the_content_of_another_file_stands_in_the_place_of_the_element() {
    let mut tree = tree_with(
        &menu()
            .with("_v", 5)
            .put(rect("a").put(Part::include("piece.xml"))),
        &[(
            "piece.xml",
            "<width><copy src='Menu' trait='_v'/></width><rect name='from the piece'/>",
        )],
    );
    assert_eq!(number(&mut tree, "Menu/a/width"), 5.0);
    assert!(tree.find("Menu/a/from the piece").is_some());
}

#[test]
fn c24_a_template_is_not_shown_and_makes_a_row_each_time_it_is_asked_for() {
    let mut tree = tree(&list_of());
    assert_eq!(tree.back_to_front().len(), 2);
    let rows = tile(&tree, "MadeUp/rows");
    let made: Vec<_> = ["first", "second", "third"]
        .into_iter()
        .map(|text| {
            let row = tree.row("Row", rows, None).expect("a row");
            let path = tree.path(row).expect("a path");
            assert!(tree.write(&format!("{path}/name/string"), text.into()));
            row
        })
        .collect();
    tree.settle();
    // Three rows below each other, each with its own text.
    assert_eq!(tree.back_to_front().len(), 8);
    for (at, text) in ["first", "second", "third"].into_iter().enumerate() {
        let path = format!("MadeUp/rows/one row:{at}");
        assert_eq!(tree.find(&path), Some(made[at]));
        #[allow(clippy::cast_precision_loss, reason = "a small number")]
        let y = 100.0 + 30.0 * at as f32;
        assert_eq!(place(&tree, &path), [40.0, y, 300.0, 30.0]);
        assert_eq!(tree.read(&format!("{path}/name/string")), Some(text.into()));
    }
    // When one goes, those after it follow.
    assert!(tree.remove(made[0]));
    tree.settle();
    assert_eq!(place(&tree, "MadeUp/rows/one row:0")[1], 100.0);
    assert_eq!(place(&tree, "MadeUp/rows/one row:1")[1], 130.0);

    let named = tree.row("row", rows, Some("mine")).expect("a row");
    assert_eq!(tree.find("MadeUp/rows/mine"), Some(named));
    assert_eq!(tree.row("nobody", rows, None), Err(TreeProblem::NoTemplate));
    assert_eq!(tree.row("row", made[0], None), Err(TreeProblem::NoTile));
}

#[test]
fn c53_a_condition_decides_about_all_of_the_value_so_far() {
    // The shape in which the files of the games have the place of a text: a sum of one part for each side, of which only
    // one counts.
    let part = |steps: &[(&str, i32)], side: i32| {
        let mut steps: Vec<_> = steps
            .iter()
            .map(|(step, with)| Part::step(step, *with))
            .collect();
        let is_it = [Part::from("copy", "me()", "_side"), Part::step("eq", side)];
        steps.push(Part::of("onlyif", is_it));
        Part::of("add", steps)
    };
    let of = |side: i32| {
        let menu = menu().with("_side", side).works(
            "_x",
            [
                part(&[("copy", 10), ("div", 2)], 1),
                part(&[("copy", 100), ("sub", 30), ("div", 2)], 2),
                part(&[("copy", 100), ("sub", 5)], 4),
            ],
        );
        number(&mut tree(&menu), "Menu/_x")
    };
    assert_eq!([of(1), of(2), of(4), of(3)], [5.0, 35.0, 95.0, 0.0]);

    // What follows a condition goes on from what it left, and several conditions must all agree.
    let menu = menu()
        .with("_on", "&true;")
        .with("_off", 0)
        .works(
            "_goes_on",
            [
                Part::step("copy", 1),
                Part::step("add", 2),
                Part::from("onlyif", "me()", "_off"),
                Part::step("add", 40),
            ],
        )
        .works(
            "_both",
            [
                Part::step("copy", 1),
                Part::from("onlyif", "me()", "_off"),
                Part::from("onlyif", "me()", "_on"),
            ],
        );
    let mut tree = tree(&menu);
    assert_eq!(number(&mut tree, "Menu/_goes_on"), 40.0);
    assert_eq!(number(&mut tree, "Menu/_both"), 0.0);
}

#[test]
fn c55_a_trait_that_ends_in_a_line_is_one_of_a_series() {
    // The value so far is the number at the end of the name. A series can begin at 0, for a choice by yes or no, and its
    // traits can stand behind the one that asks, or at the tile around.
    let chosen = |name: &str| Part::from("copy", "me()", name);
    let menu = menu().with("_Way_1", "a").put(
        rect("part")
            .with("_solid", "&false;")
            .with("_at", 2)
            .works("_kind", [chosen("_solid"), chosen("_kind_")])
            .works("_size", [chosen("_at"), chosen("_Size_")])
            .works(
                "_gone",
                [chosen("_at"), Part::step("add", 9), chosen("_size_")],
            )
            .works(
                "_outer",
                [
                    Part::step("copy", 1),
                    Part::from("copy", "parent()", "_way_"),
                ],
            )
            .with("_kind_0", "lines")
            .with("_kind_1", "full")
            .with("_size_1", 10)
            .works("_size_2", [Part::step("copy", 10), Part::step("mul", 3)]),
    );
    let mut tree = tree(&menu);
    let text = |tree: &mut TileTree, name: &str| {
        tree.settle();
        tree.read(&format!("Menu/part/{name}"))
            .map(|value| value.text())
    };
    assert_eq!(text(&mut tree, "_kind").as_deref(), Some("lines"));
    assert_eq!(text(&mut tree, "_size").as_deref(), Some("30"));
    assert_eq!(text(&mut tree, "_gone").as_deref(), Some("0"));
    assert_eq!(text(&mut tree, "_outer").as_deref(), Some("a"));
    // It follows what chooses, and the one that is chosen.
    assert!(tree.write("Menu/part/_solid", true.into()));
    assert!(tree.write("Menu/part/_size_2", 7.0.into()));
    assert_eq!(text(&mut tree, "_kind").as_deref(), Some("full"));
    assert_eq!(text(&mut tree, "_size").as_deref(), Some("7"));
}

#[test]
fn c55_a_series_can_be_among_the_values_that_all_menus_share() {
    let at = [
        Part::step("copy", 2),
        Part::from("copy", "globals()", "_high_"),
    ];
    let shared = "<rect name=\"Shared\"><_high_1>4</_high_1><_high_2>7</_high_2></rect>";
    let mut tree = tree_that_shares(&menu().works("_at", at), shared);
    assert_eq!(number(&mut tree, "Menu/_at"), 7.0);
}

#[test]
fn c62_a_font_that_is_not_given_is_worth_nothing_and_drawn_as_the_first() {
    // The text takes the font of the tile around it, and another one when that has none.
    let label = Part::called("text", "label").works(
        "font",
        [
            Part::from("copy", "parent()", "font"),
            Part::of(
                "add",
                [
                    Part::step("copy", 7),
                    Part::of(
                        "onlyif",
                        [Part::from("copy", "parent()", "font"), Part::step("eq", 0)],
                    ),
                ],
            ),
        ],
    );
    let mut tree = tree(
        &menu()
            .put(rect("a").put(label.clone()))
            .put(rect("b").with("font", 3).put(label)),
    );
    assert_eq!(number(&mut tree, "Menu/a/label/font"), 7.0);
    assert_eq!(number(&mut tree, "Menu/b/label/font"), 3.0);
}

#[test]
fn c65_a_hotrect_that_names_a_file_is_a_picture_and_any_other_is_not_seen() {
    let map = Part::called("hotrect", "map").with("filename", "made/up.dds");
    let mut tree = tree(&menu().put(map).put(Part::called("hotrect", "button")));
    let What::Picture(map) = what(&tree, "Menu/map") else {
        panic!("no picture")
    };
    assert_eq!(&*map.file, "made/up.dds");
    assert_eq!(what(&tree, "Menu/button"), What::Nothing);
    tree.write("Menu/button/filename", "made/other.dds".into());
    tree.settle();
    assert!(matches!(what(&tree, "Menu/button"), What::Picture(_)));
}

#[test]
fn c63_the_name_of_a_key_means_yes_and_an_empty_one_no() {
    let label = Part::called("text", "label").works(
        "visible",
        [
            Part::from("not", "parent()", "_pad"),
            Part::from("and", "parent()", "_key"),
        ],
    );
    let mut tree = tree(&menu().put(rect("a").with("_pad", 0).with("_key", "").put(label)));
    tree.settle();
    let label = tile(&tree, "Menu/a/label");
    assert_eq!(tree.seen(label), None);
    assert!(tree.write("Menu/a/_key", "E".into()));
    tree.settle();
    assert!(tree.seen(label).is_some());
    assert!(tree.write("Menu/a/_pad", 1.0.into()));
    tree.settle();
    assert_eq!(tree.seen(label), None);
}
