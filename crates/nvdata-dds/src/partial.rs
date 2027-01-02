// SPDX-License-Identifier: GPL-3.0-only
//! Reading a part of a texture file: where each size of each side lies, from the header alone, and reading only
//! the sizes asked for, from a given one downwards.
//!
//! The places follow from the same layout facts as [`Texture`](crate::Texture) reads them, `[documented]` by
//! Microsoft ("DDS File Layout for Textures", "DDS File Layout for Cubic Environment Maps"); the claims are C11,
//! C18 and C19 of `specs/dds/texture-formats.md`. A file that is too short, or whose header lies about its sizes,
//! is a typed error, never a panic and never an allocation beyond what the file itself holds: every length is
//! checked against the file before a byte is read.
//!
//! A texture inside a compressed archive cannot be read in part: an archive gives a compressed entry whole,
//! inflated in one piece, so [`PartialTexture`] is for a loose file or an entry stored whole. Nothing is claimed
//! here about the bytes a texture out of an archive takes; the counts this module's tests measure are of loose
//! files only.

use std::io::{Read, Seek, SeekFrom};

use crate::dds::{HEADER_LEN, check_length};
use crate::error::{DdsError, Result};
use crate::newer;
use crate::texture::{Sides, TextureHeader, read_shape};

/// The part that a cut-off file lacks, when the places of every side are asked for.
const EVERY_SIDE: &str = "texture with all its sides";

/// Where one size of one side lies in the file, from the header alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LevelPlace {
    /// The side, counted from 0.
    pub side: usize,
    /// The level, counted from 0 (the largest size).
    pub level: u32,
    /// Offset of the size in the file.
    pub at: u64,
    /// Bytes of the size. One size is at most the largest the dimensions allow, so it fits a `usize`;
    /// the offset does not, which is why it is a `u64`.
    pub len: usize,
}

impl LevelPlace {
    /// The bytes of the size in a file held in memory: the range of its place.
    ///
    /// # Errors
    /// [`DdsError::Truncated`] when the file ends before the size does.
    pub fn slice<'a>(&self, bytes: &'a [u8]) -> Result<&'a [u8]> {
        let at = usize::try_from(self.at).unwrap_or(usize::MAX);
        let found = bytes.len().saturating_sub(at);
        bytes
            .get(at..at.saturating_add(self.len))
            .ok_or(DdsError::Truncated {
                part: "size",
                at,
                needed: self.len,
                found,
            })
    }
}

/// The places of every size of every side of a file held in memory, computed from the header alone.
///
/// The file must hold every side the header names, so the places never lie; bytes behind the last side are no
/// fault.
///
/// # Errors
/// As [`Texture::read`](crate::Texture::read), and [`DdsError::Truncated`] when the file ends before the last
/// side.
pub fn level_places(bytes: &[u8]) -> Result<Vec<LevelPlace>> {
    let (header, sides, data_at) = read_shape(bytes)?;
    check_length(bytes, EVERY_SIDE, data_at, whole_bytes(&header, sides))?;
    Ok(places(&header, sides, data_at as u64))
}

/// Bytes of all the sides the header names.
fn whole_bytes(header: &TextureHeader, sides: Sides) -> usize {
    header.data_bytes().saturating_mul(sides.count())
}

/// The places of every size of every side, from a checked shape.
fn places(header: &TextureHeader, sides: Sides, data_at: u64) -> Vec<LevelPlace> {
    let side_bytes = header.data_bytes() as u64;
    let mut out = Vec::with_capacity(sides.count() * header.mip_count as usize);
    for side in 0..sides.count() {
        let mut at = data_at + side as u64 * side_bytes;
        for (level, (width, height)) in (0..header.mip_count).zip(header.levels()) {
            let len = header.layout.surface_bytes(width, height);
            out.push(LevelPlace {
                side,
                level,
                at,
                len,
            });
            at += len as u64;
        }
    }
    out
}

