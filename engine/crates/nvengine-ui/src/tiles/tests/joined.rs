// SPDX-License-Identifier: GPL-3.0-only

//! What mods add to the menus by lists, with made-up mods.

use super::*;
use crate::arrange::Tint;

/// The name of a mod, its list, and its files with what is in them.
type MadeUpMod<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);

/// Mods with their lists, over the made-up menus of the game. The order is that of the list of mods.
fn with_mods(mods: &[MadeUpMod<'_>]) -> (Front, Arc<Folder>) {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    for (of, list, files) in mods {
        let path = format!("uio/public/{of}.txt");
        folder.put(&path, list.as_bytes().to_vec());
        folder.lists.lock().unwrap().push(((*of).into(), path));
        for (path, text) in *files {
            folder.put_as_a_mod(&format!("menus/prefabs/{path}"), text.as_bytes().to_vec());
        }
    }
    let front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    (front, folder)
}

fn of_mods(front: &Front) -> Vec<String> {
    let all = front.own.of_mods();
    all.iter().map(ToString::to_string).collect()
}

/// A line of text of a mod at the upper left.
fn words(say: &str) -> String {
    format!("<text name='{say}'><x>40</x><y>40</y><string>{say}</string><font>3</font></text>")
}

#[test]
fn two_mods_add_to_one_menu_and_the_last_one_counts() {
    let one = ("one.xml", &*format!("<_said>1</_said>{}", words("One")));
    let two = ("two.xml", &*format!("<_said>2</_said>{}", words("Two")));
    let one = ("Mod One", "one.xml::MadeUpStart\ntrue", &[one][..]);
    let two = ("Mod Two", "two.xml::madeupstart\ntrue", &[two][..]);
    for (mods, last) in [([one, two], "Mod Two"), ([two, one], "Mod One")] {
        let (mut front, _) = with_mods(&mods);
        // By itself a menu to which a mod adds something has the face of its file.
        front.choose(WhichFace::Auto);
        front.open(&start_menu());
        assert!(front.has_the_file());
        let seen = front.words();
        assert!(seen.contains(&"One") && seen.contains(&"Two"), "{seen:?}");
        let said = of_mods(&front);
        assert_eq!(said.len(), 1, "{said:?}");
        assert!(said[0].starts_with("the _said of the tile MadeUpStart is set by Mod "));
        assert!(said[0].ends_with(&format!("; that of {last} counts")));
        // Nobody adds anything to the pause, so that one is ours.
        front.open(&pause_menu());
        assert!(!front.has_the_file());
        assert!(of_mods(&front).is_empty(), "each thing is said once");
    }
}

#[test]
fn a_piece_that_is_damaged_costs_only_itself_and_a_line() {
    let good = words("Good");
    let files = [
        ("good.xml", &*good),
        ("bad.xml", "<rect name='secret'><rect></rect>"),
    ];
    let list = "bad.xml::MadeUpStart\ntrue\ngone.xml::MadeUpStart\ntrue\ngood.xml::MadeUpStart\ntrue\n\
        good.xml::MadeUpStart::nowhere\ntrue\ngood.xml::MadeUpPause\nfalse\ngood.xml::AnotherMenu\ntrue\n\
        good.xml::@prefabs\\gone.xml\ntrue";
    let (mut front, _) = with_mods(&[("Mod", list, &files)]);
    front.open(&start_menu());
    assert!(front.has_the_file() && front.words().contains(&"Good"));
    let into = "is not in madeupstart";
    assert_eq!(
        of_mods(&front),
        [
            "Mod: the piece good.xml is not in madeuppause: its condition does not hold: false".to_owned(),
            "Mod: the piece good.xml is not in anothermenu: this engine does not draw that menu out of its file yet".to_owned(),
            "Mod: the piece good.xml is not in menus/prefabs/gone.xml: that file is not there".to_owned(),
            format!("Mod: the piece good.xml {into}: the menu has no tile nowhere"),
            format!("Mod: the piece bad.xml {into}: its file is damaged: not closed, line 1"),
            format!("Mod: the piece gone.xml {into}: its file: missing"),
        ]
    );
}

