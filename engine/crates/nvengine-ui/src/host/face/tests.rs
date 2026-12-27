// SPDX-License-Identifier: GPL-3.0-only

use crate::arrange::{Paint, Placed};
use crate::model::{UiModel, UiRequest};
use crate::parts::{column, field};
use crate::places::{Places, Rect};
use crate::renderer::{Shown, UiRenderer};
use crate::tree::UiTree;
use crate::{Device, PlayerId};

use super::*;

/// Draws nothing, and keeps what it was given: the parts of the menu on top, and of each one around it whether they are seen.
#[derive(Default)]
struct Seen {
    screen: Option<[f32; 2]>,
    draws: usize,
    is_arranged: bool,
    below: Vec<(String, bool)>,
    /// How many veils lie above each other.
    veils: usize,
}

fn name(tree: &UiTree) -> String {
    tree.parts()[0].id.to_string()
}

impl UiRenderer for Seen {
    fn screen(&self) -> Option<[f32; 2]> {
        self.screen
    }

    fn draw(&mut self, shown: Option<&Shown<'_>>, _: &Theme) {
        let shown = shown.expect("a menu is open");
        self.draws += 1;
        self.is_arranged = shown.arrangement.is_some();
        let below = shown.below.iter();
        self.below = below.map(|one| (name(&one.tree), one.has_parts)).collect();
        let below = shown.below.iter().map(|one| &one.arrangement);
        let decor = shown.arrangement.into_iter().chain(below);
        let decor = decor.flat_map(|one| &one.decor);
        let veils = decor.filter(|decor| matches!(decor.what, Drawn::Veil(_)));
        self.veils = veils.count();
    }

    fn places(&mut self) -> Option<Places> {
        None
    }
}

/// Lets every menu be seen around the next one as its name says.
#[derive(Debug)]
struct ByName;

impl Faces for ByName {
    fn arrange(&self, menu: &Asked<'_>) -> Option<Arrangement> {
        let around = match menu.menu.as_str() {
            "nothing" => Around::Nothing,
            "backdrop" => Around::Backdrop,
            "none at all" => return None,
            _ => Around::Everything,
        };
        let mut all = Arrangement {
            around,
            ..Arrangement::default()
        };
        if menu.menu.as_str().ends_with("page") {
            let veil = Drawn::Veil(Paint::dark(200));
            all.around = Around::Backdrop;
            all.decor.push(Decor::below(Rect::default(), veil));
        }
        if menu.menu.as_str() != "without its field" {
            let first = menu.tree.parts()[0].id.clone();
            all.placed.insert(first, Placed::at(Rect::default()));
        }
        Some(all)
    }
}

fn open(host: &mut UiHost, menu: &str) {
    let all = column(menu, [field("word", "Word", "")]);
    let open = UiRequest::Open(host.player(), UiModel::new(menu, all));
    host.handle(&Owner::Engine, open).unwrap();
}

fn below(menus: &[&str]) -> Vec<(String, bool)> {
    seen(menus).below
}

fn seen(menus: &[&str]) -> Seen {
    let mut host = UiHost::new(PlayerId(1));
    host.use_faces(Arc::new(ByName));
    for menu in menus {
        open(&mut host, menu);
    }
    let mut seen = Seen {
        screen: Some([1600.0, 900.0]),
        ..Seen::default()
    };
    host.show(&mut seen, &Theme::CALM);
    seen
}

#[test]
fn the_world_is_as_dark_behind_the_second_page_as_behind_the_first() {
    assert_eq!(seen(&["pause", "a page"]).veils, 1);
    let two = seen(&["pause", "a page", "another page"]);
    assert_eq!((two.veils, two.below.len()), (1, 2));
    assert_eq!(
        seen(&["pause", "a page", "another page", "question"]).veils,
        1
    );
}

#[test]
fn a_menu_says_what_is_seen_around_it_and_that_one_says_it_too() {
    let one = |name: &str, has_parts: bool| (name.to_owned(), has_parts);
    assert_eq!(below(&["first", "nothing"]), []);
    assert_eq!(below(&["first", "backdrop"]), [one("first", false)]);
    // Below the one of which only the backdrop is seen, no parts are seen either.
    assert_eq!(
        below(&["first", "backdrop", "question"]),
        [one("first", false), one("backdrop", true)]
    );
    assert_eq!(
        below(&["first", "other", "backdrop"]),
        [one("first", false), one("other", false)]
    );
    assert_eq!(
        below(&["first", "nothing", "question"]),
        [one("nothing", true)]
    );
    // One that has no places cannot be seen around another.
    assert_eq!(below(&["first", "none at all", "question"]), []);
}

#[test]
fn a_menu_that_would_hide_what_can_be_used_gets_no_places() {
    for (menu, is_arranged) in [("first", true), ("without its field", false)] {
        let mut host = UiHost::new(PlayerId(1));
        host.use_faces(Arc::new(ByName));
        open(&mut host, menu);
        let mut seen = Seen {
            screen: Some([1600.0, 900.0]),
            ..Seen::default()
        };
        host.show(&mut seen, &Theme::CALM);
        assert_eq!(seen.is_arranged, is_arranged, "{menu}");
    }
    assert_eq!(below(&["without its field", "question"]), []);
}

#[test]
fn the_menu_in_which_somebody_writes_is_around_the_keyboard() {
    let mut host = UiHost::new(PlayerId(1));
    host.use_faces(Arc::new(ByName));
    open(&mut host, "first");
    open(&mut host, "name");
    host.use_device(Device::Pad);
    host.activate();
    let mut seen = Seen {
        screen: Some([1600.0, 900.0]),
        ..Seen::default()
    };
    host.show(&mut seen, &Theme::CALM);
    let one = |name: &str| (name.to_owned(), true);
    assert_eq!(seen.below, [one("first"), one("name")]);
}

#[test]
fn another_size_of_the_screen_asks_again_and_what_has_no_screen_gets_no_places() {
    let mut host = UiHost::new(PlayerId(1));
    host.use_faces(Arc::new(ByName));
    open(&mut host, "first");
    let mut seen = Seen::default();
    host.show(&mut seen, &Theme::CALM);
    assert!(!seen.is_arranged);
    for (screen, draws) in [
        ([800.0, 600.0], 2),
        ([800.0, 600.0], 2),
        ([900.0, 600.0], 3),
    ] {
        seen.screen = Some(screen);
        host.show(&mut seen, &Theme::CALM);
        assert!(seen.is_arranged);
        assert_eq!(seen.draws, draws);
    }
}
