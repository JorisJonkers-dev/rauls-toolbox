// SPDX-License-Identifier: GPL-3.0-only

//! The wrist computer out of made-up files.

use std::collections::BTreeMap;

use super::*;
use crate::arrange::{Cut, Decor, Picture};
use crate::model::{MenuId, NodeId};
use crate::screens::wrist::{self, Known, Section, Sort, tests::somebody};
use crate::{Limits, UiTree};

const WIDE: [f32; 2] = [1600.0, 900.0];

/// The files with a menu that shows this page.
struct Opened {
    files: FileMenus,
    tree: UiTree,
    menu: MenuId,
    model: UiModel,
    focus: Option<NodeId>,
    face: WhichFace,
}

impl Opened {
    fn of(hand: Hand, section: Section, page: &str, focus: Option<&str>) -> Self {
        Self::knowing(&somebody(), hand, section, (page, focus))
    }

    fn knowing(known: &Known, hand: Hand, section: Section, shown: (&str, Option<&str>)) -> Self {
        let folder = Folder::of(&screens::wrist(hand));
        Self::out_of(folder, known, hand, section, shown)
    }

    fn out_of(
        folder: Arc<Folder>,
        known: &Known,
        hand: Hand,
        section: Section,
        (page, focus): (&str, Option<&str>),
    ) -> Self {
        let menus = screens::wrist(hand);
        let ours = Arc::new(StandIns::default());
        let files = FileMenus::new(Game::NewVegas, folder, bindings(&menus), ours);
        files.choose(WhichFace::Files);
        let page = NodeId::from(page);
        let focus = focus.map(NodeId::from);
        let shown = wrist::Wrist {
            section,
            page: Some(&page),
            focus: focus.as_ref(),
            quest: None,
            sort: Sort::Name,
            said: None,
            known,
        };
        let model = wrist::menu(&ENGLISH, &shown);
        let tree = UiTree::check(&model, &Limits::OF_THE_ENGINE).unwrap();
        Self {
            files,
            tree,
            menu: model.id.clone(),
            model,
            focus,
            face: WhichFace::Files,
        }
    }

    /// The face that is asked for, instead of the file.
    fn with_face(mut self, face: WhichFace) -> Self {
        self.files.choose(face);
        self.face = face;
        self
    }

    fn arrangement(&self, screen: [f32; 2]) -> Arrangement {
        let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
        let (scroll, keys) = (BTreeMap::new(), crate::Keys::new());
        let asked = Asked {
            owner: &Owner::Engine,
            menu: &self.menu,
            tree: &self.tree,
            theme: &theme,
            screen,
            focus: self.focus.as_ref().and_then(|focus| self.tree.find(focus)),
            writing: None,
            scroll: &scroll,
            texts: &ENGLISH,
            keys: &keys,
        };
        self.files.arrange(&asked).unwrap()
    }

    fn shows(&self, screen: [f32; 2]) -> Arrangement {
        let all = self.arrangement(screen);
        if self.face == WhichFace::Files {
            assert!(all.is_of_a_file, "{:?}", self.files.notes());
        }
        all
    }
}

fn words(all: &Arrangement) -> Vec<(&str, Rect)> {
    let words = all.decor.iter().filter_map(|decor| match &decor.what {
        Drawn::Words(text, _) => Some((text.as_str(), decor.rect)),
        _ => None,
    });
    words.collect()
}

fn place(all: &Arrangement, text: &str) -> Rect {
    let mut words = words(all).into_iter();
    let found = words.find(|(one, _)| *one == text);
    found
        .unwrap_or_else(|| panic!("{text}: {:?}", self::words(all)))
        .1
}

/// The files of the pictures that are seen, each with its place.
fn pictures(all: &Arrangement) -> Vec<(String, Rect)> {
    let file = |decor: &Decor| match &decor.what {
        Drawn::Picture(Picture {
            from,
            cut: Cut::Whole,
            ..
        }) => Some((format!("{from:?}"), decor.rect)),
        _ => None,
    };
    all.decor.iter().filter_map(file).collect()
}

/// The slate is in the middle of every screen, and as large as its file says.
fn left_of_the_slate(screen: [f32; 2]) -> f32 {
    (screen[0] / screen[1] * 960.0 - 1024.0) / 2.0
}

