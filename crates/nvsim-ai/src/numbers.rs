// SPDX-License-Identifier: GPL-3.0-only

//! Every number that this engine chose for people who walk.
//!
//! No page gives one of them, so none says anything about the game. Each stands here once and has the name of the
//! observation request that can replace it. Lengths are in the unit of a plugin file, times in ticks, of which a second
//! has 60.

/// How many steps of the cost a unit of length has. A cost is a whole number, so two ways are never compared by the last
/// bit of a fraction.
pub const STEPS_IN_A_UNIT: f64 = 16.0;

/// How far from the ground a place can be so that the nearest triangle still stands for it. It is the height of a body: a
/// person who stands on a kerb, or a marker that hangs a little over the floor, is on the ground.
pub const OFF_THE_GROUND: f64 = 128.0;

/// How far a way keeps from the ends of a side that it crosses, so that the body of a person, whose radius is 18, does not
/// scrape along a corner. A side that has no room for that at both ends is crossed in its middle, and so far in front of a
/// door a person stands to use it.
///
/// That a way keeps the radius of the body away from corners is a `[hypothesis]`: claim C26 of
/// `specs/world/ground-for-paths.md`, with the request `actor-path-cost`.
pub const KEPT_FROM_A_CORNER: f64 = 24.0;
