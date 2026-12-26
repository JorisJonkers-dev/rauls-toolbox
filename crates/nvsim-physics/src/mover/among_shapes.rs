// SPDX-License-Identifier: GPL-3.0-only

//! Bodies among things with the shapes of a model: where each way ends.

use nvdata_nif::solid::{Form, SolidBody, SolidModel};
use nvdata_testkit::rng::Rng;

use super::*;
use crate::testing::{World, crate_of_triangles, hull, land, shape, shaped, shapes};
use crate::{Shapes, Thing};

const EAST: [f32; 2] = [1.0, 0.0];
const WEST: [f32; 2] = [-1.0, 0.0];
const STILL: [f32; 2] = [0.0; 2];
/// Not turned.
const STRAIGHT: [f32; 2] = [0.0, 1.0];
/// A quarter turn to the left, with a length that is not 1.
const QUARTER: [f32; 2] = [2.0, 2.0];

/// Makes a shape of a box between two corners.
type Way = fn([f32; 3], [f32; 3]) -> Form;

const WAYS: [Way; 3] = [solid_box, hull, crate_of_triangles];

/// A box in the file is around its own middle, so this one is the hull of its points when that is not zero.
fn solid_box(low: [f32; 3], high: [f32; 3]) -> Form {
    if (0..3).all(|axis| low[axis] + high[axis] == 0.0) {
        Form::Box {
            half: high,
            shell: 0.0,
        }
    } else {
        hull(low, high)
    }
}

fn near(one: f32, other: f32) -> bool {
    (one - other).abs() < 0.1
}

fn kept() -> f32 {
    Rules::default().radius + SKIN
}

/// Where a body is that walks for so many ticks, over flat land.
fn after(things: &[Thing], from: [f32; 3], walk: [f32; 2], ticks: usize) -> Body {
    let world = World::flat(things);
    world.after(world.resting(from), walk, ticks)
}

/// Two posts and what lies on them, with this much room between and below.
fn frame(way: Way, wide: f32, high: f32) -> Vec<Form> {
    let half = wide / 2.0;
    vec![
        way([-5.0, -half - 20.0, 0.0], [5.0, -half, high]),
        way([-5.0, half, 0.0], [5.0, half + 20.0, high]),
        way([-5.0, -half - 20.0, high], [5.0, half + 20.0, high + 20.0]),
    ]
}

#[test]
fn a_door_frame_is_walked_through_and_its_posts_are_walls() {
    for way in WAYS {
        let frame = shapes(&frame(way, 70.0, 140.0));
        let things = [shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &frame)];
        let through = after(&things, [900.0, 1000.0, 5.0], EAST, 60);
        assert!(
            near(through.at[0], 900.0 + 350.0) && near(through.at[1], 1000.0),
            "{through:?}"
        );
        // Straight against the middle of a post.
        let stops = after(&things, [900.0, 1045.0, 5.0], EAST, 60);
        assert!(
            near(stops.at[0], 995.0 - kept()) && near(stops.at[1], 1045.0),
            "{stops:?}"
        );
        // The same frame turned to the north.
        let things = [shaped(1, [1000.0, 1000.0, 0.0], QUARTER, &frame)];
        let through = after(&things, [1000.0, 900.0, 5.0], [0.0, 1.0], 60);
        assert!(
            near(through.at[0], 1000.0) && near(through.at[1], 1250.0),
            "{through:?}"
        );
        let along = after(&things, [1100.0, 1000.0, 5.0], WEST, 60);
        assert!(near(along.at[0], 1000.0 + 55.0 + kept()), "{along:?}");
    }
}

#[test]
fn a_gap_that_is_just_wide_enough_lets_a_body_through_and_a_narrower_one_does_not() {
    let round = |low: [f32; 3], high: [f32; 3]| {
        // A post with round ends whose widest place is where the side of the box is.
        let middle = f32::midpoint(low[1], high[1]);
        let radius = (high[1] - low[1]) / 2.0;
        let ends = [[0.0, middle, low[2]], [0.0, middle, high[2]]];
        Form::Capsule { ends, radius }
    };
    for way in [WAYS[0], WAYS[1], WAYS[2], round] {
        for (room, goes) in [(0.3, true), (-0.3, false)] {
            let posts = &frame(way, 2.0 * kept() + room, 200.0)[..2];
            let things = [shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &shapes(posts))];
            // Not quite in the middle, so the sides guide it.
            let end = after(&things, [900.0, 1000.1, 5.0], EAST, 90);
            assert_eq!(end.at[0] > 1300.0, goes, "{room}: {end:?}");
            assert!(goes || end.at[0] < 1000.0, "{end:?}");
        }
    }
}

