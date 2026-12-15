// SPDX-License-Identifier: GPL-3.0-only

//! Embeds every layout file of `layouts/<game>/`. Nobody keeps a list: a record type is a file, and the registry is
//! generated from the folder.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("layouts");
    for (game, constant) in [("fnv", "FNV_FILES"), ("fo3", "FO3_FILES")] {
        nvbase_discover::data_files(&root.join(game), "json", constant)?
            .emit(&format!("{game}.rs"))?;
    }
    Ok(())
}
