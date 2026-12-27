// SPDX-License-Identifier: GPL-3.0-only

//! Whether everybody can read the modern menus of the engine, on screens of all shapes and over the brightest picture.

use std::collections::BTreeMap;
use std::time::Duration;

use super::*;
use crate::Font;
use crate::arrange::{Picture, Source};
use crate::model::{NodeId, Owner, UiAction, UiModel};
use crate::moment::{Moon, When};
use crate::outfit::{Numbers, Outfit};
use crate::parts::Kind;
use crate::screens::loading::hints::{HINTS, actions};
use crate::screens::loading::spinner::Spinner;
use crate::screens::loading::{self, Loading};
use crate::screens::pause::{self, Company, Here, May, Pause, Quest, Saved};
use crate::screens::settings::{self, Setting};
use crate::screens::start::{self, LastSave, SavedAt, Start};
use crate::stand_in::StandIns;
use crate::texts::ENGLISH;
use crate::tiles::GameFonts;
use crate::tree::{Limits, UiTree};
use crate::{DisplayColour, Faces as _, Game, GameLook, Keys};

/// 1280x720 and 1920x1080 are both the first one, then 21:9 and 4:3, and the three with letters of twice the size.
const SCREENS: [[f32; 2]; 6] = [
    [1600.0, 900.0],
    [2100.0, 900.0],
    [1200.0, 900.0],
    [800.0, 450.0],
    [1050.0, 450.0],
    [600.0, 450.0],
];
const LOOKS: [GameLook; 2] = [GameLook::NewVegas, GameLook::Fallout3];
/// What everybody can read has at least this contrast: WCAG 2.2, success criterion 1.4.3.
const READABLE: f64 = 4.5;

fn moon() -> Moon {
    Moon {
        lit: 38,
        grows: true,
    }
}

fn when() -> When {
    When {
        year: 2281,
        month: 10,
        day: 19,
        weekday: Some(3),
        hour: 9,
        minute: 30,
    }
}

fn first_screen(name: &str) -> UiModel {
    let save = LastSave {
        name: "Ada".to_owned(),
        picture: Some("last save".to_owned()),
        place: "Saltwell, the square".to_owned(),
        when: Some(when()),
        moon: Some(moon()),
        level: Some(7),
        played: Some(Duration::from_mins(862)),
        saved: Some(SavedAt {
            days_ago: 1,
            clock: [8, 51],
        }),
    };
    let start = Start {
        name,
        line: "A story of three towns and one well",
        saves: Some(12),
        last_save: Some(&save),
        mods: Some(128),
        ..Start::default()
    };
    start::menu(&ENGLISH, &start)
}

fn pause_with(goals: usize) -> UiModel {
    let goal = |at: usize| (format!("Goal {at}"), at < 2);
    let here = Here {
        place: Some("Saltwell, the square".to_owned()),
        when: Some(when()),
        moon: Some(moon()),
        weather: Some("clear".to_owned()),
        quest: Some(Quest {
            name: "The silent bell".to_owned(),
            goals: (0..goals).map(goal).collect(),
        }),
        health: Some([186, 220]),
        action_points: Some([71, 85]),
        level: Some((7, [1_340, 2_050])),
    };
    let pause = Pause {
        company: Company::Host,
        can: pause::Can {
            together: May::Yes,
            ..pause::Can::default()
        },
        saves: Some(12),
        players: Some(2),
        saved: Saved::Until(Duration::from_mins(4)),
        here: &here,
    };
    pause::menu(&ENGLISH, &pause)
}

fn settings_menu() -> UiModel {
    let reset = |_: &str| UiAction::new("reset");
    let actions = (reset, UiAction::new("back"));
    let part = crate::parts::switch("ui.bell", "Bell", true)
        .does(UiAction::new("set"))
        .changed();
    let setting = Setting {
        name: "game.needs".to_owned(),
        parts: vec![part],
    };
    settings::menu(&ENGLISH, Game::NewVegas, vec![setting], actions)
}

/// One of the longest texts that a loading screen from the files of the player has: about 250 letters.
fn loading_with_a_long_text() -> UiModel {
    let loading = Loading {
        place: "The river".to_owned(),
        tip: "The old bridges carry more than they seem to. ".repeat(5),
        when: Some(when()),
        spinner: Some(Spinner::Wheel),
        ..Loading::default()
    };
    loading::menu(&ENGLISH, &loading)
}

