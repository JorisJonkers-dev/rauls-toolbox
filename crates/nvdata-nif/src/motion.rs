// SPDX-License-Identifier: GPL-3.0-only
//! The animations of a file as plain data: sequences with a track for each thing that they move, and the value of a
//! track at a time.
//!
//! What is known of these blocks is in `specs/nif/skins-and-animations.md`, and the claims C14 to C37 here are its
//! claims.

mod maths;
pub(crate) mod read;
mod value;
pub(crate) mod write;

use crate::file::NifFile;
use crate::links::{Links, Result};
use crate::model::LeftOut;
pub use value::Pose;

/// The largest number that a key, a tangent, a point of a spline or a value may have, on either side of 0. With it no
/// value of a track is ever too large for its type. The number is a choice of this reader: `[hypothesis]` no animation
/// of the game or of a mod comes near it.
pub const LARGEST: f32 = 1e9;

/// The animations of a file. An animation file has one as a rule, and a model may have several.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Motion {
    /// The sequences, in the order of the file.
    pub sequences: Vec<Sequence>,
    /// The interpolators of a kind that is not known, and the notes of the sequences, each block once.
    pub left_out: Vec<LeftOut>,
}

/// One animation (claim C15).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sequence {
    /// Its name. It can be empty.
    pub name: String,
    /// How much it counts beside others.
    pub weight: f32,
    /// What comes after its end.
    pub repeat: Repeat,
    /// How fast it runs, where 1 is the speed of its times.
    pub frequency: f32,
    /// The time at which it starts, in seconds, as all times here.
    pub start: f32,
    /// The time at which it ends.
    pub stop: f32,
    /// The name of the node that takes the movement that adds up. It can be empty.
    pub accumulation_root: String,
    /// The marks in it, in the order of the file.
    pub text_keys: Vec<TextKey>,
    /// What it moves, in the order of the file.
    pub tracks: Vec<Track>,
}

/// What comes after the end of a sequence (claim C17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Repeat {
    /// It begins again.
    Loop,
    /// It runs back, and then forth again.
    BackAndForth,
    /// It stays as it ended.
    #[default]
    Stay,
}

/// A mark in a sequence (claim C18).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextKey {
    /// When.
    pub time: f32,
    /// The text of the file. It can have several lines.
    pub text: String,
}

/// One thing that a sequence moves.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Track {
    /// What.
    pub target: Target,
    /// How much it matters beside a track of another sequence with the same target: more, the larger it is.
    pub priority: u8,
    /// How. Nothing when the file names no interpolator here, or one of a kind that is not known, which is then in
    /// [`Motion::left_out`].
    pub movement: Option<Movement>,
}

/// The names by which a track finds what it moves (claim C16). Each can be empty.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Target {
    /// The node or the shape.
    pub node: String,
    /// The type of its property, when it is the property that changes.
    pub property: String,
    /// The type of the controller, which says what the value is for.
    pub controller: String,
    /// Which controller of that type.
    pub controller_id: String,
    /// Which value of that controller.
    pub interpolator_id: String,
}

/// What a track gives for each time (claim C19).
#[derive(Debug, Clone, PartialEq)]
pub enum Movement {
    /// The place of a node.
    Transform(TransformTrack),
    /// A number.
    Number(Channel<1>),
    /// Three numbers.
    Point(Channel<3>),
    /// Red, green, blue and alpha.
    Colour(Channel<4>),
    /// On or off.
    Switch(Switch),
}

/// The value of a track at a time. Nothing stands for a track that says nothing about it, so that what it moves stays
/// as it is (claim C21).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    /// The place of a node.
    Transform(Pose),
    /// A number.
    Number(Option<f32>),
    /// Three numbers.
    Point(Option<[f32; 3]>),
    /// Red, green, blue and alpha.
    Colour(Option<[f32; 4]>),
    /// On or off.
    Switch(Option<bool>),
}

/// The three parts of the place of a node, each on its own.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TransformTrack {
    /// The move.
    pub translation: Channel<3>,
    /// The turn.
    pub rotation: Rotation,
    /// The scale, the same in all directions.
    pub scale: Channel<1>,
}

/// Numbers that change with the time.
#[derive(Debug, Clone, PartialEq)]
pub struct Channel<const N: usize> {
    /// What they are without a curve. Nothing when the file has none (claim C20), or something that is no number up to
    /// [`LARGEST`].
    pub rest: Option<[f32; N]>,
    /// How they change.
    pub curve: Option<Curve<N>>,
}

impl<const N: usize> Default for Channel<N> {
    fn default() -> Self {
        Self {
            rest: None,
            curve: None,
        }
    }
}