#[test]
fn a_table_is_walked_under_and_stood_on() {
    for way in WAYS {
        let table = |high: f32| {
            let leg = |x: f32, y: f32| way([x - 3.0, y - 3.0, 0.0], [x + 3.0, y + 3.0, high]);
            let top = way([-100.0, -100.0, high], [100.0, 100.0, high + 5.0]);
            let legs = [
                leg(-90.0, -90.0),
                leg(90.0, -90.0),
                leg(-90.0, 90.0),
                leg(90.0, 90.0),
            ];
            let forms: Vec<_> = legs.into_iter().chain([top]).collect();
            shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &shapes(&forms))
        };
        let low = 128.0 + 2.0 * SKIN;
        let under = after(&[table(low + 0.1)], [800.0, 1000.0, 5.0], EAST, 60);
        assert!(
            near(under.at[0], 1150.0) && near(under.at[2], SKIN),
            "{under:?}"
        );
        let stops = after(&[table(low - 0.5)], [800.0, 1000.0, 5.0], EAST, 60);
        assert!(stops.at[0] < 900.0, "{stops:?}");
        // On it, over its edge, and down.
        let world = World::flat(&[table(60.0)]);
        let on = world.resting([1000.0, 1000.0, 90.0]);
        assert!(
            near(on.at[2], 65.0 + SKIN) && on.at[..2] == [1000.0; 2],
            "{on:?}"
        );
        let down = world.after(on, EAST, 90);
        assert!(near(down.at[2], SKIN) && down.motion.on_ground, "{down:?}");
        // From below its top is a ceiling.
        let world = World::flat(&[table(150.0)]);
        let jump = Wish {
            walk: STILL,
            jump: true,
        };
        let jumps = world.step(world.resting([1000.0, 1000.0, 5.0]), jump);
        let way = world.go(jumps, STILL, 60);
        let highest = way.iter().map(|body| body.at[2]).fold(0.0, f32::max);
        assert!(near(highest, 150.0 - 128.0 - SKIN), "{highest}");
    }
}

/// A stair to the east without a bottom or sides: only what one sees when one walks up.
fn stair(steps: u16, high: f32, deep: f32) -> Form {
    let (mut points, mut triangles) = (Vec::new(), Vec::new());
    for step in 0..steps {
        let [x, z] = [f32::from(step) * deep, f32::from(step) * high];
        let first = step * 6;
        for corner in [[x, z], [x, z + high], [x + deep, z + high]] {
            points.extend([-100.0, 100.0].map(|y| [corner[0], y, corner[1]]));
        }
        for side in [first, first + 2] {
            triangles.extend([[side, side + 1, side + 3], [side, side + 3, side + 2]]);
        }
    }
    let shell = 0.0;
    Form::Mesh {
        points,
        triangles,
        shell,
    }
}

#[test]
fn a_stair_of_triangles_is_walked_up_and_down() {
    let stair = shapes(&[stair(10, 20.0, 32.0)]);
    let world = World::flat(&[shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &stair)]);
    let bottom = world.resting([900.0, 1000.0, 5.0]);
    let way = world.go(bottom, EAST, 68);
    assert!(way.iter().all(|body| body.motion.on_ground), "{way:?}");
    let top = way[67];
    assert!(
        near(top.at[2], 200.0 + SKIN) && near(top.at[0], 900.0 + 68.0 * 350.0 / 60.0),
        "{top:?}"
    );
    let way = world.go(top, WEST, 68);
    assert!(way.iter().all(|body| body.motion.on_ground), "{way:?}");
    let back = way[67];
    assert!(
        near(back.at[2], SKIN) && near(back.at[0], 900.0),
        "{back:?}"
    );
    // One whose steps are too high.
    let stair = shapes(&[self::stair(10, 29.0, 32.0)]);
    let stops = after(
        &[shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &stair)],
        [900.0, 1000.0, 5.0],
        EAST,
        60,
    );
    assert!(
        near(stops.at[0], 1000.0 - kept()) && near(stops.at[2], SKIN),
        "{stops:?}"
    );
}

