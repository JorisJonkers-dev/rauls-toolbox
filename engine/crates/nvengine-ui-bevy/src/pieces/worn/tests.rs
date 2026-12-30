// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;
use std::sync::Arc;

use nvdata_testkit::font::FontMaker;
use nvengine_ui::parts::{Look, button, choice, list, page, slider, switch, tabs, text};
use nvengine_ui::tiles::GameFonts;
use nvengine_ui::{
    Arrangement, Branch, Cut, DisplayColour, ENGLISH, GameLook, Keys, Letters, Limits, Numbers,
    Outfit, Paint, Placed, Rect, Shown, Source, Theme, Tint, UiAction, UiModel, UiTree,
};

use super::*;
use crate::letters::tests::font;
use crate::pieces::{Piece, Words, pieces};

const SCREEN: [f32; 2] = [1600.0, 900.0];

fn of_the_game(name: &str) -> Picture {
    Picture {
        from: Source::Game(name.into()),
        ..Picture::free("")
    }
}

/// What a game would have: each picture is another file, so a test knows them again.
fn outfit(has_pictures: bool) -> Outfit {
    let picture = |name: &str, size: [f32; 2]| Worn {
        picture: of_the_game(name),
        size,
    };
    let numbers = Numbers {
        title: 1,
        names: 1,
        text: 1,
        filled: 2,
    };
    let notch = Worn {
        picture: Picture {
            cut: Cut::Repeat,
            ..of_the_game("notch")
        },
        size: [8.0, 32.0],
    };
    let arrows = ["before", "next"].map(|name| has_pictures.then(|| picture(name, [30.0, 60.0])));
    Outfit {
        numbers,
        fonts: GameFonts::default(),
        notch: has_pictures.then_some(notch),
        arrows,
        line: has_pictures.then(|| of_the_game("line")),
    }
}

fn theme() -> Theme {
    GameLook::NewVegas.theme(DisplayColour::OfTheLook, false)
}

/// The boxes of a list with these parts, in this outfit and with the focus on one of them.
fn drawn_with(parts: Vec<Branch>, focus: Option<&str>, outfit: Outfit) -> Vec<Piece> {
    drawn_in(list("rows", parts), focus, outfit, 1000.0)
}

/// The boxes of a part whose place is so wide.
fn drawn_in(part: Branch, focus: Option<&str>, outfit: Outfit, width: f32) -> Vec<Piece> {
    drawn_so_large(part, focus, outfit, width, 24.0)
}

/// The same with letters of this size.
fn drawn_so_large(
    part: Branch,
    focus: Option<&str>,
    outfit: Outfit,
    width: f32,
    size: f32,
) -> Vec<Piece> {
    let model = UiModel::new("menu", part);
    let tree = UiTree::check(&model, &Limits::OF_THE_ENGINE).unwrap();
    let rect = Rect {
        left: 100.0,
        top: 200.0,
        width,
        height: 600.0,
    };
    let letters = Letters {
        lines: 0,
        font: Font::Strong,
        size,
        paint: Paint::new(Tint::FirstScreen, 94),
        set: Side::Start,
    };
    let arrangement = Arrangement {
        units: SCREEN,
        placed: BTreeMap::from([(model.nodes[0].id.clone(), Placed::at(rect).with(letters))]),
        outfit: Some(Arc::new(outfit)),
        ..Arrangement::default()
    };
    let is = |id: &str| tree.parts().iter().position(|part| part.id.as_str() == id);
    let shown = Shown {
        of_mod: None,
        tree: &tree,
        arrangement: Some(&arrangement),
        below: &[],
        focus: focus.map(|id| is(id).unwrap()),
        writing: None,
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
        keys: &Keys::new(),
    };
    pieces(&shown, &theme(), SCREEN)
}

fn act() -> UiAction {
    UiAction::new("act")
}

/// The boxes that show this file.
fn showing<'a>(pieces: &'a [Piece], name: &str) -> Vec<&'a Piece> {
    let wanted = What::File(of_the_game(name).from);
    let all = pieces.iter();
    let is = |piece: &&Piece| {
        piece
            .shows
            .as_ref()
            .is_some_and(|shows| shows.what == wanted)
    };
    all.filter(is).collect()
}

fn width(piece: &Piece) -> f32 {
    match piece.node.width {
        Val::Px(width) => width,
        other => panic!("{other:?} is no width"),
    }
}

#[test]
fn a_bar_is_full_by_whole_notches() {
    for (value, full) in [(0, 0.0), (1, 1.0), (40, 10.0), (99, 25.0), (100, 25.0)] {
        let parts = vec![slider("loud", "Loud", value, [0, 100, 1]).does(act())];
        let all = drawn_with(parts, None, outfit(true));
        let bars = showing(&all, "notch");
        let long = width(bars[0]);
        let one = long / f32::from(NOTCHES);
        let seen = bars.get(1).map_or(0.0, |bar| width(bar) / one);
        assert!((seen - full).abs() < 0.01, "{value}: {seen}");
        // Each notch is as wide as the new bar needs it, and the empty ones are dimmer.
        for bar in &bars {
            let shows = bar.shows.as_ref().unwrap();
            assert!((shows.unit * 8.0 - one).abs() < 0.01);
        }
        assert_eq!(bars.len(), if full > 0.0 { 2 } else { 1 });
    }
}

