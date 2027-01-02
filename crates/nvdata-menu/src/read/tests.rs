// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;

use super::ends::is_missing;
use crate::scan::Scanner;
use crate::{
    Added, Content, Element, Fault, Includes, Kind, Limits, MenuDoc, MenuProblem, More, NoIncludes,
    Object, Place, Why,
};

fn read(text: &str) -> Result<MenuDoc, MenuProblem> {
    MenuDoc::read(
        "a.xml",
        text.as_bytes(),
        &mut NoIncludes,
        &Limits::default(),
    )
}

fn with(text: &str, files: &[(&str, &str)]) -> MenuDoc {
    with_limits(text, files, &Limits::default()).expect("a menu")
}

fn with_limits(
    text: &str,
    files: &[(&str, &str)],
    limits: &Limits,
) -> Result<MenuDoc, MenuProblem> {
    let mut files: BTreeMap<String, Vec<u8>> = files
        .iter()
        .map(|(name, text)| ((*name).to_owned(), text.as_bytes().to_vec()))
        .collect();
    MenuDoc::read("a.xml", text.as_bytes(), &mut files, limits)
}

/// The names of the elements as they lie in each other: `menu(x image(y))`.
fn shape(doc: &MenuDoc) -> String {
    fn of(element: Element<'_>) -> String {
        let inside: Vec<_> = element.children().map(of).collect();
        if inside.is_empty() {
            element.name().to_owned()
        } else {
            format!("{}({})", element.name(), inside.join(" "))
        }
    }
    doc.top().map(of).collect::<Vec<_>>().join(" ")
}

fn faults(doc: &MenuDoc) -> Vec<(u32, &'static str)> {
    doc.notes()
        .iter()
        .map(|note| (note.line, note.what.kind()))
        .collect()
}

fn first(doc: &MenuDoc) -> Element<'_> {
    let menu = doc.menu().expect("a menu");
    menu.children().next().expect("an element in it")
}

fn refused(text: &str) -> (u32, Why) {
    let problem = read(text).expect_err("a file that is refused");
    assert_eq!(problem.file, "a.xml");
    (problem.line, problem.why)
}

#[test]
fn a_menu_is_read_with_the_line_of_each_element() {
    let doc = read(
        "<?xml version=\"1.0\"?>\n<menu name=\"Made up\">\n  <x> 5 </x>\n  <rect name=\"box\">\n    <width>\n      \
         <copy src=\"me()\" trait=\"x\"/>\n    </width>\n  </rect>\n</menu>\n",
    )
    .expect("a menu");
    assert_eq!(shape(&doc), "menu(x rect(width(copy)))");
    let menu = doc.menu().expect("a menu");
    assert_eq!(menu.kind(), Kind::Object(Object::Menu));
    assert_eq!(menu.called(), Some("Made up"));
    assert_eq!(
        doc.elements().map(Element::line).collect::<Vec<_>>(),
        [2, 3, 4, 5, 6]
    );
    let copy = doc.elements().last().expect("the last element");
    assert_eq!((copy.src(), copy.of_trait()), (Some("me()"), Some("x")));
    assert_eq!(first(&doc).content(), Content::Number(5.0, "5"));
    assert_eq!(doc.notes(), []);
    assert_eq!((doc.len(), doc.depth()), (5, 4));
}

#[test]
fn a_content_is_a_number_a_text_or_a_word_of_the_program() {
    for (written, is) in [
        ("<x>007</x>", Content::Number(7.0, "007")),
        ("<x>\n -2.5\t</x>", Content::Number(-2.5, "-2.5")),
        ("<x>two words</x>", Content::Text("two words")),
        ("<x>5 &amp; 6</x>", Content::Text("5 & 6")),
        ("<x>&#53;</x>", Content::Number(5.0, "5")),
        ("<x> &true; </x>", Content::Entity("true")),
        ("<x>&amp;</x>", Content::Text("&")),
        ("<x>&true; or not</x>", Content::Text("&true; or not")),
        ("<x>1<!-- - -->2</x>", Content::Number(12.0, "12")),
        ("<x><![CDATA[<a> &lt;]]></x>", Content::Text("<a> &lt;")),
        ("<x></x>", Content::Empty),
        ("<x/>", Content::Empty),
        ("<x>\n</x>", Content::Empty),
        ("<x>\u{a0}</x>", Content::Text("\u{a0}")),
    ] {
        let doc = read(&format!("<menu>{written}</menu>")).expect("a menu");
        assert_eq!(first(&doc).content(), is, "{written}");
    }
}