/// One size read from a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredLevel {
    /// The level, counted from 0 (the largest size).
    pub level: u32,
    /// The bytes of the size, as they are stored.
    pub bytes: Vec<u8>,
}

/// A texture file read in parts: the header alone is read up front, and each size is read on ask.
///
/// A texture inside a compressed archive cannot be read in part (see the module's words); this is for a loose
/// file or an entry stored whole.
#[derive(Debug, Clone)]
pub struct PartialTexture {
    header: TextureHeader,
    sides: Sides,
    /// Where the pixels begin.
    data_at: u64,
}

impl PartialTexture {
    /// Read the header alone (128 bytes, or 148 with the newer one) and the length of the file, and check that
    /// the file holds every side the header names. The reader is read from its start, wherever it stands, so
    /// the same reader can be read again.
    ///
    /// # Errors
    /// As [`level_places`], and [`DdsError::Io`] when the reader fails.
    pub fn read<R: Read + Seek>(reader: &mut R) -> Result<Self> {
        reader
            .seek(SeekFrom::Start(0))
            .map_err(|error| DdsError::Io {
                part: "header",
                kind: error.kind(),
            })?;
        let mut head = [0_u8; HEADER_LEN];
        read_exact_at(reader, &mut head, "header", 0)?;
        let mut bytes = head.to_vec();
        if newer::follows(&head) {
            let mut extra = [0_u8; newer::LEN];
            read_exact_at(reader, &mut extra, "DX10 header", HEADER_LEN as u64)?;
            bytes.extend_from_slice(&extra);
        }
        let (header, sides, data_at) = read_shape(&bytes)?;
        let len = reader
            .seek(SeekFrom::End(0))
            .map_err(|error| DdsError::Io {
                part: "file length",
                kind: error.kind(),
            })?;
        let whole = whole_bytes(&header, sides) as u64;
        if len < data_at as u64 + whole {
            return Err(DdsError::Truncated {
                part: EVERY_SIDE,
                at: data_at,
                needed: whole_bytes(&header, sides),
                found: usize::try_from(len.saturating_sub(data_at as u64)).unwrap_or(usize::MAX),
            });
        }
        Ok(Self {
            header,
            sides,
            data_at: data_at as u64,
        })
    }

    /// The header of the texture.
    #[must_use]
    pub const fn header(&self) -> &TextureHeader {
        &self.header
    }

    /// How many sides the header says the texture has.
    #[must_use]
    pub const fn sides(&self) -> Sides {
        self.sides
    }

    /// Where each size of each side lies, from the header alone.
    #[must_use]
    pub fn places(&self) -> Vec<LevelPlace> {
        places(&self.header, self.sides, self.data_at)
    }

    /// The place of one size of one side.
    ///
    /// # Errors
    /// [`DdsError::NoSide`] and [`DdsError::NoLevel`] when the texture has no such side or size.
    fn place(&self, side: usize, level: u32) -> Result<LevelPlace> {
        if side >= self.sides.count() {
            return Err(DdsError::NoSide(side));
        }
        if level >= self.header.mip_count {
            return Err(DdsError::NoLevel(level));
        }
        let side_bytes = self.header.data_bytes() as u64;
        let mut at = self.data_at + side as u64 * side_bytes;
        for (width, height) in self.header.levels().take(level as usize) {
            at += self.header.layout.surface_bytes(width, height) as u64;
        }
        let (width, height) = self.header.levels().nth(level as usize).unwrap_or((1, 1));
        Ok(LevelPlace {
            side,
            level,
            at,
            len: self.header.layout.surface_bytes(width, height),
        })
    }