#[test]
fn a_value_has_arrows_only_where_there_is_one_to_go_to() {
    let tones = ["low", "middle", "high"].map(ToOwned::to_owned);
    for (tone, before, next) in [("low", 0, 1), ("middle", 1, 1), ("high", 1, 0)] {
        let value = match tone {
            "low" => 0,
            "middle" => 50,
            _ => 100,
        };
        let line = || slider("loud", "Loud", value, [0, 100, 5]).does(act());
        let focused = drawn_with(vec![line()], Some("loud"), outfit(true));
        let count = |all: &[Piece]| ["before", "next"].map(|name| showing(all, name).len());
        assert_eq!(count(&focused), [before, next]);
        // Without the focus a bar has none.
        assert_eq!(count(&drawn_with(vec![line()], None, outfit(true))), [0, 0]);
        // A choice has both, and the one that leads nowhere is dimmer.
        let choice = choice("tone", "Tone", &tones, tone).does(act());
        let all = drawn_with(vec![choice], Some("tone"), outfit(true));
        assert_eq!(count(&all), [1, 1]);
        let tint = |name: &str| showing(&all, name)[0].shows.as_ref().unwrap().tint;
        assert_eq!(tint("before") == tint("next"), before == next);
        // It keeps the shape of the picture of the game.
        let size = showing(&all, "next")[0].shows.as_ref().unwrap().size;
        assert!((size[1] / size[0] - 2.0).abs() < 0.01 && size[1] <= ARROW);
    }
}

#[test]
fn the_row_with_the_focus_has_the_lines_of_the_game_around_it() {
    let parts = || vec![button("a", "A", act()), button("b", "B", act())];
    let lines = |all: &[Piece]| {
        let lines = showing(all, "line").into_iter();
        let around: Vec<_> = lines.map(|line| line.within.unwrap()).collect();
        around
    };
    let all = drawn_with(parts(), Some("b"), outfit(true));
    let around = lines(&all);
    assert_eq!(around.len(), 4);
    assert!(around.iter().all(|row| *row == around[0]));
    assert_eq!(all[around[0]].spot, Some(Spot::Part("b".into())));
    assert_eq!(all[around[0]].node.border, UiRect::all(px(FRAME)));
    let without_the_focus = drawn_with(parts(), None, outfit(true));
    assert_eq!(lines(&without_the_focus).len(), 0);
}

#[test]
fn what_the_files_lack_is_drawn_in_the_same_places() {
    let parts = || {
        vec![
            slider("loud", "Loud", 40, [0, 100, 5]).does(act()),
            switch("ring", "Ring", true).does(act()),
        ]
    };
    let [with, without] = [true, false].map(|has| drawn_with(parts(), Some("loud"), outfit(has)));
    let of = |all: &[Piece], id: &str| {
        let spot = Some(Spot::Part(id.into()));
        all.iter()
            .find(|piece| piece.spot == spot)
            .unwrap()
            .node
            .clone()
    };
    for id in ["loud", "ring"] {
        assert_eq!(of(&with, id), of(&without, id));
    }
    assert!(without.iter().all(|piece| piece.shows.is_none()));
    // As many notches as with the picture, and those that are full once more.
    let notch = 0.7 * width(showing(&with, "notch")[0]) / f32::from(NOTCHES);
    let is_notch =
        |piece: &&Piece| matches!(piece.node.width, Val::Px(wide) if (wide - notch).abs() < 0.01);
    assert_eq!(without.iter().filter(is_notch).count(), 25 + 10);
    let words = without.iter().filter_map(|piece| piece.words.as_ref());
    let arrows = words.filter(|words| ["\u{25b6}", "\u{25c0}"].contains(&words.text.as_str()));
    assert_eq!(arrows.count(), 2);
}

#[test]
fn a_switch_says_its_word_and_is_full_on_its_side() {
    for (on, word, side) in [
        (true, ENGLISH.on, JustifyContent::End),
        (false, ENGLISH.off, JustifyContent::Start),
    ] {
        let parts = vec![switch("ring", "Ring", on).does(act())];
        let all = drawn_with(parts, None, outfit(true));
        let words = all.iter().filter_map(|piece| piece.words.as_ref());
        assert!(
            words
                .map(|words| words.text.as_str())
                .any(|text| text == word)
        );
        let hole = showing(&all, "line")[0].within.unwrap();
        assert_eq!(all[hole].node.justify_content, side);
    }
}

