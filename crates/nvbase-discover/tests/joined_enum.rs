// SPDX-License-Identifier: GPL-3.0-only

//! The code that `joined_enum` writes compiles and does what it says. `joined/golden/command.rs` is that code for the
//! files of `joined/`: the first test keeps the two equal, and the second uses the compiled result.

use std::path::Path;

use joined::{Command, door, wide_world};

mod joined {
    pub mod door;
    pub mod wide_world;

    include!("joined/golden/command.rs");

    impl Command {
        /// How long the command takes, which each part says for itself.
        pub fn hours(&self) -> u32 {
            command!(self, part => part.hours())
        }

        /// The command of the file with this name that takes so long.
        pub fn taking(name: &str, hours: u32) -> Option<Self> {
            command!(name, type Part => Part::taking(hours).map(Self::from), _ => None)
        }
    }

    // `cargo fmt` does not follow `include!`. This shows it the file, so that `cargo fmt --check` refuses generated
    // code that is not formatted.
    #[cfg(rustfmt)]
    #[path = "golden/command.rs"]
    mod shown_to_rustfmt;
}

#[test]
fn the_code_for_a_folder_is_the_committed_file() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/joined");
    let generated = nvbase_discover::joined_enum(&dir, "Command", "Command").unwrap();
    let committed = include_str!("joined/golden/command.rs").replace("\r\n", "\n");
    let code = committed.strip_prefix("// SPDX-License-Identifier: GPL-3.0-only\n\n");
    assert_eq!(Some(&*generated.code), code);
    assert_eq!(generated.names, Command::NAMES);
}

#[test]
fn the_macro_hands_a_value_to_its_part() {
    assert_eq!(Command::from(door::Command::Open).hours(), 0);
    assert_eq!(Command::from(wide_world::Command { hours: 3 }).hours(), 3);
}

#[test]
fn the_macro_finds_the_type_of_a_file_by_its_name() {
    let wait = wide_world::Command { hours: 3 };
    assert_eq!(Command::taking("wide_world", 3), Some(wait.into()));
    assert_eq!(Command::taking("door", 3), None);
    assert_eq!(Command::taking("window", 3), None);
}

#[test]
fn a_part_becomes_the_variant_of_its_file() {
    let open = Command::from(door::Command::Open);
    assert_eq!(open, Command::Door(door::Command::Open));
    assert_eq!(open.name(), "door");
    let wait: Command = wide_world::Command { hours: 3 }.into();
    assert_eq!(wait, Command::WideWorld(wide_world::Command { hours: 3 }));
    assert_eq!(wait.name(), "wide_world");
}