#[test]
fn the_names_of_the_pages_stand_beside_each_other_with_gaps_of_one_width() {
    for screen in [WIDE, [1200.0, 900.0], [2100.0, 900.0]] {
        let open = Opened::of(Hand::Right, Section::Items, "page apparel", None);
        let all = open.shows(screen);
        let names = ["Weapons", "Apparel", "Aid", "Misc", "Ammo"].map(|name| place(&all, name));
        // Five names of 100 in 900 leave six gaps.
        let gap = (900.0 - 500.0) / 6.0;
        let begins = left_of_the_slate(screen) + 40.0;
        for (at, name) in (0_u8..).zip(names) {
            let left = begins + gap + f32::from(at) * (100.0 + gap);
            assert!((name.left - left).abs() < 0.5, "{at}: {} {left}", name.left);
            assert!((name.top - (72.0 + 700.0)).abs() < 0.5);
        }
        // They stand half above their row, and nothing is cut off there.
        let is_name =
            |decor: &&Decor| matches!(&decor.what, Drawn::Words(text, _) if text == "Apparel");
        let clip = all.decor.iter().find(is_name).unwrap().clip;
        assert!(clip.is_none_or(|clip| clip.top <= names[1].top), "{clip:?}");
    }
}

#[test]
fn a_thing_with_its_figures_and_its_picture_is_seen_in_both_arrangements() {
    for (hand, list, beside) in [(Hand::Right, 560.0, 40.0), (Hand::Left, 40.0, 560.0)] {
        let open = Opened::of(hand, Section::Items, "page weapons", Some("thing 7 0"));
        let all = open.shows(WIDE);
        let begins = left_of_the_slate(WIDE);
        let veils = all.decor.iter();
        let mut veils = veils.filter(|decor| matches!(decor.what, Drawn::Veil(_)));
        let veil = veils.next().unwrap().rect;
        assert_eq!([veil.width, veil.height], all.units);
        assert!((place(&all, "Hammer").left - (begins + list + 10.0)).abs() < 0.5);
        let weight = place(&all, ENGLISH.wrist.weight);
        assert!((weight.left - (begins + beside)).abs() < 0.5);
        assert!((place(&all, "3.5").left - (begins + beside + 90.0)).abs() < 0.5);
        let picture = pictures(&all);
        let picture = picture.iter().find(|(file, _)| file.contains("sky"));
        assert!((picture.unwrap().1.left - (begins + beside)).abs() < 0.5);
        // The engine draws these itself, because the file has no tile for them.
        for ours in ["section stats", "section items", "section data", "sort"] {
            let placed = &all.placed[&NodeId::from(ours)];
            assert!((placed.rect.top - 852.0).abs() < 0.5, "{ours}: {placed:?}");
            // All are equally high, so the words stand on one line, the one with the frame too.
            assert!(placed.in_a_row, "{ours}");
        }
        // The page for ammunition is empty, and nothing is beside its list.
        let all = Opened::of(hand, Section::Items, "page ammo", None).shows(WIDE);
        place(&all, ENGLISH.wrist.nothing);
    }
}

#[test]
fn a_file_that_has_all_pages_hears_which_one_is_shown() {
    let head = |page: &str| {
        let open = Opened::of(Hand::Left, Section::Stats, page, None);
        let all = open.shows(WIDE);
        place(&all, ENGLISH.wrist.general);
        pictures(&all)
    };
    let files: Vec<_> = head("page status")
        .into_iter()
        .map(|(file, _)| file)
        .collect();
    // The head is whole, so its first picture is seen, and only on this page.
    assert!(files.iter().any(|file| file.contains("sky")), "{files:?}");
    assert!(
        !files.iter().any(|file| file.contains("plates0")),
        "{files:?}"
    );
    let on_another = head("page skills");
    assert_eq!(on_another.len() + 1, files.len(), "{on_another:?}");
}

#[test]
fn the_figures_have_their_numbers_beside_them_and_their_text_below() {
    let open = Opened::of(
        Hand::Right,
        Section::Stats,
        "page attributes",
        Some("figure 5"),
    );
    let all = open.shows(WIDE);
    // The place for the wind is empty, because nobody knows how it is.
    assert!(!words(&all).iter().any(|(text, _)| *text == "made up"));
    let (name, number) = (place(&all, "Strength"), place(&all, "6"));
    assert!((name.top - number.top).abs() < 0.5 && number.left > name.left);
    assert_eq!(place(&all, "120/200").top, place(&all, "HP").top);
    // What draws writes the text about it into the place that the file has for that.
    let about = all.about.unwrap().rect;
    let begins = [left_of_the_slate(WIDE) + 120.0, 72.0 + 620.0];
    assert!((about.left - begins[0]).abs() < 0.5, "{about:?}");
    assert!((about.top - begins[1]).abs() < 0.5, "{about:?}");
}

