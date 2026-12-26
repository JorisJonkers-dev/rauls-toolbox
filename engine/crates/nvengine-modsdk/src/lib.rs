// SPDX-License-Identifier: GPL-3.0-only

//! The interface between the engine and code mods.
//!
//! The interface is the WIT file `wit/mod.wit`. This crate carries its text and its version,
//! so that the host (`nvengine-codemod`) and a mod are built against the same thing.
//!
//! For the author of a mod there is more: [`guest`] has the types and the two traits that a mod is
//! written with, [`rows`] a function for each row of the function table that a mod can call, and
//! [`export_mod!`] makes the program. `examples/visits.rs` and
//! `examples/lamps.rs` are small mods.
//!
//! **Licence.** This crate and the interface are GPL-3.0-only. A code mod built with them must
//! be distributed under a GPL-3.0-compatible licence. The host checks the licence a mod's
//! manifest states.

#![forbid(unsafe_code)]

pub mod guest;
pub mod rows;

include!(concat!(env!("OUT_DIR"), "/export_mod.rs"));

/// The text of the interface definition.
pub const WIT: &str = include_str!("../wit/mod.wit");

/// The name of the interface package.
pub const PACKAGE: &str = "nvengine:code-mod";

/// The version of the interface this crate carries: major, minor, patch.
pub const INTERFACE_VERSION: (u32, u32, u32) = (0, 5, 0);

/// The version before it. An engine still runs a mod that was built for this one.
pub const PREVIOUS_VERSION: (u32, u32, u32) = (0, 4, 0);

/// The package line a WIT file must hold for [`INTERFACE_VERSION`].
#[must_use]
pub fn package_line() -> String {
    let (major, minor, patch) = INTERFACE_VERSION;
    format!("package {PACKAGE}@{major}.{minor}.{patch};")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wit_file_states_the_version_this_crate_states() {
        let lines: Vec<&str> = WIT
            .lines()
            .filter(|line| line.starts_with("package "))
            .collect();
        assert_eq!(lines, [package_line()]);
    }

    #[test]
    fn the_wit_file_carries_the_licence_notice() {
        assert!(WIT.starts_with("// SPDX-License-Identifier: GPL-3.0-only"));
        assert!(WIT.contains("compatible with GPL-3.0"));
    }
}
