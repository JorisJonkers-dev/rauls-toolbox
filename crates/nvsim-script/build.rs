// SPDX-License-Identifier: GPL-3.0-only

//! Declares every file of `src/functions/`, `src/forms/`, `src/stores/`, `src/commands/` and `src/rows/` as a module, and
//! writes what joins them. Nobody keeps a list of them.

use std::io;
use std::path::Path;

use nvbase_discover::{declared, joined_enum, modules};

fn main() -> io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    modules(&src.join("functions"), "register", "crate::FunctionTable")?.emit("functions.rs")?;
    modules(&src.join("forms"), "register", "nvsim_core::FormKinds")?.emit("forms.rs")?;
    modules(&src.join("stores"), "register", "nvsim_core::Start<'_>")?.emit("stores.rs")?;
    let commands = src.join("commands");
    declared(&commands)?
        .and(&joined_enum(&commands, "ScriptCommand", "Command")?)
        .emit("commands.rs")?;
    declared(&src.join("rows"))?.emit("rows.rs")
}
