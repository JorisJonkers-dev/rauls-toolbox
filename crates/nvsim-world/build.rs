// SPDX-License-Identifier: GPL-3.0-only

//! Finds the parts of this crate: every file in one of the folders below `src/` is one. Nobody keeps a list of them.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use nvbase_discover::{Generated, data_files, joined_enum, modules};

fn main() -> io::Result<()> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    modules(&src.join("forms"), "register", "nvsim_core::FormKinds")?.emit("forms.rs")?;
    modules(&src.join("stores"), "register", "crate::Start<'_>")?.emit("stores.rs")?;
    let commands = joined_enum(&src.join("commands"), "WorldCommand", "Command")?;
    declared(applied(commands)).emit("commands.rs")?;
    let events = joined_enum(&src.join("events"), "WorldEvent", "Event")?;
    declared(events).emit("events.rs")?;
    // Only the names of the files are used, not their text.
    let rows = data_files(&src.join("rows"), "rs", "ROWS")?;
    let code = String::new();
    declared(Generated { code, ..rows }).emit("rows.rs")
}

/// Adds the declaration of every file as a module, for the folders whose files have nothing to register.
fn declared(mut parts: Generated) -> Generated {
    // The first path is the folder.
    for (name, file) in parts.names.iter().zip(&parts.watch[1..]) {
        let file = file.display().to_string();
        // Writing to a `String` cannot fail.
        let _ = writeln!(parts.code, "#[path = {file:?}]\npub mod {name};");
    }
    parts
}

/// Adds `WorldCommand::apply`, which hands a command to its file.
fn applied(mut commands: Generated) -> Generated {
    let mut arms = String::new();
    for name in &commands.names {
        // The name that `joined_enum` gives the variant: `Move` for `move_.rs`. With another one this does not compile.
        let words = name.split('_').filter(|word| !word.is_empty());
        let variant: String = words
            .map(|word| word[..1].to_uppercase() + &word[1..])
            .collect();
        let _ = writeln!(
            arms,
            "            Self::{variant}(command) => command.apply(change),"
        );
    }
    let _ = write!(
        commands.code,
        "
impl WorldCommand {{
    /// Applies the command and returns the form that it made, when it made one.
    ///
    /// # Errors
    ///
    /// The [`Refusal`](nvsim_core::Refusal) for the sender. Nothing was changed then.
    pub fn apply<E: From<crate::WorldEvent>>(
        &self,
        change: &mut nvsim_core::Change<'_, E>,
    ) -> Result<Option<nvdata_resolve::FormId>, nvsim_core::Refusal> {{
        match self {{
{arms}        }}
    }}
}}
"
    );
    commands
}
