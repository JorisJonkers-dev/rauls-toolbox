// SPDX-License-Identifier: GPL-3.0-only

//! Where streets meet and where they end: a crossing of four and of three arms, the round kerb at a corner, and a road that
//! breaks off under the sand.

use super::net::{
    Dice, Flat, Look, Net, Point, Strip, apart, lump, mix, parts, push, scatter, shade, steps,
    tuft, unit, wander, wave,
};
use super::road::{
    Bed, Begins, COUNTY, SAND, TAR, TOWN, aside, from_afar, inner, oil, on_sand, sand, surface,
};
use super::section::{
    HALF, KERB, LONG, RADIUS, SHOULDER, STRIP, WALK, WIDE, beside, county, crossing, street, verge,
};
use super::side::{Kerb, OVER_LAND, Slab, earth, kerbs, slabs};
use crate::kit::{MODULE, Name, Part, Piece, Solid, State, sine_and_cosine};
use crate::map::noise::smooth;

/// From the middle of a crossing to where its kerbs are straight.
pub(super) const CORNER: f32 = HALF + RADIUS;
/// From there to its end is one module more, for the stop lines.
pub(super) const REACH: f32 = CORNER + MODULE;
/// From the middle of the county road to where a street that leaves it begins.
pub(super) const STEM: f32 = 10.5 * MODULE;

/// How far a place is from the round kerb of a corner, which is at the same distance to both sides.
fn from_corner(x: f32, z: f32) -> f32 {
    let [x, z] = [x.abs(), z.abs()];
    if x > CORNER {
        HALF - z
    } else if z > CORNER {
        HALF - x
    } else {
        apart([x, z], [CORNER, CORNER]) - RADIUS
    }
}

/// Points along the quarter of a circle around this middle, towards these signs.
fn arc(middle: Flat, towards: Flat, all: &mut Vec<Flat>) {
    all.extend(parts(9).map(|part| {
        let [sine, cosine] = sine_and_cosine(part * std::f32::consts::FRAC_PI_2);
        [
            middle[0] + towards[0] * RADIUS * cosine,
            middle[1] + towards[1] * RADIUS * sine,
        ]
    }));
}

/// Points along both kerbs of a straight arm.
fn straight(from: f32, to: f32, across: bool, all: &mut Vec<Flat>) {
    for part in parts(2) {
        let along = mix(from, to, part);
        for side in [-HALF, HALF] {
            all.push(if across { [side, along] } else { [along, side] });
        }
    }
}

/// Alder Street and Second Street.
const FOUR: Bed = Bed {
    long: [-REACH, REACH],
    half: HALF,
    bands: &[[-REACH, REACH]],
    section: |at| crossing(at[0], at[1]),
    free: |at| {
        let far = at[0].abs().max(at[1].abs());
        (1.0 - smooth(far, 4.6, 5.8)) * smooth(from_corner(at[0], at[1]), 0.35, 0.95)
    },
    inner: |at| {
        let far = at[0].abs().max(at[1].abs());
        1.0 - smooth(far, REACH - 0.8, REACH)
    },
    edge: |at| from_corner(at[0], at[1]),
    arcs: || {
        let mut all = Vec::new();
        for x in [-1.0, 1.0] {
            for z in [-1.0, 1.0] {
                arc([x * CORNER, z * CORNER], [-x, -z], &mut all);
            }
        }
        for side in [-1.0, 1.0] {
            straight(side * CORNER, side * REACH, true, &mut all);
            straight(side * CORNER, side * REACH, false, &mut all);
        }
        all
    },
    within: |at| from_corner(at[0], at[1]) > 0.0,
    oil: |at| 0.6 * oil(at[1], 3.35).max(oil(at[0], 3.35)),
    drift: [0.034, 0.95, 0.08],
    ragged: [false; 2],
    skids: false,
};