#[test]
fn a_ramp_of_triangles_is_walked_up_when_it_is_not_too_steep() {
    for (rise, goes) in [
        (0.3, true),
        (1.0, true),
        (1.19, true),
        (1.21, false),
        (3.0, false),
    ] {
        let ramp = Form::Mesh {
            points: vec![
                [0.0, -100.0, 0.0],
                [0.0, 100.0, 0.0],
                [400.0, -100.0, 400.0 * rise],
                [400.0, 100.0, 400.0 * rise],
            ],
            triangles: vec![[0, 2, 3], [3, 1, 0]],
            shell: 0.0,
        };
        let world = World::flat(&[shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &shapes(&[ramp]))]);
        let way = world.go(world.resting([900.0, 1030.0, 5.0]), EAST, 60);
        assert!(
            way.iter().all(|body| body.motion.on_ground),
            "{rise}: {way:?}"
        );
        let end = way[59];
        if goes {
            // A slope makes nobody slower, and it holds the body by its round end.
            let above = (1.0 + rise * rise).sqrt() * kept() - 18.0;
            assert!(
                near(end.at[0], 1250.0) && near(end.at[1], 1030.0),
                "{rise}: {end:?}"
            );
            assert!(near(end.at[2], 250.0 * rise + above), "{rise}: {end:?}");
        } else {
            assert!(
                end.at[0] < 1000.0 && near(end.at[2], SKIN),
                "{rise}: {end:?}"
            );
        }
    }
}

#[test]
fn a_round_pillar_is_gone_around() {
    let ends = [[0.0, 0.0, 0.0], [0.0, 0.0, 200.0]];
    let around = std::iter::successors(Some([40.0_f32, 0.0]), |[x, y]| {
        // A 16th of a full turn.
        let (cos, sin) = (0.923_879_5, 0.382_683_43);
        Some([x * cos - y * sin, x * sin + y * cos])
    });
    let points = around
        .take(16)
        .flat_map(|[x, y]| [[x, y, -40.0], [x, y, 240.0]]);
    let pillars = [
        Form::Capsule { ends, radius: 40.0 },
        Form::Hull {
            points: points.collect(),
            shell: 0.0,
        },
    ];
    for pillar in pillars {
        let things = [shaped(
            1,
            [1000.0, 1000.0, 0.0],
            STRAIGHT,
            &shapes(&[pillar]),
        )];
        // A little beside its middle: along its side and on behind it.
        let world = World::flat(&things);
        let way = world.go(world.resting([900.0, 1008.0, 5.0]), EAST, 120);
        let end = way[119];
        assert!(
            end.at[0] > 1350.0 && (end.at[1] - 1040.0 - kept()).abs() < 0.5,
            "{end:?}"
        );
        assert!(way.iter().all(|body| near(body.at[2], SKIN)), "{way:?}");
        // Straight at it.
        let stops = after(&things, [900.0, 1000.0, 5.0], EAST, 60);
        assert!(
            near(stops.at[0], 960.0 - kept()) && near(stops.at[1], 1000.0),
            "{stops:?}"
        );
    }
}

#[test]
fn a_ball_is_a_wall_and_is_stood_on_and_slid_off() {
    let ball = |radius: f32, z: f32| {
        let ball = shapes(&[Form::Ball { radius }]);
        [shaped(1, [1000.0, 1000.0, z], STRAIGHT, &ball)]
    };
    // Its top is only 25 high. But one tick over it he would come down where it is steep, and there nobody stands.
    let low = after(&ball(20.0, 5.0), [900.0, 1000.0, 5.0], EAST, 60);
    assert!(
        (960.0..966.0).contains(&low.at[0]) && near(low.at[2], SKIN),
        "{low:?}"
    );
    let stops = after(&ball(60.0, 60.0), [900.0, 1000.0, 5.0], EAST, 60);
    assert!(
        near(stops.at[0], 940.0 - kept()) && near(stops.at[2], SKIN),
        "{stops:?}"
    );
    let on = after(&ball(60.0, 60.0), [1020.0, 1000.0, 130.0], STILL, 5);
    let high = ((60.0 + kept()).powi(2) - 400.0).sqrt() + 60.0 - 18.0;
    assert!(
        near(on.at[2], high) && on.at[..2] == [1020.0, 1000.0],
        "{on:?}"
    );
    let off = after(&ball(60.0, 60.0), [1070.0, 1000.0, 130.0], STILL, 5);
    assert!(near(off.at[2], SKIN) && off.at[0] > 1077.0, "{off:?}");
}

