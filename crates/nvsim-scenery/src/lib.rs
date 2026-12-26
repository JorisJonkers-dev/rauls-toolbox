// SPDX-License-Identifier: GPL-3.0-only

//! What only looks: the records of a place that no rule, no script and no save asks for.
//!
//! Each kind of thing, such as the [far land](far), is a folder below `src/` that the build finds, with its forms and its
//! rows. The README says how to add one. Nothing here is state: this crate has no store, so nothing of it is in a hash
//! or in a save.

#![forbid(unsafe_code)]

#[cfg(test)]
mod testing;

include!(concat!(env!("OUT_DIR"), "/kinds.rs"));

#[cfg(test)]
mod tests {
    use nvsim_core::FormKinds;

    #[test]
    fn a_game_starts_with_every_kind_that_the_build_found() {
        crate::register(&mut FormKinds::new());
    }
}
