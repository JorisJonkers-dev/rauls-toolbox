// SPDX-License-Identifier: GPL-3.0-only

//! What is known while a place is loaded. A game with two places is in `tests/arrive.rs`.

use bevy::ecs::system::SystemState;
use nvengine_world::Spot;
use nvsim_testkit::id;

use super::*;

const FRAME: Duration = Duration::from_millis(16);

#[test]
fn a_door_and_a_fast_journey_lead_elsewhere_and_a_walk_does_not() {
    let village = |x: f32| Some((Space::World(id(0, 0x10)), Vec3::new(x, 0.0, 0.0)));
    let cellar = Some((Space::Inside(id(0, 0x20)), Vec3::ZERO));
    assert!(is_elsewhere(village(0.0), cellar));
    assert!(is_elsewhere(village(0.0), village(400.0)));
    assert!(!is_elsewhere(village(0.0), village(3.0)));
    // Into the world, and out of it.
    assert!(is_elsewhere(None, village(0.0)));
    assert!(!is_elsewhere(village(0.0), None));
    assert!(!is_elsewhere(None, None));
}

#[test]
fn the_share_never_gets_less_and_a_place_is_there_when_nothing_more_is_read() {
    let mut way = Way::default();
    let mut shares = Vec::new();
    // What is read asks for more: a model for its textures.
    for left in [10, 4, 9, 20, 5, 0, 3, 0, 0] {
        way.step(left, true, FRAME);
        shares.push(way.share);
        assert!(!way.is_over(), "{left}");
    }
    assert!(shares.is_sorted(), "{shares:?}");
    assert!(shares[0] > 0.0 && *shares.last().unwrap() < 1.0);
    way.step(0, true, FRAME);
    assert!(way.is_over());
    // Without the player in the world nothing is there yet.
    let mut way = Way::default();
    for _ in 0..10 {
        way.step(0, false, FRAME);
    }
    assert!(!way.is_over());
}

#[test]
fn it_is_quiet_only_as_long_as_nothing_happens() {
    let mut way = Way::default();
    way.step(5, true, FRAME);
    for _ in 0..3 {
        way.step(5, true, FRAME);
    }
    assert_eq!(way.quiet, 3 * FRAME);
    way.step(4, true, FRAME);
    assert_eq!(way.quiet, Duration::ZERO);
    // A picture that took very long is no reason to stop: until then nobody could ask for anything.
    way.step(4, true, 2 * GIVES_UP);
    assert!(way.quiet < GIVES_UP / 10, "{:?}", way.quiet);
}

/// `are_many` with the cells around a camera still to come, and nothing else on the way.
fn are_many_with_coming(around: u32) -> (usize, bool) {
    let spot = Spot {
        space: Space::World(id(0, 0x10)),
        grid: [0, 0],
    };
    let mut app = App::new();
    let mut near = Near::default();
    assert!(near.follow(Some(spot), around, [0.0, 1.0]));
    let coming = near.coming();
    app.insert_resource(near);
    let mut state = SystemState::<Files>::new(app.world_mut());
    let many = state.get_mut(app.world_mut()).unwrap().are_many();
    (coming, many)
}

#[test]
fn a_few_cells_on_the_way_open_no_screen_and_many_do() {
    // A small place whose files are all known: its cells come a portion at a time, and no screen opens for them.
    let (coming, many) = are_many_with_coming(1);
    assert_eq!(coming, 9);
    assert!(!many);
    // Many cells on the way are many, and the screen opens for them.
    let (coming, many) = are_many_with_coming(8);
    assert!(coming > FEW);
    assert!(many);
}