/// How high the asphalt is where Alder Street leaves the county road, which goes along X.
fn mouth(at: Flat) -> f32 {
    let far = at[1].abs();
    let road = if far < WIDE {
        county(at[1])
    } else {
        verge(far - WIDE, false)
    };
    let part = smooth(-at[1], SHOULDER, CORNER);
    mix(road, street(at[0]), part)
}

fn from_edge(at: Flat) -> f32 {
    let [x, z] = at;
    if z < -CORNER {
        HALF - x.abs()
    } else if z < -SHOULDER {
        apart([x.abs(), z], [CORNER, -CORNER]) - RADIUS
    } else {
        WIDE - z
    }
}

const THREE: Bed = Bed {
    long: [-CORNER, CORNER],
    half: WIDE,
    bands: &[[-STEM, WIDE]],
    section: mouth,
    free: |at| {
        let ends = smooth(CORNER - at[0].abs(), 0.0, 0.8) * smooth(at[1], -CORNER, 1.0 - CORNER);
        ends * smooth(from_edge(at), 0.3, 0.9)
    },
    inner: |at| smooth(CORNER - at[0].abs(), 0.0, 0.8) * smooth(at[1], -STEM, 0.8 - STEM),
    edge: from_edge,
    arcs: || {
        let mut all = Vec::new();
        for x in [-1.0, 1.0] {
            arc([x * CORNER, -CORNER], [-x, 1.0], &mut all);
        }
        straight(-CORNER, -STEM, true, &mut all);
        all.extend(parts(30).map(|part| [mix(-CORNER, CORNER, part), WIDE]));
        all
    },
    within: |at| from_edge(at) > 0.0,
    oil: |at| {
        if at[1].abs() < WIDE {
            oil(at[1], WIDE)
        } else {
            0.0
        }
    },
    drift: [0.030, 0.9, 0.08],
    // The street comes from the north, and the south is the edge of the road as it is everywhere.
    ragged: [false, true],
    skids: false,
};

/// Where a road that ends breaks off, by the place across.
fn breaks(across: f32) -> f32 {
    2.1 + 0.8 * wave([across, 3.0], 1.9, 77) + 0.35 * wave([across, 9.0], 0.5, 78)
}

fn teeth(half: f32) -> Vec<Flat> {
    let count = steps(2.0 * half / 0.22);
    parts(count)
        .map(|part| {
            let across = mix(-half, half, part);
            [breaks(across), across]
        })
        .collect()
}

/// It goes down where it breaks off.
fn sinks(at: Flat) -> f32 {
    0.16 * smooth(at[0], 0.8, 3.0)
}

/// How far the earth at the end of a road goes down at its edges, in metres. The land lies as low as this below it.
const DOWN: f32 = 0.55;

const TOWN_END: Bed = Bed {
    section: |at| street(at[1]) - sinks(at),
    inner: |at| smooth(at[0], 0.0, 0.8),
    free: |at| {
        0.8 * smooth(at[0], 0.0, 0.8) * (1.0 - smooth(at[1].abs(), HALF - 0.95, HALF - 0.35))
    },
    arcs: || teeth(HALF),
    within: |at| at[0] < breaks(at[1]),
    ..TOWN
};

const COUNTY_END: Bed = Bed {
    section: |at| county(at[1]) - 1.6 * sinks(at),
    inner: |at| smooth(at[0], 0.0, 0.8),
    free: |at| 0.8 * smooth(at[0], 0.0, 0.8) * (1.0 - smooth(at[1].abs(), WIDE - 0.6, WIDE - 0.3)),
    arcs: || teeth(WIDE),
    within: |at| at[0] < breaks(at[1]),
    ragged: [false; 2],
    ..COUNTY
};

