// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::rng::Rng;

use super::*;
use crate::testing::{World, block, land};

const EAST: [f32; 2] = [1.0, 0.0];
const STILL: [f32; 2] = [0.0; 2];

/// One tick of full speed.
fn stride(world: &World) -> f32 {
    world.rules.speed * crate::seconds_per_tick()
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 0.1
}

/// The top of a box that is `high`, from X = 100 on.
fn ledge(high: f32) -> World {
    World::flat(&[block(1, [1000.0, 0.0, -10.0], [2000.0, 2000.0, high])])
}

#[test]
fn a_body_stands_on_flat_ground_and_walks_at_its_speed() {
    let world = World::flat(&[]);
    let body = world.resting([1000.0, 1000.0, 50.0]);
    assert!(near(body.at[2], SKIN), "{body:?}");
    assert_eq!(body.at[..2], [1000.0; 2]);
    let after = world.after(body, EAST, 60);
    assert!(near(after.at[0], 1000.0 + world.rules.speed), "{after:?}");
    assert!(near(after.at[1], 1000.0) && near(after.at[2], SKIN));
    assert!(near(after.motion.speed[0], world.rules.speed) && after.motion.on_ground);
    // More than full speed is full speed, half a wish is half of it, and what is no number is no wish.
    let step = |walk| world.after(body, walk, 1).at[0] - 1000.0;
    assert!(near(step([99.0, 0.0]), stride(&world)));
    assert!(near(step([0.5, 0.0]), stride(&world) / 2.0));
    assert_eq!(
        [step([f32::NAN, 1.0]), step([f32::INFINITY, 0.0])],
        [0.0; 2]
    );
}

#[test]
fn a_body_at_rest_stays_bit_for_bit() {
    // On a slope, on an edge, and far out where a number has steps of 1/64.
    let slope = land(|x, y| f32::from(x) * 40.0 + f32::from(y) * 24.0);
    let world = World::new(Some(slope.clone()), &[])
        .with([31, -32], Some(slope), &[])
        .with(
            [5, 5],
            None,
            &[block(1, [21000.0, 21000.0, 0.0], [21100.0, 21100.0, 30.0])],
        );
    for at in [
        [700.3, 900.7, 1000.0],
        [130_000.3, -130_000.7, 3000.0],
        [21110.0, 21050.0, 60.0],
    ] {
        let body = world.resting(at);
        assert!(
            world
                .go(body, STILL, 200)
                .iter()
                .all(|later| *later == body),
            "{at:?}"
        );
        assert_eq!(body.at[..2], at[..2], "it stands where it came down");
    }
}

#[test]
fn a_body_keeps_its_speed_and_the_ground_on_every_slope_that_is_not_too_steep() {
    // Up to the middle of the cell and down again, by 1.125 for each unit of the way.
    let hill = |x: u16, _| f32::from(x.min(32 - x)) * 144.0;
    let world = World::new(Some(land(hill)), &[]);
    let mut body = world.resting([300.0, 1000.0, 500.0]);
    let way = world.go(body, EAST, 590);
    for next in way {
        assert!(next.motion.on_ground, "{next:?}");
        assert!(
            near(next.at[0] - body.at[0], stride(&world)),
            "{body:?} {next:?}"
        );
        body = next;
    }
    assert!(body.at[0] > 3700.0);
    assert!(body.motion.speed[2] < -300.0, "it goes down: {body:?}");
}

#[test]
fn a_slope_that_is_too_steep_is_a_wall_to_walk_and_lets_a_body_slide_down() {
    // 1.25 for each unit of the way, from the third point on.
    let world = World::new(
        Some(land(|x, _| f32::from(x.saturating_sub(3)) * 160.0)),
        &[],
    );
    let body = world.resting([300.0, 1000.0, 10.0]);
    let way = world.go(body, EAST, 300);
    assert!(
        way.iter()
            .all(|body| body.motion.on_ground && body.at[2] < 10.0)
    );
    // Along it he still comes forward, with the part of his way that goes along it.
    let before = way[299];
    let after = world.after(before, [0.6, 0.8], 60);
    assert!(
        near(after.at[1] - before.at[1], 0.8 * world.rules.speed),
        "{after:?}"
    );

    let motion = Motion::default();
    let thrown = Body {
        at: [1500.0, 1000.0, 1500.0],
        motion,
    };
    let way = world.go(thrown, STILL, 300);
    let lands = way.iter().position(|body| body.motion.on_ground).unwrap();
    assert!(
        near(way[lands].at[2], SKIN) && way[lands].at[0] < 384.0,
        "{:?}",
        way[lands]
    );
    assert!(
        way[..lands]
            .iter()
            .any(|body| body.motion.speed[0] < -100.0),
        "it slides"
    );
}

