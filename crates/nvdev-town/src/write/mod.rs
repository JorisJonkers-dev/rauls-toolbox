// SPDX-License-Identifier: GPL-3.0-only

//! What becomes of the kits: a [`Town`] that holds what they put, a [check](problems) of all of it, stand-in
//! [bodies](Tubes), the tools of [`Part`](crate::kit::Part) that make triangles, and the [files] of the town: a plugin, an
//! archive and the views.

mod folder;
mod ground;
mod model;
mod pictures;
mod records;
mod shape;
mod town;
mod tubes;
mod units;
mod views;
mod weather;

pub use folder::{Options, Written, files, write};
pub use shape::Turn;
pub use town::{Placed, Put, Space, Town, problems};
pub use tubes::Tubes;
