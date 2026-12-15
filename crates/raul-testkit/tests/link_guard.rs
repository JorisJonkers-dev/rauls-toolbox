// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-testkit
//! Every test binary of the repository links `raul-testkit`, so its sandbox runs before `main` (`src/sandbox.rs`).
//!
//! A test binary that does not reference the crate drops it at link time, and the binary then writes to the person's
//! real folders. This test finds the crates under `crates/` that have tests (a `tests/` or `examples/` file, or a
//! `#[cfg(test)]` module in `src/`), and fails unless each depends on `raul-testkit` and each of its test roots names it.

use std::fs;
use std::path::{Path, PathBuf};

const LINK: &str = "raul_testkit";

/// Whether the crate `name` was seeded from the old Toolbox.
fn seeded(name: &str) -> bool {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../ports/ledger/rauls-trusty-toolbox")
        .join(format!("{name}.toml"))
        .exists()
}

/// Every folder under `dir` that holds a `Cargo.toml`, skipping build output.
fn crate_dirs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        if !path.is_dir() || name == "target" || name == ".git" || name == "raul-testkit" {
            continue;
        }
        // The monorepo holds crates of other families; this guard is about the ones seeded from the old Toolbox,
        // which have a ledger entry under `ports/ledger/rauls-trusty-toolbox/`.
        if path.join("Cargo.toml").exists() && seeded(&name.to_string_lossy()) {
            out.push(path.clone());
        }
        crate_dirs(&path, out);
    }
}

/// The `.rs` files directly in `dir`.
fn rs_files(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect()
}

/// Whether any `.rs` file under `dir` has a `#[cfg(test)]` module.
fn has_unit_tests(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|e| {
        let p = e.path();
        if p.is_dir() {
            has_unit_tests(&p)
        } else {
            p.extension().is_some_and(|x| x == "rs")
                && fs::read_to_string(&p).is_ok_and(|s| s.contains("#[cfg(test)]"))
        }
    })
}

#[test]
fn every_crate_with_tests_links_the_testkit_into_each_test_binary() {
    let repo = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let mut crates = Vec::new();
    crate_dirs(&repo.join("crates"), &mut crates);
    let mut missing = Vec::new();
    for dir in crates {
        let roots: Vec<PathBuf> = rs_files(&dir.join("tests"))
            .into_iter()
            .chain(rs_files(&dir.join("examples")))
            .collect();
        let unit = has_unit_tests(&dir.join("src"));
        if roots.is_empty() && !unit {
            continue;
        }
        let rel = dir.strip_prefix(repo).unwrap_or(&dir).display().to_string();
        let manifest = fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
        if !manifest.contains("raul-testkit") {
            missing.push(format!("{rel}/Cargo.toml: no raul-testkit dependency"));
            continue;
        }
        for root in roots {
            if !fs::read_to_string(&root).unwrap_or_default().contains(LINK) {
                let shown = root.strip_prefix(repo).unwrap_or(&root).display();
                missing.push(format!("{shown}: does not name {LINK}"));
            }
        }
        if unit {
            for lib in ["src/lib.rs", "src/main.rs"] {
                let file = dir.join(lib);
                if file.exists() && !fs::read_to_string(&file).unwrap_or_default().contains(LINK) {
                    missing.push(format!("{rel}/{lib}: unit tests without {LINK}"));
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "test binaries that would escape the sandbox (add `use raul_testkit as _;`):\n{}",
        missing.join("\n")
    );
}