#[test]
fn a_body_goes_along_a_steep_slope_whose_foot_goes_up_or_down() {
    // To the east the foot goes by 0.5 for each unit of the way, and to the north the slope goes up by 2.
    for foot in [(|x| f32::from(x) * 64.0) as fn(u16) -> f32, |x| {
        f32::from(32 - x) * 64.0
    }] {
        let height = |x, y: u16| foot(x) + f32::from(y.saturating_sub(10)) * 256.0;
        let world = World::new(Some(land(height)), &[]);
        let body = world.resting([600.0, 1200.0, 1800.0]);
        let before = world.after(body, [0.6, 0.8], 60);
        let way = world.go(before, [0.6, 0.8], 240);
        assert!(way.iter().all(|body| body.motion.on_ground));
        let along = way[239].at[0] - before.at[0];
        let expected = 0.6 * 4.0 * world.rules.speed;
        assert!((along - expected).abs() < 2.0, "{along} and not {expected}");
        assert!((way[239].at[1] - before.at[1]).abs() < 2.0);
    }
}

#[test]
fn a_step_is_walked_up_and_down_and_a_higher_one_is_a_wall() {
    let step = Rules::default().step;
    for (high, goes) in [
        (4.0, true),
        (16.0, true),
        (step, true),
        (step + 1.0, false),
        (40.0, false),
        (200.0, false),
    ] {
        let world = ledge(high);
        let body = world.resting([900.0, 1000.0, 10.0]);
        let way = world.go(body, EAST, 150);
        assert!(way.iter().all(|body| body.motion.on_ground), "{high}");
        let end = way[149];
        if goes {
            assert!(
                near(end.at[2], high + SKIN) && end.at[0] > 1500.0,
                "{high}: {end:?}"
            );
            let back = world.go(end, [-1.0, 0.0], 200);
            assert!(back.iter().all(|body| body.motion.on_ground), "{high}");
            assert!(near(back[199].at[2], SKIN), "{high}");
        } else {
            assert!(
                near(end.at[0], 1000.0 - world.rules.radius - SKIN),
                "{high}: {end:?}"
            );
            assert_eq!(end.motion.speed[0], 0.0);
        }
    }
}

#[test]
fn stairs_hardly_slow_a_body() {
    let steps: Vec<_> = (0..20_u16)
        .map(|step| {
            let [west, high] = [f32::from(step) * 32.0 + 1000.0, f32::from(step + 1) * 20.0];
            block(step.into(), [west, 900.0, -10.0], [2000.0, 1100.0, high])
        })
        .collect();
    let world = World::flat(&steps);
    let bottom = world.resting([900.0, 1000.0, 10.0]);
    let up = world.go(bottom, EAST, 170);
    assert!(up.iter().all(|body| body.motion.on_ground));
    let top = up[169];
    assert!(near(top.at[2], 400.0 + SKIN), "{top:?}");
    assert!(
        top.at[0] - bottom.at[0] > 0.9 * 170.0 * stride(&world),
        "{top:?}"
    );
    let down = world.go(top, [-1.0, 0.0], 170);
    assert!(down.iter().all(|body| body.motion.on_ground));
    assert!(near(down[169].at[2], SKIN));
}

#[test]
fn a_body_goes_along_a_wall_and_stops_in_a_corner() {
    let walls = [
        block(1, [1000.0, 0.0, 0.0], [1010.0, 2000.0, 300.0]),
        block(2, [0.0, 1500.0, 0.0], [2000.0, 1510.0, 300.0]),
    ];
    let world = World::flat(&walls);
    let kept = world.rules.radius + SKIN;
    let body = world.resting([950.0, 1000.0, 10.0]);
    let along = world.after(body, [0.6, 0.8], 60);
    assert!(near(along.at[0], 1000.0 - kept), "{along:?}");
    assert!(
        near(along.motion.speed[1], 0.8 * world.rules.speed) && along.motion.speed[0].abs() < 1.0
    );
    let corner = world.after(along, [0.6, 0.8], 200);
    assert!(near(corner.at[0], 1000.0 - kept) && near(corner.at[1], 1500.0 - kept));
    assert!(
        corner.motion.speed.iter().all(|speed| speed.abs() < 1.0),
        "{corner:?}"
    );
    assert!(corner.motion.on_ground);
    // It comes out again.
    let out = world.after(corner, [-1.0, 0.0], 60);
    assert!(near(out.at[0], corner.at[0] - world.rules.speed));
}

