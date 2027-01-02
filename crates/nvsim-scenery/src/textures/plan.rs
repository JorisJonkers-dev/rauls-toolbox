// SPDX-License-Identifier: GPL-3.0-only

//! The plan of a step and the changes it takes: the types `Budget::step` reads and returns. They are
//! plain values, so the caller owns them and puts them where the sizes are managed.

use super::aim::TextureId;
use super::need::Sight;

/// Which thing sees a texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ThingId(pub u32);

/// The number of a planned load: a counter that goes up and is never used twice, so a late report of an
/// old load is never taken for a new one, even of the same texture and size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LoadId(pub u64);

/// What changed since the last step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Change {
    /// A thing sees a texture so: it came into sight, or it moved and this is its new sight.
    Seen {
        /// The thing.
        thing: ThingId,
        /// The texture it sees.
        texture: TextureId,
        /// How it is seen.
        sight: Sight,
    },
    /// A thing went out of sight.
    Gone {
        /// The thing.
        thing: ThingId,
    },
}

/// One size of one texture in a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Planned {
    /// The number of the load. A give-up is not a load and carries none: 0.
    pub id: LoadId,
    /// The texture.
    pub texture: TextureId,
    /// The level in the chain, 0 being the largest size.
    pub level: u32,
    /// Pixels across.
    pub size: u32,
    /// Bytes the size takes.
    pub bytes: u64,
}

/// The plan of a step: which sizes to give up, which to load, which loads to stop, and in which order.
///
/// The loads are plans, not done: their bytes count against the limit from this moment, and each must be
/// reported back with `Budget::loaded` or `Budget::failed` naming its number.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    /// The sizes to give up, in the order of it: what the aim does not want, texture by texture, largest
    /// size first. Only sizes actually held are named, never one still under way.
    pub give_up: Vec<Planned>,
    /// The sizes to load, in the order of it: the smallest sizes of the textures that hold nothing first,
    /// then the raises — in each line the wait that began first loads whatever its size, then what is left
    /// of the allowance goes to the others in the order of the line (the raises by the largest lack), while
    /// they fit. A texture has at most one load under way, so its next size is planned only once the last
    /// is reported.
    pub load: Vec<Planned>,
    /// The loads under way that the aim no longer wants, cancelled in this step, each with the number it
    /// was planned with, so the caller can stop the read. Their bytes are already freed, and they are
    /// never named in the give-up.
    pub cancelled: Vec<Planned>,
    /// Bytes above the limit after the step; 0 when the budget holds. Above 0 only when the smallest sizes
    /// of the textures in sight alone are more than the limit: then this is the shortfall after the step.
    pub over: u64,
}
