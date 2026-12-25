// SPDX-License-Identifier: GPL-3.0-only

//! Finds the parts of this crate: every file in one of the folders below `src/` is one. Nobody keeps a list of them.

use std::io;
use std::path::Path;

use nvbase_discover::{declared, joined_enum, modules};

fn main() -> io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    modules(&src.join("forms"), "register", "nvsim_core::FormKinds")?.emit("forms.rs")?;
    modules(&src.join("stores"), "register", "nvsim_core::Start<'_>")?.emit("stores.rs")?;
    modules(
        &src.join("functions"),
        "register",
        "nvsim_script::FunctionTable",
    )?
    .emit("functions.rs")?;
    let commands = src.join("commands");
    declared(&commands)?
        .and(&joined_enum(&commands, "QuestCommand", "Command")?)
        .emit("commands.rs")?;
    let events = src.join("events");
    declared(&events)?
        .and(&joined_enum(&events, "QuestEvent", "Event")?)
        .emit("events.rs")?;
    declared(&src.join("rows"))?.emit("rows.rs")
}