#[test]
fn the_place_decides_what_an_element_is() {
    let doc = read("<menu><copy>1</copy><x><add>1</add><min><sub>2</sub></min></x></menu>")
        .expect("a menu");
    let kinds: Vec<_> = doc
        .elements()
        .map(|element| (element.name(), matches!(element.kind(), Kind::Operator(_))))
        .collect();
    assert_eq!(
        kinds,
        [
            ("menu", false),
            ("copy", false),
            ("x", false),
            ("add", true),
            ("min", true),
            ("sub", true)
        ]
    );
}

#[test]
fn a_file_that_is_no_xml_is_refused_with_the_line() {
    for (text, line, why) in [
        (
            "<menu>\n<rect>\n<x>5</x>\n",
            2,
            Why::NotClosed {
                name: "rect".into(),
            },
        ),
        // One closing tag too few, which ends the inner one.
        (
            "<menu>\n<rect>\n</menu>",
            1,
            Why::NotClosed {
                name: "menu".into(),
            },
        ),
        ("<menu>\n<x>1</x", 2, Why::NoEnd),
        ("<menu>\n<rect name=\"a>\n</rect></menu>", 2, Why::NoQuote),
        ("", 0, Why::NoMenu),
        ("plain text", 0, Why::NoMenu),
        ("<rect/>", 0, Why::NoMenu),
        // Upper and lower case are told apart (C1).
        ("<Menu/>", 0, Why::NoMenu),
    ] {
        assert_eq!(refused(text), (line, why), "{text}");
    }
}

#[test]
fn a_file_beyond_a_limit_is_refused() {
    let limits = Limits {
        file_bytes: 200,
        elements: 5,
        depth: 4,
        ..Limits::default()
    };
    let read = |text: &str| with_limits(text, &[], &limits).map_err(|problem| problem.why);
    assert!(read("<menu><a/><a/><a/><a/></menu>").is_ok());
    assert_eq!(
        read("<menu><a/><a/><a/><a/><a/></menu>"),
        Err(Why::TooManyElements { most: 5 })
    );
    assert!(read("<menu><x><add><add/></add></x></menu>").is_ok());
    assert_eq!(
        read("<menu><x><add><add><add/></add></add></x></menu>"),
        Err(Why::TooDeep { most: 4 })
    );
    assert!(read(&format!("<menu>{}</menu>", " ".repeat(187))).is_ok());
    assert_eq!(
        read(&format!("<menu>{}</menu>", " ".repeat(188))),
        Err(Why::TooLarge {
            bytes: 201,
            most: 200
        })
    );
}

#[test]
fn a_fault_with_one_meaning_does_not_stop_the_reading() {
    for (text, is, notes) in [
        (
            "<menu><x>1<add/>2</x>3</menu>",
            "menu(x(add))",
            vec![(1, "loose text"), (1, "loose text")],
        ),
        (
            "<menu><x>\n<addd><add/></addd></x></menu>",
            "menu(x(addd(add)))",
            vec![(2, "no operator")],
        ),
        (
            "<menu><rect name='a' name='b'/></menu>",
            "menu(rect)",
            vec![(1, "attribute twice")],
        ),
        (
            "<menu><rect name=a/></menu>",
            "menu(rect)",
            vec![(1, "bare attribute")],
        ),
        (
            "<menu><!-- a -- b --></menu>",
            "menu",
            vec![(1, "hyphens in comment")],
        ),
        (
            "<menu><x>1 < 2</x></menu>",
            "menu(x)",
            vec![(1, "bare mark")],
        ),
        (
            "<menu/><rect/>\n<x/>",
            "menu rect x",
            vec![(1, "beside the menu"), (2, "beside the menu")],
        ),
        ("<menu><include/></menu>", "menu", vec![(1, "no file name")]),
    ] {
        let doc = read(text).expect(text);
        assert_eq!(shape(&doc), is, "{text}");
        assert_eq!(faults(&doc), notes, "{text}");
    }
}