#[test]
fn a_jump_is_as_high_as_the_rule_says_and_a_ceiling_ends_it() {
    let highest = |world: &World| {
        let body = world.resting([1000.0, 1000.0, 10.0]);
        let jump = Wish {
            walk: STILL,
            jump: true,
        };
        let mut way = vec![world.step(body, jump)];
        assert!(!way[0].motion.on_ground);
        // Whoever asks again in the air has asked for nothing.
        way.extend(
            std::iter::successors(Some(way[0]), |body| Some(world.step(*body, jump)))
                .skip(1)
                .take(20),
        );
        way.extend(world.go(way[20], STILL, 60));
        assert!(near(way[80].at[2], SKIN) && way[80].at[..2] == body.at[..2]);
        way.iter().map(|body| body.at[2]).fold(0.0, f32::max)
    };
    let free = highest(&World::flat(&[]));
    let jump = Rules::default().jump;
    assert!((jump - 4.0..=jump + 1.0).contains(&free), "{free}");
    let ceiling = [block(1, [0.0, 0.0, 150.0], [2000.0, 2000.0, 160.0])];
    let low = highest(&World::flat(&ceiling));
    assert!(near(low, 150.0 - Rules::default().height - SKIN), "{low}");
}

#[test]
fn a_jump_against_a_steep_slope_goes_no_higher_and_ends_at_its_foot() {
    let slopes =
        [160_u16, 256, 800].map(|steep| land(move |x, _| f32::from(x.saturating_sub(3) * steep)));
    // Between two steep slopes a gully goes up, and that is too steep as well.
    let gully = land(|x, y| match x.saturating_sub(3) {
        0 => 0.0,
        east => f32::from(east * 192 + y.abs_diff(8) * 256),
    });
    for ground in slopes.into_iter().chain([gully]) {
        let world = World::new(Some(ground), &[]);
        let start = world.after(world.resting([100.0, 1024.0, 10.0]), EAST, 30);
        let jump = Wish {
            walk: EAST,
            jump: true,
        };
        for before in [0, 10, 60] {
            let foot = world.go(start, EAST, before).pop().unwrap_or(start);
            let way = world.go(world.step(foot, jump), EAST, 300);
            let highest = way.iter().map(|body| body.at[2]).fold(0.0, f32::max);
            assert!(highest < world.rules.jump + 2.0, "{before}: {highest}");
            let end = way[299];
            assert!(end.motion.on_ground && end.at[2] < 10.0, "{end:?} {foot:?}");
        }
    }
}

#[test]
fn a_jump_leads_onto_what_is_too_high_for_a_step() {
    let world = ledge(60.0);
    let body = world.resting([900.0, 1000.0, 10.0]);
    let before = world.after(body, EAST, 60);
    let jumps = world.step(
        before,
        Wish {
            walk: EAST,
            jump: true,
        },
    );
    let after = world.after(jumps, EAST, 60);
    assert!(
        after.at[0] > 1100.0 && near(after.at[2], 60.0 + SKIN),
        "{after:?}"
    );
    // Down there he falls, and he lands.
    let back = world.go(after, [-1.0, 0.0], 120);
    assert!(back.iter().any(|body| !body.motion.on_ground));
    assert!(back[119].motion.on_ground && near(back[119].at[2], SKIN));
}

#[test]
fn no_fall_is_fast_enough_to_go_through_a_floor() {
    // A floor as thin as nothing, very far below.
    let floor = block(1, [0.0, 0.0, 0.0], [2000.0, 2000.0, 0.0]);
    let world = World::new(None, &[floor]);
    let motion = Motion::default();
    let way = world.go(
        Body {
            at: [1000.0, 1000.0, 20_000.0],
            motion,
        },
        STILL,
        900,
    );
    let fastest = way
        .iter()
        .map(|body| -body.motion.speed[2])
        .fold(0.0, f32::max);
    assert_eq!(fastest, world.rules.fastest);
    assert!(near(way[899].at[2], SKIN) && way[899].motion.on_ground);
}

