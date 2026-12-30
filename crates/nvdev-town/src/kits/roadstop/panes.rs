// SPDX-License-Identifier: GPL-3.0-only

//! Glass in frames: whole, cracked, or what is left of it, with boards over some of it, and blinds behind.

use super::dirt::dust;
use super::look;
use crate::form::{Build, Flat, Plane, Tint, WHITE, bar, boxed, count, face, plus, quad};
use crate::kit::State;

/// The plane of a window that faces the outside of a piece. To the right on it is to the east.
pub(super) const fn window(z: f32) -> Plane {
    Plane {
        from: [0.0, 0.0, z],
        right: [1.0, 0.0, 0.0],
        on: [0.0, 1.0, 0.0],
        up: [0.0, 0.0, -1.0],
    }
}

/// A pane between two corners, as far gone as its piece.
pub(super) fn pane(b: &mut Build, plane: &Plane, low: Flat, high: Flat) {
    let whole = !b.gone([0.02, 0.16, 0.72, 1.0]);
    let surface = look::glass(b.state);
    let back = plane.up.map(|n| -n);
    let corners = [low, [high[0], low[1]], high, [low[0], high[1]]];
    if whole {
        // The whole picture goes on each pane, so that its dirt lies in the corners, turned or not.
        let [near, far] = if b.dice.chance(0.5) {
            [0.0, 1.0]
        } else {
            [1.0, 0.0]
        };
        let places = [[near, 1.0], [far, 1.0], [far, 0.0], [near, 0.0]];
        b.on(surface, WHITE, |part| {
            for (toward, off) in [(plane.up, 0.0), (back, -0.004)] {
                let at = corners.map(|corner| plane.point(corner, off));
                quad(part, at, [toward; 4], places);
            }
        });
        if (high[1] - low[1]) > 0.5 {
            dust(b, plane, [low[0], high[0]], low[1], 0.2);
        }
        return;
    }
    if b.gone([0.0, 0.1, 0.3, 0.45]) {
        boards(b, plane, low, high);
        return;
    }
    // Shards stay in the frame, long and short.
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    let mut shards = Vec::new();
    for (a, c) in sides {
        let way = [c[0] - a[0], c[1] - a[1]];
        let long = (way[0] * way[0] + way[1] * way[1]).sqrt();
        let inward = [-way[1] / long, way[0] / long];
        let mut from = 0.0;
        while from < 1.0 {
            let to = (from + b.dice.from(0.07, 0.24)).min(1.0);
            let point =
                |part: f32, deep: f32| [0, 1].map(|n| a[n] + way[n] * part + inward[n] * deep);
            if !b.gone([0.0, 0.25, 0.4, 0.6]) {
                let deep = b.dice.roll();
                let deep = 0.02 + deep * deep * 0.3 * (high[1] - low[1]).min(high[0] - low[0]);
                let tip = point(b.dice.from(from, to), deep);
                shards.push([point(from, 0.0), point(to, 0.0), tip]);
            }
            from = to;
        }
    }
    b.on(surface, [214, 224, 220], |part| {
        for shard in shards {
            for (toward, off) in [(plane.up, 0.0), (back, -0.004)] {
                face(part, &shard.map(|point| plane.point(point, off)), toward);
            }
        }
    });
}

/// Boards that somebody nailed over a hole, no two alike.
pub(super) fn boards(b: &mut Build, plane: &Plane, low: Flat, high: Flat) {
    let timber = look::timber(State::Broken);
    let mut y = low[1] + 0.03;
    while y < high[1] - 0.08 {
        let wide = b.dice.from(0.12, 0.2);
        let [lift, tilt] = [b.dice.from(0.018, 0.035), b.dice.from(-0.035, 0.035)];
        let [left, right] = [b.dice.from(0.0, 0.09), b.dice.from(0.0, 0.09)];
        let light = b.dice.from(0.72, 1.0);
        if !b.dice.chance(0.14) {
            let middle = y + wide / 2.0;
            let from = plane.point([low[0] - 0.05 + left, middle - tilt], lift);
            let to = plane.point([high[0] + 0.05 - right, middle + tilt], lift);
            let tint = shade(light);
            b.on(timber, tint, |part| {
                bar(part, &boxed(0.022, wide, 0.004), from, to, plane.on);
            });
        }
        y += wide + b.dice.from(0.0, 0.05);
    }
}

/// White, this much darker.
pub(super) fn shade(light: f32) -> Tint {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is held between 0 and 255"
    )]
    let byte = (light * 255.0).clamp(0.0, 255.0) as u8;
    [byte; 3]
}

/// A blind of slats behind a window, let down as far as its cord held.
pub(super) fn blind(b: &mut Build, plane: &Plane, [left, right]: Flat, [low, high]: Flat) {
    let down = b.dice.from(0.25, 1.0);
    let askew = b.by([0.0, 0.05, 0.22, 0.4]) * b.dice.from(-1.0, 1.0);
    let number = 18;
    let lost = b.by([0.0, 0.05, 0.25, 0.6]);
    let enamel = look::enamel(b.state);
    for n in 0..number {
        let y = high - 0.03 - (high - low - 0.05) * down * count(n) / 17.0;
        let tilt = askew * count(n) / 17.0 * (right - left) * 0.5;
        if b.dice.chance(lost) {
            continue;
        }
        let light = b.dice.from(0.7, 0.95);
        let slat = [
            plane.point([left, y - tilt], 0.012),
            plane.point([right, y + tilt], 0.012),
            plane.point([right, y + tilt + 0.014], -0.012),
            plane.point([left, y - tilt + 0.014], -0.012),
        ];
        let toward = plus(plane.on, plane.up, 1.0);
        b.on(enamel, shade(light), |part| {
            face(part, &slat, toward);
            face(part, &slat, toward.map(|n| -n));
        });
    }
}

/// An upright or a level bar of a frame, flat on the plane.
pub(super) fn rail(b: &mut Build, plane: &Plane, from: Flat, to: Flat, [wide, deep]: Flat) {
    let ends = [from, to].map(|end| plane.point(end, 0.0));
    let up = plane.up;
    let metal = look::steel(b.state);
    b.on(metal, WHITE, |part| {
        // The section has its width along the plane and its depth out of it.
        bar(part, &boxed(wide, deep, 0.007), ends[0], ends[1], up);
    });
}