#[test]
fn a_trait_that_its_own_name_closes_without_a_slash_is_closed_there() {
    let doc = read("<menu>\n<x><copy>1</copy><x>\n<y>2</y>\n<rect><x> 3 <x></rect></menu>");
    let doc = doc.expect("a menu");
    assert_eq!(shape(&doc), "menu(x(copy) y rect(x))");
    assert_eq!(faults(&doc), [(2, "no slash"), (4, "no slash")]);
    // An operator can stand in one of its kind, an object in one too, and a tag that says more is meant to open something.
    let doc = read("<menu><rect><rect><x><add><add>1</add></add></x></rect></rect></menu>");
    let doc = doc.expect("a menu");
    assert_eq!(shape(&doc), "menu(rect(rect(x(add(add)))))");
    assert_eq!(faults(&doc), []);
    let doc = read("<menu><x><x/><x name=\"a\"></x></x></menu>").expect("a menu");
    assert_eq!(faults(&doc), [(1, "no operator"), (1, "no operator")]);
}

#[test]
fn a_closing_tag_with_another_name_closes_the_innermost_element_of_its_sort() {
    for (text, is, notes) in [
        (
            "<menu><rect><image><x>1</x></rect>\n<y/></rect></menu>",
            "menu(rect(image(x) y))",
            vec![(1, "other name")],
        ),
        (
            "<menu><rect><x><add>1</sub><sub>2</sub></y><y/></rect></menu>",
            "menu(rect(x(add sub) y))",
            vec![(1, "other name"), (1, "other name")],
        ),
        // The closing tag of the trait also ends the step that was forgotten.
        (
            "<menu><x>\n<add><copy>1</copy>\n</x><y/></menu>",
            "menu(x(add(copy)) y)",
            vec![(2, "not closed")],
        ),
        // What puts a file in never holds anything.
        (
            "<menu><image><include src='b.xml'><y/></image></menu>",
            "menu(image(z y))",
            vec![],
        ),
        // The first tag of this one stands in a comment.
        (
            "<menu>\n</x><rect/><y/></menu>\n</menu>",
            "menu(rect y)",
            vec![(2, "nothing to close"), (3, "nothing to close")],
        ),
    ] {
        let doc = with(text, &[("b.xml", "<z/>")]);
        assert_eq!(shape(&doc), is, "{text}");
        assert_eq!(faults(&doc), notes, "{text}");
    }
}

#[test]
fn a_trait_that_is_not_closed_ends_where_the_next_one_begins() {
    for (text, is, line) in [
        (
            "<menu><rect>\n<x> 1 <y>2</y><rect><y/></rect></rect></menu>",
            "menu(rect(x y rect(y)))",
            2,
        ),
        (
            "<menu><rect>\n<x><copy>1</copy><y/><rect/></rect></menu>",
            "menu(rect(x(copy) y rect))",
            2,
        ),
        ("<menu><rect>\n\n<x> 1 </rect></menu>", "menu(rect(x))", 3),
    ] {
        let doc = read(text).expect(text);
        assert_eq!(shape(&doc), is, "{text}");
        assert_eq!(faults(&doc), [(line, "not closed")], "{text}");
    }
    // This one is closed, so what stands in it is no part of what is around it.
    let doc = read("<menu><x> 1 <y>2</y><rect><y/></rect></x></menu>").expect("a menu");
    assert_eq!(shape(&doc), "menu(x(y rect(y)))");
    assert_eq!(faults(&doc), [(1, "no operator"), (1, "no operator")]);
}

#[test]
fn a_file_of_nothing_but_first_tags_is_refused_in_a_short_time() {
    // The first tags lie in each other without end, so the depth limit refuses the file after a few dozen elements,
    // however many of the 20,000 follow.
    let text = format!("<menu>{}</menu>", "<x> 1 <y> 2 ".repeat(20_000));
    assert_eq!(refused(&text), (1, Why::TooDeep { most: 64 }));
}