/// A mesh for the physics of what is not flat: that of the ground without its small holes.
fn solid(bed: &Bed) -> Solid {
    let mut points = scatter(
        [bed.long[0], bed.bands[0][0]],
        [bed.long[1], bed.bands[bed.bands.len() - 1][1]],
        [8, 8],
        &mut Dice::new(1),
    );
    points.retain(|at| (bed.within)(*at));
    points.extend((bed.arcs)());
    let net = Net::over(&points, bed.section, bed.within);
    let number = |n: usize| u32::try_from(n).expect("a crossing has few points");
    let triangles = net.triangles.iter().map(|three| three.map(number));
    Solid::Mesh(net.at.clone(), triangles.collect())
}

/// From afar: the same ground with few points.
fn far(bed: &Bed, state: State) -> Part {
    let mut part = Part::new(slabs(state));
    let Solid::Mesh(points, triangles) = solid(bed) else {
        return part;
    };
    for at in points {
        let look = Look {
            uv: slabs(state).uv(at[0], at[2]),
            tint: shade(from_afar(state, 1.0), 1.0, 1.0),
        };
        push(&mut part, at, [0.0, 1.0, 0.0], look);
    }
    part.triangles = triangles;
    part
}

/// The film of sand on a crossing, which is the last of its parts.
fn film(near: &mut [Part]) -> &mut Part {
    near.last_mut().expect("a road has parts")
}

/// Seams of tar across the arms of a crossing, where the next piece begins.
fn seams(film: &mut Part, ends: &[[Flat; 2]], nets: &[Net], seed: u32) {
    let mut dice = Dice::new(seed);
    for [from, to] in ends {
        let way = wander(*from, *to, 0.16, 0.18, &mut dice);
        let strip = Strip {
            way: &way,
            half: &|part| 0.009 + 0.005 * wave([part * 60.0, 1.0], 1.0, seed),
            soft: 1.2,
            above: 0.007,
            tint: shade(TAR, 1.0, 0.85),
        };
        strip.draw(film, |at| nets[0].height(at), on_sand);
    }
}

/// The crossing of two streets of the town. It is a square whose corner is at 0, 0; the round corners are pieces of their
/// own.
pub(super) fn cross_4(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let (mut near, nets) = surface(state, &FOUR, 1, Begins::Within, seed);
    let wide = HALF - 0.32;
    let ends = [-1.0, 1.0].map(|side| {
        let x = side * (REACH - 0.02);
        [[[x, -wide], [x, wide]], [[-wide, x], [wide, x]]]
    });
    seams(film(&mut near), &ends.concat(), &nets, seed + 1);
    let mut piece = Piece::new(name);
    piece.near = near;
    piece.far = vec![far(&FOUR, state)];
    piece.solid = vec![solid(&FOUR)];
    aside(&mut piece, [REACH, REACH]);
    piece
}

/// Where a street of the town leaves the county road, to the north of it. The county road goes along +X from X 0, and its
/// middle is at Z 0.
pub(super) fn cross_3(name: Name, seed: u32) -> Piece {
    let state = name.state;
    let (mut near, nets) = surface(state, &THREE, 1, Begins::Within, seed);
    let wide = HALF - 0.32;
    let north = 0.02 - STEM;
    let mut ends = vec![[[-wide, north], [wide, north]]];
    ends.extend([-1.0, 1.0].map(|side| {
        let x = side * (CORNER - 0.02);
        [[x, -WIDE], [x, WIDE]]
    }));
    // Where the asphalt of the street was laid against that of the road.
    ends.push([[-CORNER + 0.6, -WIDE - 0.1], [CORNER - 0.6, -WIDE - 0.1]]);
    seams(film(&mut near), &ends, &nets, seed + 1);
    let mut piece = Piece::new(name);
    piece.near = near;
    piece.far = vec![far(&THREE, state)];
    piece.solid = vec![solid(&THREE)];
    aside(&mut piece, [CORNER, 0.0]);
    piece
}

