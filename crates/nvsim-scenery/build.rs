// SPDX-License-Identifier: GPL-3.0-only

//! Finds the kinds of thing of this crate: every folder below `src/` is one. Nobody keeps a list of them.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

use nvbase_discover::{Generated, is_module_name};

fn main() -> io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    folders(&src, "register", "nvsim_core::FormKinds")?.emit("kinds.rs")
}

/// Declares `mod.rs` of every folder as a public module, and one function that calls `function` of each, in name order.
fn folders(dir: &Path, function: &str, target: &str) -> io::Result<Generated> {
    let paths: io::Result<Vec<PathBuf>> = fs::read_dir(dir)?.map(|one| Ok(one?.path())).collect();
    let mut found = paths?;
    found.retain(|path| path.is_dir());
    found.sort();
    let (mut modules, mut calls, mut names) = (String::new(), String::new(), Vec::new());
    for folder in found {
        let name = folder.file_name().unwrap_or_default().to_string_lossy();
        if !is_module_name(&name) {
            let problem = format!("{}: this name cannot be a module", folder.display());
            return Err(io::Error::new(io::ErrorKind::InvalidInput, problem));
        }
        let path = folder.join("mod.rs").display().to_string();
        // Writing to a `String` cannot fail.
        let _ = writeln!(modules, "#[path = {path:?}]\npub mod {name};");
        let _ = writeln!(calls, "    {name}::{function}(target);");
        names.push(name.into_owned());
    }
    let code = format!(
        "{modules}\n/// Calls `{function}` of every kind, in the order of their names.\n\
         pub fn {function}(target: &mut {target}) {{\n    let _ = &target;\n{calls}}}\n"
    );
    let watch = vec![dir.to_path_buf()];
    Ok(Generated { code, watch, names })
}