fn loading_of(place: &str) -> UiModel {
    let loading = Loading {
        place: place.to_owned(),
        tip: "The old bridges carry more than they seem to. Walk at the side, where the steel is."
            .to_owned(),
        when: Some(when()),
        moon: Some(moon()),
        has_next: true,
        picture: None,
        letters: None,
        spinner: Some(Spinner::Wheel),
        share: 0.64,
    };
    loading::menu(&ENGLISH, &loading)
}

/// Every whole page, with names of all lengths.
fn pages() -> Vec<UiModel> {
    let long = "The long way down from the bells of Saltwell to the dry sea";
    vec![
        first_screen("Nine Bells"),
        first_screen(long),
        first_screen(&"Nine".repeat(15)),
        start::menu(&ENGLISH, &Start::default()),
        pause_with(3),
        pause_with(40),
        pause::menu(&ENGLISH, &Pause::default()),
        settings_menu(),
        settings::question(
            &ENGLISH,
            [UiAction::new("stay"), UiAction::new("reset")],
            Duration::ZERO,
        ),
        loading_of("The river"),
        loading_with_a_long_text(),
        loading_of(long),
        loading_of(""),
    ]
}

fn keys() -> Keys {
    let key = |name: &str| name.to_owned();
    Keys {
        confirm: key("\u{21b5}"),
        back: key("Esc"),
        up: key("\u{2191}"),
        down: key("\u{2193}"),
        left: key("\u{2190}"),
        right: key("\u{2192}"),
        previous: key("PgUp"),
        next: key("PgDn"),
        put_back: key("R"),
        preview: key("F"),
        apply: key("E"),
        pad: false,
    }
}

/// The menu at its places, with the focus on this part.
fn arranged(
    menu: &UiModel,
    theme: &Theme,
    screen: [f32; 2],
    focus: Option<&str>,
) -> (UiTree, Arrangement) {
    let tree = UiTree::check(menu, &Limits::OF_THE_ENGINE).unwrap();
    let focus = focus.map(|id| tree.find(&id.into()).unwrap());
    let arrangement = StandIns::default().arrange(&Asked {
        owner: &Owner::Engine,
        menu: &menu.id,
        tree: &tree,
        theme,
        screen,
        focus,
        writing: None,
        keys: &keys(),
        scroll: &BTreeMap::new(),
        texts: &ENGLISH,
    });
    let arrangement = arrangement.unwrap();
    let lacks: Vec<_> = arrangement.lacks(&tree).collect();
    assert!(lacks.is_empty(), "{:?} on {screen:?}: {lacks:?}", menu.id);
    (tree, arrangement)
}

fn everywhere(mut look: impl FnMut(&UiModel, &Theme, [f32; 2])) {
    for game in LOOKS {
        let theme = game.theme(DisplayColour::OfTheLook, false);
        for screen in SCREENS {
            for menu in pages() {
                look(&menu, &theme, screen);
            }
        }
    }
}

fn is_in(outer: Rect, inner: Rect) -> bool {
    inner.left >= outer.left - 0.01
        && inner.top >= outer.top - 0.01
        && inner.right() <= outer.right() + 0.01
        && inner.bottom() <= outer.bottom() + 0.01
}

fn meet(one: Rect, other: Rect) -> bool {
    one.left < other.right() - 0.01
        && other.left < one.right() - 0.01
        && one.top < other.bottom() - 0.01
        && other.top < one.bottom() - 0.01
}

/// The name of what is there and its place: the parts, the sentence about one, and the keys.
fn seen(tree: &UiTree, all: &Arrangement) -> Vec<(String, Rect)> {
    let placed = all.placed.iter();
    // Of all pages, one is there.
    let placed = placed.filter(|(id, _)| tree.is_shown(tree.find(id).unwrap()));
    let parts = placed.map(|(id, placed)| (id.to_string(), placed.rect));
    let about = all.about.iter().map(|about| ("about".into(), about.rect));
    let hints = all.decor.iter().filter_map(|decor| match &decor.what {
        // No key is wide, so they are over long before the place of the text on the right begins.
        Drawn::Hints(..) => Some((
            "keys".to_owned(),
            Rect {
                width: decor.rect.width.min(px(500.0)).min(0.5 * all.units[0]),
                ..decor.rect
            },
        )),
        Drawn::Words(text, _) => Some((text.clone(), decor.rect)),
        Drawn::Spinner(..) => Some(("what turns".to_owned(), decor.rect)),
        _ => None,
    });
    parts.chain(about).chain(hints).collect()
}

