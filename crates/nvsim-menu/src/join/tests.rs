// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;

use nvdata_menu::{Element, Includes, Limits, MenuDoc, More, Opened, Place};

use super::{
    Both, FROM, Installed, Joined, Joining, LeftOut, List, WhyNot, condition, list, path_in,
    path_of,
};

/// A made-up player: files by their paths, and plugins.
#[derive(Default)]
struct Has {
    files: BTreeMap<String, String>,
    plugins: Vec<&'static str>,
}

impl Has {
    fn files(files: &[(&str, &str)]) -> Self {
        let files = files
            .iter()
            .map(|(name, text)| (path_of(name), (*text).to_owned()));
        Self {
            files: files.collect(),
            plugins: vec!["made up.esp"],
        }
    }
}

impl Installed for Has {
    fn has_file(&self, path: &str) -> bool {
        self.files.contains_key(path)
    }

    fn has_folder(&self, path: &str) -> bool {
        self.files.keys().any(|file| file.starts_with(path))
    }

    fn has_plugin(&self, name: &str) -> bool {
        self.plugins.contains(&name)
    }
}

/// Opens the files for a menu, with the pieces of the mods.
struct Pieces<'a> {
    has: &'a Has,
    joining: Joining<'a>,
}

impl Includes for Pieces<'_> {
    fn open(&mut self, name: &str, from: &str, most: usize) -> Option<Vec<u8>> {
        self.opened(name, from, most).map(|opened| opened.bytes)
    }

    fn opened(&mut self, name: &str, _: &str, _: usize) -> Option<Opened> {
        // As the engine opens a file that a menu puts in: from each folder of FROM in turn (C23), and under the path of
        // the folder that has it.
        let (path, file) = FROM.iter().find_map(|folder| {
            let path = path_in(folder, name);
            self.has.files.get(&path).map(|file| (path, file))
        })?;
        Some(Opened {
            bytes: file.clone().into_bytes(),
            path,
        })
    }

    fn more(&mut self, place: &Place<'_>) -> Vec<More> {
        self.joining.more(place)
    }
}

const MENU: &str = r#"<menu name="Made"><rect name="one"><x>1</x></rect><rect name="two"/></menu>"#;

fn lists<'a>(all: &[(&'a str, &'a str)]) -> Vec<List<'a>> {
    let list = |(of, text): &(&'a str, &'a str)| List {
        of,
        bytes: text.as_bytes(),
        is_for_others: false,
    };
    all.iter().map(list).collect()
}

/// The menu with everything in it, as `menu(rect(x) rect)`, what is left out of it and where two mods meet.
fn join(menu: &str, has: &Has, mods: &[(&str, &str)]) -> (String, Vec<LeftOut>, Vec<Both>) {
    let joined = Joined::new(&lists(mods), has);
    let mut pieces = Pieces {
        has,
        joining: joined.joining(),
    };
    let doc = MenuDoc::read("made.xml", menu.as_bytes(), &mut pieces, &Limits::default());
    let doc = doc.expect("a menu");
    let mut out = joined.left_out().to_vec();
    out.extend(pieces.joining.left_out(&doc));
    let menu = doc.menu().expect("a menu");
    (shape(menu), out, joined.both(&doc))
}

fn shape(element: Element<'_>) -> String {
    let inside: Vec<_> = element.children().map(shape).collect();
    let name = element.called().unwrap_or(element.name());
    if inside.is_empty() {
        name.to_owned()
    } else {
        format!("{name}({})", inside.join(" "))
    }
}

fn why(out: &[LeftOut]) -> Vec<(&str, String)> {
    let line = |out: &LeftOut| out.why.to_string();
    out.iter()
        .map(|out| (out.piece.file.as_str(), line(out)))
        .collect()
}

#[test]
fn a_list_names_pieces_with_the_condition_under_each() {
    let text = "; a word before\r\n\r\nA\\one.xml::Menu::Tile\r\ntrue\r\ntrue\r\n\
        two.xml::@Prefabs\\b.xml\r\n; in between\r\n#..\\c.xml\r\nthree.xml:menu\nfour.xml:menu:tile\n?a::b.esp\nnothing";
    let all = list::read(text);
    let all: Vec<_> = all
        .iter()
        .map(|named| {
            let into = match &named.into {
                super::Goes::Menu(name) => name.clone(),
                super::Goes::File(path) => format!("@{path}"),
            };
            (named.file, into, named.tile, named.condition)
        })
        .collect();
    assert_eq!(
        all,
        [
            ("A\\one.xml", "menu".into(), Some("Tile"), Some("true")),
            (
                "two.xml",
                "@menus/prefabs/b.xml".into(),
                None,
                Some("#..\\c.xml")
            ),
            ("three.xml", "menu".into(), None, None),
            ("four.xml", "menu".into(), Some("tile"), Some("?a::b.esp")),
        ]
    );
    assert_eq!(list::read(""), []);
    assert_eq!(list::read(&"a::b\n".repeat(400_000)).len(), (1 << 20) / 5);
}

