// SPDX-License-Identifier: GPL-3.0-only

//! The far land: whose files a worldspace shows, and what the record of a placed thing says of being seen from afar.
//!
//! The land and the things that are seen from afar are files of the player's installation, which `nvdata-lod` reads. The
//! records only say which worldspace they are of, and which placed things a maker of such files takes.

mod marks;
mod world;

use nvsim_core::FormKinds;

pub use marks::FarMarksForm;
pub use world::{FarWorld, FarWorldForm, far_world};

/// Adds the forms of the far land. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<FarMarksForm>();
    kinds.add::<FarWorldForm>();
}
