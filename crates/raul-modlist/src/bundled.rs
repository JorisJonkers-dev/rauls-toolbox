// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The lists raul carries (`lists/` of this crate), embedded so they work offline (ADR-0023).

use crate::error::Error;
use crate::layer::Layer;
use crate::model::ModList;
use crate::stack::{below, resolve};

const BEAUTIFUL: &str = include_str!("../lists/beautiful.toml");
const ESSENTIALS: &str = include_str!("../lists/essentials.toml");
const BEAUTIFUL_LITE: &str = include_str!("../lists/beautiful-lite.toml");
const VANILLA_PLUS: &str = include_str!("../lists/vanilla-plus.toml");

/// The ids of the bundled lists: Beautiful first, then the three subsets of it, smallest look first.
pub const BUNDLED_IDS: &[&str] = &["beautiful", "essentials", "beautiful-lite", "vanilla-plus"];

/// What the file of the bundled list `id` says, without the lists that it builds on: `None` when raul carries no such
/// list, an error when the embedded text is broken (a test makes that impossible in a release).
///
/// # Errors
/// The same as [`Layer::parse`].
#[must_use]
pub fn bundled_layer(id: &str) -> Option<Result<Layer, Error>> {
    match id {
        "beautiful" => Some(Layer::parse(BEAUTIFUL)),
        "essentials" => Some(Layer::parse(ESSENTIALS)),
        "beautiful-lite" => Some(Layer::parse(BEAUTIFUL_LITE)),
        "vanilla-plus" => Some(Layer::parse(VANILLA_PLUS)),
        _ => None,
    }
}

/// The whole bundled list `id`: `None` when raul carries no such list.
///
/// # Errors
/// The same as [`Layer::parse`] and [`resolve`].
#[must_use]
pub fn bundled(id: &str) -> Option<Result<ModList, Error>> {
    let whole = |top: Layer| {
        let lists = below(&top, |id| bundled_layer(id).transpose())?;
        resolve(&top, &lists).map(|stack| stack.list)
    };
    bundled_layer(id).map(|top| top.and_then(whole))
}
