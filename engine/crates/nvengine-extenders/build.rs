// SPDX-License-Identifier: GPL-3.0-only

//! Declares every file of `src/functions/` as a module and writes `register`, which calls
//! `register` of each. Nobody keeps a list of them.

use std::path::Path;

fn main() -> std::io::Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/functions");
    nvbase_discover::modules(&dir, "register", "nvsim_script::FunctionTable")?.emit("functions.rs")
}
