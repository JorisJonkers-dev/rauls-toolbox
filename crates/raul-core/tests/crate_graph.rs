// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The crate graph of docs/REORG.md section 3, enforced: which Toolbox crate may depend on which. It reads the
//! `[dependencies]` and `[build-dependencies]` of each crate's manifest (dev-dependencies are tests and do not shape
//! the shipped program). The rules are listed in docs/ARCHITECTURE.md, "Crate graph rules".

use raul_testkit::{covers, ids};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// The names a crate's manifest lists under `[dependencies]` and `[build-dependencies]`.
fn dependencies(crate_dir: &str) -> BTreeSet<String> {
    let path = repository().join(crate_dir).join("Cargo.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let doc: toml::Table = text.parse().unwrap();
    ["dependencies", "build-dependencies"]
        .iter()
        .filter_map(|section| doc.get(*section).and_then(toml::Value::as_table))
        .flat_map(|t| t.keys().cloned())
        .collect()
}

fn starting(set: &BTreeSet<String>, prefix: &str) -> BTreeSet<String> {
    set.iter()
        .filter(|n| n.starts_with(prefix))
        .cloned()
        .collect()
}

#[test]
fn the_runner_and_the_supply_depend_on_no_other_toolbox_crate() {
    covers(&[ids::guarantees::build::CRATE_GRAPH]);
    for dir in ["crates/raul-runner", "crates/raul-supply"] {
        if !repository().join(dir).join("Cargo.toml").exists() {
            // raul-supply is planned (REORG section 3) and not split out yet; the rule holds when it is.
            assert_ne!(dir, "crates/raul-runner", "the runner crate is gone");
            continue;
        }
        let found = starting(&dependencies(dir), "raul-");
        assert!(found.is_empty(), "{dir} depends on {found:?}");
    }
}
