// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;
use std::time::Duration;

use nvengine_ui::parts::{bar, button, choice, column, field, list, slider, switch, text};
use nvengine_ui::{
    Arrangement, Branch, Decor, Drawn, ENGLISH, Keys, Limits, Picture, UiAction, UiModel, UiTree,
};

use super::*;

const SCREEN: [f32; 2] = [1600.0, 900.0];

/// The boxes of this menu with the focus on a part, and what is written.
fn drawn(menu: Branch, focus: Option<&str>, writing: Option<&str>) -> Vec<Piece> {
    scrolled(menu, focus, writing, &BTreeMap::new())
}

fn scrolled(
    menu: Branch,
    focus: Option<&str>,
    writing: Option<&str>,
    scroll: &BTreeMap<NodeId, Scroll>,
) -> Vec<Piece> {
    let tree = UiTree::check(&UiModel::new("menu", menu), &Limits::OF_THE_ENGINE).unwrap();
    let is = |id: &str| tree.parts().iter().position(|part| part.id.as_str() == id);
    let focus = focus.map(|id| is(id).unwrap());
    let (texts, keys) = (&ENGLISH, &Keys::new());
    let shown = Shown {
        of_mod: None,
        tree: &tree,
        arrangement: None,
        below: &[],
        focus,
        writing,
        scroll,
        texts,
        keys,
    };
    let pieces = pieces(&shown, &Theme::CALM, SCREEN);
    // Bevy makes them in this order, each in one that is there.
    for (at, piece) in pieces.iter().enumerate() {
        assert_eq!(piece.within.is_none(), at == 0);
        assert!(
            piece
                .within
                .is_none_or(|outer| outer < at && pieces[outer].words.is_none())
        );
    }
    pieces
}

fn texts(pieces: &[Piece]) -> Vec<&str> {
    let words = pieces.iter().filter_map(|piece| piece.words.as_ref());
    words.map(|words| words.text.as_str()).collect()
}

fn of<'a>(pieces: &'a [Piece], id: &str) -> &'a Piece {
    let spot = Some(Spot::Part(NodeId::from(id)));
    pieces.iter().find(|piece| piece.spot == spot).unwrap()
}

fn act() -> UiAction {
    UiAction::new("act")
}

#[test]
fn only_the_part_with_the_focus_has_the_line_around_it() {
    let two = || {
        column(
            "all",
            [
                button("a", "A", act()).about("The first."),
                button("b", "B", act()),
            ],
        )
    };
    let accent = colour(Theme::CALM.accent);
    for (focus, other) in [("a", "b"), ("b", "a")] {
        let pieces = drawn(two(), Some(focus), None);
        assert_eq!(of(&pieces, focus).border, accent);
        assert_eq!(of(&pieces, other).border, of(&pieces, other).ground);
        // The last line says what it is for, and is empty for one that does not say it.
        let about = if focus == "a" { "The first." } else { "" };
        assert_eq!(texts(&pieces), ["A", "B", about]);
    }
    // Without any part that says it there is no such line.
    let pieces = drawn(column("all", [button("a", "A", act())]), None, None);
    assert_eq!(texts(&pieces), ["A"]);
}

#[test]
fn the_name_of_a_mod_stands_above_its_menu() {
    let model = UiModel::new("menu", text("title", Look::Title, "Settings"));
    let shown = Shown {
        of_mod: Some("bells"),
        tree: &UiTree::check(&model, &Limits::OF_A_MOD).unwrap(),
        arrangement: None,
        below: &[],
        focus: None,
        writing: None,
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
        keys: &Keys::new(),
    };
    let pieces = pieces(&shown, &Theme::CALM, SCREEN);
    assert_eq!(texts(&pieces), ["Mod: bells", "Settings"]);
}

#[test]
fn what_stands_beside_the_others_is_left_out_when_everything_is_below_each_other() {
    let here = column("here", [text("place", Look::Plain, "Saltwell")]);
    let menu = column("all", [button("a", "A", act()), here.beside()]);
    assert_eq!(texts(&drawn(menu, None, None)), ["A"]);
}

#[test]
fn a_value_is_seen_in_its_part() {
    let options = ["Thin", "Thick"].map(str::to_owned);
    let menu = column(
        "all",
        [
            switch("on", "On", true),
            slider("far", "Far", 25, [0, 100, 5]),
            choice("mist", "Mist", &options, "Thick"),
            field("who", "Who", ""),
            bar("rope", "Rope", 3, 4),
        ],
    );
    let pieces = drawn(menu, None, None);
    let shown = [
        "On", "On", "Far", "25", "Mist", "\u{2039}", "Thick", "\u{203a}", "Who", "empty", "Rope",
        "3 / 4",
    ];
    assert_eq!(texts(&pieces), shown);
    let line = Some(Spot::Line("far".into()));
    let line = pieces.iter().position(|piece| piece.spot == line).unwrap();
    let full: Vec<_> = pieces
        .iter()
        .filter(|piece| piece.within == Some(line))
        .collect();
    assert_eq!(full[1].node.width, percent(25));
    assert_eq!(full[2].node.left, percent(25));
}

