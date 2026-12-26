// SPDX-License-Identifier: GPL-3.0-only

//! Embeds every function group file of `catalogue/` and every list of names of `names/`. Nobody keeps a list of them.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    nvbase_discover::data_files(&dir.join("catalogue"), "toml", "GROUP_FILES")?
        .emit("groups.rs")?;
    nvbase_discover::data_files(&dir.join("names"), "toml", "NAME_FILES")?.emit("names.rs")
}
