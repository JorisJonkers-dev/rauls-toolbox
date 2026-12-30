// SPDX-License-Identifier: GPL-3.0-only

//! What is read in a menu out of a file, over any picture.

use super::*;
use crate::contrast::{self, Ground, READABLE};
use crate::{Letters, Paint, Theme};

/// The made-up menus of a game with a dark ground behind what is read.
fn with_grounds(game: Game, hand: Hand) -> Front {
    let mut menus = screens::screens(hand);
    for menu in &mut menus {
        menu.binding = format!("ground = true\n{}", menu.binding);
    }
    Front::new(game, Folder::of(&menus), &menus)
}

/// What is seen of a place in a window.
fn seen_in(window: Rect, place: Rect) -> Option<Rect> {
    let (left, top) = (window.left.max(place.left), window.top.max(place.top));
    let seen = Rect {
        left,
        top,
        width: window.right().min(place.right()) - left,
        height: window.bottom().min(place.bottom()) - top,
    };
    (seen.width > 0.0 && seen.height > 0.0).then_some(seen)
}

/// Every text of the menu that is on top, with its place and its paint.
fn texts(front: &Front) -> Vec<(String, Rect, Paint)> {
    let seen = front.seen();
    let [width, height] = seen.units;
    let screen = Rect {
        width,
        height,
        ..Rect::default()
    };
    let decor = seen.decor.iter().filter_map(|decor| match &decor.what {
        Drawn::Words(text, letters) => {
            let place = seen_in(decor.clip.unwrap_or(screen), decor.rect)?;
            Some((text.clone(), place, letters.paint))
        }
        _ => None,
    });
    let of = |letters: Letters, rect: Rect, name: &str| (name.to_owned(), rect, letters.paint);
    let parts = seen.placed.iter().filter(|(_, placed)| !placed.hollow);
    let parts =
        parts.filter_map(|(id, placed)| Some(of(placed.letters?, placed.rect, id.as_str())));
    let shown = front.host.shown().unwrap();
    let focus = &shown.tree.parts()[shown.focus.unwrap()];
    let about = focus.about.as_ref().and(seen.about);
    let about = about.and_then(|placed| Some(of(placed.letters?, placed.rect, "about")));
    decor.chain(parts).chain(about).collect()
}

/// How well the text that is read worst is seen when all behind the menu is white.
fn worst(front: &Front, theme: &Theme) -> (f32, String) {
    let grounds = front
        .seen()
        .decor
        .iter()
        .filter_map(|decor| match &decor.what {
            Drawn::Soft(paint, _) => Some((decor.rect, decor.depth, paint.solid)),
            _ => None,
        });
    let grounds: Vec<_> = grounds.collect();
    let all = texts(front).into_iter().map(|(text, rect, paint)| {
        assert_eq!(paint.solid, u8::MAX, "{text} lets something through");
        let is_below = |place: &Rect| {
            place.left <= rect.left
                && place.top <= rect.top
                && place.right() >= rect.right()
                && place.bottom() >= rect.bottom()
        };
        let ground = grounds.iter().find(|(place, ..)| is_below(place));
        let (.., solid) = ground.unwrap_or_else(|| panic!("{text} at {rect:?} has no ground"));
        let behind = Ground {
            solid: *solid,
            least: 0,
        };
        let colour = theme.of_files.paint(paint);
        let contrast = contrast::between(contrast::light(colour), behind.over_white());
        (contrast, text)
    });
    all.min_by(|one, other| one.0.total_cmp(&other.0)).unwrap()
}

#[test]
fn every_text_of_the_menus_of_a_game_is_read_over_white() {
    for (game, hand) in games() {
        for menu in [start_menu(), pause_menu(), settings_menu(game)] {
            for clear in [false, true] {
                let mut front = with_grounds(game, hand);
                front.theme = GameLook::from(game).theme(DisplayColour::OfTheLook, clear);
                front.open(&menu);
                for _ in 0..12 {
                    let (contrast, text) = worst(&front, &front.theme);
                    assert!(
                        contrast >= READABLE,
                        "{game:?} {}: {contrast} of {text}",
                        menu.id
                    );
                    front.go(Direction::Down);
                }
            }
        }
    }
}

#[test]
fn a_ground_lies_below_the_letters_and_only_behind_what_is_read() {
    let mut front = with_grounds(Game::NewVegas, Hand::Right);
    front.open(&settings_menu(Game::NewVegas));
    let seen = front.seen();
    let grounds = seen.decor.iter();
    let grounds: Vec<_> = grounds
        .filter(|decor| matches!(decor.what, Drawn::Soft(..)))
        .collect();
    let mut words = seen.decor.iter();
    assert!(words.all(|decor| {
        !matches!(decor.what, Drawn::Words(..))
            || grounds.iter().all(|ground| ground.depth < decor.depth)
    }));
    // The picture is seen beside them.
    let covered: f32 = grounds
        .iter()
        .map(|ground| ground.rect.width * ground.rect.height)
        .sum();
    let share = covered / (seen.units[0] * seen.units[1]);
    assert!((0.05..0.6).contains(&share), "{share}");
}

#[test]
fn a_file_whose_binding_says_nothing_of_a_ground_has_none() {
    let menus = screens::screens(Hand::Right);
    let mut front = Front::new(Game::NewVegas, Folder::of(&menus), &menus);
    front.open(&start_menu());
    let mut decor = front.seen().decor.iter();
    assert!(!decor.any(|decor| matches!(decor.what, Drawn::Soft(..))));
}

/// The texts of these three stand on a picture or on the world, and their files have no shade behind them.
#[test]
fn the_three_menus_of_both_games_have_one() {
    for game in [Game::NewVegas, Game::Fallout3] {
        let all = Bindings::of(game);
        for menu in [start_menu(), pause_menu(), settings_menu(game)] {
            assert!(all.get(&menu.id).unwrap().ground, "{game:?} {}", menu.id);
        }
    }
}