#[test]
fn a_seam_stops_nobody() {
    // A floor and a wall of tiles, all of one thing or each of its own, cut in triangles one way and the other.
    for way in WAYS {
        let floor = |x: f32, y: f32| way([x, y, -10.0], [x + 64.0, y + 64.0, 0.0]);
        let wall = |x: f32, z: f32| way([x, 300.0, z], [x + 64.0, 310.0, z + 64.0]);
        let tiles = (0..16_u8)
            .flat_map(|x| (0..10_u8).map(move |y| [f32::from(x) * 64.0, f32::from(y) * 64.0]));
        let forms: Vec<_> = tiles.flat_map(|[x, y]| [floor(x, y), wall(x, y)]).collect();
        let at = [1000.0, 1000.0, 100.0];
        let one = vec![shaped(1, at, STRAIGHT, &shapes(&forms))];
        let each = forms
            .iter()
            .zip(1..)
            .map(|(form, local)| shaped(local, at, STRAIGHT, &shapes(std::slice::from_ref(form))));
        for things in [one, each.collect()] {
            let world = World::new(None, &things);
            let start = world.resting([1050.0, 1100.0, 105.0]);
            let mut before = start;
            for body in world.go(start, [0.6, 0.8], 120) {
                let went = [body.at[0] - before.at[0], body.at[1] - before.at[1]];
                assert!(
                    body.motion.on_ground && near(body.at[2], 100.0 + SKIN),
                    "{body:?}"
                );
                assert!((went[0] - 3.5).abs() < 0.01, "{before:?} {body:?}");
                assert!(body.at[1] < 1300.0 - kept() + 0.05, "{body:?}");
                before = body;
            }
            assert!(near(before.at[1], 1300.0 - kept()), "{before:?}");
        }
    }
}

#[test]
fn a_plate_without_a_thickness_holds_from_above_and_from_below() {
    let forms = [
        Form::Box {
            half: [200.0, 200.0, 0.0],
            shell: 0.0,
        },
        hull([-200.0, -200.0, 0.0], [200.0, 200.0, 0.0]),
        crate_of_triangles([-200.0, -200.0, 0.0], [200.0, 200.0, 0.0]),
    ];
    for form in forms {
        let plate = shapes(&[form]);
        let world = World::new(None, &[shaped(1, [1000.0, 1000.0, 50.0], STRAIGHT, &plate)]);
        // As fast as a body falls.
        let motion = Motion {
            speed: [0.0, 0.0, -3500.0],
            on_ground: false,
        };
        let on = world.after(
            Body {
                at: [1010.0, 1020.0, 2000.0],
                motion,
            },
            STILL,
            60,
        );
        assert!(near(on.at[2], 50.0 + SKIN) && on.motion.on_ground, "{on:?}");
        assert_eq!(on.at[..2], [1010.0, 1020.0]);
        // Thrown up against it.
        let motion = Motion {
            speed: [0.0, 0.0, 3500.0],
            on_ground: false,
        };
        let way = world.go(
            Body {
                at: [1010.0, 1020.0, -1000.0],
                motion,
            },
            STILL,
            60,
        );
        let highest = way.iter().map(|body| body.at[2]).fold(f32::MIN, f32::max);
        assert!(near(highest, 50.0 - 128.0 - SKIN), "{highest}");
        // Against its edge: at the height of the middle of a body it is a wall.
        let world = World::flat(&[shaped(1, [1000.0, 1000.0, 60.0], STRAIGHT, &plate)]);
        let stops = world.after(world.resting([700.0, 1000.0, 5.0]), EAST, 60);
        assert!(near(stops.at[0], 800.0 - kept()), "{stops:?}");
    }
}

#[test]
fn a_mesh_with_holes_lets_through_what_fits() {
    // A floor of planks from the west to the east, with one gap to the north of the first and another one further on.
    let plank = |from: f32, to: f32| crate_of_triangles([-300.0, from, 0.0], [300.0, to, 0.0]);
    let floor = shapes(&[plank(0.0, 100.0), plank(130.0, 200.0), plank(240.0, 300.0)]);
    let world = World::flat(&[shaped(1, [1000.0, 1000.0, 200.0], STRAIGHT, &floor)]);
    let start = world.resting([1000.0, 1050.0, 205.0]);
    let way = world.go(start, [0.0, 0.5], 40);
    let lowest = way.iter().map(|body| body.at[2]).fold(f32::MAX, f32::min);
    assert!(way.iter().all(|body| body.motion.on_ground));
    // The gap is 30 wide, and the body sinks into it as far as its round end does.
    let sinks = kept() - (kept() * kept() - 15.0 * 15.0).sqrt();
    assert!((lowest - (200.0 + SKIN - sinks)).abs() < 1.5, "{lowest}");
    assert!(
        near(way[39].at[1], 1050.0 + 40.0 * 350.0 / 120.0) && near(way[39].at[2], 200.0 + SKIN)
    );
    // The second gap is wider than he is.
    let through = world.go(way[39], [0.0, 0.5], 90);
    assert!(near(through[89].at[2], SKIN), "{:?}", through[89]);
}

