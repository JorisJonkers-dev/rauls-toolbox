// SPDX-License-Identifier: GPL-3.0-only

//! Where a thing is held while the wind moves the rest of it.

use super::facts::{Bounds, Part};

/// Where a thing is fastened.
///
/// Left and right are the two ends of its longer side, along X or along Y: the left one has the smaller numbers. Up is Z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Fastened {
    /// Along its upper edge.
    Top,
    /// Along its left edge.
    Left,
    /// Along its right edge.
    Right,
    /// Along its lower edge: its foot.
    Bottom,
    /// At its corners.
    Corners,
    /// At the two ends of its longer side.
    Ends,
    /// At one place.
    Point {
        /// The place, in the space of the model and in units of the plugin files.
        at: [f32; 3],
        /// The line about which it can swing, as a direction of any length. Nothing when it can swing every way.
        about: Option<[f32; 3]>,
    },
}

/// How near something has to be to an edge, as a share of the size of the cloth.
const NEAR: f32 = 0.1;
/// How much of an edge has to be held.
const HELD: f32 = 0.5;

/// Where a cloth is held: at the edge along which the rest of the model lies.
///
/// A cloth that lies more than it hangs, such as a roof, is held at its corners. One without anything at an edge hangs from its
/// upper edge. The lower edge is never the answer, because no cloth stands.
pub(super) fn of_cloth(cloth: &Bounds, rest: &[&Part]) -> Fastened {
    let [x, y, height] = cloth.size();
    let (along, across) = if x >= y { (0, 1) } else { (1, 0) };
    if x.min(y) > height {
        return Fastened::Corners;
    }
    // The share of an edge that others touch. The edge is at `end` of the axis `edge` and goes along the axis `way`.
    let held = |edge: usize, end: f32, way: usize| {
        let near = NEAR * cloth.size()[edge];
        let deep = NEAR * cloth.size()[along];
        let near_edge = |other: &Bounds| {
            let [low, high] = [other.min, other.max];
            low[edge] <= end + near
                && high[edge] >= end - near
                && low[across] <= cloth.max[across] + deep
                && high[across] >= cloth.min[across] - deep
        };
        let touching = rest
            .iter()
            .map(|part| &part.bounds)
            .filter(|one| near_edge(one));
        let shares = touching.map(|other| {
            let from = other.min[way].max(cloth.min[way]);
            let to = other.max[way].min(cloth.max[way]);
            (to - from).max(0.0) / cloth.size()[way].max(f32::MIN_POSITIVE)
        });
        shares.sum::<f32>()
    };
    let top = held(2, cloth.max[2], along);
    let left = held(along, cloth.min[along], 2);
    let right = held(along, cloth.max[along], 2);
    if top >= HELD || left.max(right) < HELD {
        Fastened::Top
    } else if left.min(right) >= HELD {
        Fastened::Corners
    } else if left > right {
        Fastened::Left
    } else {
        Fastened::Right
    }
}

/// The place from which parts hang that no joint holds: the middle of what is uppermost.
pub(super) fn uppermost(parts: &[&Part]) -> Fastened {
    let highest = parts.iter().max_by(|a, b| a.top[2].total_cmp(&b.top[2]));
    Fastened::Point {
        at: highest.map_or([0.0; 3], |part| part.top),
        about: None,
    }
}