    /// The bytes of one size of one side, read from the reader; nothing else is read.
    ///
    /// # Errors
    /// [`DdsError::NoSide`], [`DdsError::NoLevel`], [`DdsError::Io`] when the reader fails, and
    /// [`DdsError::Truncated`] when the reader ends before the size does (the length was checked at
    /// [`PartialTexture::read`], so this is a reader that changed underneath).
    pub fn read_level<R: Read + Seek>(
        &self,
        reader: &mut R,
        side: usize,
        level: u32,
    ) -> Result<Vec<u8>> {
        let place = self.place(side, level)?;
        reader
            .seek(SeekFrom::Start(place.at))
            .map_err(|error| DdsError::Io {
                part: "size",
                kind: error.kind(),
            })?;
        let mut bytes = vec![0_u8; place.len];
        read_exact_at(reader, &mut bytes, "size", place.at)?;
        Ok(bytes)
    }

    /// The sizes from `from` downwards (to the smallest), each read once, in the order of the file.
    ///
    /// # Errors
    /// As [`PartialTexture::read_level`].
    pub fn read_from<R: Read + Seek>(
        &self,
        reader: &mut R,
        side: usize,
        from: u32,
    ) -> Result<Vec<StoredLevel>> {
        if side >= self.sides.count() {
            return Err(DdsError::NoSide(side));
        }
        if from >= self.header.mip_count {
            return Err(DdsError::NoLevel(from));
        }
        (from..self.header.mip_count)
            .map(|level| {
                let bytes = self.read_level(reader, side, level)?;
                Ok(StoredLevel { level, bytes })
            })
            .collect()
    }
}

/// Read exactly `buf.len()` bytes from the reader, or the error that says how far it came.
fn read_exact_at<R: Read>(
    reader: &mut R,
    buf: &mut [u8],
    part: &'static str,
    at: u64,
) -> Result<()> {
    let mut done = 0;
    while done < buf.len() {
        match reader.read(&mut buf[done..]) {
            Ok(0) => {
                return Err(DdsError::Truncated {
                    part,
                    at: usize::try_from(at).unwrap_or(usize::MAX),
                    needed: buf.len(),
                    found: done,
                });
            }
            Ok(read) => done += read,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => {
                return Err(DdsError::Io {
                    part,
                    kind: error.kind(),
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::texture::Layout;

    /// A shape of 16 by 16, BC1, four sizes, two sides, pixels at 128.
    fn shape() -> (TextureHeader, Sides, usize) {
        let header = TextureHeader {
            width: 16,
            height: 16,
            mip_count: 4,
            layout: Layout::Block(crate::BlockKind::Bc1),
        };
        (header, Sides::Six, 128)
    }

    #[test]
    fn the_places_of_a_side_follow_one_another() {
        let (header, sides, data_at) = shape();
        let places = places(&header, sides, data_at as u64);
        assert_eq!(places.len(), 6 * 4);
        // 16 by 16 of BC1 is 4 by 4 blocks of 8 bytes; each size halves.
        let lens = [128_usize, 32, 8, 8];
        for side in 0..6 {
            let mut at = 128 + side as u64 * 176;
            for (level, &len) in lens.iter().enumerate() {
                let place = places[side * 4 + level];
                assert_eq!(
                    (place.side, place.level),
                    (side, u32::try_from(level).unwrap())
                );
                assert_eq!(place.at, at);
                assert_eq!(place.len, len);
                at += len as u64;
            }
        }
    }

    #[test]
    fn a_place_beyond_the_file_is_an_error_and_not_a_panic() {
        let place = LevelPlace {
            side: 0,
            level: 0,
            at: 100,
            len: 50,
        };
        let bytes = [0_u8; 120];
        assert!(matches!(
            place.slice(&bytes),
            Err(DdsError::Truncated {
                part: "size",
                at: 100,
                needed: 50,
                found: 20
            })
        ));
        assert_eq!(
            LevelPlace {
                side: 0,
                level: 0,
                at: 100,
                len: 20
            }
            .slice(&bytes)
            .unwrap(),
            &bytes[100..120]
        );
    }
}