/// The end of a road: it breaks off, and earth and sand have come over it.
pub(super) fn dead_end(name: Name, town: bool, seed: u32) -> Piece {
    let state = name.state;
    let bed = if town { &TOWN_END } else { &COUNTY_END };
    let (mut near, _) = surface(state, bed, 2, Begins::Within, seed);
    let mut dice = Dice::new(seed + 5);
    let half = bed.half;
    let mut ground = Part::new(earth());
    let out = half + if town { -0.02 } else { 1.7 };
    let height = |at: Flat| {
        let over = at[0] - breaks(at[1]);
        let end = smooth(at[0], 2.6, LONG + 1.4);
        let bank = 0.10 * (1.0 - end) * smooth(over, -0.3, 0.7);
        let low = (bed.section)([1.0, at[1].clamp(-half, half)]) - 0.13;
        let wide = 2.4 + 0.9 * wave([at[0], at[1].signum()], 1.6, seed + 7);
        let edge = smooth(out - at[1].abs(), 0.0, wide);
        // It goes into the land where the road is gone, so that no edge of it hangs over what lies lower.
        let past = smooth(over, -0.5, 0.5);
        mix(low, 0.02 + bank, past) - DOWN * end - (1.0 - edge) * mix(0.06, DOWN, past)
            + 0.03 * wave(at, 0.6, seed) * edge
    };
    let points = scatter(
        [0.9, -out],
        [LONG + 1.4, out],
        [12, steps(2.0 * out / 0.42)],
        &mut dice,
    );
    let net = Net::over(&points, height, |_| true);
    let look = |at: Point| Look {
        uv: earth().uv(at[0], at[2]),
        tint: shade(
            [0.97, 0.95, 0.92],
            0.92 + 0.08 * wave([at[0], at[2]], 0.7, seed),
            1.0,
        ),
    };
    net.draw(&mut ground, look, |_| true, |_| None);
    for _ in 0..26 {
        let across = dice.between(-0.95, 0.95) * half;
        let on = [breaks(across) + dice.between(-0.4, 1.5), across];
        let size = dice.between(0.03, 0.15);
        let light = dice.between(0.6, 0.95);
        lump(
            &mut near[0],
            [on[0], net.height(on), on[1]],
            size,
            light,
            &mut dice,
        );
    }
    let mut weeds = Part::new(sand());
    for _ in 0..18 {
        let across = dice.between(-0.98, 0.98) * half;
        let on = [breaks(across) + dice.between(0.0, 1.6), across];
        let tall = dice.between(0.1, 0.34);
        tuft(
            &mut weeds,
            [on[0], net.height(on), on[1]],
            tall,
            12,
            &mut dice,
        );
    }
    let mut over = Part::new(sand());
    let solid_at = |at: Flat| {
        let far = (at[0] - breaks(at[1])).abs();
        let ends = smooth(at[0], 0.9, 1.6) * (1.0 - smooth(at[0], LONG, LONG + 1.4));
        let sides = smooth(out - at[1].abs(), 0.0, 0.4);
        ends * sides
            * smooth(
                wave(at, 0.9, seed + 3) + 0.9 * (1.0 - smooth(far, 0.0, 1.2)),
                0.1,
                0.8,
            )
    };
    let top = Net::over(
        &points,
        |at| {
            let asphalt = if (bed.within)(at) {
                (bed.section)(at) + 0.02
            } else {
                -1.0
            };
            net.height(at).max(asphalt) + 0.008 + 0.05 * solid_at(at)
        },
        |_| true,
    );
    let look = |at: Point| Look {
        uv: on_sand([at[0], at[2]]),
        tint: shade(SAND, 0.95, solid_at([at[0], at[2]])),
    };
    top.draw(
        &mut over,
        look,
        |at| solid_at([at[0], at[2]]) > 0.03,
        |_| None,
    );
    near.extend([ground, weeds, over]);
    let mut piece = Piece::new(name);
    piece.near = near;
    piece.far = vec![far(bed, state)];
    piece.solid = vec![solid(bed)];
    aside(&mut piece, [0.0, half]);
    piece
}

/// Which arm of a corner is the county road, which has no kerb.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Arm {
    Neither,
    /// The one that goes on along +X.
    AlongX,
    /// The one that goes on along +Z.
    AlongZ,
}

