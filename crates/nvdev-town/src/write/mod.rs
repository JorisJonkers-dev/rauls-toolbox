// SPDX-License-Identifier: GPL-3.0-only

//! What becomes of the kits: a [`Town`] that holds what they put, a [check](problems) of all of it, stand-in
//! [bodies](Tubes), and the tools of [`Part`](crate::kit::Part) that make triangles.

mod shape;
mod town;
mod tubes;

pub use shape::Turn;
pub use town::{Placed, Put, Space, Town, problems};
pub use tubes::Tubes;
