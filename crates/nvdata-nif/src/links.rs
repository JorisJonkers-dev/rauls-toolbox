// SPDX-License-Identifier: GPL-3.0-only
//! The blocks of a file as the readers of plain data go from one to the next, with what they leave out and how much
//! they may still take.

use std::collections::HashSet;

use crate::block::{Body, Profile};
use crate::error::NifError;
use crate::file::{Block, NifFile};
use crate::io::Reader;
use crate::model::{LeftOut, ModelError, Why};

/// The longest name of a block type that [`LeftOut::kind`] repeats, and the longest text with a name, in bytes.
const MAX_KIND: usize = 64;

/// A text with a name.
pub(crate) const TEXT: &[u8] = b"NiStringExtraData";

/// The newest stream that is read: the second user version of Fallout: New Vegas. A later one belongs to a later game,
/// whose shapes name their textures in another way.
const NEWEST_STREAM: u32 = 34;

/// How many bytes the skins, the animations or the solid shapes of one file may take. Many shapes may name one skin,
/// many targets one list of keys, and many lists one solid shape, so a small file could ask for any number. The number is a choice of this reader: `[hypothesis]` no
/// file of the game or of a mod comes near it.
pub const MAX_BYTES: usize = 1 << 26;

pub(crate) type Result<T> = std::result::Result<T, ModelError>;

/// What is wrong with a block. Whoever knows its number makes a [`ModelError`] of it.
pub(crate) struct Wrong(pub &'static str);

impl From<NifError> for Wrong {
    fn from(_: NifError) -> Self {
        Self("does not have the fields of its type")
    }
}

/// A block of a known type has no bytes behind its fields.
pub(crate) fn ended(r: &Reader<'_>) -> std::result::Result<(), Wrong> {
    if r.remaining() == 0 {
        Ok(())
    } else {
        Err(Wrong("has more bytes than the fields of its type"))
    }
}

impl Wrong {
    pub(crate) const fn at(self, block: usize) -> ModelError {
        wrong(block, self.0)
    }
}

pub(crate) const fn wrong(block: usize, what: &'static str) -> ModelError {
    ModelError::Block { block, what }
}

/// The blocks of a file.
pub(crate) struct Links<'a> {
    file: &'a NifFile,
    /// What the reader did not take, each block once.
    pub left_out: Vec<LeftOut>,
    /// The blocks that are in it.
    told: HashSet<usize>,
    /// What is left of [`MAX_BYTES`].
    bytes_left: usize,
}

impl<'a> Links<'a> {
    pub(crate) fn new(file: &'a NifFile) -> Result<Self> {
        let stream = file.header.profile().user_version2;
        if stream > NEWEST_STREAM {
            return Err(ModelError::LaterGame(stream));
        }
        Ok(Self {
            file,
            left_out: Vec::new(),
            told: HashSet::new(),
            bytes_left: MAX_BYTES,
        })
    }

    pub(crate) fn profile(&self) -> Profile {
        self.file.header.profile()
    }

    /// The block that another one names.
    pub(crate) fn link(&self, from: usize, link: i32) -> Result<Option<usize>> {
        if link == -1 {
            return Ok(None);
        }
        let block = usize::try_from(link).ok();
        let there = block.filter(|block| *block < self.file.blocks.len());
        there
            .map(Some)
            .ok_or(wrong(from, "names a block that is not there"))
    }

    pub(crate) fn body(&self, block: usize) -> &'a Body {
        &self.file.blocks[block].body
    }

    /// The name of the type of a block. A file that was made in code may have a number without one.
    pub(crate) fn kind(&self, block: usize) -> &'a [u8] {
        let index = usize::from(self.file.blocks[block].type_index);
        let types = &self.file.header.block_types;
        types.get(index).map_or(b"", Vec::as_slice)
    }

    /// The content of a block of a type that the container does not know.
    pub(crate) fn bytes(&mut self, block: usize) -> Result<&'a [u8]> {
        let bytes = self.look_at(block, self.kind(block))?;
        self.spend(block, bytes.len())?;
        Ok(bytes)
    }

    /// The same, when its type is this one.
    pub(crate) fn bytes_of(&mut self, block: usize, kind: &[u8]) -> Result<&'a [u8]> {
        self.look_at(block, kind)?;
        self.bytes(block)
    }

    /// The same, for one who takes only a part of it and counts that part.
    pub(crate) fn look_at(&self, block: usize, kind: &[u8]) -> Result<&'a [u8]> {
        match self.body(block) {
            Body::Opaque(bytes) if self.kind(block) == kind => Ok(bytes),
            _ => Err(wrong(block, "is of another type than its place asks for")),
        }
    }

    /// Counts what is taken for a block, before it is made.
    pub(crate) fn spend(&mut self, block: usize, bytes: usize) -> Result<()> {
        self.count(bytes).map_err(|what| what.at(block))
    }

    /// The same, for one who names the block later.
    pub(crate) fn count(&mut self, bytes: usize) -> std::result::Result<(), Wrong> {
        self.bytes_left = self
            .bytes_left
            .checked_sub(bytes)
            .ok_or(Wrong("gives the file more than is read"))?;
        Ok(())
    }

    /// An entry of the string table, or an empty text for -1.
    pub(crate) fn text(&mut self, block: usize, index: i32) -> Result<String> {
        if index == -1 {
            return Ok(String::new());
        }
        let entry = usize::try_from(index).ok();
        let entry = entry.and_then(|at| self.file.header.strings.get(at));
        let entry = entry.ok_or(wrong(block, "names a text that is not there"))?;
        // What is no UTF-8 becomes longer.
        let text = String::from_utf8_lossy(entry);
        self.spend(block, text.len())?;
        Ok(text.into_owned())
    }

    /// The name and the text of a `NiStringExtraData`, when the block is one that is sound.
    pub(crate) fn named_text(&self, block: usize) -> Option<(String, String)> {
        let Block {
            body: Body::Opaque(bytes),
            ..
        } = self.file.blocks.get(block)?
        else {
            return None;
        };
        if self.kind(block) != TEXT {
            return None;
        }
        let ([name, text_at], []) = bytes.as_chunks::<4>() else {
            return None;
        };
        let text = |index: &[u8; 4]| {
            let index = usize::try_from(i32::from_le_bytes(*index)).ok()?;
            let entry = self.file.header.strings.get(index)?;
            let entry = entry.get(..entry.len().min(MAX_KIND))?;
            Some(String::from_utf8_lossy(entry).into_owned())
        };
        Some((text(name)?, text(text_at)?))
    }

    pub(crate) fn leave_out(&mut self, block: usize, why: Why) {
        if !self.told.insert(block) {
            return;
        }
        let kind = self.kind(block);
        let kind = String::from_utf8_lossy(&kind[..kind.len().min(MAX_KIND)]).into_owned();
        self.left_out.push(LeftOut { block, kind, why });
    }

    /// Names the block of a link, when there is one.
    pub(crate) fn leave_out_link(&mut self, from: usize, link: i32, why: Why) -> Result<()> {
        if let Some(block) = self.link(from, link)? {
            self.leave_out(block, why);
        }
        Ok(())
    }
}
