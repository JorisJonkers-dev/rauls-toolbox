// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-core
//! The plain form of a path (requirement D2: Fallout mods mix `Meshes/` and `meshes/`, and the engine does not
//! care). Who provides a path, and who wins it, is `nvdata-vfs`'s to say: this crate keeps no file index.

/// The plain form of a path for comparing: forward slashes, no leading slash, lower case. Idempotent.
#[must_use]
pub fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim_start_matches('/')
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};
    use proptest::prelude::*;

    #[test]
    fn a_path_is_lowercased_with_forward_slashes_and_no_leading_slash() {
        covers(&[ids::staging::tree::CASE_INSENSITIVE_INDEX]);
        assert_eq!(
            normalize_path("\\Meshes\\Armor/X.NIF"),
            "meshes/armor/x.nif"
        );
        assert_eq!(normalize_path("//a"), "a");
    }

    proptest! {
        #[test]
        fn normalising_twice_changes_nothing(path in "[ -~]{0,40}") {
            let once = normalize_path(&path);
            prop_assert_eq!(normalize_path(&once), once);
        }
    }
}
