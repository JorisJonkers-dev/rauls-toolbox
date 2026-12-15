// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-testkit
//! Keeps every test write inside the repository, before the test starts.
//!
//! A test binary that links this crate runs [`enter`] before `main`, through the platform's initialisation section,
//! so no test has to call it. It points `HOME`, the XDG and Windows application folders, the temporary folder
//! (`TMPDIR`, `TMP`, `TEMP`) and the Toolbox's own `RAUL_CONFIG_DIR` / `RAUL_DATA_DIR` at a folder of this process
//! under `target/test-tmp` of the repository. Children a test starts inherit the same environment.
//!
//! The Toolbox's resolvers refuse a folder outside [`ROOT_ENV`] while it is set (`raul-core`), so a test that sets
//! its own folder elsewhere fails instead of writing there. The application itself never runs this code: only test
//! binaries link this crate.

use std::path::{Component, Path, PathBuf};

/// The variable that names the sandbox of this test process. Its presence means "running under test".
pub const ROOT_ENV: &str = "RAUL_TEST_SANDBOX";

/// The folder every test sandbox lives in: `target/test-tmp` of the repository this crate is part of. Its `..` parts
/// are folded away here, not by the file system, so the path is the one the code compares against (on Windows,
/// `canonicalize` would return a verbatim `\\?\` path).
#[must_use]
pub fn base() -> PathBuf {
    let mut out = PathBuf::new();
    for part in Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/test-tmp"
    ))
    .components()
    {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other),
        }
    }
    let _ = std::fs::create_dir_all(&out);
    out
}

/// The sandbox of this process: `target/test-tmp/<process id>`.
#[must_use]
pub fn root() -> PathBuf {
    base().join(std::process::id().to_string())
}

/// Points every folder a test can write to at the sandbox of this process and creates them.
///
/// Called before `main` in each test binary. A process that already has a sandbox (one a test started) keeps it.
#[allow(unsafe_code)]
pub fn enter() {
    // A child a sandboxed test starts (a systest child, or the same binary run again) keeps its parent's sandbox.
    if std::env::var_os(ROOT_ENV).is_some() {
        return;
    }
    let root = root();
    let home = root.join("home");
    let tmp = root.join("tmp");
    for folder in [&home, &tmp, &root.join("config"), &root.join("data")] {
        let _ = std::fs::create_dir_all(folder);
    }
    let vars: [(&str, PathBuf); 14] = [
        ("HOME", home.clone()),
        ("USERPROFILE", home.clone()),
        ("XDG_CONFIG_HOME", home.join(".config")),
        ("XDG_DATA_HOME", home.join(".local/share")),
        ("XDG_STATE_HOME", home.join(".local/state")),
        ("XDG_CACHE_HOME", home.join(".cache")),
        ("APPDATA", home.join("AppData/Roaming")),
        ("LOCALAPPDATA", home.join("AppData/Local")),
        ("TMPDIR", tmp.clone()),
        ("TMP", tmp.clone()),
        ("TEMP", tmp),
        ("RAUL_CONFIG_DIR", root.join("config")),
        ("RAUL_DATA_DIR", root.join("data")),
        (ROOT_ENV, root),
    ];
    for (name, value) in &vars {
        // SAFETY: runs before `main`, when no other thread exists.
        unsafe { std::env::set_var(name, value) };
    }
    // SAFETY: as above.
    unsafe { std::env::set_var("RAUL_NO_KEYRING", "1") };
}

#[cfg(target_os = "linux")]
#[allow(unsafe_code)]
#[used]
#[unsafe(link_section = ".init_array")]
static INIT: extern "C" fn() = init;

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
#[used]
#[unsafe(link_section = "__DATA,__mod_init_func")]
static INIT: extern "C" fn() = init;

#[cfg(windows)]
#[allow(unsafe_code)]
#[used]
#[unsafe(link_section = ".CRT$XCU")]
static INIT: extern "C" fn() = init;

extern "C" fn init() {
    enter();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_temporary_folder_and_home_are_inside_the_repository() {
        let repo_target = base();
        assert!(Path::new(&std::env::var_os("HOME").unwrap()).starts_with(&repo_target));
        assert!(std::env::temp_dir().starts_with(&repo_target));
        assert!(Path::new(&std::env::var_os(ROOT_ENV).unwrap()).starts_with(&repo_target));
    }
}
