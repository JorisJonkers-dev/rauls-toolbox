// SPDX-License-Identifier: GPL-3.0-only

/// One variant for every file of the folder, in the order of their names.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// From `door.rs`.
    Door(door::Command),
    /// From `wide_world.rs`.
    WideWorld(wide_world::Command),
}

impl Command {
    /// The names of the files, in the order of the variants.
    #[rustfmt::skip]
    pub const NAMES: &'static [&'static str] = &[
        "door",
        "wide_world",
    ];

    /// The name of the file that this variant comes from, one of [`Self::NAMES`].
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Door(_) => "door",
            Self::WideWorld(_) => "wide_world",
        }
    }
}

impl From<door::Command> for Command {
    fn from(part: door::Command) -> Self {
        Self::Door(part)
    }
}

impl From<wide_world::Command> for Command {
    fn from(part: wide_world::Command) -> Self {
        Self::WideWorld(part)
    }
}

/// Gives `$result` for the part of a value, or for the type of the file with this name.
#[allow(unused_macros)]
macro_rules! command {
    ($name:expr, type $part:ident => $result:expr, _ => $none:expr) => {
        match $name {
            "door" => {
                type $part = door::Command;
                $result
            }
            "wide_world" => {
                type $part = wide_world::Command;
                $result
            }
            _ => $none,
        }
    };
    ($value:expr, $part:ident => $result:expr) => {
        match $value {
            Command::Door($part) => $result,
            Command::WideWorld($part) => $result,
        }
    };
}