#[test]
fn a_piece_for_a_file_that_no_menu_puts_in_is_named_once_every_menu_was_read() {
    let files = [("good.xml", ""), ("lonely.xml", "<rect/>")];
    let list = "good.xml::@prefabs\\lonely.xml\ntrue\ngood.xml::@prefabs\\made up\\mods.xml\ntrue";
    let (mut front, folder) = with_mods(&[("Mod", list, &files)]);
    folder.put(screens::OF_A_MOD, screens::button_of_a_mod("Ring").bytes());
    front.open(&start_menu());
    front.open(&pause_menu());
    assert_eq!(of_mods(&front), [""; 0]);
    front.open(&settings_menu(Game::NewVegas));
    assert_eq!(
        of_mods(&front),
        [
            "Mod: the piece good.xml is not in menus/prefabs/lonely.xml: no menu that this engine draws puts that file in"
        ]
    );
}

#[test]
fn a_piece_goes_only_into_the_file_that_was_opened_of_two_with_one_name() {
    // Every menu puts in `made up\mods.xml`, and a mod brings it under two spellings: the engine opens the one of
    // `menus/prefabs/`, and a piece for the other one stays out of it and is named once every menu was read.
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    folder.put_as_a_mod(
        "menus/prefabs/made up/mods.xml",
        words("Prefab").into_bytes(),
    );
    folder.put_as_a_mod("menus/made up/mods.xml", words("Menus").into_bytes());
    folder.put_as_a_mod("menus/prefabs/good.xml", words("Piece").into_bytes());
    folder.put(
        "uio/public/Mod.txt",
        b"good.xml::@made up\\mods.xml\ntrue".to_vec(),
    );
    folder
        .lists
        .lock()
        .unwrap()
        .push(("Mod".into(), "uio/public/Mod.txt".into()));
    let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    front.open(&start_menu());
    // The piece went into neither of the two files of one name.
    assert!(!front.words().contains(&"Piece"));
    front.open(&pause_menu());
    assert_eq!(of_mods(&front), [""; 0]);
    front.open(&settings_menu(Game::NewVegas));
    assert_eq!(
        of_mods(&front),
        ["Mod: the piece good.xml is not in menus/made up/mods.xml: \
no menu that this engine draws puts that file in"
            .to_owned()]
    );
}

#[test]
fn the_list_for_mods_that_are_not_here_is_one_line() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    let list = "a.xml:MadeUpStart\ntrue\nb.xml:MadeUpStart\ntrue\ngood.xml:MadeUpStart\ntrue";
    folder.put(
        crate::tiles::LIST_OF_THE_ORGANIZER,
        list.as_bytes().to_vec(),
    );
    folder.put_as_a_mod("menus/prefabs/good.xml", words("Good").into_bytes());
    let own = (
        "Organizer".to_owned(),
        crate::tiles::LIST_OF_THE_ORGANIZER.to_owned(),
    );
    folder.lists.lock().unwrap().push(own);
    let mut front = Front::new(Game::NewVegas, folder, &menus);
    front.open(&start_menu());
    assert!(front.words().contains(&"Good"));
    let said = front.own.of_mods();
    assert!(said.iter().all(crate::tiles::OfMods::is_as_meant));
    let said: Vec<_> = said.iter().map(ToString::to_string).collect();
    assert_eq!(said, ["Organizer: 2 pieces are for mods that are not here"]);
}

