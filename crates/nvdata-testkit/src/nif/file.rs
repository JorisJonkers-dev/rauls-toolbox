// SPDX-License-Identifier: GPL-3.0-only
//! A container of version 20.2.0.7 around blocks that are given as bytes.
//!
//! The layout is that of the rows `nif-header-fields`, `nif-block-table` and `nif-footer-roots` in
//! `notices/lodwright-rs/provenance`. It is written here once more, so that the reader is not tested with its own
//! writer.

/// The bytes of a block, field by field.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bytes(pub Vec<u8>);

impl Bytes {
    /// One byte.
    pub fn byte(&mut self, value: u8) -> &mut Self {
        self.0.push(value);
        self
    }

    /// 16 bits.
    pub fn short(&mut self, value: u16) -> &mut Self {
        self.0.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// 32 bits.
    pub fn word(&mut self, value: u32) -> &mut Self {
        self.0.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// The number of a block or of a text, or -1 for none.
    pub fn link(&mut self, value: Option<u32>) -> &mut Self {
        self.word(value.unwrap_or(u32::MAX))
    }

    /// How many links follow, and the links.
    pub fn links(&mut self, values: &[u32]) -> &mut Self {
        self.word(length(values.len()));
        for value in values {
            self.word(*value);
        }
        self
    }

    /// Numbers of 32 bits with a point.
    pub fn numbers(&mut self, values: &[f32]) -> &mut Self {
        for value in values {
            self.0.extend_from_slice(&value.to_le_bytes());
        }
        self
    }

    /// How long a text is, and the text.
    pub fn sized(&mut self, text: &str) -> &mut Self {
        self.word(length(text.len()));
        self.0.extend_from_slice(text.as_bytes());
        self
    }
}

fn length(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

/// A file that is being made. A block has the number that [`NifBuilder::add`] gives it, from 0 on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NifBuilder {
    /// The second user version: 34 for the newest files of both games.
    pub stream: u32,
    /// The blocks at the top.
    pub roots: Vec<u32>,
    blocks: Vec<(String, Bytes)>,
    texts: Vec<String>,
}

impl Default for NifBuilder {
    fn default() -> Self {
        Self {
            stream: 34,
            roots: vec![0],
            blocks: Vec::new(),
            texts: Vec::new(),
        }
    }
}

impl NifBuilder {
    /// Adds a block and gives its number.
    pub fn add(&mut self, kind: &str, bytes: Bytes) -> u32 {
        self.blocks.push((kind.to_owned(), bytes));
        length(self.blocks.len() - 1)
    }

    /// The number that the next block gets.
    #[must_use]
    pub fn next(&self) -> u32 {
        length(self.blocks.len())
    }

    /// The bytes of a block that is there, to change them.
    ///
    /// # Panics
    /// When there is no block with this number.
    pub fn block(&mut self, number: u32) -> &mut Vec<u8> {
        &mut self.blocks[number as usize].1.0
    }

    /// The numbers of the blocks of a type.
    #[must_use]
    pub fn of_kind(&self, kind: &str) -> Vec<u32> {
        let blocks = self.blocks.iter().enumerate();
        let of_kind = blocks.filter(|(_, block)| block.0 == kind);
        of_kind.map(|(number, _)| length(number)).collect()
    }

    /// The types of the blocks, each once, in the order in which they came.
    #[must_use]
    pub fn kinds(&self) -> Vec<String> {
        let mut kinds: Vec<String> = Vec::new();
        for (kind, _) in &self.blocks {
            if !kinds.contains(kind) {
                kinds.push(kind.clone());
            }
        }
        kinds
    }

    /// The number of a text in the table of the file.
    pub fn text(&mut self, text: &str) -> u32 {
        if let Some(known) = self.texts.iter().position(|one| one == text) {
            return length(known);
        }
        self.texts.push(text.to_owned());
        length(self.texts.len() - 1)
    }

    /// The file.
    #[must_use]
    pub fn build(&self) -> Vec<u8> {
        let kinds = self.kinds();
        let mut out = Bytes(b"Gamebryo File Format, Version 20.2.0.7\n".to_vec());
        out.word(0x1402_0007).byte(1).word(11);
        out.word(length(self.blocks.len())).word(self.stream);
        // Three texts about how the file was made, each with a zero at its end.
        for _ in 0..3 {
            out.byte(1).byte(0);
        }
        out.short(u16::try_from(kinds.len()).unwrap_or(u16::MAX));
        for kind in &kinds {
            out.sized(kind);
        }
        for (kind, _) in &self.blocks {
            let number = kinds.iter().position(|one| one == kind);
            out.short(number.and_then(|n| u16::try_from(n).ok()).unwrap_or(0));
        }
        for (_, bytes) in &self.blocks {
            out.word(length(bytes.0.len()));
        }
        out.word(length(self.texts.len()));
        let longest = self.texts.iter().map(String::len).max();
        out.word(length(longest.unwrap_or(0)));
        for text in &self.texts {
            out.sized(text);
        }
        out.word(0);
        for (_, bytes) in &self.blocks {
            out.0.extend_from_slice(&bytes.0);
        }
        out.links(&self.roots);
        out.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_its_types_once_and_its_blocks_in_their_order() {
        let mut file = NifBuilder::default();
        let name = file.text("a name");
        assert_eq!((name, file.text("a name"), file.next()), (0, 0, 0));
        let mut bytes = Bytes::default();
        bytes.link(Some(name)).link(None).links(&[]);
        assert_eq!(file.add("MadeUp", bytes.clone()), 0);
        assert_eq!(file.add("Another", Bytes::default()), 1);
        assert_eq!(file.add("MadeUp", bytes), 2);
        assert_eq!(file.kinds(), ["MadeUp", "Another"]);
        assert_eq!(file.of_kind("MadeUp"), [0, 2]);
        let built = file.build();
        // The two blocks of 12 bytes and one root.
        let end = &built[built.len() - 32..];
        assert_eq!(end[24..], [1, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(end[..12], [0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0]);
    }
}
