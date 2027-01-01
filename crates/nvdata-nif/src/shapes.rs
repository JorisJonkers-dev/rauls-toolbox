// SPDX-License-Identifier: GPL-3.0-only
//! The shapes of a model that change with the time, as its file says it: every controller that moves the corners of a
//! shape, with the shapes that it can take and the keys of their weights.
//!
//! What is known of these blocks is in `specs/nif/changing-shapes.md`, and the claims C1 to C8 here are its claims.
//! The numbers are those of the file; which shape is there at which time is worked out by [`Mover::at`] alone.
//! [`Model`](crate::model::Model) gives the parts of the same file that stand still, and
//! [`Motion`](crate::motion::Motion) the animations that move whole nodes.

mod read;
#[cfg(test)]
mod tests;
mod write;

use crate::file::NifFile;
use crate::links::Result;
use crate::model::LeftOut;
use crate::motion::Channel;
use crate::surface::Timing;

/// The shapes of a model that change.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shapes {
    /// One for each shape that such a controller moves, in the order of the tree of the model. Several shapes can name
    /// one controller, and it is here for each of them.
    pub movers: Vec<Mover>,
    /// What the file has besides them that could change a shape, each block once, in the order in which it was come
    /// upon.
    pub left_out: Vec<LeftOut>,
}

/// One shape that changes, by the keys of its file (claims C1 and C2).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mover {
    /// The number of the block of the shape that it moves in the file. It tells this mover from another of the same
    /// file, where a name can be empty or the same twice, and [`Model::of`](crate::model::Model::of) leaves out
    /// hidden, skinned and empty shapes, so the order of the parts is not the order of the shapes: whoever pairs a
    /// mover with a part walks the tree of the file and matches them by this number. A mover made in code names
    /// nothing with it.
    pub block: usize,
    /// The name of the shape that it moves. It can be empty, and the same twice: [`Mover::block`] tells them apart.
    pub shape: String,
    /// When it runs: the fields that every controller of the file has.
    pub timing: Timing,
    /// Whether the file says to work out the direction of each corner anew while the shape changes (claim C7).
    pub update_normals: bool,
    /// The one byte after the link to the data. The description of the format names it `Always Update`, and no page
    /// says what the game does with it: nothing here rests on it (see the open questions of the spec).
    pub always: bool,
    /// Whether the vectors of a morph are the way from the corner that stands still, and not the place that it takes
    /// (claim C6).
    pub relative: bool,
    /// The shapes that it can take, in the order of the file (claim C3).
    pub morphs: Vec<Morph>,
}

/// One shape that a [`Mover`] can take (claim C3).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Morph {
    /// Its name. It can be empty.
    pub name: String,
    /// How much it counts beside the others, as the file says it beside the link to the keys: the number without a
    /// curve (claim C2).
    pub weight: f32,
    /// How much it counts at a time, by the keys of the file. Nothing when the file names no interpolator there, or
    /// one that does not read or does not give one number, which is then named (claim C4).
    pub keys: Option<Channel<1>>,
    /// One vector for each corner of the shape that stands still (claims C3 and C6).
    pub vectors: Vec<[f32; 3]>,
}

impl Shapes {
    /// Reads the changing shapes of a file. Bytes behind the footer are ignored, as
    /// [`NifFile::read_ignoring_trailing_bytes`] does it. A file without any is no error.
    ///
    /// # Errors
    /// See [`Shapes::of`], and those of the container.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(&NifFile::read_ignoring_trailing_bytes(bytes)?)
    }

    /// The changing shapes of a file that was read. A block that is damaged or of a kind that is not known is left out
    /// by name, or is there as far as it reads and is named too.
    ///
    /// # Errors
    /// [`ModelError::LaterGame`](crate::model::ModelError::LaterGame) for a file of a later game.
    /// [`ModelError::Block`](crate::model::ModelError::Block) when the tree of the model is damaged: a block is in it
    /// twice, which could be a circle, or names one that is not there, and when the changing shapes of the file are
    /// larger than [`MAX_BYTES`](crate::MAX_BYTES).
    pub fn of(file: &NifFile) -> Result<Self> {
        read::shapes(file)
    }
}

impl Mover {
    /// How much each morph counts at a time (claim C5). Before its first key a channel has the value of the first, and
    /// after its last that of the last, as it is for a [track](crate::motion::Track::at); a morph without one counts
    /// as the file says beside its link.
    ///
    /// The same mover and time give the same bits on every system, and every number is finite for a mover that was
    /// read.
    #[must_use]
    pub fn weights(&self, time: f32) -> Vec<f32> {
        self.morphs.iter().map(|morph| morph.at(time)).collect()
    }

    /// The shape at a time: the place of each corner of the shape that stands still, changed by every morph as much as
    /// it counts (claim C6). Nothing when a morph does not name the same number of corners as the shape that stands
    /// still. Every number of the place is held within [`LARGEST`](crate::motion::LARGEST): the kinds of keys with
    /// tension and bias can give a weight that no file holds, and a place beyond every number counts as the largest.
    ///
    /// The same mover and time give the same bits on every system.
    #[must_use]
    pub fn at(&self, rest: &[[f32; 3]], time: f32) -> Option<Vec<[f32; 3]>> {
        let weights = self.weights(time);
        let fits = self
            .morphs
            .iter()
            .all(|morph| morph.vectors.len() == rest.len());
        if !fits {
            return None;
        }
        // The ways that the morphs name are added; the places that they name are mixed with the one that stands
        // still, by their weights (claim C6). One round in 64 bits, as it is for the value of a track.
        let share: f64 = if self.relative {
            0.0
        } else {
            weights.iter().copied().map(f64::from).sum()
        };
        let places = (0..rest.len()).map(|corner| {
            let mut place = rest[corner].map(f64::from);
            if !self.relative {
                place = place.map(|number| number * (1.0 - share));
            }
            for (morph, weight) in self.morphs.iter().zip(&weights) {
                for (axis, number) in place.iter_mut().enumerate() {
                    *number += f64::from(*weight) * f64::from(morph.vectors[corner][axis]);
                }
            }
            place
        });
        let limit = f64::from(crate::motion::LARGEST);
        #[allow(clippy::cast_possible_truncation)]
        // The place is held within `LARGEST` before it is made small.
        Some(
            places
                .map(|place| place.map(|number| number.clamp(-limit, limit) as f32))
                .collect(),
        )
    }
}

impl Morph {
    /// How much it counts at a time. See [`Mover::weights`].
    #[must_use]
    pub fn at(&self, time: f32) -> f32 {
        self.keys
            .as_ref()
            .and_then(|keys| keys.at(time))
            .map_or(self.weight, |[weight]| weight)
    }
}