#[test]
fn a_value_is_brighter_than_its_name_and_what_cannot_be_used_has_no_glow() {
    let line = |id: &str| slider(id, id, 40, [0, 100, 5]).does(act());
    let parts = vec![
        line("loud"),
        line("quiet").locked("Not yet"),
        line("chosen"),
    ];
    let all = drawn_with(parts, Some("chosen"), outfit(true));
    let words: Vec<_> = all
        .iter()
        .filter_map(|piece| piece.words.as_ref())
        .collect();
    let of = |text: &str| words.iter().find(|words| words.text == text).unwrap();
    let light = |words: &Words| words.colour.to_linear().green;
    let values: Vec<_> = words.iter().filter(|words| words.text == "40").collect();
    assert!(light(values[0]) > light(of("loud")));
    assert_eq!(of("loud").font, Font::Game(1));
    assert_eq!(of("quiet").font, Font::Game(2));
    // On the row with the focus both are as bright as they can be.
    assert!(light(of("chosen")) > light(values[0]));
    let last = values.last().unwrap();
    assert!((light(last) - light(of("chosen"))).abs() < 0.001);
}

#[test]
fn letters_that_are_darker_in_their_file_are_seen_as_bright_as_the_others() {
    let wanted = Color::srgb(0.9, 0.6, 0.2);
    let light = Color::srgb(WITHOUT_A_GLOW, WITHOUT_A_GLOW, WITHOUT_A_GLOW).to_linear();
    let paint = made_up_for(wanted, WITHOUT_A_GLOW).to_linear();
    let wanted = wanted.to_linear();
    assert!((paint.red * light.red - wanted.red).abs() < 0.001);
    assert!((paint.blue * light.blue - wanted.blue).abs() < 0.001);
}

#[test]
fn only_a_title_is_in_large_letters_where_the_names_have_the_same_font() {
    let title = |size: f32| {
        let outfit = outfit(true);
        assert_eq!(outfit.numbers.title, outfit.numbers.names);
        let parts = list("rows", vec![button("name", "Settings", act())]);
        let of = |all: &[Piece]| {
            let mut words = all.iter().filter_map(|piece| piece.words.as_ref());
            words.next().unwrap().text.clone()
        };
        of(&drawn_so_large(parts, None, outfit, 1000.0, size))
    };
    assert_eq!(title(24.0), "Settings");
    assert_eq!(title(80.0), "SETTINGS");
}

#[test]
fn a_heading_is_as_high_as_a_row_and_begins_where_the_names_do() {
    let heading = text("more", Look::Heading, "More options");
    let all = drawn_with(vec![button("a", "A", act()), heading], None, outfit(true));
    let is_heading = |piece: &Piece| {
        piece
            .words
            .as_ref()
            .is_some_and(|words| words.text == "More options")
    };
    let words = all.iter().find(|piece| is_heading(piece)).unwrap();
    let row = &all[words.within.unwrap()].node;
    let (Val::Px(above), Val::Px(below)) = (row.margin.top, row.margin.bottom) else {
        panic!("{:?}", row.margin);
    };
    let theme = outfit(true).dress(&theme());
    assert!((above + theme.heading + below - theme.row).abs() < 0.01);
    assert!(above > 0.4 * theme.row);
    assert_eq!(row.margin.left, px(INSIDE));
    // The line after it is one of the game.
    assert_eq!(showing(&all, "line").len(), 1);
}

#[test]
fn on_a_narrow_screen_the_names_of_the_pages_come_closer_to_each_other() {
    let names = [
        "Gameplay",
        "Display",
        "Audio",
        "Interface",
        "Controls",
        "Advanced",
    ];
    let page = |name: &&str| page(name, name, [button(&format!("in {name}"), "Go", act())]);
    let seen = |wide: f32| {
        let pages = tabs("pages", names.iter().map(page));
        let all = drawn_in(pages, None, outfit(true), wide);
        let words = all.iter().filter_map(|piece| piece.words.as_ref());
        let is_name = |words: &&Words| names.contains(&words.text.as_str());
        words.filter(is_name).count()
    };
    let text: f32 = names
        .iter()
        .map(|name| measure::width(Font::Game(1), 24.0, name))
        .sum();
    // With this much on both sides of each name, and what is between two of them.
    let wide = |inside: f32| text + 6.0 * (drawn(6.0) + 2.0 * drawn(inside));
    assert_eq!([26.5, 18.0, 10.5].map(|inside| seen(wide(inside))), [6; 3]);
    assert!(seen(wide(8.0)) < 6);
}

#[test]
fn a_text_that_is_too_long_ends_with_dots_in_the_letters_of_the_game() {
    let font = font(&FontMaker::new("made_up"));
    let measured = Measured {
        font: &font,
        unit: 2.0,
    };
    let text = "all the bells ring at the same time, and nobody hears one of them";
    let whole = measured.width(text);
    assert_eq!(measured.cut(text, whole + 1.0, 1), text);
    assert_eq!(measured.cut(text, 90.0, 0), text);
    assert_eq!(measured.cut(text, f32::INFINITY, 1), text);
    for lines in 1..4_u16 {
        let room = 0.2 * whole;
        let cut = measured.cut(text, room, lines);
        assert!(
            cut.ends_with(DOTS) && !cut.ends_with(&format!(" {DOTS}")),
            "{cut}"
        );
        assert!(text.starts_with(cut.trim_end_matches('.')));
        assert!(measured.width(&cut) <= f32::from(lines) * room, "{cut}");
    }
    // Where not even the dots have room there are only those.
    assert_eq!(measured.cut(text, 1.0, 1), DOTS);
}
