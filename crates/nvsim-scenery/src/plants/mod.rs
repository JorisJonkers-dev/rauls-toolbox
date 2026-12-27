// SPDX-License-Identifier: GPL-3.0-only

//! Grass and trees: what their records say, and where grass grows.
//!
//! A texture of the land lists its grasses, and a grass says on which slopes and how far from water it grows. [`grow`] makes
//! the grass of a cell from that. It is a function of the land and of nothing else, so the same cell has the same grass on
//! every machine and after every load, and none of it is state.
//!
//! What the numbers of a record mean is for the greater part a `[hypothesis]`: the request `grass-placement`. The reading
//! of them is in [`grow`](mod@grow) alone.

mod grass;
pub mod grow;
#[cfg(test)]
mod testing;
mod tree;
mod water;

use nvsim_core::FormKinds;

pub use grass::{FromWater, GrassForm, GrassesForm, WaterSide};
pub use grow::{Grasses, Soil, Tuft, grow};
pub use tree::TreeForm;
pub use water::water_of_cell;

/// Adds the forms of grass and trees. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<GrassForm>();
    kinds.add::<GrassesForm>();
    kinds.add::<TreeForm>();
    water::register(kinds);
}