#[test]
fn of_two_attributes_with_one_name_the_last_counts() {
    let doc = read("<menu><rect name='a' name='b' other='c'/></menu>").expect("a menu");
    assert_eq!(first(&doc).called(), Some("b"));
    assert_eq!(doc.other_attributes(), 1);
    assert_eq!(faults(&doc), [(1, "attribute twice")]);
    // Also one that nothing uses, and one of the element that puts a file in.
    let doc = with(
        "<menu><rect other='1' other='2'/><include src='gone' src='b.xml' other='3'/></menu>",
        &[("b.xml", "<image/>")],
    );
    assert_eq!(shape(&doc), "menu(rect image)");
    assert_eq!(doc.other_attributes(), 3);
    assert_eq!(faults(&doc), [(1, "attribute twice"); 2]);
    assert!(doc.notes().iter().all(|note| note.what.is_against_xml()));
}

#[test]
fn a_log_gets_nothing_that_the_file_says() {
    let doc = with(
        "<menu name='secret'>\n<_secret>secret</_secret><x>5</x><include src='secret\n1'/></menu>",
        &[("secret\n1", "<string>&secret;</string>")],
    );
    let all: Vec<_> = doc
        .elements()
        .map(|element| format!("{element:?} {:?}", element.content()))
        .collect();
    assert_eq!(
        all,
        [
            "Element(0, Object(Menu), line 1) Empty",
            "Element(1, Trait, line 2) Text(6 bytes)",
            "Element(2, Trait, line 2) Number(5, 1 bytes)",
            "Element(3, Trait, line 1) Entity(6 bytes)",
        ]
    );
    let long = format!("{doc:?} {:?}", doc.files());
    assert_eq!(
        long,
        "MenuDoc(4 elements, 2 files, 0 notes, text 37 bytes) \
         [FileOfMenu(name 5 bytes, 86 bytes, from None, nested 0, left out false), \
         FileOfMenu(name 8 bytes, 25 bytes, from Some(0), nested 1, left out false)]"
    );
    assert_eq!(doc.files()[1].to_string(), "secret 1");
}

#[test]
fn what_is_no_operator_is_kept_apart_with_everything_in_it() {
    let doc = read("<menu><x><rect><copy>1</copy></rect></x></menu>").expect("a menu");
    let kinds: Vec<_> = doc.elements().skip(2).map(Element::kind).collect();
    assert_eq!(kinds, [Kind::Unknown, Kind::Unknown]);
    assert_eq!(faults(&doc), [(1, "no operator")]);
}

#[test]
fn an_old_file_with_the_letters_of_its_time_is_read() {
    let doc = MenuDoc::read(
        "a.xml",
        b"<menu><string>caf\xe9</string></menu>",
        &mut NoIncludes,
        &Limits::default(),
    )
    .expect("a menu");
    assert_eq!(first(&doc).content(), Content::Text("caf\u{e9}"));
}

#[test]
fn a_file_is_put_in_where_the_element_stands() {
    let doc = with(
        "<menu><rect><include src='b.xml'/><y/></rect><x><include src='steps.xml'></include></x></menu>",
        &[
            ("b.xml", "<image name='from b'/>\n<text/>"),
            ("steps.xml", "<copy>1</copy><add>2</add>"),
        ],
    );
    assert_eq!(shape(&doc), "menu(rect(image text y) x(copy add))");
    assert_eq!(doc.notes(), []);
    let image = doc.elements().nth(2).expect("the image");
    assert_eq!((image.file(), image.line()), (1, 1));
    assert_eq!(doc.files()[1].name, "b.xml");
    assert_eq!(doc.files()[1].from, Some(0));
    assert_eq!(doc.files()[1].nested, 1);
    // An operator is one also when it comes from another file.
    let add = doc.elements().last().expect("the last operator");
    assert!(matches!(add.kind(), Kind::Operator(_)));
}

#[test]
fn a_file_that_is_missing_or_refused_costs_the_menu_that_piece() {
    let doc = with(
        "<menu>\n<x/>\n<include src='gone.xml'/>\n<include src='bad.xml'/><y/></menu>",
        &[(
            "bad.xml",
            "<rect/>\n<image other='1'><!-- a -- b -->\n<z>1</z>",
        )],
    );
    assert_eq!(shape(&doc), "menu(x y)");
    let problems: Vec<_> = doc
        .notes()
        .iter()
        .map(|note| match &note.what {
            Fault::LeftOut(problem) => (note.line, &*problem.file, problem.line, &problem.why),
            other => panic!("{other:?}"),
        })
        .collect();
    let not_closed = Why::NotClosed {
        name: "image".into(),
    };
    assert_eq!(
        problems,
        [
            (3, "gone.xml", 0, &Why::Missing),
            (4, "bad.xml", 2, &not_closed)
        ]
    );
    assert!(doc.files()[1..].iter().all(|file| file.left_out));
    assert_eq!((doc.len(), doc.other_attributes(), doc.depth()), (3, 0, 2));
    assert_eq!(
        doc.notes()[1].what.to_string(),
        "a file was left out: bad.xml, line 2: the element image is not closed"
    );
}

