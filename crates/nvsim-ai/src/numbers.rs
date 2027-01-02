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

/// How far from his mark somebody can be who still sits there. The longest way of an animation from a mark to the place
/// where one rests is less than 80 units, and whoever was put farther away by a script does not sit there any more.
pub const SEAT: f64 = 128.0;

/// By how much a mark of a piece of furniture can be from where it was when somebody took it, and still count as the
/// same place. Physics can nudge a piece by a unit, and two meshes seldom fit to the last bit, so a nudge must not make
/// somebody stand up and sit down again; the distance is less than a step of a stair, so a piece that is raised,
/// lowered or shifted by a hundred units counts as moved.
pub const MOVED: f64 = 16.0;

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

/// How many steps all searches of one tick make together. A step looks at one place, so this bounds what a tick can cost:
/// about a thousandth of a second. The README has the numbers.
pub const STEPS_IN_A_TICK: u32 = 1600;

/// How many steps a search makes at most. After that the place is too far away. It is more than the largest worldspace
/// needs for a way through a town, and it bounds the memory of a search.
pub const STEPS_OF_A_SEARCH: u32 = 200_000;

/// How near to a place somebody has to be to have arrived there. A person who walks makes 3 units in a tick, so nobody
/// steps over it, and it is less than a body is wide.
///
/// How near is near enough in the game is not known: the request is `actor-task-arrival`.
pub const ARRIVED: f64 = 12.0;

/// How near to the place in front of a door somebody has to be to use it.
///
/// The 64 units are a choice of this engine and no rule of the game. A door holds whoever walks into it, and nothing says how
/// thick it is, so its place on the ground can be nearer to it than a body comes. Whoever walks straight there is within this
/// before the door holds him.
///
/// That a door is used from a triangle of the ground is `[documented]`: claim C17 of `specs/world/ground-for-paths.md`. That
/// a person walks to it and is gone there is a `[hypothesis]`, C19, and the request is `actor-path-door`.
pub const AT_A_DOOR: f64 = 64.0;

/// How many markers a patrol has at most. A longer row is cut, so that a plugin cannot make a tick last.
pub const MARKS_OF_A_PATROL: usize = 1000;

/// How long somebody waits at a marker at most, in ticks: an hour.
pub const LONGEST_WAIT: u32 = 60 * 60 * 60;

/// How often a point for somebody who wanders is drawn before he stays where he is for a while.
pub const DRAWS: u32 = 16;

/// How often a person looks whether another task has come, in ticks: 5 seconds. Everybody has his own moment in that time,
/// so a town does not choose in one tick.
///
/// How often it is in the game is not known: claim C4 of `specs/actors/tasks-of-a-person.md`, with the request
/// `actor-task-choice`.
pub const CHOICE: u64 = 300;

/// How long somebody who wanders stands before he goes on, in ticks: from 2 to 8 seconds.
///
/// That he stands for some seconds is a `[hypothesis]`: claim C22 of the same page, with the request `actor-task-wander`.
pub const PAUSE: [u32; 2] = [120, 480];

/// Which part of the full speed a person walks with, of 255. The full speed of `nvsim-physics` is 350 units in a second,
/// so this is about 150, or 2.5 in a tick.
///
/// How fast people walk in the game is not known: claim C28 of the same page, with the request `actor-task-arrival`.
pub const WALK: u8 = 110;

/// How far a person turns in a tick, in steps of which a whole turn has 65,536: a whole turn in a second.
pub const TURN_IN_A_TICK: u16 = 1092;

/// How often a person who walks looks whether he comes nearer, in ticks, and by how much his way has to be shorter then. He
/// walks about 150 units in that time.
pub const LOOK_AT: u64 = 60;
/// See [`LOOK_AT`].
pub const NEARER: f64 = 32.0;

/// How many ways to one goal a person takes that he cannot walk to their end, before he gives up.
pub const WAYS_TO_A_GOAL: u8 = 5;

/// How long somebody stands who has given up, in ticks: 10 seconds. Then he tries again.
pub const GIVEN_UP: u64 = 600;