#[test]
fn whoever_starts_in_a_mesh_comes_out_on_the_nearer_side() {
    let motion = Motion::default();
    // A wall that is a single plate, along the Y axis and turned a little.
    for turn in [STRAIGHT, [0.1, 1.0]] {
        let wall = shapes(&[crate_of_triangles([0.0, -300.0, 0.0], [0.0, 300.0, 300.0])]);
        let world = World::flat(&[shaped(1, [1000.0, 1000.0, 0.0], turn, &wall)]);
        for (from, side) in [(-10.0, -1.0), (-0.1, -1.0), (0.1, 1.0), (10.0, 1.0)] {
            let at = [1000.0 + from, 1000.0, SKIN];
            let out = world.after(Body { at, motion }, STILL, 1);
            let [x, y] = [out.at[0] - 1000.0, out.at[1] - 1000.0];
            let [sin, cos] = if turn == STRAIGHT {
                [0.0, 1.0]
            } else {
                [0.198_019_8, 0.980_198]
            };
            assert!(near(x * cos + y * sin, side * kept()), "{from}: {out:?}");
        }
    }
    // A floor that goes through him.
    let floor = shapes(&[crate_of_triangles(
        [-300.0, -300.0, 0.0],
        [300.0, 300.0, 0.0],
    )]);
    for (high, end) in [
        (40.0, 40.0 + SKIN),
        (10.0, 10.0 + SKIN),
        (100.0, 100.0 - 128.0 - SKIN),
    ] {
        let world = World::new(
            None,
            &[shaped(1, [1000.0, 1000.0, 500.0 + high], STRAIGHT, &floor)],
        );
        let at = [1040.0, 1010.0, 500.0];
        let out = world.after(Body { at, motion }, STILL, 1);
        assert!(
            near(out.at[2], 500.0 + end) && out.at[..2] == at[..2],
            "{high}: {out:?}"
        );
    }
    // In a room of triangles he is in nothing.
    let room = shapes(&[crate_of_triangles(
        [-100.0, -100.0, 0.0],
        [100.0, 100.0, 200.0],
    )]);
    let world = World::new(None, &[shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &room)]);
    let stays = world.resting([1010.0, 1000.0, SKIN]);
    assert!(
        near(stays.at[2], SKIN) && stays.at[..2] == [1010.0, 1000.0],
        "{stays:?}"
    );
    let walks = world.after(stays, EAST, 60);
    assert!(near(walks.at[0], 1100.0 - kept()), "{walks:?}");
}

/// The middle of a body that walks along a wall of one plate can be exactly in the plane of the plate before he comes to it.
#[test]
fn the_edge_of_a_plate_is_a_wall_for_who_comes_exactly_in_its_plane() {
    let wall = shapes(&[crate_of_triangles([0.0, 0.0, 0.0], [300.0, 0.0, 300.0])]);
    let things = [shaped(1, [1000.0, 1000.0, 0.0], STRAIGHT, &wall)];
    let stops = after(&things, [900.0, 1000.0, 5.0], EAST, 60);
    assert!(
        near(stops.at[0], 1000.0 - kept()) && near(stops.at[1], 1000.0),
        "{stops:?}"
    );
}

#[test]
fn a_slope_of_land_and_a_thing_on_it_are_one_floor() {
    let hill = land(|x, _| f32::from(x) * 32.0);
    let house = shapes(&[hull([-100.0, -100.0, -100.0], [100.0, 100.0, 20.0])]);
    let world = World::new(
        Some(hill),
        &[shaped(1, [1000.0, 1000.0, 225.0], STRAIGHT, &house)],
    );
    let way = world.go(world.resting([800.0, 1000.0, 300.0]), EAST, 90);
    assert!(way.iter().all(|body| body.motion.on_ground), "{way:?}");
    let end = way[89];
    assert!(near(end.at[0], 800.0 + 525.0), "{end:?}");
}

/// One of the shapes that a file can have, of any size and also of none, around the middle of its thing.
fn any_form(rng: &mut Rng) -> Form {
    let mut number = |most: f32| {
        let step = u16::try_from(rng.below(2001)).unwrap();
        (f32::from(step) / 1000.0 - 1.0) * most
    };
    let kind = number(1.0);
    let flat = if number(1.0) > 0.6 { 0.0 } else { 1.0 };
    let mut point = || [number(80.0), number(80.0), number(80.0) * flat];
    let points: Vec<_> = (0..9).map(|_| point()).collect();
    let [half, ends] = [points[0].map(f32::abs), points[1]];
    let shell = number(1.0).max(0.0);
    let radius = number(50.0).abs();
    if kind < -0.6 {
        Form::Box { half, shell }
    } else if kind < -0.2 {
        Form::Ball { radius }
    } else if kind < 0.2 {
        Form::Capsule {
            ends: [ends, points[2]],
            radius,
        }
    } else if kind < 0.6 {
        Form::Hull { points, shell }
    } else {
        let triangles = [
            [0, 1, 2],
            [2, 1, 3],
            [3, 4, 5],
            [5, 6, 7],
            [7, 8, 0],
            [1, 1, 2],
        ]
        .to_vec();
        Form::Mesh {
            points,
            triangles,
            shell,
        }
    }
}