#[test]
fn there_is_no_gap_between_two_cells() {
    // The four cells around zero. Their heights meet, and the ground is rough.
    let rough =
        |x: i32, y: i32| f32::from(i16::try_from((x * 7 + y * 13).rem_euclid(5)).unwrap()) * 16.0;
    let mut world = World::default();
    for [east, north] in [[-1, -1], [0, -1], [-1, 0], [0, 0]] {
        let point = |x: u16, y: u16| rough(east * 32 + i32::from(x), north * 32 + i32::from(y));
        world = world.with([east, north], Some(land(point)), &[]);
    }
    let start = world.resting([0.0, 0.0, 200.0]);
    assert_eq!(start.at[..2], [0.0; 2]);
    // Along both borders, and to and fro over them.
    for walk in [EAST, [0.0, -1.0], [0.02, 0.9], [-0.7, 0.01], [-0.5, 0.5]] {
        for body in world.go(start, walk, 300) {
            let ground = world.ground(body.at).unwrap();
            assert!(
                body.at[2] > ground - 0.1 && body.at[2] < ground + 20.0,
                "{walk:?} {body:?} {ground}"
            );
            assert!(body.motion.on_ground);
        }
    }
}

#[test]
fn a_border_where_two_cells_are_not_equally_high_loses_nobody() {
    // A plugin that changes only one of them leaves a gap in the ground, without a wall in it.
    for (higher, ticks, passes) in [(24.0, 120, true), (96.0, 120, false), (200.0, 500, true)] {
        let west = World::new(Some(land(|_, _| 0.0)), &[]);
        let world = west.with([1, 0], Some(land(|_, _| higher)), &[]);
        let below = world.resting([4000.0, 1000.0, 50.0]);
        let way = world.go(below, EAST, ticks);
        let end = way[ticks - 1];
        if passes {
            assert!(
                near(end.at[2], higher + SKIN) && end.at[0] > 4200.0,
                "{end:?}"
            );
        } else {
            // The edge of the higher ground is a wall.
            assert!(near(end.at[2], SKIN) && end.at[0] < 4096.0, "{end:?}");
        }
        // Below one that is higher than he is he walks on under the ground, falls, and is put on it at last.
        let falls = way.iter().any(|body| !body.motion.on_ground);
        assert_eq!(falls, higher > world.rules.height, "{higher}");
        let at = [4200.0, 1000.0, higher + SKIN];
        let down = world.after(Body { at, ..below }, [-1.0, 0.0], 180);
        assert!(near(down.at[2], SKIN) && down.at[0] < 4000.0, "{down:?}");
    }
}

#[test]
fn a_speed_that_no_body_can_have_is_the_greatest_one_or_none() {
    let world = World::flat(&[]);
    let at = [1000.0, 1000.0, 1000.0];
    let thrown = |speed| {
        let on_ground = false;
        let motion = Motion { speed, on_ground };
        world.step(Body { at, motion }, Wish::default())
    };
    let far = thrown([f32::MAX, 0.0, 0.0]).at[0] - at[0];
    assert!(near(far, world.rules.fastest / 60.0), "{far}");
    for none in [f32::NAN, f32::INFINITY] {
        let body = thrown([0.0, none, 0.0]);
        assert_eq!(body, thrown([0.0; 3]));
    }
}

#[test]
fn a_body_between_two_slopes_stands_and_can_jump() {
    // Both rise by 2 for each unit of the way.
    let world = World::new(Some(land(|x, _| f32::from(x.abs_diff(10)) * 256.0)), &[]);
    let body = world.resting([1300.0, 1000.0, 400.0]);
    assert!((body.at[0] - 1280.0).abs() < 1.0, "{body:?}");
    assert!(
        world
            .go(body, STILL, 100)
            .iter()
            .all(|later| *later == body)
    );
    let up = world.go(body, EAST, 60);
    assert!(
        up.iter()
            .all(|body| body.motion.on_ground && (body.at[0] - 1280.0).abs() < 1.0)
    );
    // Along the bottom it can walk.
    let along = world.after(body, [0.0, 1.0], 60);
    assert!(
        near(along.at[1] - body.at[1], world.rules.speed),
        "{along:?}"
    );
    let jump = Wish {
        walk: STILL,
        jump: true,
    };
    assert!(world.step(body, jump).at[2] > body.at[2] + 1.0);
}

