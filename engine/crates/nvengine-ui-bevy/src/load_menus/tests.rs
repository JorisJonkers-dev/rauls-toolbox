// SPDX-License-Identifier: GPL-3.0-only

use nvengine_ui::Direction::Up;
use nvengine_ui::screens::load::Made;
use nvengine_ui::screens::pause::May;

use super::*;
use crate::engine_menus::tests::Player;
use crate::{open_pause, open_start};

/// How many frames a question is open before its answers count.
const A_MOMENT: usize = 5;

fn save(key: &str, number: u32) -> Save {
    Save {
        key: key.to_owned(),
        made: Made::ByHand(number),
        ..Save::default()
    }
}

fn two() -> Vec<Character> {
    let of = |key: &str, name: &str, saves: Vec<Save>| Character {
        key: key.to_owned(),
        name: name.to_owned(),
        saves,
        ..Character::default()
    };
    vec![
        of("a", "Ada", vec![save("a/save-2", 2), save("a/save-1", 1)]),
        of("b", "Ben", vec![save("b/save-1", 1)]),
    ]
}

fn player(characters: Vec<Character>) -> Player {
    let mut playing = Playing {
        characters: characters.into(),
        ..Playing::default()
    };
    playing.at_the_start.load = May::Yes;
    playing.at_the_start.new_game = May::Yes;
    playing.in_the_pause.load = May::Yes;
    Player::new(playing)
}

/// What whoever has the games heard in the last frame.
fn heard(player: &mut Player) -> Vec<Wish> {
    let mut answers = player
        .app
        .world_mut()
        .resource_mut::<bevy::ecs::message::Messages<Answered>>();
    let all: Vec<_> = answers.drain().collect();
    all.iter()
        .filter_map(|Answered(one)| Wish::of(one))
        .collect()
}

fn becomes(player: &mut Player, characters: Vec<Character>) -> String {
    let world = player.app.world_mut();
    world.resource_mut::<Playing>().characters = characters.into();
    player.after(1)
}

#[test]
fn from_the_first_screen_and_from_the_pause_a_save_of_any_character_is_loaded() {
    for menu in [open_start, open_pause] {
        let mut player = player(two());
        player.opens(menu);
        let seen = player.uses("load");
        assert!(
            seen.starts_with("# Load game\n> [Ada] 2 saves\n  [Ben] 1 save"),
            "{seen}"
        );
        let seen = player.uses("character b");
        assert!(seen.starts_with("# Ben\n> [Save 1]"), "{seen}");
        let seen = player.uses("save b/save-1");
        assert!(
            seen.starts_with("# Save 1\nBen\n") && seen.contains("> [Load]"),
            "{seen}"
        );
        // Whoever presses twice loads nothing.
        heard(&mut player);
        player.uses("load");
        assert_eq!(heard(&mut player), []);
        player.after(A_MOMENT);
        player.uses("load");
        assert_eq!(heard(&mut player), [Wish::Load("b/save-1".to_owned())]);
        // A step back leads through every page.
        assert!(player.back().starts_with("# Ben"));
        assert!(player.back().starts_with("# Load game"));
        assert!(!player.back().starts_with("# Load game"));
    }
}

#[test]
fn what_was_deleted_goes_from_every_page_and_the_page_of_nobody_closes() {
    let mut player = player(two());
    player.opens(open_start);
    player.uses("load");
    player.uses("character a");
    player.uses("save a/save-2");
    player.after(A_MOMENT);
    let seen = player.uses("delete");
    assert!(seen.starts_with("# Delete Save 2?"), "{seen}");
    // The question came in the place of the menu of the save, so a step back leads to the saves.
    let seen = player.back();
    assert!(seen.starts_with("# Ada\n> [Save 2]"), "{seen}");
    player.uses("save a/save-2");
    player.after(A_MOMENT);
    player.uses("delete");
    player.after(A_MOMENT);
    heard(&mut player);
    player.uses("delete");
    assert_eq!(heard(&mut player), [Wish::Delete("a/save-2".to_owned())]);
    let mut left = two();
    left[0].saves.remove(0);
    let seen = becomes(&mut player, left.clone());
    assert!(seen.starts_with("# Ada\n> [Save 1]"), "{seen}");
    let seen = player.uses("delete-character");
    assert!(
        seen.starts_with("# Delete Ada?\n1 save will be deleted."),
        "{seen}"
    );
    player.after(A_MOMENT);
    heard(&mut player);
    player.uses("delete");
    let gone = Wish::DeleteCharacter("a".to_owned());
    assert_eq!(heard(&mut player), [gone]);
    left.remove(0);
    let seen = becomes(&mut player, left);
    assert!(seen.starts_with("# Load game\n> [Ben] 1 save"), "{seen}");
    let seen = becomes(&mut player, Vec::new());
    assert!(!seen.contains("Load game\n>"), "{seen}");
}

#[test]
fn a_new_character_and_a_save_get_the_name_that_is_written() {
    let mut player = player(two());
    player.opens(open_start);
    let seen = player.uses("new-game");
    assert!(
        seen.starts_with("# New game\n") && seen.contains("Character 3"),
        "{seen}"
    );
    player.after(A_MOMENT);
    let writes = |player: &mut Player, letters: &str| {
        let host = &mut player.app.world_mut().resource_mut::<Menus>().0;
        host.navigate(Up);
        host.activate();
        (0..20).for_each(|_| host.erase());
        host.write(letters);
        host.activate();
        player.after(1)
    };
    let seen = writes(&mut player, "Cleo");
    assert!(seen.contains("Cleo"), "{seen}");
    heard(&mut player);
    player.uses("begin");
    assert_eq!(heard(&mut player), [Wish::Begin("Cleo".to_owned())]);
    // The game could not begin, so it is still there. Then it can, and everything goes.
    assert!(player.after(1).starts_with("# New game"));
    close_load(&mut player.app.world_mut().resource_mut::<Menus>());
    assert!(!player.after(1).starts_with("# New game"));

    player.uses("load");
    player.uses("character a");
    player.uses("save a/save-1");
    player.after(A_MOMENT);
    assert!(player.uses("rename").contains("Save 1"));
    player.after(A_MOMENT);
    writes(&mut player, "Noon");
    heard(&mut player);
    let seen = player.uses("keep");
    let named = Wish::Name("a/save-1".to_owned(), "Noon".to_owned());
    assert_eq!(heard(&mut player), [named]);
    assert!(seen.starts_with("# Ada\n"), "{seen}");
    let mut all = two();
    all[0].saves[1].title = "Noon".to_owned();
    let seen = becomes(&mut player, all);
    assert!(seen.contains("> [Noon]"), "{seen}");
}