#[test]
fn everything_is_on_the_screen_and_nothing_is_on_top_of_something_else() {
    everywhere(|menu, theme, screen| {
        let (tree, all) = arranged(menu, theme, screen, None);
        let whole = Rect {
            left: 0.0,
            top: 0.0,
            width: screen[0],
            height: screen[1],
        };
        let seen = seen(&tree, &all);
        for (at, (id, rect)) in seen.iter().enumerate() {
            let here = format!("{id} of {:?} on {screen:?}: {rect:?}", menu.id);
            assert!(is_in(whole, *rect), "{here}");
            for (other, place) in &seen[at + 1..] {
                // The keys say it already, so that is where the part is.
                if [id, other]
                    .iter()
                    .any(|one| ["back", "next"].contains(&one.as_str()))
                {
                    continue;
                }
                assert!(!meet(*rect, *place), "{here} and {other}: {place:?}");
            }
        }
        // A box has all of what is in it, or nothing.
        let boxes = all.decor.iter().filter_map(|decor| match decor.what {
            Drawn::Panel(_) => Some(decor.rect),
            _ => None,
        });
        for panel in boxes.chain(all.about_box.iter().map(|about| about.rect)) {
            assert!(
                is_in(whole, panel),
                "{:?} on {screen:?}: {panel:?}",
                menu.id
            );
            for (id, rect) in &seen {
                let here = format!("{id} of {:?} on {screen:?}: {rect:?}", menu.id);
                assert!(
                    !meet(panel, *rect) || is_in(panel, *rect),
                    "{here}: {panel:?}"
                );
            }
        }
    });
}

#[test]
fn whoever_made_a_picture_and_wants_to_be_named_is_named_beside_it() {
    let named = |look: GameLook| {
        let theme = look.theme(DisplayColour::OfTheLook, false);
        let (_, all) = arranged(&loading_of("The river"), &theme, SCREENS[0], None);
        let words = all.decor.into_iter().filter_map(|decor| match decor.what {
            Drawn::Words(text, _) => Some(text),
            _ => None,
        });
        words.collect::<Vec<_>>()
    };
    let bridge = named(GameLook::Fallout3);
    assert_eq!(bridge.len(), 1);
    assert!(bridge[0].contains("CC BY 4.0"), "{bridge:?}");
    assert_eq!(named(GameLook::NewVegas), Vec::<String>::new());
}

#[test]
fn no_hint_is_longer_than_two_lines_on_any_screen() {
    everywhere(|menu, theme, screen| {
        if menu.id != loading::id() {
            return;
        }
        let (_, all) = arranged(menu, theme, screen, None);
        let wide = all.placed[&NodeId::from("tip")].rect.width / px(1.0);
        for hint in HINTS {
            let mut text = hint.text.to_owned();
            for action in actions(hint.text) {
                text = text.replace(&format!("{{{action}}}"), "Numpad subtract");
            }
            assert!(
                loading::lines(theme, &text, wide) <= 2,
                "{text}: {wide} on {screen:?}"
            );
        }
    });
}

/// How wide the letters of a game are, as a part of the size that this project says for them: those of names in large letters, and
/// all others `[observed]`, in pictures of its menus that this engine drew.
const OF_A_GAME: [f32; 2] = [0.59, 0.645];