#[test]
fn files_that_put_each_other_in_come_to_an_end() {
    let doc = with(
        "<menu><include src='b.xml'/></menu>",
        &[
            ("b.xml", "<x/><include src='c.xml'/>"),
            ("c.xml", "<y/><include src='B.XML'/><include src='a.xml'/>"),
        ],
    );
    assert_eq!(shape(&doc), "menu(x y)");
    assert_eq!(faults(&doc), [(1, "file left out"); 2]);
}

#[test]
fn files_are_put_in_as_deep_and_as_often_as_the_limits_say() {
    let limits = Limits {
        nested: 2,
        files: 4,
        all_bytes: 200,
        ..Limits::default()
    };
    let doc =
        |text: &str, files: &[(&str, &str)]| with_limits(text, files, &limits).expect("a menu");
    let deep = doc(
        "<menu><include src='1'/></menu>",
        &[
            ("1", "<a/><include src='2'/>"),
            ("2", "<b/><include src='3'/>"),
            ("3", "<c/>"),
        ],
    );
    assert_eq!(shape(&deep), "menu(a b)");
    let often = doc(
        &format!("<menu>{}</menu>", "<include src='1'/>".repeat(6)),
        &[("1", "<a/>")],
    );
    assert_eq!(shape(&often), "menu(a a a a)");
    assert_eq!(faults(&often).len(), 2);
    let large = doc(
        &format!("<menu>{}</menu>", "<include src='1'/>".repeat(3)),
        &[("1", &format!("<a/>{}", " ".repeat(60)))],
    );
    assert_eq!(shape(&large), "menu(a a)");
}

/// The menus of the games put a line or a frame in more than a hundred places, and what is at their end counts too.
#[test]
fn a_small_file_can_be_put_in_a_few_hundred_times() {
    let menu = format!("<menu>{}<b/></menu>", "<include src='1'/>".repeat(300));
    let doc = with(&menu, &[("1", "<a/>")]);
    assert_eq!(faults(&doc), []);
    assert_eq!(shape(&doc), format!("menu({}b)", "a ".repeat(300)));
}

#[test]
fn the_elements_and_the_depth_count_through_the_files() {
    let limits = Limits {
        elements: 4,
        depth: 3,
        ..Limits::default()
    };
    let doc = |piece: &str| {
        let doc = with_limits(
            "<menu><rect><include src='1'/></rect><x/></menu>",
            &[("1", piece)],
            &limits,
        );
        shape(&doc.expect("a menu"))
    };
    assert_eq!(doc("<a/>"), "menu(rect(a) x)");
    assert_eq!(doc("<a><add/></a>"), "menu(rect x)");
    assert_eq!(doc("<a/><a/><a/>"), "menu(rect x)");
    // The piece fits, and then what follows in the menu itself does not.
    let full = with_limits(
        "<menu><rect><include src='1'/></rect><x/></menu>",
        &[("1", "<a/><a/>")],
        &limits,
    );
    assert_eq!(
        full.expect_err("too many").why,
        Why::TooManyElements { most: 4 }
    );
}

#[test]
fn a_piece_has_any_number_of_elements_at_the_top_and_no_menu() {
    let doc = MenuDoc::read_piece(
        "piece",
        b"<x>1</x><rect/><text/>",
        &mut NoIncludes,
        &Limits::default(),
    )
    .expect("a piece");
    assert_eq!(shape(&doc), "x rect text");
    assert!(doc.menu().is_none() && doc.notes().is_empty());
    assert!(!doc.is_empty());
}

#[test]
fn only_so_many_notes_are_kept() {
    let doc = read(&format!("<menu>{}</menu>", "<include/>".repeat(150))).expect("a menu");
    assert_eq!((doc.notes().len(), doc.more_notes()), (100, 50));
}

