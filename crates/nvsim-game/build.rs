// SPDX-License-Identifier: GPL-3.0-only

//! Finds the domains: every file in `src/domains/` is one. Nobody keeps a list of them.

use std::io;
use std::path::Path;

use nvbase_discover::{joined_enum, modules};

fn main() -> io::Result<()> {
    let domains = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/domains");
    modules(&domains, "register", "crate::Parts")?
        .and(&joined_enum(&domains, "Command", "Command")?)
        .and(&joined_enum(&domains, "Event", "Event")?)
        .emit("domains.rs")
}