#[test]
fn the_loading_screen_has_room_for_the_wider_letters_of_a_game() {
    let wide = |text: &str, letter: f32, size: f32, theme: &Theme| {
        letter * size / theme.letter * f32::from(u16::try_from(text.chars().count()).unwrap())
    };
    let numbers = Numbers {
        title: 2,
        names: 1,
        text: 1,
        filled: 1,
    };
    let outfit = Outfit {
        numbers,
        fonts: GameFonts::default(),
        notch: None,
        arrows: [None, None],
        line: None,
    };
    for look in LOOKS {
        let theme = outfit.dress(&look.theme(DisplayColour::OfTheLook, false));
        let menus = pages().into_iter().filter(|menu| menu.id == loading::id());
        for (menu, screen) in menus.flat_map(|menu| SCREENS.map(|screen| (menu.clone(), screen))) {
            let (tree, all) = arranged(&menu, &theme, screen, None);
            let text_of = |id: &str| tree.parts()[tree.find(&id.into()).unwrap()].kind.text();
            let [title, tip] = ["title", "tip"].map(|id| &all.placed[&NodeId::from(id)]);
            let here = format!("{:?} on {screen:?}", text_of("title"));
            let letters = title.letters.unwrap();
            let longest = text_of("title")
                .split(' ')
                .map(|word| wide(word, OF_A_GAME[0], letters.size, &theme));
            let is_least = letters.size <= px(40.0 * theme.letter) + 0.01;
            assert!(
                is_least || longest.fold(0.0, f32::max) <= title.rect.width,
                "{here}"
            );
            assert!(title.rect.bottom() <= tip.rect.top + 0.01, "{here}");
            let Some(day) = all.placed.get(&NodeId::from("day")) else {
                continue;
            };
            let begins = day.rect.right()
                - wide(
                    text_of("day"),
                    OF_A_GAME[1],
                    day.letters.unwrap().size,
                    &theme,
                );
            let moon = all
                .decor
                .iter()
                .find(|decor| matches!(decor.what, Drawn::Moon(_)));
            assert!(day.rect.left <= begins + 0.01, "{here}");
            assert!(moon.is_none_or(|moon| moon.rect.right() < begins), "{here}");
        }
    }
}

/// How high a line is, as a part of its letters.
fn line_of(font: Font) -> f32 {
    if font == Font::Heading { 0.95 } else { 1.38 }
}

#[test]
fn every_text_has_room_for_its_lines_and_every_list_for_some_entries() {
    everywhere(|menu, theme, screen| {
        let (tree, all) = arranged(menu, theme, screen, None);
        for part in tree.parts() {
            let Some(placed) = all.placed.get(&part.id) else {
                continue;
            };
            let here = format!("{} of {:?} on {screen:?}", part.id, menu.id);
            match (&part.kind, placed.letters) {
                (Kind::Text { .. }, Some(letters)) => {
                    let needs = f32::from(letters.lines) * line_of(letters.font) * letters.size;
                    assert!(placed.rect.height >= needs - 0.01, "{here}: {needs}");
                    assert!(placed.rect.width >= 60.0, "{here}");
                }
                (Kind::List { .. }, _) => {
                    let height = placed.rect.height;
                    assert!(height >= px(3.0 * ROW) - 0.01, "{here}: {height}");
                }
                _ => {}
            }
        }
    });
}

/// How bright a colour is, as light and not as the eye sees it.
fn light(part: u8) -> f64 {
    let part = f64::from(part) / 255.0;
    if part <= 0.040_45 {
        part / 12.92
    } else {
        ((part + 0.055) / 1.055).powf(2.4)
    }
}

/// What draws mixes light.
fn over(below: [f64; 3], paint: Colour) -> [f64; 3] {
    let [red, green, blue, solid] = paint.0;
    let solid = f64::from(solid) / 255.0;
    let paint = [red, green, blue].map(light);
    [0, 1, 2].map(|at| solid.mul_add(paint[at], (1.0 - solid) * below[at]))
}

fn luminance([red, green, blue]: [f64; 3]) -> f64 {
    0.2126_f64.mul_add(red, 0.7152_f64.mul_add(green, 0.0722 * blue))
}

fn contrast(letters: Colour, behind: [f64; 3]) -> f64 {
    let one = luminance(over(behind, letters)) + 0.05;
    let other = luminance(behind) + 0.05;
    if one > other {
        one / other
    } else {
        other / one
    }
}

