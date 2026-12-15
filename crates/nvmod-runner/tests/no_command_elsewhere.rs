// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-runner
//! ADR-0005: `std::process::Command` is used in `nvmod-runner` and nowhere else in the shipped code. Clippy's
//! `disallowed-methods` (see `clippy.toml`) catches a new `Command::new`; this test also catches the other ways in
//! (`Command::from`, a renamed import, an `#[allow]` that silences the lint), and it runs under plain `cargo test`.
//! It walks every crate of the `nvmod` component and of the kernel families its code came from: the folders `nvmod-*`,
//! `nvdata-*` and `nvdiag-*` under `crates/` (the PE and BSA readers, the file readers and the run log were `nvmod-*`
//! crates once).

use nvmod_testkit::{covers, ids};
use std::path::{Path, PathBuf};

/// Source files outside the runner crate that may still start a process, with the reason. A path starts at the
/// `crates/` folder, so `nvmod-testkit/src/nvrs.rs` is in `crates/nvmod-testkit`.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "nvmod-testkit/src/nvrs.rs",
        "test support that builds fixture archives with tar and chmod",
    ),
    (
        "nvmod-testkit/src/standin.rs",
        "test support that compiles stand-in programs with rustc",
    ),
];

/// The name prefixes of the walked crate folders.
const WALKED: &[&str] = &["nvmod-", "nvdata-", "nvdiag-"];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The `crates/` folder: this crate sits in `crates/nvmod-runner`.
fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// The folder of every crate of the walked families, with its name: the folders `nvmod-*`, `nvdata-*` and `nvdiag-*`
/// under `crates/`.
/// A folder without `src` is not a crate.
fn crate_dirs() -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(crates()).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if WALKED.iter().any(|prefix| name.starts_with(prefix)) && entry.path().join("src").is_dir()
        {
            found.push((name, entry.path()));
        }
    }
    found
}

#[test]
fn only_the_runner_crate_uses_process_command() {
    covers(&[ids::tools::runner::ONLY_RUNNER_SPAWNS]);
    let mut offenders = Vec::new();
    for (name, dir) in crate_dirs() {
        if name == "nvmod-runner" {
            continue;
        }
        let mut files = Vec::new();
        // Only `src`: integration tests start the built binary, which is not a tool call.
        rust_files(&dir.join("src"), &mut files);
        for file in files {
            let relative = format!(
                "{name}/{}",
                file.strip_prefix(&dir)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            );
            if EXCEPTIONS.iter().any(|(path, _)| *path == relative) {
                continue;
            }
            let text = std::fs::read_to_string(&file).unwrap();
            if text.contains("process::Command")
                || text.contains("process::{") && text.contains("Command")
                || text.contains("disallowed_methods")
            {
                offenders.push(relative);
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "these files use std::process::Command or silence its lint; go through nvmod_runner::Runner instead: {offenders:?}"
    );
}

#[test]
fn the_walk_sees_the_runner_and_the_other_crates() {
    let names: Vec<String> = crate_dirs().into_iter().map(|(name, _)| name).collect();
    for expected in [
        "nvmod-runner",
        "nvmod-tools",
        "nvmod-core",
        "nvmod-api",
        "nvmod-cli",
        "nvmod-testkit",
        "nvdata-pe",
        "nvdata-ini",
        "nvdiag-log",
    ] {
        assert!(
            names.iter().any(|name| name == expected),
            "the walk misses {expected}: {names:?}"
        );
    }
}

#[test]
fn every_exception_still_exists() {
    let crates = crates();
    for (path, _) in EXCEPTIONS {
        assert!(
            crates.join(path).is_file(),
            "{path} is gone; drop it from EXCEPTIONS"
        );
    }
}