#[test]
fn a_gully_between_two_steep_slopes_is_walked_up_and_down() {
    // Both sides rise by 2, and the bottom by 1 for 4 units of the way.
    let height = |x: u16, y: u16| f32::from(x.abs_diff(10)) * 256.0 + f32::from(y) * 32.0;
    let world = World::new(Some(land(height)), &[]);
    let body = world.resting([1290.0, 1500.0, 700.0]);
    assert_eq!(world.go(body, STILL, 100), vec![body; 100]);
    for north in [1.0, -1.0] {
        let way = world.go(body, [0.0, north], 60);
        assert!(way.iter().all(|body| body.motion.on_ground));
        assert!(near((way[59].at[1] - body.at[1]).abs(), world.rules.speed));
    }
    // One whose bottom is too steep as well holds nobody.
    let height = |x: u16, y: u16| f32::from(x.abs_diff(10)) * 256.0 + f32::from(y) * 192.0;
    let world = World::new(Some(land(height)), &[]);
    let motion = Motion::default();
    let at = [1280.0, 3000.0, 4600.0];
    let way = world.go(Body { at, motion }, STILL, 120);
    assert!(way.iter().all(|body| !body.motion.on_ground));
    assert!(way[119].at[1] < 2500.0, "{:?}", way[119]);
}

#[test]
fn a_body_falls_past_a_wall_that_leans_over_as_if_it_were_not_there() {
    // It leans by one degree, so the body touches its upper edge and nothing below that.
    let mut wall = block(1, [-50.0, -200.0, -300.0], [0.0, 200.0, 0.0]);
    wall.at = [1000.0, 1000.0, 600.0];
    wall.turn = [0.0, 0.0087, 0.0, 1.0];
    let world = World::flat(&[wall]);
    let free = World::flat(&[]);
    let at = [1000.0 + world.rules.radius + SKIN, 1000.0, 580.0];
    let motion = Motion {
        speed: [0.0, 0.0, -200.0],
        on_ground: false,
    };
    let [beside, alone] = [world, free].map(|world| world.go(Body { at, motion }, [-0.1, 0.0], 30));
    for (beside, alone) in beside.iter().zip(&alone) {
        assert!(
            (beside.at[2] - alone.at[2]).abs() < 2.0,
            "{beside:?} {alone:?}"
        );
    }
}

#[test]
fn a_body_that_starts_inside_something_comes_out() {
    let world = World::flat(&[block(1, [1000.0, 1000.0, -10.0], [1400.0, 1400.0, 300.0])]);
    let kept = world.rules.radius + SKIN;
    // It is nearest to the west side.
    let body = world.resting([1030.0, 1200.0, 100.0]);
    assert!(
        near(body.at[0], 1000.0 - kept) && near(body.at[2], SKIN),
        "{body:?}"
    );
    // Halfway in the ground, and with the whole body under it.
    let half = world.after(
        Body {
            at: [500.0, 500.0, -60.0],
            motion: Motion::default(),
        },
        STILL,
        1,
    );
    assert!(near(half.at[2], SKIN), "{half:?}");
    let at = [500.0, 500.0, -4000.0];
    let below = world.after(
        Body {
            at,
            motion: Motion::default(),
        },
        STILL,
        400,
    );
    assert!(
        near(below.at[2], SKIN) && below.motion.on_ground,
        "{below:?}"
    );
}

#[test]
fn a_body_with_no_room_stays_and_can_walk_out() {
    // Two walls that are nearer to each other than a body is wide, open to the south.
    let walls = [
        block(1, [1000.0, 1000.0, 0.0], [1100.0, 2000.0, 300.0]),
        block(2, [1120.0, 1000.0, 0.0], [1220.0, 2000.0, 300.0]),
        block(3, [1000.0, 1100.0, 0.0], [1220.0, 2000.0, 300.0]),
    ];
    let world = World::flat(&walls);
    let motion = Motion {
        on_ground: true,
        ..Motion::default()
    };
    let body = Body {
        at: [1110.0, 1060.0, SKIN],
        motion,
    };
    let stays = world.go(body, STILL, 50);
    assert!(
        stays
            .iter()
            .all(|body| (body.at[0] - 1110.0).abs() < 9.0 && body.at[2] < 1.0),
        "{stays:?}"
    );
    let out = world.after(body, [0.0, -1.0], 120);
    assert!(out.at[1] < 980.0 && out.motion.on_ground, "{out:?}");
}

