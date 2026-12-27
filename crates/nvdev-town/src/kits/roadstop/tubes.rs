// SPDX-License-Identifier: GPL-3.0-only

//! Glass tubes that glow, and those that no longer do. A piece with a tube that burns is a lamp, and one without is dark.

use super::form::{Build, Flat, Plane, Point, Tint, UP, WHITE, crate_of, face, plus, unit};
use super::letters::{Stroke, curve, plate, ring};
use super::look;
use crate::kit::{Kind, Lamp, State, Surface};

/// How a lamp of this kit is in a state: it burns, it flickers, or it is dead.
pub(super) fn lamp(state: State, colour: [u8; 3], radius: f32) -> Kind {
    Kind::Lamp(Lamp {
        colour,
        radius,
        flickers: state == State::Worn,
        burns: burns(state),
    })
}

pub(super) fn burns(state: State) -> bool {
    state < State::Broken
}

/// The glass of a tube: it glows, or it is grey and empty.
pub(super) fn glass(state: State, colour: [u8; 3], lit: bool) -> (Surface, Tint) {
    if lit && burns(state) {
        (look::glow(colour), WHITE)
    } else {
        (look::enamel(state), [186, 176, 168])
    }
}

/// A tube along a wall from one point to another, on little stands, in lengths of four feet with black ends. `out` leads
/// away from the wall.
pub(super) fn along(b: &mut Build, path: &[Point], out: Point, colour: [u8; 3]) {
    for (number, pair) in path.windows(2).enumerate() {
        if b.gone([0.0, 0.0, 0.3, 0.7]) {
            stand(b, pair[0], out);
            continue;
        }
        // The first length always burns when the piece is a lamp.
        let dead = b.gone([0.0, 0.2, 1.0, 1.0]) && number > 0;
        let (surface, tint) = glass(b.state, colour, !dead);
        let way = unit(plus(pair[1], pair[0], -1.0));
        let [from, to] = [plus(pair[0], way, 0.02), plus(pair[1], way, -0.02)];
        let hang = if b.gone([0.0, 0.0, 0.15, 0.4]) {
            -0.12
        } else {
            0.0
        };
        let to = plus(to, UP, hang);
        let [first, last] = [plus(from, way, 0.05), plus(to, way, -0.05)];
        b.on(surface, tint, |part| {
            part.tube(&[(first, 0.0085), (last, 0.0085)], 6);
        });
        b.on(look::rubber(), WHITE, |part| {
            part.tube(&[(from, 0.0105), (first, 0.0105)], 6);
            part.tube(&[(last, 0.0105), (to, 0.0105)], 6);
        });
        for at in [plus(first, way, 0.08), plus(last, way, -0.08)] {
            stand(b, at, out);
        }
    }
}

/// A stand of glass with a foot of steel, on which a tube lies.
fn stand(b: &mut Build, at: Point, out: Point) {
    let foot = plus(at, out, -0.045);
    b.on(look::steel(b.state), WHITE, |part| {
        part.tube(
            &[
                (foot, 0.012),
                (plus(foot, out, 0.012), 0.008),
                (plus(at, out, -0.008), 0.004),
            ],
            5,
        );
    });
}

/// Letters as open trays with a tube in each. `front` is how deep a tray is. Gives how many letters burn.
pub(super) fn trays(
    b: &mut Build,
    strokes: &[Stroke],
    plane: &Plane,
    [wide, front]: [f32; 2],
    body: (Surface, Tint),
    colour: [u8; 3],
) -> usize {
    let section = super::letters::tray(wide, front);
    let mut burning = 0;
    let mut letter = usize::MAX;
    let [mut here, mut dead] = [true, false];
    let mut lean = 0.0;
    for stroke in strokes {
        if stroke.letter != letter {
            letter = stroke.letter;
            here = !b.gone([0.0, 0.0, 0.1, 0.35]) || letter == 0;
            dead = b.gone([0.0, 0.18, 1.0, 1.0]) && letter > 0;
            lean = b.by([0.0, 0.0, 0.05, 0.16]) * b.dice.from(-1.0, 1.0);
            burning += usize::from(here && !dead && burns(b.state));
        }
        if !here {
            continue;
        }
        // A letter that has come loose hangs from its left foot.
        let foot = stroke.points[0];
        let tipped = Plane {
            from: plus(
                plus(plane.from, plane.right, -lean * foot[1]),
                plane.on,
                lean * foot[0],
            ),
            right: plus(plane.right, plane.on, -lean),
            on: plus(plane.on, plane.right, lean),
            ..*plane
        };
        b.on(body.0, body.1, |part| stroke.solid(part, &tipped, &section));
        let (surface, tint) = glass(b.state, colour, !dead);
        if !b.gone([0.0, 0.0, 0.35, 0.75]) {
            b.on(surface, tint, |part| {
                stroke.tube(part, &tipped, front * 0.62, wide * 0.1 + 0.002, 5);
            });
        }
    }
    burning
}