#[test]
fn a_condition_asks_for_files_plugins_and_other_mods() {
    let has = Has::files(&[("VUI+\\made.xml", ""), ("..\\other\\deep.xml", "")]);
    for (text, is) in [
        ("true", Ok(true)),
        ("FALSE", Ok(false)),
        ("#vui+\\Made.xml", Ok(true)),
        ("#..\\Other\\deep.xml", Ok(true)),
        ("#other\\deep.xml", Ok(false)),
        ("?Made Up.esp", Ok(true)),
        ("?another & more.esp", Ok(false)),
        ("vui+", Ok(true)),
        ("darn", Ok(false)),
        ("!darnui", Ok(true)),
        ("!!true", Ok(true)),
        ("vui+\t&&\t!darn", Ok(true)),
        ("vui+ && darn", Ok(false)),
        ("darn || vui+", Ok(true)),
        ("darn && true || true", Ok(true)),
        ("true || true && darn", Ok(true)),
        ("$(true)", Err("$(true)")),
        // Nobody can say it then, whatever the other part is.
        ("true || another", Err("another")),
        ("", Err("")),
    ] {
        assert_eq!(condition::holds(text, &has), is, "{text}");
    }
}

#[test]
fn two_mods_add_to_one_menu_and_the_order_of_the_mods_decides() {
    let has = Has::files(&[
        ("a.xml", "<x>10</x><y>1</y><rect name='of a'/>"),
        ("b.xml", "<x>20</x><rect name='of b'/>"),
    ]);
    let a = ("Mod A", "a.xml::made::one\ntrue");
    let b = ("Mod B", "b.xml::Made::One\ntrue");
    for (mods, is, last) in [
        (
            [a, b],
            "Made(one(x x y of a x of b) two)",
            ["Mod A", "Mod B"],
        ),
        (
            [b, a],
            "Made(one(x x of b x y of a) two)",
            ["Mod B", "Mod A"],
        ),
    ] {
        let (shape, out, both) = join(MENU, &has, &mods);
        assert_eq!(shape, is);
        assert_eq!(out, []);
        let both: Vec<_> = both
            .iter()
            .map(|both| (&*both.tile, &*both.of_trait, both.mods.clone()))
            .collect();
        assert_eq!(both, [("one", "x", last.map(Into::into).to_vec())]);
    }
}

#[test]
fn a_piece_goes_to_the_end_of_the_menu_or_of_a_file_that_is_put_in() {
    let has = Has::files(&[
        ("a.xml", "<rect name='a'/>"),
        ("b.xml", "<include src='c.xml'/>"),
        ("c.xml", "<rect name='c'/>"),
        ("box.xml", "<rect name='inner'/>"),
        ("..\\deep.xml", "<rect name='deep'/>"),
    ]);
    let menu = "<menu name='Made'><include src='Box.xml'/><rect name='r'><include src='box.xml'/></rect></menu>";
    let mods = [(
        "Mod",
        "a.xml::Made\ntrue\nb.xml::@prefabs\\BOX.xml\ntrue\na.xml::@prefabs\\box.xml::inner\ntrue\n\
         ..\\deep.xml::made::made\ntrue",
    )];
    let (shape, out, both) = join(menu, &has, &mods);
    assert_eq!(shape, "Made(inner(a) c r(inner(a) c) a deep)");
    assert_eq!((out, both), (vec![], vec![]));
}

#[test]
fn a_piece_goes_into_a_file_put_in_from_menus_and_not_from_prefabs() {
    // The @ of a list names a file from `menus/` on (C69), and a menu puts in a file from there when `menus/prefabs/`
    // has none with the name that it writes.
    let has = Has::files(&[
        ("a.xml", "<rect name='a'/>"),
        ("..\\shared\\x.xml", "<rect name='x'/>"),
    ]);
    let menu = "<menu name='Made'><include src='shared\\x.xml'/></menu>";
    let mods = [("Mod", "a.xml::@shared\\x.xml\ntrue")];
    let (shape, out, _) = join(menu, &has, &mods);
    assert_eq!(shape, "Made(x a)");
    assert_eq!(out, []);
}