#[test]
fn a_piece_that_is_left_out_gives_its_elements_back_and_its_bytes_not() {
    let limits = Limits {
        elements: 4,
        all_bytes: 300,
        ..Limits::default()
    };
    let menu = |bad: usize| {
        let bad = "<include src='bad'/>".repeat(bad);
        format!("<menu>{bad}<include src='good'/></menu>")
    };
    let bad = format!("<x/><y/><rect>{}", " ".repeat(26));
    let files = [("bad", &*bad), ("good", "<a/><b/><c/>")];
    let read = |times| {
        let doc = with_limits(&menu(times), &files, &limits).expect("a menu");
        (shape(&doc), doc.notes().len())
    };
    // The elements of the pieces that were left out make no difference.
    assert_eq!(read(4), ("menu(a b c)".to_owned(), 4));
    // Their bytes do: each time the file was read.
    assert_eq!(read(5), ("menu".to_owned(), 6));
}

#[test]
fn no_more_is_read_than_what_is_left() {
    /// A reader of files that writes down how much it was asked for.
    struct Asked(Vec<usize>, usize);
    impl Includes for Asked {
        fn open(&mut self, _: &str, _: &str, most: usize) -> Option<Vec<u8>> {
            self.0.push(most);
            Some(vec![b' '; self.1.min(most + 1)])
        }
    }
    let menu = format!("<menu>{}</menu>", "<include src='1'/>".repeat(5));
    let limits = Limits {
        file_bytes: 200,
        all_bytes: menu.len() + 450,
        ..Limits::default()
    };
    for (size, asked, left_out) in [
        // Too large each: what was read of them is spent all the same.
        (1000, [200, 200, 48, 0, 0], 5),
        (150, [200, 200, 150, 0, 0], 2),
    ] {
        let mut files = Asked(Vec::new(), size);
        let doc = MenuDoc::read("a.xml", menu.as_bytes(), &mut files, &limits).expect("a menu");
        assert_eq!(files.0, asked);
        assert_eq!(doc.notes().len(), left_out);
    }
}

#[test]
fn no_caller_gets_a_document_that_is_too_deep_to_walk() {
    let limits = Limits {
        depth: usize::MAX,
        ..Limits::default()
    };
    let deep = |times: usize| {
        let text = format!(
            "<menu>{}{}</menu>",
            "<rect>".repeat(times),
            "</rect>".repeat(times)
        );
        with_limits(&text, &[], &limits).map(|doc| doc.depth())
    };
    assert_eq!(deep(255), Ok(256));
    let refused = deep(5_000).map_err(|problem| problem.why);
    assert_eq!(refused, Err(Why::TooDeep { most: 256 }));
}

/// Files, and at the end of which tile of which file somebody adds which: an empty name is the file itself.
struct Adds {
    files: BTreeMap<String, Vec<u8>>,
    more: Vec<(&'static str, &'static str, &'static str)>,
    asked: Vec<String>,
}

impl Includes for Adds {
    fn open(&mut self, name: &str, from: &str, most: usize) -> Option<Vec<u8>> {
        self.files.open(name, from, most)
    }