#[test]
fn the_map_is_pulled_until_the_player_is_in_the_middle_of_its_window() {
    let open = Opened::of(Hand::Right, Section::Data, "page world-map", None);
    let all = open.shows(WIDE);
    let map = pictures(&all)
        .into_iter()
        .find(|(file, _)| file.contains("sky"));
    let map = map.unwrap().1;
    // He is at a quarter and at half of it, and the window is 800 by 400 and begins at 100 and 120.
    let begins = [left_of_the_slate(WIDE) + 100.0, 72.0 + 120.0];
    assert!(
        (map.left + 0.25 * 1024.0 - (begins[0] + 400.0)).abs() < 1.0,
        "{map:?}"
    );
    assert!(
        (map.top + 0.5 * 1024.0 - (begins[1] + 200.0)).abs() < 1.0,
        "{map:?}"
    );
    assert!((map.width - 1024.0).abs() < 0.5);
}

/// In the files of the games the names of the pages are below the page. The way down from them leads to the other sections, and the
/// way up from there to the page that is open and into it, without turning to another one.
#[test]
fn the_directions_lead_over_the_names_to_the_sections_and_back_to_the_same_page() {
    use Direction::{Down, Left, Right, Up};
    for hand in [Hand::Right, Hand::Left] {
        let menus = screens::wrist(hand);
        let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
        let (known, page) = (somebody(), NodeId::from("page aid"));
        let shown = wrist::Wrist {
            section: Section::Items,
            page: Some(&page),
            focus: None,
            quest: None,
            sort: Sort::Name,
            said: None,
            known: &known,
        };
        front.open(&wrist::menu(&ENGLISH, &shown));
        assert!(front.has_the_file());
        assert_eq!(front.focus(), "thing 10 0");
        assert_eq!(front.go(Down), "page aid");
        assert_eq!(front.go(Down), "section data");
        assert_eq!(front.go(Right), "sort");
        assert_eq!(front.go(Left), "section data");
        assert_eq!(front.go(Left), "section stats");
        assert_eq!(front.go(Up), "page aid");
        assert_eq!(front.go(Up), "thing 10 0");
        // The names of the pages are nearer to the button at the right end than the last section, which stands in its line.
        assert_eq!(front.go(Down), "page aid");
        while front.focus() != "page ammo" {
            front.go(Right);
        }
        assert_eq!(front.go(Down), "sort");
        assert_eq!(front.go(Left), "section data");
    }
}

#[test]
fn below_the_name_of_every_page_are_the_sections() {
    let all = [
        (
            Section::Stats,
            ["status", "attributes", "skills", "perks", "general"],
        ),
        (
            Section::Items,
            ["weapons", "apparel", "aid", "misc", "ammo"],
        ),
        (
            Section::Data,
            ["local-map", "world-map", "quests", "notes", "radio"],
        ),
    ];
    let known = somebody();
    for (section, page) in all
        .into_iter()
        .flat_map(|(section, pages)| pages.map(|page| (section, format!("page {page}"))))
    {
        let menus = screens::wrist(Hand::Right);
        let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
        let id = NodeId::from(page.as_str());
        let shown = wrist::Wrist {
            section,
            page: Some(&id),
            focus: None,
            quest: None,
            sort: Sort::Name,
            said: None,
            known: &known,
        };
        front.open(&wrist::menu(&ENGLISH, &shown));
        let mut way = vec![front.focus()];
        while way.last() != Some(&page) {
            way.push(front.go(Direction::Down));
            assert!(way.len() < 9, "{way:?}");
        }
        let below = front.go(Direction::Down);
        let is_there = below.starts_with("section ") || below == "sort";
        assert!(is_there, "{page}: {below}");
        assert_eq!(front.go(Direction::Up), page);
    }
}

#[test]
fn a_text_that_is_too_long_for_its_window_gets_smaller_letters() {
    let size = |about: &str| {
        let mut known = somebody();
        about.clone_into(&mut known.attributes[0].about);
        let at = ("page attributes", Some("figure 5"));
        let open = Opened::knowing(&known, Hand::Right, Section::Stats, at);
        open.shows(WIDE).about.unwrap().letters.unwrap().size
    };
    let whole = size("It is short.");
    assert!((size("It is short as well.") - whole).abs() < 0.01);
    let long = size(&"It says a lot about a few things. ".repeat(12));
    assert!(long < whole && long > 0.69 * whole, "{long} of {whole}");
}

#[test]
fn what_goes_by_a_part_is_not_seen_without_it() {
    let under = |focus: Option<&str>| {
        let open = Opened::of(Hand::Right, Section::Items, "page weapons", focus);
        let all = open.shows(WIDE);
        words(&all)
            .iter()
            .any(|(text, _)| *text == "goes with the picture")
    };
    assert!(under(Some("thing 7 0")));
    assert!(!under(None));
}