/// A thing that is so many times as large as its model is where a model would be that has all its numbers so many times as
/// large, skin included.
#[test]
fn a_grown_thing_is_as_solid_as_a_model_that_is_as_large() {
    let mut rng = Rng::new(571);
    let (mut met, mut narrow) = ([0; 5], 0);
    for case in 0..2000 {
        let size = [0.1, 0.5, 1.5, 3.0, 12.0][case % 5];
        let form = any_form(&mut rng);
        let model = |scale: f32| {
            let mut shape = shape(form.clone());
            (shape.place.scale, shape.place.translation) = (scale, [20.0 * scale, 0.0, 0.0]);
            let bodies = vec![SolidBody {
                shapes: vec![shape],
                ..SolidBody::default()
            }];
            Arc::new(Shapes::of(&SolidModel {
                bodies,
                ..SolidModel::default()
            }))
        };
        let mut number = |most: f32| {
            let step = u16::try_from(rng.below(2001)).unwrap();
            (f32::from(step) / 1000.0 - 1.0) * most
        };
        let models = [1.0, size].map(model);
        if models[0].left_out() != models[1].left_out() {
            // Whether a triangle is too narrow goes by the model, before the thing grows.
            narrow += 1;
            continue;
        }
        let mut thing = shaped(1, [1000.0, 1000.0, 200.0], STRAIGHT, &models[0]);
        thing.turn = [number(1.0), number(1.0), number(1.0), 1.0];
        (thing.size, thing.low, thing.high) = (size, [-10.0; 3], [10.0; 3]);
        let mut large = shaped(1, thing.at, STRAIGHT, &models[1]);
        large.turn = thing.turn;
        (large.low, large.high) = ([-10.0 * size; 3], [10.0 * size; 3]);
        let worlds = [thing, large].map(|thing| World::new(None, &[thing]));
        let reach = 60.0 * size + 40.0;
        let at = [
            1000.0 + number(reach),
            1000.0 + number(reach),
            150.0 + number(reach),
        ];
        let gaps = worlds.each_ref().map(|world| {
            let solids = world.solids(at);
            let area = Aabb::from_half_extents(Vector::ZERO, Vector::splat(4.0 * reach));
            let around = super::around(at, &area, &world.rules, &solids);
            let gaps = around.touching(Vector::ZERO, 2.0 * reach);
            let gaps = gaps.map(|(piece, gap)| (piece.bounds(), gap));
            gaps.collect::<Vec<_>>()
        });
        let [grown, large] = gaps;
        assert_eq!(grown.len(), large.len(), "{case}: {form:?}");
        for (grown, large) in grown.into_iter().zip(large) {
            // A point of a hull is on a grid of a thousandth of a unit in the model.
            let most = 0.01 + size / 256.0;
            let what = || format!("{case}, {size}: {form:?} {grown:?} {large:?}");
            let far = (grown.0.mins - large.0.mins)
                .abs()
                .max((grown.0.maxs - large.0.maxs).abs());
            assert!(far.max_element() < most, "{}", what());
            match (grown.1, large.1) {
                (Gap::At(one), Gap::At(other)) => {
                    met[case % 5] += 1;
                    assert!((one.distance - other.distance).abs() < most, "{}", what());
                }
                // Just at the middle of the body it is one of the two.
                (Gap::At(touch), Gap::Inside) | (Gap::Inside, Gap::At(touch)) => {
                    assert!(
                        touch.under.is_finite() && touch.distance < 2.0 * CLOSE,
                        "{}",
                        what()
                    );
                }
                (Gap::Inside, Gap::Inside) => {}
                (Gap::Far, _) | (_, Gap::Far) => panic!("{}", what()),
            }
        }
    }
    assert!(
        met.iter().all(|met| *met > 200) && narrow < 20,
        "{met:?} {narrow}"
    );
}