#[test]
fn a_piece_goes_into_a_file_under_each_spelling_of_its_name() {
    // A menu puts in a file under any spelling that the folders of FROM give (C23), and the @ of a list names the file
    // from `menus/` on (C69), so every spelling must find the piece for the file that it resolves to.
    let has = Has::files(&[
        ("a.xml", "<rect name='a'/>"),
        ("box.xml", "<rect name='b'/>"),
    ]);
    for src in ["box.xml", "prefabs\\box.xml", "menus\\prefabs\\box.xml"] {
        let menu = format!("<menu name='Made'><include src='{src}'/></menu>");
        let mods = [("Mod", "a.xml::@prefabs\\box.xml\ntrue")];
        let (shape, out, _) = join(&menu, &has, &mods);
        assert_eq!(shape, "Made(b a)", "{src}");
        assert_eq!(out, [], "{src}");
    }
}

#[test]
fn a_piece_goes_only_into_the_file_that_was_opened_of_two_with_one_name() {
    // Two files of one name in two of the folders of FROM are two files: the menu opens one of them, and only the
    // piece for that one goes into it. The piece for the other one stays out.
    let has = Has::files(&[
        ("a.xml", "<rect name='a'/>"),
        ("box.xml", "<rect name='b'/>"),
        ("..\\box.xml", "<rect name='m'/>"),
    ]);
    let mods = [(
        "Mod",
        "a.xml::@prefabs\\box.xml\ntrue\na.xml::@box.xml\ntrue",
    )];
    for (src, is) in [("box.xml", "Made(b a)"), ("..\\box.xml", "Made(m a)")] {
        let menu = format!("<menu name='Made'><include src='{src}'/></menu>");
        let (shape, out, _) = join(&menu, &has, &mods);
        assert_eq!(shape, is, "{src}");
        assert_eq!(out, [], "{src}");
    }
}

#[test]
fn a_piece_goes_into_the_one_file_that_is_there_from_each_folder_of_from() {
    // Only one of the folders of FROM holds the file, and the piece goes into it under the path of that folder.
    for (file, src, piece) in [
        ("box.xml", "box.xml", "a.xml::@prefabs\\box.xml"),
        ("..\\box.xml", "..\\box.xml", "a.xml::@box.xml"),
        ("..\\..\\box.xml", "..\\..\\box.xml", "a.xml::@..\\box.xml"),
    ] {
        let has = Has::files(&[("a.xml", "<rect name='a'/>"), (file, "<rect name='one'/>")]);
        let menu = format!("<menu name='Made'><include src='{src}'/></menu>");
        let text = format!("{piece}\ntrue");
        let mods = [("Mod", &*text)];
        let (shape, out, _) = join(&menu, &has, &mods);
        assert_eq!(shape, "Made(one a)", "{file}");
        assert_eq!(out, [], "{file}");
    }
}

#[test]
fn a_piece_goes_into_a_tile_of_the_file_that_is_the_menu_itself() {
    // The engine reads a menu under its whole path, and a tile of that file can still take a piece for the file.
    let has = Has::files(&[("a.xml", "<rect name='a'/>")]);
    let joined = Joined::new(
        &lists(&[("Mod", "a.xml::@prefabs\\made.xml::one\ntrue")]),
        &has,
    );
    let mut pieces = Pieces {
        has: &has,
        joining: joined.joining(),
    };
    let menu = "<menu name='Made'><rect name='one'/></menu>";
    let doc = MenuDoc::read(
        "menus/prefabs/made.xml",
        menu.as_bytes(),
        &mut pieces,
        &Limits::default(),
    )
    .expect("a menu");
    let menu = doc.menu().expect("a menu");
    assert_eq!(shape(menu), "Made(one(a))");
}