#[test]
fn a_file_that_two_mods_bring_whole_is_named_with_the_one_that_counts() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    folder.put_as_a_mod(menus[0].file, screens::start(Hand::Left).part.bytes());
    let mods = vec!["Mod One".to_owned(), "Mod Two".to_owned()];
    let mut brings = folder.mods.lock().unwrap();
    brings.insert(menus[0].file.to_owned(), mods);
    drop(brings);
    let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    front.open(&start_menu());
    let file = menus[0].file;
    let line = format!("the file {file} is brought by Mod One and Mod Two; that of Mod Two counts");
    assert_eq!(of_mods(&front)[0], line);
}

/// A mod with files of its own beside a menu: one of them is damaged, and one belongs to a mod that is not here.
#[test]
fn a_file_that_a_mod_puts_in_and_that_is_damaged_or_not_there_is_named() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    let xml = String::from_utf8(menus[0].part.bytes()).unwrap();
    let xml = xml.replace("<include src=\"made up\\mods.xml\"/>", "");
    let (head, end) = xml.rsplit_once("</menu>").unwrap();
    let wants = "<include src='bad.xml'/><include src='gone.xml'/><include src='gone.xml'/>";
    let whole = format!("{head}{wants}{}</menu>{end}", words("Good"));
    folder.put_as_a_mod(menus[0].file, whole.into_bytes());
    folder.put_as_a_mod("menus/prefabs/bad.xml", b"<rect><text>".to_vec());
    let brings = [(menus[0].file, "Mod"), ("menus/prefabs/bad.xml", "Other")];
    let brings = brings.map(|(file, of)| (file.to_owned(), vec![of.to_owned()]));
    folder.mods.lock().unwrap().extend(brings);
    let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    front.open(&start_menu());
    assert!(front.has_the_file() && front.words().contains(&"Good"));
    let by = format!("the file {} puts in", menus[0].file);
    let lines = [
        format!("Other: {by} bad.xml, which is left out: not closed, line 1"),
        format!("Mod: {by} gone.xml, which is left out: missing"),
    ];
    assert_eq!(of_mods(&front), lines);
}

#[test]
fn a_player_without_such_mods_pays_nothing_for_it() {
    let menus = screens::screens(Hand::Right);
    let folder = Folder::of(&menus);
    let mut front = Front::new(Game::NewVegas, Arc::clone(&folder), &menus);
    front.open(&start_menu());
    assert_eq!(of_mods(&front), [""; 0]);
    assert!(
        !folder
            .opened
            .lock()
            .unwrap()
            .iter()
            .any(|path| path.starts_with("uio/"))
    );
    assert_eq!(folder.times(menus[0].file), 1);
}

/// As menu mods write it: the words have their size from a text that nobody sees, and the sources have no brackets.
#[test]
fn a_text_that_is_hidden_still_gives_its_size_to_others() {
    let piece = "<text name='measure'><visible>0</visible><string>Four</string><font>1</font></text>\
        <rect name='row'><width><copy src='measure' trait='width'/></width><height>10</height>\
        <text name='seen'><x><copy src='parent' trait='width'/></x><string>Row</string><font>1</font></text></rect>";
    let list = "row.xml::MadeUpStart\ntrue";
    let (mut front, _) = with_mods(&[("Mod", list, &[("row.xml", piece)])]);
    front.open(&start_menu());
    assert_eq!(of_mods(&front), [""; 0]);
    assert!(!front.words().contains(&"Four"));
    let decor = front.seen().decor.iter();
    let row = decor.filter(|decor| matches!(&decor.what, Drawn::Words(text, _) if text == "Row"));
    let left: Vec<_> = row.map(|decor| decor.rect.left).collect();
    assert!(
        matches!(left[..], [left] if (left - 4.0 * 0.48 * 30.0).abs() < 0.1),
        "{left:?}"
    );
}

