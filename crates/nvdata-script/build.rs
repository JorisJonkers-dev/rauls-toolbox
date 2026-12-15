// SPDX-License-Identifier: GPL-3.0-only

//! Embeds every function group file of `catalogue/`. Nobody keeps a list of them.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalogue");
    nvbase_discover::data_files(&dir, "toml", "GROUP_FILES")?.emit("groups.rs")
}
