// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! Two things read at build time.
//!
//! The version of the engine linked into this build (`engine/crates/nvengine` in the root release manifest) goes into
//! the `NV_RS_VERSION` variable, so `raul engine status` and the System page name the engine that really runs when no
//! engine package is active (ADR-0026), not a label.
//!
//! The commit this build was made from goes into `RAUL_COMMIT` (short, or `unknown` when the source is not a git
//! checkout), so a local development build can say which commit it is (ADR-0026, decision 6). It is read from the
//! `.git` files, not by starting `git`: only the runner starts programs. Whether this is a release build is decided
//! by `RAUL_RELEASE_BUILD`, which only the release workflow sets; `build_info` reads it with `option_env!`.

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-env-changed=RAUL_RELEASE_BUILD");
    println!("cargo:rerun-if-env-changed=RAUL_COMMIT");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    engine_version(&root);
    commit(&root);
}

fn engine_version(root: &Path) {
    let manifest = root.join(".release-please-manifest.json");
    println!("cargo:rerun-if-changed={}", manifest.display());
    let text = std::fs::read_to_string(&manifest)
        .unwrap_or_else(|e| panic!("{} cannot be read ({e})", manifest.display()));
    let doc: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest.display()));
    let version = doc["engine/crates/nvengine"].as_str().unwrap_or_else(|| {
        panic!(
            "{} has no version for \"engine/crates/nvengine\"",
            manifest.display()
        )
    });
    println!("cargo:rustc-env=NV_RS_VERSION={version}");
}

fn commit(root: &Path) {
    let found = std::env::var("RAUL_COMMIT")
        .ok()
        .filter(|c| !c.trim().is_empty())
        .or_else(|| head_commit(root))
        .unwrap_or_else(|| "unknown".to_owned());
    let short: String = found.trim().chars().take(9).collect();
    println!("cargo:rustc-env=RAUL_COMMIT={short}");
}

/// The commit `HEAD` names in the checkout at `root` (a folder, or a worktree's `.git` file).
fn head_commit(root: &Path) -> Option<String> {
    let dot_git = root.join(".git");
    let git_dir = if dot_git.is_dir() {
        dot_git
    } else {
        let text = std::fs::read_to_string(&dot_git).ok()?;
        let target = text.trim().strip_prefix("gitdir:")?.trim();
        root.join(target)
    };
    let common = std::fs::read_to_string(git_dir.join("commondir"))
        .ok()
        .map_or_else(|| git_dir.clone(), |c| git_dir.join(c.trim()));
    let head_file = git_dir.join("HEAD");
    println!("cargo:rerun-if-changed={}", head_file.display());
    let head = std::fs::read_to_string(&head_file).ok()?;
    let head = head.trim();
    let Some(reference) = head.strip_prefix("ref:") else {
        return Some(head.to_owned());
    };
    let reference = reference.trim();
    for dir in [&git_dir, &common] {
        let file: PathBuf = dir.join(reference);
        println!("cargo:rerun-if-changed={}", file.display());
        if let Ok(sha) = std::fs::read_to_string(&file) {
            return Some(sha.trim().to_owned());
        }
    }
    let packed = std::fs::read_to_string(common.join("packed-refs")).ok()?;
    println!(
        "cargo:rerun-if-changed={}",
        common.join("packed-refs").display()
    );
    packed.lines().find_map(|line| {
        let (sha, name) = line.split_once(' ')?;
        (name == reference).then(|| sha.to_owned())
    })
}
