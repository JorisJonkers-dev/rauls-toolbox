// SPDX-License-Identifier: GPL-3.0-only

//! Declares every file of `src/screens/` as a module, and joins what each says about where its menus stand. Nobody keeps a
//! list of them.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let screens = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/screens");
    nvbase_discover::modules(&screens, "stand_ins", "crate::stand_in::StandIns")?.emit("screens.rs")
}