/// What is behind a place when the world and every picture are as bright as they can be.
fn behind(all: &Arrangement, theme: &Theme, [x, y]: [f32; 2]) -> [f64; 3] {
    let brightest = |picture: &Picture| {
        let tones = theme.tones.filter(|_| picture.toned);
        tones.map_or([1.0; 3], |tones| over([0.0; 3], tones[tones.len() - 1]))
    };
    let is_here = |rect: Rect| {
        (rect.left..=rect.right()).contains(&x) && (rect.top..=rect.bottom()).contains(&y)
    };
    let mut light = [1.0; 3];
    let mut decor: Vec<_> = all.decor.iter().collect();
    decor.sort_by(|one, other| one.depth.total_cmp(&other.depth));
    for one in decor.into_iter().filter(|decor| is_here(decor.rect)) {
        match &one.what {
            Drawn::Fill(paint) | Drawn::Veil(paint) => {
                light = over(light, theme.palette.paint(*paint));
            }
            Drawn::Panel(_) => light = over(light, theme.ground),
            Drawn::Picture(picture) => light = brightest(picture),
            Drawn::Turns(pictures, ..) => {
                let each = pictures.iter().map(brightest);
                light = each.fold([0.0; 3], |all: [f64; 3], one| {
                    std::array::from_fn(|part| all[part].max(one[part]))
                });
            }
            Drawn::Shade { stops, across } => {
                let way = if *across {
                    (x - one.rect.left) / one.rect.width
                } else {
                    (y - one.rect.top) / one.rect.height
                };
                let next = stops.iter().position(|(at, _)| *at >= way);
                let next = next.unwrap_or(stops.len() - 1);
                let [from, to] = [stops[next.saturating_sub(1)], stops[next]];
                let [one, other] = [from, to].map(|(_, paint)| theme.palette.paint(paint));
                let long = to.0 - from.0;
                let way = if long > 0.0 {
                    (way - from.0) / long
                } else {
                    1.0
                };
                let solid = (1.0 - way).mul_add(f32::from(one.0[3]), way * f32::from(other.0[3]));
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "it is between two numbers that fit"
                )]
                let solid = solid as u8;
                light = over(light, one.at(solid));
            }
            _ => {}
        }
    }
    light
}