#[test]
fn what_is_written_is_seen_with_the_place_of_the_next_letter() {
    let one = || column("all", [field("who", "Who", "Ada")]);
    assert_eq!(texts(&drawn(one(), Some("who"), None)), ["Who", "Ada"]);
    assert_eq!(
        texts(&drawn(one(), Some("who"), Some("Be"))),
        ["Who", "Be|"]
    );
}

#[test]
fn a_part_that_is_not_known_shows_its_text_and_what_is_in_it() {
    let dial = Branch::new("dial", "dial", "A dial").holds([button("in", "In it", act())]);
    let pieces = drawn(column("all", [dial.clone()]), None, None);
    assert_eq!(texts(&pieces), ["A dial", "In it"]);
    assert!(of(&pieces, "dial").words.is_none());
    // With an action it is a button, and only that is what the mouse presses.
    let pieces = drawn(column("all", [dial.does(act())]), Some("dial"), None);
    assert_eq!(of(&pieces, "dial").border, colour(Theme::CALM.accent));
}

#[test]
fn a_long_list_has_a_mark_that_says_where_one_is() {
    let menu = || column("all", [list("list", [text("a", Look::Plain, "A")])]);
    let count = drawn(menu(), None, None).len();
    let scroll = |down| {
        let scroll = Scroll {
            down,
            view: 100.0,
            all: 400.0,
        };
        let pieces = scrolled(
            menu(),
            None,
            None,
            &BTreeMap::from([("list".into(), scroll)]),
        );
        assert_eq!(pieces.len(), count + 1);
        assert!((of(&pieces, "list").down - down).abs() < f32::EPSILON);
        let mark = pieces.last().unwrap();
        assert_eq!(mark.node.height, px(25));
        mark.node.top
    };
    // A list that fits is not long, however its parts fall on whole pixels.
    let scroll_of = |all| {
        let fits = Scroll {
            down: 0.0,
            view: 100.0,
            all,
        };
        BTreeMap::from([("list".into(), fits)])
    };
    let pieces = scrolled(menu(), None, None, &scroll_of(103.0));
    assert_eq!(pieces.len(), count);
    // At the end of the list the mark ends with it: 300 down, and 75 of the 100 that are seen.
    assert_eq!([scroll(0.0), scroll(300.0)], [px(0), px(375)]);
}

#[test]
fn a_line_is_full_by_the_part_of_the_way() {
    let parts = [
        [0, 0, 10],
        [5, 0, 10],
        [10, 0, 10],
        [-5, -10, 0],
        [12, 0, 10],
    ];
    let parts = parts.map(|[value, least, most]| part_of(value, least, most));
    assert_eq!(parts, [0.0, 0.5, 1.0, 0.5, 1.0]);
    // The ends of what a number can be.
    assert!((part_of(0, i64::MIN, i64::MAX) - 0.5).abs() < 0.01);
}

#[test]
fn pictures_that_take_turns_share_a_number_only_with_those_of_their_place() {
    let picture = || Picture::free("one");
    let turns = |many: usize| {
        let all = (0..many).map(|_| picture()).collect();
        let second = Duration::from_secs(1);
        Decor::below(
            nvengine_ui::Rect::default(),
            Drawn::Turns(all, second, second),
        )
    };
    let arrangement = Arrangement {
        units: SCREEN,
        decor: vec![turns(3), turns(2)],
        ..Arrangement::default()
    };
    let model = UiModel::new("menu", text("title", Look::Title, "Settings"));
    let shown = Shown {
        of_mod: None,
        tree: &UiTree::check(&model, &Limits::OF_THE_ENGINE).unwrap(),
        arrangement: Some(&arrangement),
        below: &[],
        focus: None,
        writing: None,
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
        keys: &Keys::new(),
    };
    let pieces = pieces(&shown, &Theme::CALM, SCREEN);
    let turns = pieces.iter().filter_map(|piece| piece.shows.as_ref()?.turn);
    let turns: Vec<_> = turns.collect();
    let numbers: Vec<_> = turns.iter().map(|turn| turn.number).collect();
    assert_eq!(numbers, [0, 1, 2, 0, 1]);
    let places: Vec<_> = turns.iter().map(|turn| turn.place).collect();
    assert_eq!(places[..3], [places[0]; 3]);
    assert_eq!(places[3..], [places[3]; 2]);
    assert_ne!(places[0], places[3]);
}

#[test]
fn dim_letters_of_the_game_are_as_strong_as_where_the_numbers_are_mixed() {
    let solid = |number: u8, solid: u8| {
        let Colour(mixed) = placed::as_the_game_mixes(Colour([number, number, number, solid]));
        assert_eq!(mixed[..3], [number; 3]);
        mixed[3]
    };
    // Dark ones need more of themselves here, and light ones less.
    assert!(solid(0, 128) > 180 && solid(255, 128) < 128);
    for number in [0, 100, 255] {
        assert_eq!((solid(number, 0), solid(number, 255)), (0, 255));
    }
}