/// The round kerb of a corner, with the strip and the walk behind it. The straight kerbs that it joins would meet at 0, 0,
/// and it lies on the side of +X and +Z.
pub(super) fn corner(name: Name, arm: Arm, seed: u32) -> Piece {
    let state = name.state;
    let mut dice = Dice::new(seed);
    let long = RADIUS * std::f32::consts::FRAC_PI_2;
    // Along the kerb from the arm along X to the one along Z.
    let bend = |along: f32, across: f32| -> Flat {
        let [sine, cosine] = sine_and_cosine(along / RADIUS);
        let far = RADIUS - across;
        [RADIUS - sine * far, RADIUS - cosine * far]
    };
    // At the county road the kerb goes down into the shoulder.
    let to_road = |at: Flat| match arm {
        Arm::Neither => 0.0,
        Arm::AlongX => smooth(at[0], 0.0, RADIUS),
        Arm::AlongZ => smooth(at[1], 0.0, RADIUS),
    };
    let floor = |at: Flat| match arm {
        Arm::Neither => street(HALF),
        // The place on the piece where the street leaves the road.
        Arm::AlongX => mouth([HALF + at[0], -SHOULDER - at[1]]),
        Arm::AlongZ => mouth([HALF + at[1], -SHOULDER - at[0]]),
    };
    let low = |along: f32| {
        let at = bend(along, 0.0);
        0.9 * smooth(to_road(at), 0.45, 0.95)
    };
    let mut stone = Part::new(kerbs(state));
    // A kerb has the street on its left. So this one goes from the arm along Z to the one along X, against `bend`.
    let kerb = Kerb {
        long,
        low: &|along| low(long - along),
        state,
        seed: seed + 1,
        bend: &|along, across| bend(long - along, across),
        floor: &|along, across| {
            let at = bend(long - along, across);
            floor(at)
                + if arm == Arm::Neither {
                    street(HALF + across) - street(HALF)
                } else {
                    0.0
                }
        },
    };
    kerb.draw(&mut stone);

    // The walk around the corner: one slab at the corner of the lot, and one at each arm.
    let mut walk = Part::new(slabs(state));
    let far = |at: Flat| at[0].min(at[1]);
    let sinks = |at: Flat| 0.03 * smooth(to_road(at), 0.5, 1.0);
    let top = |at: Flat| beside(far(at).clamp(STRIP, WALK - 1e-3)) - sinks(at) * 0.5;
    let much = match state {
        State::Kept => 0.003,
        State::Worn => 0.009,
        State::Broken | State::Ruined => 0.012,
    };
    let places = [
        ([STRIP, STRIP], [WALK, WALK], Arm::Neither),
        ([WALK, STRIP], [RADIUS, WALK], Arm::AlongX),
        ([STRIP, WALK], [WALK, RADIUS], Arm::AlongZ),
    ];
    for (number, (from, to, side)) in (0_u32..).zip(places) {
        if side == arm && arm != Arm::Neither && state >= State::Broken {
            continue;
        }
        let slab = Slab {
            from,
            to,
            up: dice.between(-0.6, 0.8) * much,
            leans: [0, 1].map(|_| dice.between(-1.0, 1.0) * much),
            look: dice.below(16),
            light: dice.between(0.84, 1.0),
            cut: (state > State::Kept && number == 0)
                .then(|| [dice.between(0.35, 0.65), 0.6 * much]),
            seed: seed + 10 + number,
        };
        slab.draw(&mut walk, &top);
    }

    // Earth between the kerb and the walk, and behind the walk.
    let mut ground = Part::new(earth());
    let round = |at: Flat| RADIUS - apart(at, [RADIUS, RADIUS]);
    let open = |at: Flat| {
        let front = far(at) < STRIP + 0.02 && round(at) > KERB - 0.03;
        front || far(at) > WALK - 0.03
    };
    let up = |at: Flat| {
        let near = smooth(round(at), KERB, KERB + 0.4) * smooth(STRIP - far(at), 0.0, 0.3);
        let ends = inner(at[0].min(RADIUS), RADIUS + 0.8) * inner(at[1].min(RADIUS), RADIUS + 0.8);
        let kerb = mix(
            beside(far(at).clamp(0.0, WALK)),
            floor(at) + 0.04,
            smooth(to_road(at), 0.55, 1.0),
        );
        kerb - 0.012 - 0.012 * near + 0.014 * ends * wave(at, 0.5, seed)
    };
    let mut points = scatter([0.0, 0.0], [RADIUS, RADIUS], [11, 11], &mut dice);
    points.extend(parts(14).map(|part| bend(part * long, KERB - 0.012)));
    for part in parts(8) {
        let on = mix(STRIP + 0.018, RADIUS, part);
        points.extend([[on, STRIP + 0.018], [STRIP + 0.018, on]]);
    }
    points.extend([
        [WALK - 0.02, WALK - 0.02],
        [RADIUS, WALK - 0.02],
        [WALK - 0.02, RADIUS],
    ]);
    points.retain(|at| round(*at) > KERB - 0.02 || far(*at) > WALK - 0.03);
    let net = Net::over(&points, up, open);
    let look = |at: Point| {
        let at = [at[0], at[2]];
        let edge = 0.2 * (1.0 - smooth((round(at) - KERB).min(STRIP - far(at)).abs(), 0.0, 0.15));
        Look {
            uv: earth().uv(at[0] + 1.3, at[1] + 0.4),
            tint: shade(
                [0.97, 0.95, 0.93],
                0.92 + 0.08 * wave(at, 0.6, seed + 2) - edge,
                1.0,
            ),
        }
    };
    let behind = |at: Point| at[0].min(at[2]) > WALK - 0.1;
    net.draw(&mut ground, look, |at| !behind(at), |_| None);
    // Sand behind the walk, which gets thin where the land begins.
    let mut film = Part::new(sand());
    let mut sheet = net.clone();
    for at in sheet.at.iter_mut().filter(|at| behind(**at)) {
        at[1] = at[1].max(OVER_LAND);
    }
    let look = |at: Point| {
        let at = [at[0], at[2]];
        Look {
            uv: on_sand(at),
            tint: shade(
                SAND,
                0.94,
                0.96 * (1.0 - smooth(far(at), WALK + 0.1, RADIUS - 0.05)),
            ),
        }
    };
    sheet.draw(&mut film, look, behind, |_| None);
    let mut weeds = Part::new(sand());
    let (count, high) = match state {
        State::Kept => (3_u8, 0.13),
        State::Worn => (6, 0.20),
        State::Broken | State::Ruined => (9, 0.30),
    };
    for number in 0..count {
        let along = dice.between(0.1, 0.9) * long;
        let on = if number % 3 == 0 {
            [WALK + 0.05, WALK + 0.05].map(|n| n + dice.between(0.0, 0.4))
        } else {
            bend(along, KERB + dice.between(0.0, 0.25))
        };
        let tall = high * dice.between(0.4, 1.0);
        let blades = 7 + dice.below(5);
        tuft(
            &mut weeds,
            [on[0], net.height(on), on[1]],
            tall,
            blades,
            &mut dice,
        );
    }

    let mut piece = Piece::new(name);
    piece.far = vec![corner_far(state, &floor, &bend, long)];
    piece.solid = vec![corner_solid(&floor, &bend, long)];
    piece.near = vec![stone, walk, ground, weeds, film];
    piece
}