#[test]
fn a_small_and_a_large_thing_hold_a_body_where_their_sides_are() {
    // The box around what is drawn, and the same as a shape: 80 long, 40 wide and 20 high, on the place of the thing.
    let [low, high] = [[-40.0, -20.0, 0.0], [40.0, 20.0, 20.0]];
    let mut without = shaped(1, [1000.0; 3], STRAIGHT, &shapes(&[hull(low, high)]));
    without.shapes = None;
    (without.low, without.high) = (low, high);
    let with = WAYS.map(|way| shaped(1, [1000.0; 3], STRAIGHT, &shapes(&[way(low, high)])));
    for thing in with.into_iter().chain([without]) {
        for size in [0.5_f32, 1.0, 3.0] {
            // It stands on the ground, a quarter turn to the left.
            let thing = Thing {
                at: [1000.0, 1000.0, 0.0],
                turn: [0.0, 0.0, 1.0, 1.0],
                size,
                ..thing.clone()
            };
            let world = World::flat(&[thing]);
            let on = world.resting([1000.0, 1000.0, 20.0 * size + 5.0]);
            assert!(near(on.at[2], 20.0 * size + SKIN), "{size}: {on:?}");
            // The long way is from the south to the north now.
            let edge = |way: usize, half: f32| {
                let mut from = [1000.0, 1000.0, 5.0];
                from[way] += half * size + 30.0;
                let mut walk = STILL;
                walk[way] = -1.0;
                (
                    world.after(world.resting(from), walk, 20),
                    half * size + kept(),
                )
            };
            for (way, half) in [(0, 20.0), (1, 40.0)] {
                // Who falls on it just inside its edge stands on it, and who falls beside it stands on the ground.
                let falls = |far: f32| {
                    let mut from = [1000.0, 1000.0, 20.0 * size + 5.0];
                    from[way] += half * size + far;
                    world.resting(from).at[2]
                };
                assert!(near(falls(-1.0), 20.0 * size + SKIN), "{size}, {way}");
                assert!(near(falls(kept() + 1.0), SKIN), "{size}, {way}");
            }
            // The others are so low that who walks against them steps onto them.
            if size > 1.0 {
                for (way, half) in [(0, 20.0), (1, 40.0)] {
                    let (stops, far) = edge(way, half);
                    assert!(near(stops.at[way], 1000.0 + far), "{size}: {stops:?}");
                }
            }
        }
    }
}

#[test]
fn a_size_that_is_none_holds_nobody() {
    let crate_ = shapes(&[hull([-40.0; 3], [40.0; 3])]);
    for size in [
        f32::NAN,
        f32::INFINITY,
        -1.0,
        0.0,
        f32::MIN_POSITIVE,
        1.0 / 1024.0,
        f32::MAX,
    ] {
        let mut thing = shaped(1, [1000.0, 1000.0, 300.0], STRAIGHT, &crate_);
        thing.size = size;
        let boxed = Thing {
            shapes: None,
            ..thing.clone()
        };
        for thing in [thing, boxed] {
            let world = World::flat(&[thing]);
            let falls = world.resting([1000.0, 1000.0, 400.0]);
            assert!(near(falls.at[2], SKIN), "{size}: {falls:?}");
        }
    }
    // Its shapes would reach further than any world.
    let mut thing = shaped(1, [1000.0, 1000.0, 300.0], STRAIGHT, &crate_);
    thing.size = 20_000.0;
    let falls = World::flat(&[thing]).resting([1000.0, 1000.0, 400.0]);
    assert!(near(falls.at[2], SKIN), "{falls:?}");
}