#[test]
fn what_does_not_go_in_is_kept_with_the_reason_and_costs_only_itself() {
    let has = Has::files(&[
        ("good.xml", "<rect name='good'/>"),
        ("bad.xml", "<rect>\n<rect name='bad'/>"),
        ("twice.xml", "<rect name='twice'/>"),
        ("own.xml", "<rect name='own'/>"),
    ]);
    let menu = "<menu name='Made'><rect name='one'/><include src='own.xml'/></menu>";
    let first = "bad.xml::made\ntrue\ngone.xml::made::one\ntrue\ntwice.xml::made\ntrue\nown.xml::made\ntrue";
    let second = "good.xml::made\ntrue\ntwice.xml::made\ntrue\ngood.xml::made::three\ntrue\n\
        no.xml::made\n?gone.esp\nodd.xml::made\n%\nbare.xml::made\ngood.xml::Another\ntrue";
    let (shape, out, both) = join(menu, &has, &[("First", first), ("Second", second)]);
    assert_eq!(shape, "Made(one own good twice)");
    assert_eq!(both, []);
    assert_eq!(
        why(&out),
        [
            (
                "no.xml",
                "its condition does not hold: ?gone.esp".to_owned()
            ),
            ("odd.xml", "its condition is not known here: %".to_owned()),
            ("bare.xml", "the list says no condition for it".to_owned()),
            ("twice.xml", "the list of Second names it again".to_owned()),
            ("own.xml", "the menu file has it already".to_owned()),
            ("good.xml", "the menu has no tile three".to_owned()),
            ("gone.xml", "its file: missing".to_owned()),
            (
                "bad.xml",
                "its file is damaged: not closed, line 1".to_owned()
            ),
        ]
    );
}

#[test]
fn a_list_for_mods_without_one_says_only_how_many_of_them_are_not_here() {
    let has = Has::files(&[("a.xml", "<rect name='a'/>")]);
    let text =
        "a.xml:made\ntrue\ngone.xml:made\ntrue\nfar.xml:made\n?far.esp\na.xml:other\n?gone.esp";
    let mut lists = lists(&[("Organizer", text)]);
    lists[0].is_for_others = true;
    let joined = Joined::new(&lists, &has);
    assert_eq!(joined.pieces().len(), 1);
    assert_eq!(joined.not_here(), [("Organizer".into(), 2)]);
    // What is here is said as it is for every other mod.
    let out = why(joined.left_out());
    assert_eq!(
        out,
        [("a.xml", "its condition does not hold: ?gone.esp".to_owned())]
    );
}

#[test]
fn a_piece_goes_into_the_first_tile_with_its_name_and_into_two_tiles_when_the_list_says_so() {
    let has = Has::files(&[("a.xml", "<rect name='a'/>")]);
    let menu = "<menu name='Made'><rect name='one'/><rect name='one'/><rect name='two'/></menu>";
    let text = "a.xml::made::one\ntrue\na.xml::made::two\ntrue";
    let (shape, out, _) = join(menu, &has, &[("Mod", text)]);
    assert_eq!(shape, "Made(one(a) one two(a))");
    assert_eq!(out, []);
}

#[test]
fn a_player_without_such_mods_has_the_menu_as_it_is() {
    let (shape, out, both) = join(MENU, &Has::default(), &[("Mod", "; nothing yet")]);
    assert_eq!(shape, "Made(one(x) two)");
    assert_eq!((out, both), (vec![], vec![]));
    assert!(Joined::new(&[], &Has::default()).is_empty());
}

#[test]
fn a_log_gets_nothing_that_a_list_says() {
    let has = Has::files(&[("secret.xml", "<x>1</x>")]);
    let text = "secret.xml::secret::secret\ntrue\nsecret.xml::secret\nsecret";
    let joined = Joined::new(&lists(&[("secret", text)]), &has);
    let said = format!(
        "{joined:?} {:?} {:?}",
        joined.joining(),
        lists(&[("secret", text)])
    );
    assert_eq!(joined.pieces().len(), 1);
    assert!(!said.replace("secret.xml", "").contains("secret"), "{said}");
    // What a log gets is how much there is: 57 bytes of a list with one piece that goes in and one that stays out.
    assert_eq!(
        format!("{:?}", lists(&[("secret", text)])[0]),
        "List(57 bytes)"
    );
    assert_eq!(format!("{joined:?}"), "Joined(1 pieces, 1 left out)");
    assert_eq!(
        format!("{:?}", joined.joining()),
        "Joining(0 pieces of Joined(1 pieces, 1 left out))"
    );
    let why = [WhyNot::NoTile("secret".into()), WhyNot::File("missing", 0)];
    assert_eq!(format!("{why:?}"), "[NoTile, File(missing, line 0)]");
}