/// A turn that changes with the time. Four numbers are w, x, y and z (claim C32).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rotation {
    /// What it is without a curve, as [`Channel::rest`].
    pub rest: Option<[f32; 4]>,
    /// How it changes.
    pub curve: Option<Turning>,
}

/// On or off, changing with the time.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Switch {
    /// What it is without a key.
    pub rest: Option<bool>,
    /// The times and what it is from each of them on.
    pub keys: Vec<(f32, bool)>,
}

/// The way of numbers through the time. No key of a file is before the one in front of it. An empty list is no curve.
#[derive(Debug, Clone, PartialEq)]
pub enum Curve<const N: usize> {
    /// Straight from key to key.
    Linear(Vec<Key<N>>),
    /// A polynomial of the third degree from key to key, with tangents at both ends (claims C26 and C27).
    Hermite(Vec<TangentKey<N>>),
    /// The same with tangents that follow from the keys around (claims C28 and C29).
    Tbc(Vec<TbcKey<N>>),
    /// Each value stays until the next key.
    Step(Vec<Key<N>>),
    /// A B-spline.
    Spline(Spline<N>),
}

/// The way of a turn through the time (claims C24, C30 and C31).
#[derive(Debug, Clone, PartialEq)]
pub enum Turning {
    /// The shorter way from key to key at an even speed.
    Linear(Vec<Key<4>>),
    /// Kind 2, which has no tangents for turns. It gives the same values as [`Turning::Linear`].
    Quadratic(Vec<Key<4>>),
    /// The curve of [`Curve::Tbc`], brought to length 1.
    Tbc(Vec<TbcKey<4>>),
    /// Each value stays until the next key.
    Step(Vec<Key<4>>),
    /// Angles in radians about X, then Y, then Z. An axis without a curve does not turn.
    Angles([Option<Curve<1>>; 3]),
    /// A B-spline, brought to length 1.
    Spline(Spline<4>),
}

/// A value at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Key<const N: usize> {
    /// When.
    pub time: f32,
    /// What.
    pub value: [f32; N],
}

/// A value at a time, with tangents.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TangentKey<const N: usize> {
    /// When.
    pub time: f32,
    /// What.
    pub value: [f32; N],
    /// The tangent for the piece after the key, as a change over that whole piece (claim C27).
    pub forward: [f32; N],
    /// The one for the piece before it.
    pub backward: [f32; N],
}

/// A value at a time, with the three numbers of Kochanek and Bartels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TbcKey<const N: usize> {
    /// When.
    pub time: f32,
    /// What.
    pub value: [f32; N],
    /// How tight the curve is at the key: 1 stops there.
    pub tension: f32,
    /// Whether it follows the piece before the key (1) or the one after it (-1).
    pub bias: f32,
    /// Whether it has a corner at the key.
    pub continuity: f32,
}

/// An open uniform B-spline of the third degree (claims C33 to C37).
#[derive(Debug, Clone, PartialEq)]
pub struct Spline<const N: usize> {
    /// The time of its first point.
    pub start: f32,
    /// The time of its last point.
    pub stop: f32,
    /// The points that pull at it.
    pub points: Points<N>,
}

/// The points of a spline, as the file has them.
#[derive(Debug, Clone, PartialEq)]
pub enum Points<const N: usize> {
    /// As they are.
    Whole(Vec<[f32; N]>),
    /// As small numbers. Each stands for the offset plus half the range times the number divided by 32,767 (claim C35).
    Packed {
        /// What 0 stands for.
        offset: f32,
        /// How far 32,767 is from it.
        half_range: f32,
        /// The points.
        points: Vec<[i16; N]>,
    },
}

impl Motion {
    /// Reads the animations of a file. Bytes behind the footer are ignored, as
    /// [`NifFile::read_ignoring_trailing_bytes`] does it. A file without any is no error.
    ///
    /// # Errors
    /// See [`Motion::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The animations of a file that was read.
    ///
    /// # Errors
    /// [`ModelError::LaterGame`](crate::model::ModelError::LaterGame) for a file of a later game.
    /// [`ModelError::Block`](crate::model::ModelError::Block) when a block names one that is not there or is of
    /// another type, does not have the fields of its type, has a key before the one in front of it, keys of a kind that
    /// is not known, a curve that runs past its list, or a number that is none or is above [`LARGEST`], and when the
    /// animations of the file are larger than [`MAX_BYTES`](crate::MAX_BYTES).
    pub fn of(file: &NifFile) -> Result<Self> {
        let mut links = Links::new(file)?;
        let mut sequences = Vec::new();
        for block in 0..file.blocks.len() {
            if links.kind(block) == b"NiControllerSequence" {
                sequences.push(read::sequence(&mut links, block)?);
            }
        }
        Ok(Self {
            sequences,
            left_out: links.left_out,
        })
    }
}

#[cfg(test)]
mod tests;