/// Any body anywhere in a full world of any shapes: it never comes into anything, it always is somewhere, and nothing throws
/// it.
#[test]
fn a_body_that_goes_anywhere_never_comes_into_a_shape() {
    let mut left = 0;
    for seed in 1..=36 {
        // The things of the last twelve worlds are smaller and larger than their models.
        let sizes = match seed {
            1..=24 => [1.0; 3],
            25..=32 => [0.4, 1.6, 2.5],
            _ => [0.01, 0.06, 4.0],
        };
        let mut rng = Rng::new(seed);
        let models: Vec<_> = (0..20)
            .map(|_| {
                let forms = [any_form(&mut rng), any_form(&mut rng)];
                let body = SolidBody {
                    shapes: forms.map(shape).to_vec(),
                    ..SolidBody::default()
                };
                let bodies = vec![body];
                let shapes = Shapes::of(&SolidModel {
                    bodies,
                    ..SolidModel::default()
                });
                left += shapes.left_out().len();
                Arc::new(shapes)
            })
            .collect();
        let mut number = |most: f32| {
            let step = u16::try_from(rng.below(2001)).unwrap();
            (f32::from(step) / 1000.0 - 1.0) * most
        };
        let (grid, corner) = if seed % 2 == 0 {
            ([0, 0], [0.0, 0.0])
        } else {
            ([31, -32], [126_976.0, -131_072.0])
        };
        let things: Vec<_> = (0..120)
            .zip(models.iter().cycle())
            .map(|(local, model)| {
                let at = [
                    corner[0] + 1000.0 + number(600.0),
                    corner[1] + 1000.0 + number(600.0),
                    number(150.0),
                ];
                let mut thing = shaped(local, at, STRAIGHT, model);
                thing.turn = [number(1.0), number(1.0), number(1.0), 1.0];
                thing.size = sizes[local as usize % 3];
                // Some have no shape left, and then there is the box.
                (thing.low, thing.high) = ([-10.0; 3], [10.0; 3]);
                thing
            })
            .collect();
        let world = World::default().with(grid, Some(land(|_, _| 0.0)), &things);
        let mut body = Body {
            at: [corner[0] + 1000.0, corner[1] + 1000.0, 1000.0],
            motion: Motion::default(),
        };
        let mut walk = STILL;
        let mut was_free = true;
        let (mut since, mut left) = (0, body.at);
        for tick in 0..1200 {
            if tick % 40 == 0 {
                let home = [0, 1].map(|axis| (corner[axis] + 1000.0 - body.at[axis]) / 600.0);
                walk = [number(1.0) + home[0], number(1.0) + home[1]];
            }
            let jump = number(1.0) > 0.95;
            let before = body;
            body = world.step(body, Wish { walk, jump });
            let what = || format!("seed {seed} tick {tick}: {before:?} {body:?}");
            assert!(
                body.at.iter().all(|number| number.is_finite()),
                "{}",
                what()
            );
            // No further than it falls and than a step is high.
            let far = (0..3).map(|axis| (body.at[axis] - before.at[axis]).powi(2));
            let speed = before
                .motion
                .speed
                .iter()
                .map(|speed| speed * speed)
                .sum::<f32>();
            let most = speed.sqrt() / 60.0 + 350.0 / 60.0 + 30.0;
            assert!(far.sum::<f32>().sqrt() < most || !was_free, "{}", what());
            let far = (0..3).map(|axis| (body.at[axis] - left[axis]).abs());
            if body.motion.on_ground || far.fold(0.0, f32::max) > 4.0 {
                (since, left) = (tick, body.at);
            }
            assert!(tick - since < 60, "{} hangs", what());
            assert!(body.at[2] > -0.1, "{} is under the ground", what());
            let solids = world.solids(body.at);
            let around = super::near(body.at, Vector::ZERO, 0.0, &world.rules, 0.1, &solids);
            let free = around
                .touching(Vector::ZERO, world.rules.radius)
                .next()
                .is_none();
            assert!(free || !was_free, "{} is in something", what());
            was_free = free;
        }
    }
    assert!(left > 20, "{left}");
}

/// Who has come to rest on anything stays there to the last bit, so that nobody has to be told of him.
#[test]
fn whoever_stands_on_a_shape_does_not_tremble() {
    let mut rng = Rng::new(514);
    let mut stands = 0;
    for case in 0..400 {
        let form = loop {
            let form = any_form(&mut rng);
            let body = SolidBody {
                shapes: vec![shape(form.clone())],
                ..SolidBody::default()
            };
            let bodies = vec![body];
            let model = SolidModel {
                bodies,
                ..SolidModel::default()
            };
            let shapes = Shapes::of(&model);
            if !shapes.is_empty() {
                break Arc::new(shapes);
            }
        };
        let mut number = |most: f32| {
            let step = u16::try_from(rng.below(2001)).unwrap();
            (f32::from(step) / 1000.0 - 1.0) * most
        };
        let mut thing = shaped(1, [1000.0, 1000.0, 200.0], STRAIGHT, &form);
        thing.turn = [number(1.0), number(1.0), number(1.0), 1.0];
        thing.size = [1.0, 1.0, 0.4, 2.5][case % 4];
        let world = World::flat(&[thing]);
        let from = [1000.0 + number(20.0), 1000.0 + number(20.0), 400.0];
        let motion = Motion::default();
        let rests = world.after(Body { at: from, motion }, STILL, 180);
        if rests.motion.on_ground {
            stands += u32::from(rests.at[2] > 10.0);
            let way = world.go(rests, STILL, 5);
            assert!(
                way.iter().all(|body| *body == rests),
                "{case}: {rests:?} {way:?}"
            );
        }
    }
    assert!(stands > 100, "{stands}");
}
