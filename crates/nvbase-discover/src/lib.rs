// SPDX-License-Identifier: GPL-3.0-only

//! Build-script helpers that find entries as files.
//!
//! The repository keeps no list by hand (docs/PLAN.md, section 9): an entry is a file, and the
//! build finds it. This crate is the one implementation of that, used from `build.rs`:
//!
//! - [`data_files`] writes Rust code that embeds every data file of a folder;
//! - [`modules`] writes Rust code that declares every Rust file of a folder as a module and
//!   calls one function of each.
//!
//! Both sort by file name, so the result does not depend on the file system's order. Both
//! return the `cargo::rerun-if-changed` lines to print, so that adding a file rebuilds.
//!
//! Use it as a build dependency only.

#![forbid(unsafe_code)]

use std::fmt::Write as _;
use std::io;
use std::path::{Path, PathBuf};

/// Code for a build script to write, and the lines it must print.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Generated {
    /// Rust source to write into `OUT_DIR` and `include!` from the crate.
    pub code: String,
    /// The folder and the files found; print one `cargo::rerun-if-changed=` line for each.
    pub watch: Vec<PathBuf>,
    /// The stems of the files found, sorted.
    pub names: Vec<String>,
}

impl Generated {
    /// Writes the code to `OUT_DIR/<file_name>` and prints the rerun lines.
    ///
    /// # Errors
    ///
    /// Returns the I/O error when `OUT_DIR` is not set or the file cannot be written.
    pub fn emit(&self, file_name: &str) -> io::Result<()> {
        let out = std::env::var_os("OUT_DIR")
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "OUT_DIR is not set"))?;
        std::fs::write(Path::new(&out).join(file_name), &self.code)?;
        for path in &self.watch {
            println!("cargo::rerun-if-changed={}", path.display());
        }
        Ok(())
    }
}

/// Whether a file stem can be a Rust module name: lower case letters, digits and `_`, not
/// starting with a digit.
#[must_use]
pub fn is_module_name(stem: &str) -> bool {
    let mut chars = stem.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The files of `dir` with the given extension, sorted by name. Folders and other files are
/// skipped. A file whose stem is not a module name is an error: the stem is the entry's id.
fn entries(dir: &Path, extension: &str, skip: &[&str]) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some(extension) {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_owned();
        if skip.contains(&stem.as_str()) {
            continue;
        }
        if !is_module_name(&stem) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "{}: name the file with lower case letters, digits and `_` only",
                    path.display()
                ),
            ));
        }
        found.push((stem, path));
    }
    found.sort();
    Ok(found)
}

fn watch(dir: &Path, found: &[(String, PathBuf)]) -> Vec<PathBuf> {
    std::iter::once(dir.to_path_buf())
        .chain(found.iter().map(|(_, path)| path.clone()))
        .collect()
}

/// Embeds every `*.<extension>` file of `dir`.
///
/// The code defines `pub const <const_name>: &[(&str, &str)]`: the file stem and the file's
/// text, sorted by stem.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be read or a file name is not an id.
pub fn data_files(dir: &Path, extension: &str, const_name: &str) -> io::Result<Generated> {
    let found = entries(dir, extension, &[])?;
    let mut code = format!(
        "/// Every `*.{extension}` file of the folder: its stem and its text.\npub const {const_name}: &[(&str, &str)] = &[\n"
    );
    for (stem, path) in &found {
        // Writing to a `String` cannot fail.
        let _ = writeln!(
            code,
            "    ({stem:?}, include_str!({:?})),",
            path.display().to_string()
        );
    }
    code.push_str("];\n");
    Ok(Generated {
        code,
        watch: watch(dir, &found),
        names: found.into_iter().map(|(stem, _)| stem).collect(),
    })
}

/// Declares every `*.rs` file of `dir`, except `mod.rs`, as a public module, and defines
/// `pub fn <function>(target: &mut <target_type>)` that calls `<module>::<function>(target)`
/// for each, in name order.
///
/// # Errors
///
/// Returns the I/O error when the folder cannot be read or a file name is not a module name.
pub fn modules(dir: &Path, function: &str, target_type: &str) -> io::Result<Generated> {
    let found = entries(dir, "rs", &["mod"])?;
    let mut code = String::new();
    for (stem, path) in &found {
        let _ = writeln!(
            code,
            "#[path = {:?}]\npub mod {stem};",
            path.display().to_string()
        );
    }
    let _ = writeln!(
        code,
        "\n/// Calls `{function}` of every module of the folder, in name order.\npub fn {function}(target: &mut {target_type}) {{"
    );
    if found.is_empty() {
        code.push_str("    let _ = target;\n");
    }
    for (stem, _) in &found {
        let _ = writeln!(code, "    {stem}::{function}(target);");
    }
    code.push_str("}\n");
    Ok(Generated {
        code,
        watch: watch(dir, &found),
        names: found.into_iter().map(|(stem, _)| stem).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(files: &[&str]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("a temporary folder");
        for file in files {
            std::fs::write(dir.path().join(file), "x").expect("a file");
        }
        dir
    }

    #[test]
    fn data_files_are_embedded_in_name_order() {
        let dir = folder(&["zeta.toml", "alpha.toml", "notes.md"]);
        std::fs::create_dir(dir.path().join("sub.toml")).expect("a folder");
        let generated = data_files(dir.path(), "toml", "GROUPS").expect("generated");
        assert_eq!(generated.names, ["alpha", "zeta"]);
        assert!(generated.code.starts_with("/// Every `*.toml` file"));
        assert!(
            generated
                .code
                .contains("pub const GROUPS: &[(&str, &str)] = &[")
        );
        let alpha = generated.code.find("\"alpha\"").expect("alpha");
        let zeta = generated.code.find("\"zeta\"").expect("zeta");
        assert!(alpha < zeta);
        assert_eq!(generated.watch.len(), 3);
    }

    #[test]
    fn modules_are_declared_and_called_and_mod_rs_is_skipped() {
        let dir = folder(&["second.rs", "first.rs", "mod.rs"]);
        let generated = modules(dir.path(), "register", "Table").expect("generated");
        assert_eq!(generated.names, ["first", "second"]);
        assert!(generated.code.contains("pub mod first;"));
        assert!(
            generated
                .code
                .contains("pub fn register(target: &mut Table) {")
        );
        assert!(
            generated
                .code
                .contains("    first::register(target);\n    second::register(target);")
        );
        assert!(!generated.code.contains("mod mod;"));
    }

    #[test]
    fn an_empty_folder_gives_an_empty_list_and_a_function_that_does_nothing() {
        let dir = folder(&[]);
        let data = data_files(dir.path(), "toml", "GROUPS").expect("generated");
        assert_eq!(data.names.len(), 0);
        let code = modules(dir.path(), "register", "Table")
            .expect("generated")
            .code;
        assert!(code.contains("let _ = target;"));
    }

    #[test]
    fn a_file_name_that_is_no_id_is_refused() {
        for name in ["Bad-Name.toml", "9lives.toml", "with space.toml"] {
            let dir = folder(&[name]);
            assert!(data_files(dir.path(), "toml", "GROUPS").is_err(), "{name}");
        }
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        let dir = folder(&[]);
        assert!(data_files(&dir.path().join("none"), "toml", "GROUPS").is_err());
    }
}