/// From afar: a fan from the lot to the kerb.
fn corner_far(
    state: State,
    floor: &dyn Fn(Flat) -> f32,
    bend: &dyn Fn(f32, f32) -> Flat,
    long: f32,
) -> Part {
    let mut part = Part::new(slabs(state));
    for (at, up) in fan(floor, bend, long) {
        let look = Look {
            uv: slabs(state).uv(at[0], at[1]),
            tint: shade([1.0, 0.92, 0.82], 0.72, 1.0),
        };
        push(&mut part, [at[0], up, at[1]], unit([0.02, 1.0, 0.02]), look);
    }
    part.triangles = (1..6).map(|n| [0, n, n + 1]).collect();
    for three in &mut part.triangles {
        let [a, b, c] = three.map(|n| part.at[n as usize]);
        if (b[2] - a[2]) * (c[0] - a[0]) < (b[0] - a[0]) * (c[2] - a[2]) {
            three.swap(1, 2);
        }
    }
    part
}

fn fan(
    floor: &dyn Fn(Flat) -> f32,
    bend: &dyn Fn(f32, f32) -> Flat,
    long: f32,
) -> Vec<(Flat, f32)> {
    let mut all = vec![([RADIUS, RADIUS], 0.0)];
    all.extend(parts(5).map(|part| {
        let at = bend(part * long, 0.02);
        (at, floor(at).max(-0.01))
    }));
    all
}

