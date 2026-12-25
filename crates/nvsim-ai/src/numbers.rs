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

/// How far the middle of a body has to be from a wall: the radius of the bodies of `nvsim-physics`.
pub const BODY: f64 = 18.0;

/// How far a way keeps from the ends of a side that it crosses, so that a [`BODY`] does not scrape along a corner. A side that has no room for that at both ends is crossed in its middle, and so far in front of a
/// door a person stands to use it.
///
/// That a way keeps the radius of the body away from corners is a `[hypothesis]`: claim C26 of
/// `specs/world/ground-for-paths.md`, with the request `actor-path-cost`.
pub const KEPT_FROM_A_CORNER: f64 = 24.0;

/// How much higher or lower something can be and still be on the same floor. Less than any two floors of a house are apart,
/// and more than ground for paths can lie above or below the floor.
pub const STOREY: f64 = 100.0;

/// By how much two heights of one place can differ that are on the same ground: two meshes seldom fit to the last bit where
/// they meet. It is less than a step of a stair, so a stage never counts as the floor in front of it.
pub const SAME_FLOOR: f64 = 16.0;

/// How much a step costs on ordinary ground, on preferred ground and in water.
///
/// A cost is a length times one of these. So a person takes preferred ground when the way over it is no more than a third
/// longer, and goes through water when the way round is more than four times as long. Nobody walks into deep water for a
/// short cut, and everybody gets out of it.
///
/// That length counts, that preferred ground is cheaper and that water is dearer is a `[hypothesis]`: claims C21, C22 and
/// C26 of `specs/world/ground-for-paths.md`, with the request `actor-path-cost`. How much is ours.
pub const ORDINARY: u64 = 4;
/// See [`ORDINARY`].
pub const PREFERRED: u64 = 3;
/// See [`ORDINARY`].
pub const WATER: u64 = 16;

/// How many steps all searches of one tick make together. A step looks at one place, so this bounds what a tick can cost.
pub const STEPS_IN_A_TICK: u32 = 400;

/// How many steps a search makes at most. After that the place is too far away. It is more than the largest worldspace
/// needs for a way through a town, and it bounds the memory of a search.
pub const STEPS_OF_A_SEARCH: u32 = 200_000;

/// How near to a place somebody has to be to have arrived there. A person who walks makes 3 units in a tick, so nobody
/// steps over it, and it is less than a body is wide.
///
/// How near is near enough in the game is not known: the request is `actor-task-arrival`.
pub const ARRIVED: f64 = 12.0;

/// How many markers a patrol has at most. A longer row is cut, so that a plugin cannot make a tick last.
pub const MARKS_OF_A_PATROL: usize = 1000;

/// How long somebody waits at a marker at most, in ticks: an hour.
pub const LONGEST_WAIT: u32 = 60 * 60 * 60;

/// How often a point for somebody who wanders is drawn before he stays where he is for a while.
pub const DRAWS: u32 = 16;