#[test]
fn a_thing_with_a_number_that_is_none_is_not_there() {
    let mut odd =
        [1, 2, 3, 4, 5].map(|number| block(number, [1100.0, 0.0, 0.0], [1200.0, 2000.0, 300.0]));
    odd[0].at[1] = f32::NAN;
    odd[1].high[2] = f32::INFINITY;
    odd[2].turn = [0.0; 4];
    odd[3].low[0] = 1300.0;
    // Its length is more than a number can be.
    odd[4].turn = [1e20, 0.0, 0.0, 1e20];
    let world = World::flat(&odd);
    let body = world.resting([1000.0, 1000.0, 10.0]);
    assert!(near(
        world.after(body, EAST, 60).at[0],
        1000.0 + world.rules.speed
    ));
}

/// Any body anywhere in a full and turned world: it is never in the ground, never in the middle of a thing, and always
/// somewhere.
#[test]
fn a_body_that_goes_anywhere_never_comes_into_anything() {
    for seed in 1..=24 {
        let mut rng = Rng::new(seed);
        let mut number =
            |most: f32| (f32::from(u16::try_from(rng.below(2001)).unwrap()) / 1000.0 - 1.0) * most;
        let heights: Vec<_> = (0..33 * 33).map(|_| number(60.0)).collect();
        // The middle of the world, and as far out as one goes.
        let (grid, corner) = if seed % 2 == 0 {
            ([0, 0], [0.0, 0.0])
        } else {
            ([31, -32], [126_976.0, -131_072.0])
        };
        let things: Vec<_> = (0..150)
            .map(|local| {
                let mut thing = block(local, [0.0; 3], [0.0; 3]);
                thing.at = [
                    corner[0] + 1000.0 + number(600.0),
                    corner[1] + 1000.0 + number(600.0),
                    number(150.0),
                ];
                thing.high = [number(80.0), number(80.0), number(80.0)].map(f32::abs);
                thing.turn = [number(0.3), number(0.3), number(1.0), 1.0];
                thing
            })
            .collect();
        let land = land(|x, y| heights[usize::from(y) * 33 + usize::from(x)]);
        let world = World::default().with(grid, Some(land), &things);
        let mut body = Body {
            at: [corner[0] + 1000.0, corner[1] + 1000.0, 1000.0],
            motion: Motion::default(),
        };
        let mut walk = STILL;
        let mut was_free = true;
        let (mut since, mut left) = (0, body.at);
        for tick in 0..1500 {
            if tick % 40 == 0 {
                // Mostly back to the middle, so that it stays among the things.
                let home = [0, 1].map(|axis| (corner[axis] + 1000.0 - body.at[axis]) / 600.0);
                walk = [number(1.0) + home[0], number(1.0) + home[1]];
            }
            let jump = number(1.0) > 0.95;
            body = world.step(body, Wish { walk, jump });
            assert!(body.at.iter().all(|number| number.is_finite()));
            // Nobody hangs in the air for a second: he could not even jump.
            let far = (0..3).map(|axis| (body.at[axis] - left[axis]).abs());
            if body.motion.on_ground || far.fold(0.0, f32::max) > 4.0 {
                (since, left) = (tick, body.at);
            }
            assert!(tick - since < 60, "seed {seed} tick {tick}: {body:?} hangs");
            let ground = world.ground(body.at).unwrap();
            assert!(
                body.at[2] > ground - 0.1,
                "seed {seed} tick {tick}: {body:?} is under {ground}"
            );
            let solids = world.solids(body.at);
            let near = super::near(body.at, Vector::ZERO, 0.0, &world.rules, 0.1, &solids);
            let free = near
                .touching(Vector::ZERO, world.rules.radius)
                .next()
                .is_none();
            assert!(
                free || !was_free,
                "seed {seed} tick {tick}: {body:?} is in something"
            );
            was_free = free;
        }
    }
}