/// The iron box that fed the tubes.
pub(super) fn feeder(b: &mut Build, at: Point) {
    let half = [0.16, 0.11, 0.09];
    b.on(look::zinc(b.state), [150, 146, 138], |part| {
        crate_of(part, plus(at, half, -1.0), plus(at, half, 1.0), 0.01);
    });
}

/// A plane that somebody reads who stands before the piece: to the right is to the west. `turned` is for its back.
pub(super) fn sheet(from: Point, turned: bool) -> Plane {
    let side = if turned { 1.0 } else { -1.0 };
    Plane {
        from,
        right: [side, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, side],
    }
}

/// The lines of the owl of Pallas, 1.3 wide: one line goes round both eyes and meets at the beak.
pub(super) fn owl_lines() -> [Vec<Flat>; 2] {
    let face = [
        [-0.56, -0.24],
        [-0.66, 0.1],
        [-0.52, 0.42],
        [-0.26, 0.48],
        [-0.06, 0.3],
        [0.0, 0.08],
    ];
    let other = face.iter().rev().skip(1).map(|[x, y]| [-x, *y]);
    let face: Vec<Flat> = face.iter().copied().chain(other).collect();
    [
        curve(&face, 3),
        vec![[-0.06, -0.1], [0.0, -0.26], [0.06, -0.1]],
    ]
}

/// The mark of Pallas: a calm owl of a few lines, all our own.
pub(super) fn owl(b: &mut Build, plane: &Plane, size: f32, lit: bool) {
    let line = |points: &[Flat], closed: bool| Stroke {
        points: points.iter().map(|at| at.map(|n| n * size)).collect(),
        closed,
        letter: 0,
    };
    let eyes = [-0.3, 0.3].map(|x| ring([x, 0.08], [0.17, 0.17], 18));
    b.on(look::enamel(b.state), WHITE, |part| {
        for points in owl_lines() {
            line(&points, false).solid(
                part,
                plane,
                &plate(0.08 * size, 0.03 * size.sqrt(), 0.004 * size),
            );
        }
        // Three feathers.
        for [x, y] in [[-0.22, -0.5], [0.22, -0.5], [0.0, -0.64]] {
            line(
                &[[x - 0.09, y + 0.04], [x, y - 0.05], [x + 0.09, y + 0.04]],
                false,
            )
            .solid(
                part,
                plane,
                &plate(0.05 * size, 0.02 * size.sqrt(), 0.003 * size),
            );
        }
    });
    b.on(look::enamel(b.state), look::AMBER, |part| {
        for eye in &eyes {
            let disc: Vec<Point> = eye
                .iter()
                .map(|at| plane.point(at.map(|n| n * size), 0.012 * size))
                .collect();
            face(part, &disc, plane.up);
        }
    });
    b.on(look::laminate(), look::BLACK, |part| {
        for x in [-0.3, 0.3] {
            let disc: Vec<Point> = ring([x * size, 0.08 * size], [0.085 * size; 2], 12)
                .iter()
                .map(|at| plane.point(*at, 0.018 * size))
                .collect();
            face(part, &disc, plane.up);
        }
    });
    if lit && !b.gone([0.0, 0.0, 0.4, 0.8]) {
        let (surface, tint) = glass(b.state, look::WARM, true);
        b.on(surface, tint, |part| {
            for eye in &eyes {
                line(eye, true).tube(part, plane, 0.055, 0.011, 6);
            }
        });
    }
}
