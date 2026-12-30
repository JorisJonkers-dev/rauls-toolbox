// SPDX-License-Identifier: GPL-3.0-only

//! Finds the kits: every folder below `src/kits/` is one. Nobody keeps a list of them. It also writes the tests of the
//! kits: one for each kit, and one for each part of a kit whose folder holds a file `test-parts`, so that a kit that
//! comes in later is tested by itself.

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
    let (mut sound, mut read_back) = (String::new(), String::new());
    let mut watch = vec![kits.clone()];
    for (name, folder) in &found {
        let path = folder.join("mod.rs").display().to_string();
        // Writing to a `String` cannot fail.
        let _ = writeln!(modules, "#[path = {path:?}]\npub mod {name};");
        let _ = writeln!(calls, "        ({name:?}, {name}::kit()),");
        let parts = test_parts(folder, &mut watch)?;
        for part in 0..parts {
            let suffix = if parts == 1 {
                String::new()
            } else {
                format!("_{part}")
            };
            let _ = writeln!(
                sound,
                "    #[test]\n    fn {name}_is_sound{suffix}() {{\n        crate::write::sound_kit({name:?}, {part}, {parts});\n    }}"
            );
            let _ = writeln!(
                read_back,
                "#[test]\nfn the_town_of_{name}_is_read_back{suffix}() {{\n    read_back_kit({name:?}, {part}, {parts});\n}}"
            );
        }
        watch.push(folder.clone());
    }
    let code = format!(
        "{modules}\n/// Every kit with the name of its folder, in the order of the names.\n\
         #[must_use]\npub fn all() -> Vec<(&'static str, &'static dyn crate::kit::Kit)> {{\n    \
         vec![\n{calls}    ]\n}}\n\n/// The tests of the kits, one for each, and one for each part of a divided kit.\n\
         #[cfg(test)]\nmod tests {{\n{sound}}}\n"
    );
    let names: Vec<String> = found.iter().map(|(name, _)| name.clone()).collect();
    Generated {
        code,
        watch: watch.clone(),
        names: names.clone(),
    }
    .emit("kits.rs")?;
    Generated {
        code: read_back,
        watch,
        names,
    }
    .emit("read_back_kits.rs")
}

/// Into how many parts the tests of a kit are divided. A file `test-parts` in the folder of the kit says so; without
/// one, the kit is tested whole.
fn test_parts(folder: &Path, watch: &mut Vec<PathBuf>) -> io::Result<usize> {
    let file = folder.join("test-parts");
    if !file.is_file() {
        return Ok(1);
    }
    watch.push(file.clone());
    let text = fs::read_to_string(&file)?;
    let parts = text.trim().parse::<usize>().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{}: not a number of parts", file.display()),
        )
    })?;
    if parts == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("{}: a kit has at least one part", file.display()),
        ));
    }
    Ok(parts)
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
