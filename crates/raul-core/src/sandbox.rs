// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The guard a test's resolvers pass through: under a test, the Toolbox folders must lie inside the test's sandbox.
//!
//! `raul-testkit` points every folder of a test binary at its sandbox before `main` and names it in
//! `RAUL_TEST_SANDBOX`. A folder the resolvers find outside that sandbox is a test writing where it must not, so it
//! fails at once. A production run has no such variable and is not checked.

use std::path::{Path, PathBuf};

/// The variable `raul-testkit` sets to the sandbox of a test process.
pub const ROOT_ENV: &str = "RAUL_TEST_SANDBOX";

/// Returns `folder`, unless a test sandbox is named and `folder` lies outside it.
///
/// # Panics
/// When `sandbox` is set and `folder` is not inside it.
#[must_use]
pub fn guard(folder: Option<PathBuf>, sandbox: Option<&Path>) -> Option<PathBuf> {
    if let (Some(found), Some(root)) = (folder.as_deref(), sandbox)
        && !found.starts_with(root)
    {
        panic!(
            "a test resolved the Toolbox folder {} outside its sandbox {}: name RAUL_CONFIG_DIR / RAUL_DATA_DIR inside it",
            found.display(),
            root.display()
        );
    }
    folder
}

/// [`guard`] for the environment of this process.
#[must_use]
pub fn guard_env(folder: Option<PathBuf>) -> Option<PathBuf> {
    let sandbox = std::env::var_os(ROOT_ENV).map(PathBuf::from);
    guard(folder, sandbox.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_inside_the_sandbox_is_returned() {
        let root = Path::new("/sandbox/42");
        let inside = PathBuf::from("/sandbox/42/data/raul");
        assert_eq!(guard(Some(inside.clone()), Some(root)), Some(inside));
    }

    #[test]
    fn without_a_sandbox_any_folder_is_returned() {
        let outside = PathBuf::from("/home/p/.local/share/raul");
        assert_eq!(guard(Some(outside.clone()), None), Some(outside));
    }

    #[test]
    #[should_panic(expected = "outside its sandbox")]
    fn a_folder_outside_the_sandbox_is_refused() {
        let _ = guard(
            Some(PathBuf::from("/home/p/.local/share/raul")),
            Some(Path::new("/sandbox/42")),
        );
    }
}
