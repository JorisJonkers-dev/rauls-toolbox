// SPDX-License-Identifier: GPL-3.0-only

//! The one error type of the crate.

use std::fmt;

/// Why an id, a key, a load order or a master map was refused. Every message names the plugin
/// and the value involved.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// A local id above 24 bits.
    LocalOutOfRange {
        /// The refused value.
        value: u64,
    },
    /// A plugin slot above 29 bits.
    SlotOutOfRange {
        /// The refused value.
        value: u64,
    },
    /// A 64-bit value that is not a form id: it needs more than 53 bits.
    IdOutOfRange {
        /// The refused value.
        value: u64,
    },
    /// Text that is not a form id or a form key.
    BadText {
        /// The refused text.
        text: String,
        /// What is wrong with it.
        reason: &'static str,
    },
    /// A plugin name with no base name, such as an empty name or `Data\`.
    EmptyPluginName {
        /// The refused name.
        name: String,
    },
    /// Two plugins of a load order that fold to the same name.
    DuplicatePlugin {
        /// The name that came first.
        first: String,
        /// The name that came again.
        second: String,
    },
    /// A load order longer than the slots allow.
    TooManyPlugins {
        /// The length asked for.
        len: usize,
        /// The longest load order.
        max: usize,
    },
    /// A plugin that names more masters than the file format holds.
    TooManyMasters {
        /// The plugin.
        plugin: String,
        /// The number of masters it names.
        count: usize,
    },
    /// A plugin that is not in the load order.
    UnknownPlugin {
        /// The plugin.
        plugin: String,
    },
    /// A master that is not in the load order.
    MissingMaster {
        /// The plugin that names it.
        plugin: String,
        /// The master.
        master: String,
    },
    /// A raw id whose master byte is larger than the plugin's master count.
    MasterIndexOutOfRange {
        /// The plugin the id was read from.
        plugin: String,
        /// The raw id.
        raw: u32,
        /// The number of masters of the plugin.
        masters: usize,
    },
    /// A slot that no plugin of the load order holds.
    UnknownSlot {
        /// The slot.
        slot: u32,
    },
    /// A form made at run time, which no plugin owns and so has no key.
    RunTimeForm {
        /// The id.
        id: u64,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LocalOutOfRange { value } => {
                write!(f, "local id {value:#x} does not fit in 24 bits")
            }
            Self::SlotOutOfRange { value } => {
                write!(f, "plugin slot {value:#x} does not fit in 29 bits")
            }
            Self::IdOutOfRange { value } => {
                write!(f, "form id {value:#x} does not fit in 53 bits")
            }
            Self::BadText { text, reason } => write!(f, "`{text}` is not an id: {reason}"),
            Self::EmptyPluginName { name } => {
                write!(f, "plugin name `{name}` has no base name")
            }
            Self::DuplicatePlugin { first, second } => write!(
                f,
                "plugin `{second}` is in the load order twice (it is the same name as `{first}` once folded)"
            ),
            Self::TooManyPlugins { len, max } => write!(
                f,
                "a load order of {len} plugins is too long: the slots number at most {max}"
            ),
            Self::TooManyMasters { plugin, count } => write!(
                f,
                "plugin `{plugin}` names {count} masters; a plugin file holds at most 255"
            ),
            Self::UnknownPlugin { plugin } => {
                write!(f, "plugin `{plugin}` is not in the load order")
            }
            Self::MissingMaster { plugin, master } => write!(
                f,
                "plugin `{plugin}` needs the master `{master}`, which is not in the load order"
            ),
            Self::MasterIndexOutOfRange {
                plugin,
                raw,
                masters,
            } => write!(
                f,
                "form id {raw:08X} of plugin `{plugin}` names master {} but the plugin has {masters} master(s)",
                raw >> 24
            ),
            Self::UnknownSlot { slot } => {
                write!(f, "no plugin of the load order holds slot {slot}")
            }
            Self::RunTimeForm { id } => write!(
                f,
                "form id {id:08X} was made at run time and belongs to no plugin, so it has no key"
            ),
        }
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_name_the_plugin_and_the_value() {
        let missing = Error::MissingMaster {
            plugin: "B.esp".into(),
            master: "A.esm".into(),
        }
        .to_string();
        assert!(missing.contains("B.esp") && missing.contains("A.esm"));
        let index = Error::MasterIndexOutOfRange {
            plugin: "B.esp".into(),
            raw: 0x0500_0001,
            masters: 2,
        }
        .to_string();
        assert!(index.contains("B.esp") && index.contains("05000001") && index.contains('2'));
        let many = Error::TooManyMasters {
            plugin: "B.esp".into(),
            count: 256,
        }
        .to_string();
        assert!(many.contains("B.esp") && many.contains("256"));
        let twice = Error::DuplicatePlugin {
            first: "A.esm".into(),
            second: "a.ESM".into(),
        }
        .to_string();
        assert!(twice.contains("A.esm") && twice.contains("a.ESM"));
        assert!(
            Error::LocalOutOfRange { value: 0x100_0000 }
                .to_string()
                .contains("0x1000000")
        );
    }
}
