// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeSet;
use std::path::Path;

use super::*;

const ALONE: Now = Now {
    game: Game::NewVegas,
    inside: None,
    new_game: false,
    together: false,
    pad: false,
};

/// Every action has this key.
#[expect(
    clippy::unnecessary_wraps,
    reason = "it stands for what knows the keys of the player"
)]
fn any(_: &str) -> Option<String> {
    Some("Left shift".to_owned())
}

/// So many hints in a row.
fn first(so_many: usize, now: Now, key: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let mut hints = Hints::new(7);
    (0..so_many).filter_map(|_| hints.next(now, &key)).collect()
}

/// The hints of the table that fit, as they are written there.
fn all_of(now: Now) -> BTreeSet<&'static str> {
    let fits = |hint: &&Hint| hint.only.iter().all(|only| only.fits(now));
    HINTS.iter().filter(fits).map(|hint| hint.text).collect()
}

#[test]
fn there_are_many_and_each_is_there_once_and_has_a_source() {
    assert!(HINTS.len() >= 60, "{}", HINTS.len());
    let texts: BTreeSet<_> = HINTS.iter().map(|hint| hint.text).collect();
    assert_eq!(texts.len(), HINTS.len());
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../specs");
    for hint in HINTS {
        assert!(hint.text.ends_with('.'), "{}", hint.text);
        // One of a game stands on claims with a public page.
        for from in hint.from.split(", ").filter(|from| from.contains('/')) {
            let mut words = from.split(' ');
            let file = specs.join(words.next().unwrap()).with_extension("md");
            let spec = std::fs::read_to_string(&file).unwrap_or_else(|_| panic!("{from}"));
            for claim in words {
                let part = spec.split(&format!("### {claim}\n")).nth(1);
                let part = part.unwrap_or_else(|| panic!("{from}: {claim}"));
                let part = part.split("\n### ").next().unwrap();
                assert!(part.contains("- tag: documented"), "{from}: {claim}");
            }
        }
    }
}

#[test]
fn a_hint_has_the_key_that_the_player_set() {
    let new = Now {
        new_game: true,
        ..ALONE
    };
    let key = |action: &str| (action == "body.jump").then(|| "J".to_owned());
    assert_eq!(first(1, new, key), ["Press J to jump."]);
    // None names an action that has no key, or an empty one.
    for none in [|_: &str| None, |_: &str| Some(String::new())] {
        let all = first(300, new, none);
        let texts: BTreeSet<_> = all.iter().map(String::as_str).collect();
        let without = all_of(new).into_iter();
        let without: BTreeSet<_> = without.filter(|text| !text.contains('{')).collect();
        assert_eq!(texts, without);
    }
}

#[test]
fn all_that_fit_come_before_one_comes_again() {
    let fit = all_of(ALONE).len();
    let shown = first(2 * fit, ALONE, any);
    for round in shown.chunks(fit) {
        let round: BTreeSet<_> = round.iter().collect();
        assert!(round.len() >= fit - 1, "{} of {fit}", round.len());
    }
    let twice = shown.windows(2).filter(|pair| pair[0] == pair[1]);
    assert_eq!(twice.count(), 0);
    // Another chance, another order.
    assert_ne!(
        Hints::new(8).next(ALONE, any),
        Hints::new(9).next(ALONE, any)
    );
}

#[test]
fn a_hint_fits_the_game_the_place_and_who_plays() {
    let only = |now: Now, only: Only| {
        let is = |hint: &&Hint| hint.only.contains(&only);
        let all = all_of(now);
        HINTS.iter().filter(is).any(|hint| all.contains(hint.text))
    };
    let vegas = Only::In(Game::NewVegas);
    let other = Only::In(Game::Fallout3);
    let there = Now {
        game: Game::Fallout3,
        ..ALONE
    };
    assert!(only(ALONE, vegas) && !only(ALONE, other));
    assert!(only(there, other) && !only(there, vegas));
    let at = |inside| Now {
        inside: Some(inside),
        ..ALONE
    };
    assert!(only(at(true), Only::Inside) && !only(at(true), Only::Outside));
    assert!(only(at(false), Only::Outside) && !only(at(false), Only::Inside));
    // Nobody knows where it is.
    assert!(!only(ALONE, Only::Inside) && !only(ALONE, Only::Outside));
    let together = Now {
        together: true,
        ..ALONE
    };
    assert!(only(together, Only::Together) && !only(together, Only::Alone));
    assert!(!only(ALONE, Only::Together) && only(ALONE, Only::Alone));
    let pad = Now { pad: true, ..ALONE };
    assert!(!only(pad, Only::Keyboard) && only(ALONE, Only::Keyboard));
}

#[test]
fn a_new_game_begins_with_the_first_steps() {
    let new = Now {
        new_game: true,
        ..ALONE
    };
    let steps = HINTS
        .iter()
        .filter(|hint| hint.only.contains(&Only::NewGame));
    let steps = steps.count();
    assert!(steps >= 3);
    let shown = first(steps, new, any);
    assert!(
        shown.iter().all(|text| text.contains("Left shift")),
        "{shown:?}"
    );
    assert!(!only_new(ALONE));
}

fn only_new(now: Now) -> bool {
    let is_new = |hint: &&Hint| hint.only.contains(&Only::NewGame);
    let all = all_of(now);
    HINTS
        .iter()
        .filter(is_new)
        .any(|hint| all.contains(hint.text))
}
