// SPDX-License-Identifier: GPL-3.0-only

//! Where everybody goes.

use nvsim_core::{Start, StoreKey};

use crate::doing::Route;

/// The way of every person who goes somewhere, by the reference that is his body.
pub const ROUTES: StoreKey<Route> = StoreKey::new("ai.routes");

/// Adds the store of this file. The build calls it.
pub fn register(start: &mut Start<'_>) {
    start.store(ROUTES, []);
}
