// SPDX-License-Identifier: GPL-3.0-only

//! [`RecordKind`]: the type of a record.

use std::fmt;

/// The type of a record, as the four bytes a plugin file writes: `WEAP`, `NPC_`, `REFR`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecordKind([u8; 4]);

impl RecordKind {
    /// The kind with these four bytes.
    #[must_use]
    pub const fn new(signature: [u8; 4]) -> Self {
        Self(signature)
    }

    /// The four bytes.
    #[must_use]
    pub const fn signature(self) -> [u8; 4] {
        self.0
    }
}

impl fmt::Display for RecordKind {
    /// The four letters; a byte that is not printable ASCII is written as `\xNN`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.escape_ascii())
    }
}

impl fmt::Debug for RecordKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RecordKind({self})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_reads_as_its_letters_and_a_damaged_one_as_its_bytes() {
        let kind = RecordKind::new(*b"NPC_");
        assert_eq!(kind.to_string(), "NPC_");
        assert_eq!(format!("{kind:?}"), "RecordKind(NPC_)");
        assert_eq!(kind.signature(), *b"NPC_");
        assert_eq!(
            RecordKind::new([b'A', 0, 0xFF, b'\n']).to_string(),
            "A\\x00\\xff\\n"
        );
    }
}
