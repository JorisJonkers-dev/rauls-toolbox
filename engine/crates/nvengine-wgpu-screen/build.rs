// SPDX-License-Identifier: GPL-3.0-only

//! Finds the folders of this crate: every one below `src/` is a package of effects. Nobody keeps a list of them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

use nvbase_discover::{Generated, is_module_name};

fn main() -> io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let found = folders(&src)?;
    effects(&src, &found).emit("folders.rs")?;
    drawn(&src, &found).emit("drawn.rs")
}

/// The folders with their names, in the order of the names.
fn folders(src: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    for one in fs::read_dir(src)? {
        let path = one?.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if !is_module_name(&name) {
            let problem = format!("{}: this name cannot be a module", path.display());
            return Err(io::Error::new(io::ErrorKind::InvalidInput, problem));
        }
        found.push((name.into_owned(), path));
    }
    found.sort();
    Ok(found)
}

/// Declares `mod.rs` of every folder as a public module, and the function `register`, which calls that of each and gives the
/// effects of each with the name of the folder.
fn effects(src: &Path, found: &[(String, PathBuf)]) -> Generated {
    let (mut modules, mut calls) = (String::new(), String::new());
    for (name, folder) in found {
        let path = folder.join("mod.rs").display().to_string();
        // Writing to a `String` cannot fail.
        let _ = writeln!(modules, "#[path = {path:?}]\npub mod {name};");
        let _ = writeln!(calls, "        ({name:?}, {name}::register(app)),");
    }
    let code = format!(
        "{modules}\n/// Registers every folder, in the order of their names.\n\
         fn register(app: &mut bevy::app::App) -> Vec<(&'static str, Vec<Effect>)> {{\n    \
         let _ = &app;\n    vec![\n{calls}    ]\n}}\n"
    );
    generated(src, found, code)
}

/// The same for the tests that draw: `drawn.rs` of a folder has the function `drawn`.
fn drawn(src: &Path, found: &[(String, PathBuf)]) -> Generated {
    let (mut modules, mut tests) = (String::new(), String::new());
    for (name, folder) in found {
        let path = folder.join("drawn.rs");
        if path.exists() {
            let path = path.display().to_string();
            let _ = writeln!(modules, "#[path = {path:?}]\nmod {name};");
            let _ = writeln!(tests, "    (\"drawn::{name}\", {name}::drawn),");
        }
    }
    let code = format!(
        "{modules}\n/// The test of each folder that has one.\n\
         const OF_THE_FOLDERS: &[(&str, fn())] = &[\n{tests}];\n"
    );
    generated(src, found, code)
}

fn generated(src: &Path, found: &[(String, PathBuf)], code: String) -> Generated {
    let folders = found.iter().map(|(_, folder)| folder.clone());
    Generated {
        code,
        watch: std::iter::once(src.to_path_buf()).chain(folders).collect(),
        names: found.iter().map(|(name, _)| name.clone()).collect(),
    }
}