#[test]
fn a_page_without_contents_says_so_at_the_place_that_the_binding_gives_and_has_no_row_for_it() {
    for hand in [Hand::Left, Hand::Right] {
        let of = |page| Opened::of(hand, Section::Data, page, None).shows(WIDE);
        let all = of("page quests");
        let quests = all.placed[&"none quests".into()];
        assert_eq!(quests.rect.left, all.units[0] / 2.0 - 300.0);
        assert_eq!(quests.rect.top, 150.0);
        assert!(!quests.in_a_row);
        // The page for which the binding says nothing has a row in the list of the file.
        let notes = of("page notes").placed[&"none notes".into()];
        assert_ne!(notes.rect.top, quests.rect.top);
    }
}

#[test]
fn a_button_of_a_mod_among_the_names_of_the_pages_goes_beside_the_pages() {
    for hand in [Hand::Right, Hand::Left] {
        let folder = Folder::of(&screens::wrist(hand));
        let ring = screens::button_of_a_mod("Ring").with("x", 200);
        folder.put(screens::OF_A_MOD, ring.with("y", 700).bytes());
        let shown = ("page status", None);
        let mut opened = Opened::out_of(folder, &somebody(), hand, Section::Stats, shown);
        opened.shows(WIDE);
        assert!(opened.files.has_other_buttons(&opened.menu));
        let model = opened.files.with_added(opened.model.clone());
        opened.tree = UiTree::check(&model, &Limits::OF_THE_ENGINE).unwrap();
        let all = opened.shows(WIDE);
        assert!(!opened.files.has_other_buttons(&opened.menu));
        let parts = opened.tree.parts().iter();
        let ring = parts
            .map(|part| &part.id)
            .find(|id| id.as_str().starts_with(TILE));
        assert!(all.placed[ring.unwrap()].rect.width > 0.0);
    }
}

/// Somebody with two made-up quests, one running and followed, one done.
fn with_quests() -> Known {
    let objective = |text: &str, is_done| wrist::Objective {
        text: text.to_owned(),
        is_done,
    };
    let quest = |key: &str, name: &str, is_bright, is_followed, objectives| wrist::Quest {
        key: key.to_owned(),
        name: name.to_owned(),
        is_bright,
        is_followed,
        objectives,
    };
    let mut known = somebody();
    known.quests = vec![
        quest(
            "1",
            "Find the bell",
            true,
            true,
            vec![
                objective("Ring the bell", false),
                objective("Leave the tower", true),
            ],
        ),
        quest("2", "Open the door", false, false, vec![]),
    ];
    known
}

#[test]
fn the_quests_and_the_objectives_of_the_one_with_the_focus_are_seen_in_both_arrangements() {
    for (hand, list, beside) in [(Hand::Right, 560.0, 40.0), (Hand::Left, 40.0, 560.0)] {
        let known = with_quests();
        let open = Opened::knowing(
            &known,
            hand,
            Section::Data,
            ("page quests", Some("quest 1")),
        );
        let all = open.shows(WIDE);
        let begins = left_of_the_slate(WIDE);
        // The quests stand in the list of the file, and the objectives of the one with the focus beside them.
        for name in ["Find the bell", "Open the door"] {
            assert!(
                (place(&all, name).left - (begins + list + 10.0)).abs() < 0.5,
                "{name}"
            );
        }
        for name in ["Ring the bell", "Leave the tower"] {
            assert!(
                (place(&all, name).left - (begins + beside + 10.0)).abs() < 0.5,
                "{name}"
            );
        }
    }
}

#[test]
fn in_our_own_face_the_objectives_stand_beside_the_quests_and_the_dark_one_is_quiet() {
    for hand in [Hand::Right, Hand::Left] {
        let known = with_quests();
        let open = Opened::knowing(
            &known,
            hand,
            Section::Data,
            ("page quests", Some("quest 1")),
        )
        .with_face(WhichFace::Ours);
        let all = open.shows(WIDE);
        let quests = &all.placed[&NodeId::from("list quests")];
        let objectives = &all.placed[&NodeId::from("list objectives 1")];
        // The objectives stand beside the list of the quests, at the same height: claim C28.
        assert!(
            objectives.rect.left > quests.rect.left,
            "{quests:?} {objectives:?}"
        );
        assert!((objectives.rect.top - quests.rect.top).abs() < 0.5);
        // One that is done is dark, and one that runs is not: claim C28. How dark a row looks is ours.
        let dark = all.dress.get(&NodeId::from("quest 2")).unwrap();
        assert!(dark.letters.is_some(), "{dark:?}");
        assert!(!all.dress.contains_key(&NodeId::from("quest 1")));
        // An objective that is done is dark as well, and an open one is not: claim C28.
        let dark = all.dress.get(&NodeId::from("goal 1")).unwrap();
        assert!(dark.letters.is_some(), "{dark:?}");
        assert!(!all.dress.contains_key(&NodeId::from("goal 0")));
    }
}
