// SPDX-License-Identifier: GPL-3.0-only

//! Finds the kits: every folder below `src/kits/` is one. Nobody keeps a list of them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

use nvbase_discover::{Generated, is_module_name};

fn main() -> io::Result<()> {
    let kits = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("kits");
    let found = folders(&kits)?;
    let (mut modules, mut calls) = (String::new(), String::new());
    for (name, folder) in &found {
        let path = folder.join("mod.rs").display().to_string();
        // Writing to a `String` cannot fail.
        let _ = writeln!(modules, "#[path = {path:?}]\npub mod {name};");
        let _ = writeln!(calls, "        ({name:?}, {name}::kit()),");
    }
    let code = format!(
        "{modules}\n/// Every kit with the name of its folder, in the order of the names.\n\
         #[must_use]\npub fn all() -> Vec<(&'static str, &'static dyn crate::kit::Kit)> {{\n    \
         vec![\n{calls}    ]\n}}\n"
    );
    let folders = found.iter().map(|(_, folder)| folder.clone());
    Generated {
        code,
        watch: std::iter::once(kits.clone()).chain(folders).collect(),
        names: found.iter().map(|(name, _)| name.clone()).collect(),
    }
    .emit("kits.rs")
}

/// The folders with their names, in the order of the names. A folder that is empty is no kit yet.
fn folders(kits: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    for one in fs::read_dir(kits)? {
        let path = one?.path();
        if !path.join("mod.rs").is_file() {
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