fn corner_solid(floor: &dyn Fn(Flat) -> f32, bend: &dyn Fn(f32, f32) -> Flat, long: f32) -> Solid {
    let points = fan(floor, bend, long)
        .into_iter()
        .map(|(at, up)| [at[0], up.max(0.0), at[1]]);
    Solid::Mesh(points.collect(), (1..6).map(|n| [0, n, n + 1]).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arms_of_a_crossing_are_as_high_as_the_streets_that_come() {
        for state in State::ALL {
            let four = cross_4(Name::new("streets", "cross_4", state), 3);
            let three = cross_3(Name::new("streets", "cross_3", state), 3);
            for (piece, axis, at, middle) in [
                (&four, 0, 0.0, REACH),
                (&four, 2, 2.0 * REACH, REACH),
                (&three, 2, -STEM, CORNER),
            ] {
                assert_eq!(piece.near.iter().find_map(Part::problem), None);
                let points = piece.near[0].at.iter();
                let end: Vec<_> = points.filter(|on| (on[axis] - at).abs() < 1e-3).collect();
                assert!(end.len() > 5);
                for on in end {
                    let across = on[2 - axis] - middle;
                    assert!((on[1] - street(across)).abs() < 1e-3, "{state:?} {on:?}");
                }
            }
            for on in three.near[0]
                .at
                .iter()
                .filter(|on| on[0] < 1e-3 && on[2].abs() < WIDE)
            {
                assert!((on[1] - county(on[2])).abs() < 1e-3, "{on:?}");
            }
        }
    }

    #[test]
    fn a_road_that_ends_begins_like_the_others_and_goes_under() {
        for (town, bed) in [(true, &TOWN), (false, &COUNTY)] {
            let piece = dead_end(Name::new("streets", "dead_end", State::Ruined), town, 4);
            assert_eq!(piece.near.iter().find_map(Part::problem), None);
            let asphalt = &piece.near[0].at;
            for on in asphalt.iter().filter(|on| on[0] < 1e-3) {
                let should = (bed.section)([0.0, on[2] - bed.half]);
                assert!((on[1] - should).abs() < 1e-3, "{on:?}");
            }
            // The earth over it ends below the land, on all three sides.
            let earth = &piece.near[piece.near.len() - 3].at;
            let out = earth.iter().map(|on| on[2]).fold(f32::MIN, f32::max);
            let first = earth.iter().map(|on| on[2]).fold(f32::MAX, f32::min);
            let edge = |on: &&Point| {
                on[0] > LONG + 1.3 || (on[0] > 3.6 && (on[2] > out - 0.02 || on[2] < first + 0.02))
            };
            let edges: Vec<_> = earth.iter().filter(edge).collect();
            assert!(edges.len() > 20, "{}", edges.len());
            assert!(edges.iter().all(|on| on[1] < -0.4), "{edges:?}");
        }
    }
}
