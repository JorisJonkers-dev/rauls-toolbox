// SPDX-License-Identifier: GPL-3.0-only

//! Declares every file of `src/screens/` as a module. Nobody keeps a list of them.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let screens = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/screens");
    nvbase_discover::declared(&screens)?.emit("screens.rs")
}