/// The menus of a game stand beside each other (C73): a mod has the place of the wrist computer in the file of the display.
#[test]
fn a_menu_reads_what_the_file_of_another_one_says() {
    let at = "<_Left>120</_Left>";
    let row = "<_from><copy src='sibling(MadeUpPause)' trait='_Left'/></_from><text name='seen'>\
        <x><copy src='parent' trait='_from'/></x><string>Row</string><font>1</font></text>";
    let list = "at.xml::MadeUpPause\ntrue\nrow.xml::MadeUpStart\ntrue";
    let files = [("at.xml", at), ("row.xml", row)];
    for is_open in [false, true] {
        let (mut front, _) = with_mods(&[("Mod", list, &files)]);
        if is_open {
            front.open(&pause_menu());
        }
        front.open(&start_menu());
        let decor = front.seen().decor.iter();
        let row =
            decor.filter(|decor| matches!(&decor.what, Drawn::Words(text, _) if text == "Row"));
        let left: Vec<_> = row.map(|decor| decor.rect.left).collect();
        assert!(
            matches!(left[..], [left] if (left - 120.0).abs() < 0.1),
            "{left:?}"
        );
        assert_eq!(of_mods(&front), [""; 0]);
    }
}

/// The menus of a game stand beside each other (C73): what a menu reads of another one is as that one has it
/// when it was open, and not what was kept of its file from a time when it was not.
#[test]
fn a_menu_reads_another_one_as_it_is_now_and_not_as_it_was() {
    let at = "<_Left>120</_Left>";
    let probe = "<_Probe><copy src='sibling(MadeUpPause)' trait='_Left'/></_Probe>";
    let reads = "<_Left><copy src='sibling(MadeUpSettings)' trait='_Left'/></_Left>";
    let row = "<_from><copy src='sibling(MadeUpPause)' trait='_Left'/></_from><text name='seen'>\
        <x><copy src='parent' trait='_from'/></x><string>Row</string><font>1</font></text>";
    let list = "at.xml::MadeUpSettings\ntrue\nprobe.xml::MadeUpSettings\ntrue\nreads.xml::MadeUpPause\ntrue\nrow.xml::MadeUpStart\ntrue";
    let files = [
        ("at.xml", at),
        ("probe.xml", probe),
        ("reads.xml", reads),
        ("row.xml", row),
    ];
    let (mut front, _) = with_mods(&[("Mod", list, &files)]);
    // The settings read the pause while the pause was never open: what its file says is kept.
    front.open(&settings_menu(Game::NewVegas));
    // The pause is open now and reads the settings as they are.
    front.open(&pause_menu());
    // The start is made over the live pause and must read what the pause has now.
    front.open(&start_menu());
    let decor = front.seen().decor.iter();
    let row = decor.filter(|decor| matches!(&decor.what, Drawn::Words(text, _) if text == "Row"));
    let left: Vec<_> = row.map(|decor| decor.rect.left).collect();
    assert!(
        matches!(left[..], [left] if (left - 120.0).abs() < 0.1),
        "{left:?}"
    );
    assert_eq!(of_mods(&front), [""; 0]);
}

/// A mod begins with one colour, takes it away when the menu has one, and adds that of the menu (C74).
#[test]
fn a_colour_can_be_worked_out_of_two_others() {
    let colour = "<systemcolor><copy>&hudmain;</copy><onlyifnot src='parent' trait='_colour'/>\
        <add src='parent' trait='_colour'/></systemcolor>";
    let row = format!("{}{colour}</text>", words("Row").replace("</text>", ""));
    for (given, tint) in [("0", Tint::Main), ("&pipboy;", Tint::Wrist)] {
        let row = format!("<_colour>{given}</_colour>{row}");
        let files = [("row.xml", &*row)];
        let (mut front, _) = with_mods(&[("Mod", "row.xml::MadeUpStart\ntrue", &files)]);
        front.open(&start_menu());
        let mut decor = front.seen().decor.iter();
        let is = decor.find_map(|decor| match &decor.what {
            Drawn::Words(text, letters) if text == "Row" => Some(letters.paint.tint),
            _ => None,
        });
        assert_eq!(is, Some(tint));
    }
}