    fn more(&mut self, place: &Place<'_>) -> Vec<More> {
        let tile = place.tile.unwrap_or("the file");
        let is_menu = if place.is_menu { "!" } else { "" };
        let line = format!("{}/{}:{tile}{is_menu}", place.menu, place.file.0);
        self.asked.push(line);
        let more = self.more.iter().enumerate();
        more.filter(|(_, (file, of, _))| *file == place.file.0 && *of == place.tile.unwrap_or(""))
            .map(|(number, (_, _, file))| More {
                number,
                file: (*file).to_owned(),
            })
            .collect()
    }
}

fn with_more(
    menu: &str,
    files: &[(&str, &str)],
    more: &[(&'static str, &'static str, &'static str)],
) -> (MenuDoc, Vec<String>) {
    let files = files
        .iter()
        .map(|(name, text)| ((*name).to_owned(), text.as_bytes().to_vec()));
    let mut adds = Adds {
        files: files.collect(),
        more: more.to_vec(),
        asked: Vec::new(),
    };
    let doc = MenuDoc::read("a.xml", menu.as_bytes(), &mut adds, &Limits::default());
    (doc.expect("a menu"), adds.asked)
}

#[test]
fn a_file_is_added_at_the_end_of_a_tile_and_of_a_file() {
    let menu = "<menu name='M'><rect name='r'><x>1</x></rect><image name='i'/><include src='b.xml'/></menu>";
    let files = [
        ("b.xml", "<text name='t'/>"),
        ("one", "<x>2</x>"),
        ("two", "<rect name='of two'/><y/>"),
    ];
    let more = [
        ("a.xml", "r", "one"),
        ("a.xml", "M", "two"),
        ("a.xml", "i", "one"),
        ("b.xml", "", "one"),
        ("b.xml", "t", "two"),
    ];
    let (doc, asked) = with_more(menu, &files, &more);
    assert_eq!(
        shape(&doc),
        "menu(rect(x x) image(x) text(rect y) x rect y)"
    );
    let added: Vec<_> = doc
        .added()
        .iter()
        .map(|added| (added.number, doc.files()[added.file].name.as_str()))
        .collect();
    assert_eq!(
        added,
        [(0, "one"), (2, "one"), (4, "two"), (3, "one"), (1, "two")]
    );
    assert!(doc.added().iter().all(|added| added.why.is_none()));
    // Each tile and each file that is put in is asked for once, and the menu says that it is the menu.
    assert_eq!(
        asked,
        [
            "M/a.xml:r",
            "M/one:the file",
            "M/a.xml:i",
            "M/one:the file",
            "M/b.xml:t",
            "M/two:of two",
            "M/two:the file",
            "M/b.xml:the file",
            "M/one:the file",
            "M/a.xml:M!",
            "M/two:of two",
            "M/two:the file",
        ]
    );
}

#[test]
fn no_file_is_added_at_the_end_of_a_template() {
    // A template is not shown where it stands, so nobody is asked at its end: a file added there would stand in
    // every use of the template and be kept from the tile with its name.
    let menu =
        "<menu name='M'><template name='t'><rect name='in'/></template><rect name='t'/></menu>";
    let files = [("one", "<x>2</x>")];
    let more = [("a.xml", "t", "one")];
    let (doc, asked) = with_more(menu, &files, &more);
    assert_eq!(shape(&doc), "menu(template(rect) rect(x))");
    assert_eq!(
        asked,
        ["M/a.xml:in", "M/a.xml:t", "M/one:the file", "M/a.xml:M!"]
    );
}

#[test]
fn a_file_that_is_added_and_damaged_costs_only_itself() {
    let files = [("bad", "<rect><y/>"), ("good", "<y/>")];
    let more = [
        ("a.xml", "M", "gone"),
        ("a.xml", "M", "bad"),
        ("a.xml", "M", "a.xml"),
        ("a.xml", "M", "good"),
    ];
    let (doc, _) = with_more("<menu name='M'><x>1</x></menu>", &files, &more);
    assert_eq!(shape(&doc), "menu(x y)");
    assert_eq!(faults(&doc), []);
    let why = |added: &Added| added.why.as_ref().map(|why| (why.why.kind(), why.line));
    assert_eq!(
        doc.added().iter().map(why).collect::<Vec<_>>(),
        [
            Some(("missing", 0)),
            Some(("not closed", 1)),
            Some(("circle of files", 0)),
            None
        ]
    );
}

#[test]
fn a_trait_is_missing_when_a_closing_tag_of_an_object_ends_what_is_open() {
    // A trait "y" opens in the element "x" that has just begun, and the closing tag of the
    // object "rect" ends them both: nothing is left open, so the trait has no closing tag.
    assert!(is_missing(&Scanner::new("<y></rect>", 0), Some("x")));
    // The closing tag of the element itself comes, and then the text ends: not missing.
    assert!(!is_missing(&Scanner::new("</x>", 0), Some("x")));
}

#[test]
fn a_trait_never_stands_in_a_trait_and_objects_stand_in_others_of_their_name() {
    // `<x>` in the open "x" is its closing tag without the slash, so "x" is closed, and the
    // closing tag of "y" finds nothing open and is no object's: not missing.
    assert!(!is_missing(&Scanner::new("<x></y></rect>", 0), Some("x")));
    // Two "rect" open, one in the other, and each closing tag ends one of them. The text ends
    // with "t" still open: not missing.
    assert!(!is_missing(
        &Scanner::new("<rect><rect></rect></rect>", 0),
        Some("t"),
    ));
}
