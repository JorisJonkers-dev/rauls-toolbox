// SPDX-License-Identifier: GPL-3.0-only

//! One test for each claim C6 to C24 of `specs/menus/menu-files.md` that says how a menu behaves, on made-up files.
//! The reader has its own tests in `nvdata-menu`; here a file is read and worked out as the engine does it.

use std::collections::BTreeMap;

use nvdata_menu::{Limits, MenuDoc};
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
    assert_eq!((plain.zoom, plain.repeat), (Zoom::Percent(100.0), false));

    // Without a zoom it is the size of the texture, and the same size again is no change.
    let plain = tile(&tree, "Menu/plain");
    assert!(tree.picture_size(plain, 200.0, 80.0));
    assert_eq!(number(&mut tree, "Menu/plain/filewidth"), 200.0);
    tree.settle();
    assert!(tree.picture_size(plain, 200.0, 80.0));
    assert_eq!(tree.settle(), Settled::default());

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
            .put(rect("none")),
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
                    .put(reads("_io", "io()"))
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
    tree.set_io("_v", 7.0.into());
    assert_eq!(number(&mut tree, "Menu/me/_io"), 7.0);
    tree.set_screen(1920.0, 960.0);
    assert_eq!(number(&mut tree, "Menu/me/_screen"), 1920.0);
}

#[test]
fn c21_every_operator_is_there_and_a_condition_is_for_the_step_before() {
    let mut menu = menu().with("_on", "&true;").with("_off", 0);
    for (name, steps) in [
        ("_min", vec![Part::step("copy", 7), Part::step("min", 3)]),
        ("_max", vec![Part::step("copy", 7), Part::step("max", 30)]),
        ("_div", vec![Part::step("copy", 7), Part::step("div", 2)]),
        ("_mod", vec![Part::step("copy", 7), Part::step("mod", 4)]),
        (
            "_if",
            vec![
                Part::step("copy", 1),
                Part::from("onlyif", "me()", "_on"),
                Part::step("copy", 2),
                Part::from("onlyif", "me()", "_off"),
                Part::step("add", 10),
                Part::from("onlyifnot", "me()", "_off"),
                Part::step("add", 100),
                Part::from("onlyifnot", "me()", "_on"),
            ],
        ),
        (
            "_twice",
            vec![
                Part::step("copy", 1),
                Part::step("copy", 2),
                Part::from("onlyif", "me()", "_off"),
                Part::from("onlyif", "me()", "_on"),
            ],
        ),
        (
            "_on_then_off",
            vec![
                Part::step("copy", 1),
                Part::step("copy", 2),
                Part::from("onlyif", "me()", "_on"),
                Part::from("onlyif", "me()", "_off"),
                Part::step("add", 10),
                Part::from("onlyifnot", "me()", "_off"),
                Part::from("onlyif", "me()", "_on"),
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
        ("_if", 11.0),
        ("_twice", 1.0),
        ("_on_then_off", 11.0),
    ] {
        assert_eq!(number(&mut tree, &format!("Menu/{name}")), is, "{name}");
    }
    let chance = number(&mut tree, "Menu/_rand");
    assert!((0.0..10.0).contains(&chance), "{chance}");
}

#[test]
fn c22_a_comparison_gives_true_for_2_or_false_for_1() {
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
    assert_eq!(number(&mut tree, "Menu/_yes"), 2.0);
    assert_eq!(number(&mut tree, "Menu/_no"), 1.0);
    assert_eq!(number(&mut tree, "Menu/_both"), 1.0);
    // The word false switches off, although the number that it stands for is not 0.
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
