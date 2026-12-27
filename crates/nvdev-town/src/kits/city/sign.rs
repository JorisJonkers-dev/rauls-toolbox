// SPDX-License-Identifier: GPL-3.0-only

//! Words on the houses: flat letters, open trays with a glass tube in each, and letters as tall as a person on a frame.

use super::look;
use crate::form::{Build, Plane, Point, Tint, UP, WHITE, plus};
use crate::kit::{Kind, Lamp, State, Surface};
use crate::letters::{Text, plate, tray};

/// A plane that somebody reads who stands before the piece: to the right is to the west.
pub(super) const fn reads(from: Point) -> Plane {
    Plane {
        from,
        right: [-1.0, 0.0, 0.0],
        on: UP,
        up: [0.0, 0.0, -1.0],
    }
}

/// The same for who comes along the wall from where `x` is small, or from the other end.
pub(super) const fn sideways(from: Point, west: bool) -> Plane {
    let side = if west { 1.0 } else { -1.0 };
    Plane {
        from,
        right: [0.0, 0.0, side],
        on: UP,
        up: [-side, 0.0, 0.0],
    }
}

/// Whether what glows on a piece of this state burns.
pub(super) const fn burns(state: State) -> bool {
    matches!(state, State::Kept | State::Worn)
}

/// A lamp of the kit: it burns while it is kept, flickers when it is worn, and is dead after that.
pub(super) fn lamp(state: State, colour: [u8; 3], radius: f32) -> Kind {
    Kind::Lamp(Lamp {
        colour,
        radius,
        flickers: state == State::Worn,
        burns: burns(state),
    })
}

/// The glass of a tube: it glows, or it is grey and empty.
pub(super) fn tube(state: State, colour: [u8; 3], lit: bool) -> (Surface, Tint) {
    if lit && burns(state) {
        (look::glow(colour), WHITE)
    } else {
        (look::enamel(state), [176, 168, 158])
    }
}

/// Which letters of a sign are still there: some fell, more of them in a worse state.
fn there(b: &mut Build, letter: usize) -> bool {
    letter == 0 || !b.gone([0.0, 0.04, 0.16, 0.45])
}

/// Flat letters on a wall.
pub(super) fn flat(
    b: &mut Build,
    text: &Text,
    plane: &Plane,
    [thick, deep]: [f32; 2],
    paint: (Surface, Tint),
) {
    let mut last = usize::MAX;
    let mut here = true;
    for stroke in &text.strokes {
        if stroke.letter != last {
            last = stroke.letter;
            here = there(b, last);
        }
        if here {
            b.on(paint.0, paint.1, |part| {
                stroke.solid(part, plane, &plate(thick, deep, deep * 0.2));
            });
        }
    }
}

/// Open trays with a tube in each.
pub(super) fn trays(
    b: &mut Build,
    text: &Text,
    plane: &Plane,
    [wide, deep]: [f32; 2],
    body: Tint,
    colour: [u8; 3],
) {
    let section = tray(wide, deep);
    let mut last = usize::MAX;
    let [mut here, mut lit] = [true, true];
    for stroke in &text.strokes {
        if stroke.letter != last {
            last = stroke.letter;
            here = there(b, last);
            lit = last == 0 || !b.gone([0.0, 0.3, 1.0, 1.0]);
        }
        if !here {
            continue;
        }
        let surface = look::enamel(b.state);
        b.on(surface, body, |part| stroke.solid(part, plane, &section));
        let (surface, tint) = tube(b.state, colour, lit);
        b.on(surface, tint, |part| {
            stroke.tube(part, plane, deep * 0.6, wide * 0.09 + 0.004, 4);
        });
    }
}

/// Letters on a frame of iron behind them, as they stand on a roof. Gives nothing: the frame begins at 0.
pub(super) fn on_a_frame(b: &mut Build, text: &Text, plane: &Plane, high: f32, foot: f32) {
    let back = plane.up.map(|n| -n);
    let half = text.wide / 2.0;
    let mut x = -half - 0.2;
    let iron = look::rust();
    while x < half + 0.3 {
        let from = plane.point([x, -foot], -0.12);
        let top = plane.point([x, high * 0.94], -0.12);
        let behind = plus(plus(from, back, 1.5), plane.on, 0.0);
        b.on(iron, WHITE, |part| {
            part.tube(&[(from, 0.035), (top, 0.03)], 4);
            part.tube(&[(plus(top, plane.on, -0.3), 0.028), (behind, 0.028)], 4);
        });
        x += 1.45;
    }
    for y in [-0.12, high * 0.5, high * 0.92] {
        b.on(iron, WHITE, |part| {
            part.tube(
                &[
                    (plane.point([-half - 0.3, y], -0.09), 0.03),
                    (plane.point([half + 0.3, y], -0.09), 0.03),
                ],
                4,
            );
        });
    }
}
