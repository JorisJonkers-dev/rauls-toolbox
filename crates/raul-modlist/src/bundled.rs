// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The lists raul carries (`lists/` of this crate), embedded so they work offline (ADR-0023).

use crate::error::Error;
use crate::model::ModList;

const BEAUTIFUL: &str = include_str!("../lists/beautiful.toml");
const ESSENTIALS: &str = include_str!("../lists/essentials.toml");
const BEAUTIFUL_LITE: &str = include_str!("../lists/beautiful-lite.toml");
const VANILLA_PLUS: &str = include_str!("../lists/vanilla-plus.toml");

/// The ids of the bundled lists: Beautiful first, then the three subsets of it, smallest look first.
pub const BUNDLED_IDS: &[&str] = &["beautiful", "essentials", "beautiful-lite", "vanilla-plus"];

/// The bundled list `id`: `None` when raul carries no such list, an error when the embedded text is broken
/// (a test makes that impossible in a release).
///
/// # Errors
/// The same as [`ModList::parse`].
#[must_use]
pub fn bundled(id: &str) -> Option<Result<ModList, Error>> {
    match id {
        "beautiful" => Some(ModList::parse(BEAUTIFUL)),
        "essentials" => Some(ModList::parse(ESSENTIALS)),
        "beautiful-lite" => Some(ModList::parse(BEAUTIFUL_LITE)),
        "vanilla-plus" => Some(ModList::parse(VANILLA_PLUS)),
        _ => None,
    }
}