/// The least contrast of these letters anywhere in this place. The letters end at the end of a line, and not where its place
/// ends.
fn least(all: &Arrangement, theme: &Theme, rect: Rect, letters: Colour) -> f64 {
    let ways = [0.02_f32, 0.25, 0.5, 0.75, 0.98];
    let places = ways.iter().flat_map(|x| ways.map(|y| (*x, y)));
    places
        .map(|(x, y)| {
            let at = [
                x.mul_add(rect.width, rect.left),
                y.mul_add(rect.height, rect.top),
            ];
            contrast(letters, behind(all, theme, at))
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn every_text_can_be_read_over_the_brightest_picture() {
    everywhere(|menu, theme, screen| {
        let (tree, all) = arranged(menu, theme, screen, None);
        let read = |what: &str, rect: Rect, letters: Colour| {
            let is = least(&all, theme, rect, letters);
            let here = format!("{what} of {:?} on {screen:?}, {rect:?}", menu.id);
            assert!(is >= READABLE, "{here}: only {is:.2}");
        };
        for part in tree.parts() {
            let Some(placed) = all.placed.get(&part.id) else {
                continue;
            };
            let id = part.id.as_str();
            match (&part.kind, placed.letters) {
                _ if placed.hollow => {}
                // A box with a question is solid, and the letters on that have a test of their own.
                _ if id == "all" => {}
                (Kind::Text { text, .. }, Some(letters)) => {
                    let mut rect = placed.rect;
                    let wide = if letters.font == Font::Heading {
                        title_in(
                            theme,
                            text,
                            letters.size / px(1.0),
                            [rect.width / px(1.0), f32::INFINITY],
                        )
                        .wide
                            * px(1.0)
                    } else {
                        about_as_wide(theme, text, letters.size)
                    };
                    let wide = wide.min(rect.width);
                    if letters.set == Side::End {
                        rect.left = rect.right() - wide;
                    }
                    rect.width = wide;
                    read(id, rect, theme.palette.paint(letters.paint));
                }
                _ => {
                    for letters in [theme.letters, theme.quiet_letters, theme.faint] {
                        read(id, placed.rect, letters);
                    }
                }
            }
        }
        if let Some(about) = &all.about {
            let text = "x".repeat(60);
            let width =
                about_as_wide(theme, &text, about.letters.unwrap().size).min(about.rect.width);
            let rect = Rect {
                width,
                ..about.rect
            };
            read("about", rect, theme.quiet_letters);
        }
        for decor in &all.decor {
            match &decor.what {
                Drawn::Hints(..) => {
                    let rect = Rect {
                        width: px(500.0).min(0.5 * screen[0]),
                        ..decor.rect
                    };
                    read("keys", rect, theme.quiet_letters);
                }
                Drawn::Words(text, letters) => {
                    assert!(about_as_wide(theme, text, letters.size) <= decor.rect.width + 0.01);
                    read(text, decor.rect, theme.palette.paint(letters.paint));
                }
                _ => {}
            }
        }
    });
}

#[test]
fn letters_can_be_read_on_what_has_the_focus_and_in_every_box() {
    for colour in [
        DisplayColour::OfTheLook,
        DisplayColour::Amber,
        DisplayColour::Green,
        DisplayColour::Blue,
        DisplayColour::White,
    ] {
        for (game, clear) in LOOKS
            .into_iter()
            .flat_map(|look| [(look, false), (look, true)])
        {
            let theme = game.theme(colour, clear);
            // A box can be over anything.
            let on = |ground: Colour| over(over([1.0; 3], theme.ground), ground);
            for (letters, ground) in [
                (theme.on_accent, theme.accent),
                (theme.letters, theme.ground),
                (theme.quiet_letters, theme.ground),
                (theme.faint, theme.ground),
                (theme.warning, theme.ground),
                (theme.accent, theme.ground),
                (theme.letters, theme.focus),
                (theme.quiet_letters, theme.focus),
                (theme.letters, theme.track),
            ] {
                let is = contrast(letters, on(ground));
                assert!(
                    is >= READABLE,
                    "{colour:?}, {game:?}, {clear}: {letters:?} on {ground:?}: {is:.2}"
                );
            }
            // Whoever does not see the colour sees that one line is full of something bright, or has a frame.
            assert!(contrast(theme.accent, on(theme.ground)) >= 3.0);
        }
    }
}

#[test]
fn the_name_is_as_large_as_it_can_be_and_the_entries_stay_where_they_are() {
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let place = |name: &str, id: &str| {
        let (_, all) = arranged(&first_screen(name), &theme, SCREENS[0], None);
        all.placed[&id.into()]
    };
    let size = |name: &str| place(name, "title").letters.unwrap().size;
    assert!((size("Nine Bells") - px(156.0)).abs() < 0.01);
    assert!(size(&"Nine ".repeat(30)) < px(100.0));
    let entries = |name: &str| place(name, "entries").rect.bottom();
    assert!((entries("Nine Bells") - entries(&"Nine ".repeat(30))).abs() < 0.01);
}

#[test]
fn the_last_goals_are_there_when_there_is_no_room_for_all() {
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let goals = |goals: usize, screen| {
        let (_, all) = arranged(&pause_with(goals), &theme, screen, None);
        let ids = all.placed.keys().map(NodeId::as_str);
        let numbers = ids.filter_map(|id| id.strip_prefix("goal ")?.parse().ok());
        let mut numbers: Vec<usize> = numbers.collect();
        numbers.sort_unstable();
        numbers
    };
    assert_eq!(goals(3, SCREENS[0]), [0, 1, 2]);
    let many = goals(40, SCREENS[0]);
    assert!(many.len() > 3, "{many:?}");
    assert_eq!(many.last(), Some(&39));
    // The health is there all the same.
    let (_, all) = arranged(&pause_with(40), &theme, SCREENS[0], None);
    assert!(all.placed.contains_key(&"strength".into()));
}

#[test]
fn only_a_part_that_is_changed_can_be_put_back() {
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let does = |focus: &str| {
        let (_, all) = arranged(&settings_menu(), &theme, SCREENS[0], Some(focus));
        let mut hints = all.decor.into_iter().filter_map(|decor| match decor.what {
            Drawn::Hints(hints, _) => Some(hints),
            _ => None,
        });
        let does = hints.next().unwrap().into_iter().map(|hint| hint.does);
        does.collect::<Vec<_>>()
    };
    let always = [ENGLISH.key_back, ENGLISH.key_change];
    assert_eq!(does("game.difficulty"), always);
    let changed = [&always[..], &[ENGLISH.key_put_back]].concat();
    assert_eq!(does("ui.bell"), changed);
}

#[test]
fn the_pictures_of_the_engine_have_the_tones_of_the_look_and_that_of_a_save_has_its_own_colours() {
    let theme = GameLook::Fallout3.theme(DisplayColour::OfTheLook, false);
    let pictures = |menu: &UiModel| {
        let (_, all) = arranged(menu, &theme, SCREENS[0], None);
        let pictures = all.decor.into_iter().flat_map(|decor| match decor.what {
            Drawn::Picture(picture) => vec![picture],
            Drawn::Turns(pictures, ..) => pictures,
            _ => Vec::new(),
        });
        let about = all.about_box.and_then(|about| about.picture);
        let pictures = pictures.chain(about.map(|(picture, _)| picture));
        pictures
            .map(|picture| match picture.from {
                Source::Free(role) => (role, picture.toned),
                other @ Source::Game(_) => panic!("{other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let start = pictures(&first_screen("Nine Bells"));
    assert_eq!(start.len(), crate::looks::PICTURES_OF_FALLOUT_3.len() + 1);
    for (role, toned) in &start {
        assert_eq!(*toned, role != "last save", "{role}");
    }
    let loading = pictures(&loading_of("The river"));
    assert_eq!(loading, [(crate::looks::WHILE_LOADING[1].to_owned(), true)]);
    let settings = pictures(&settings_menu());
    assert_eq!(settings, [("settings play".to_owned(), true)]);
}

#[test]
fn a_share_of_the_light_that_the_eye_sees_is_more_of_the_light_itself() {
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let solid = [0.0, 0.5, 0.9, 1.0].map(|share| dark(&theme, share).solid);
    assert_eq!(solid, [0, 200, 253, 255]);
}

#[test]
fn entries_have_no_gap_after_the_last_one() {
    assert!((height_of(7) - 452.0).abs() < 0.01);
}

/// The settings with an option of the picture and one of sound, with a preview beside the first, and something that is tried.
fn settings_with(preview: bool, tried: bool) -> UiModel {
    let row = |name: &str| settings::Setting {
        name: name.to_owned(),
        parts: vec![crate::parts::slider(name, name, 40, [0, 100, 5]).does(UiAction::new("set"))],
    };
    let preview = preview.then(|| settings::Preview {
        split: (50, UiAction::new("split")),
        enlarged: 3,
        whole: UiAction::new("whole"),
    });
    let apply = tried.then(|| UiAction::new("apply"));
    let reset = |_: &str| UiAction::new("reset");
    settings::menu_with_preview(
        &ENGLISH,
        Game::NewVegas,
        vec![row("graphics.god-rays"), row("audio.volume")],
        (preview, apply),
        (reset, UiAction::new("back")),
    )
}

#[test]
fn a_preview_has_its_line_and_its_buttons_and_apply_is_there_as_long_as_something_is_tried() {
    let theme = GameLook::NewVegas.theme(DisplayColour::OfTheLook, false);
    let pictures = |all: &Arrangement| {
        let roles = all.decor.iter().filter_map(|decor| match &decor.what {
            Drawn::Picture(picture) => Some(format!("{:?}", picture.from)),
            _ => None,
        });
        let roles: Vec<_> = roles.collect();
        [settings::BEFORE, settings::AFTER].map(|role| roles.iter().any(|one| one.contains(role)))
    };
    for screen in SCREENS {
        let menu = settings_with(false, false);
        let (_, all) = arranged(&menu, &theme, screen, Some("graphics.god-rays"));
        if all.preview.is_none() {
            continue;
        }
        for (preview, tried) in [(true, true), (true, false), (false, true), (false, false)] {
            // It fails when a part that a player can use is not drawn.
            let menu = settings_with(preview, tried);
            let (tree, all) = arranged(&menu, &theme, screen, Some("graphics.god-rays"));
            assert_eq!(pictures(&all), [preview; 2], "{screen:?}");
            assert_eq!(all.placed.contains_key(&settings::APPLY.into()), tried);
            // The box below begins where the buttons end.
            let about = all.about_box.as_ref().unwrap().rect;
            let buttons = [settings::WHOLE, settings::APPLY].map(|id| all.placed.get(&id.into()));
            for button in buttons.into_iter().flatten() {
                assert!(!meet(button.rect, about), "{screen:?}: {:?}", button.rect);
            }
            assert_eq!(tree.find(&settings::WHOLE.into()).is_some(), preview);
        }
    }
}

#[test]
fn the_preview_on_the_whole_screen_is_as_large_as_the_screen() {
    let theme = GameLook::Fallout3.theme(DisplayColour::OfTheLook, false);
    for screen in SCREENS {
        let actions = ["split", "back"].map(UiAction::new);
        let menu = settings::whole_preview(&ENGLISH, "God rays", 30, actions);
        let (_, all) = arranged(&menu, &theme, screen, None);
        let line = all.placed[&"preview split".into()].rect;
        assert_eq!([line.width, line.height], screen);
    }
}
