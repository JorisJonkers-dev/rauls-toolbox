// SPDX-License-Identifier: GPL-3.0-only

//! The picture of a mod in a text language: what the memory of its interpreter was after it had read
//! the mod, as far as that differs from an interpreter that read nothing.
//!
//! It is made on the machine of the player and never fetched. Its bytes are read as those of a
//! stranger all the same: nothing in them is trusted to fit, and nothing in them is code. All of the
//! numbers are little-endian:
//!
//! | Bytes | What |
//! | --- | --- |
//! | 8 | [`MARK`] |
//! | 32 | The digest of the interpreter that made it |
//! | 4 | The pages of the memory |
//! | 4 | How many pieces there are |
//! | 8 and more for each piece | Its place, its length, and its bytes. The pieces stand in order, and none is empty |
//! | 32 | The digest of everything before |

use std::sync::Arc;

use nvbase_digest::Sha256;

use crate::state::{BYTES_PER_STEP, CALL_STEPS, price};

/// What a picture starts with. The last byte is the version of the format.
const MARK: [u8; 8] = *b"nvpict\0\x01";

/// The size of a page of memory.
pub const PAGE: usize = 64 * 1024;

/// The most pages that a memory can have.
const MOST_PAGES: u32 = 65_536;

const DIGEST: usize = nvbase_digest::LEN;

/// So many bytes are compared at once.
const BLOCK: usize = 64;

/// The calls of the interpreter for one piece.
const CALLS: u64 = 2;

/// Two pieces that are nearer than this are one. The bytes between them cost less than the calls.
#[expect(clippy::cast_possible_truncation, reason = "it is a small number")]
const GAP: usize = (CALLS * CALL_STEPS * BYTES_PER_STEP) as usize;

const NONE: &str = "it is no picture of a mod. One is made from the text of the mod when the mod is \
                    installed";

const DAMAGED: &str = "its picture is damaged. Make it again from the text of the mod";

/// A piece of memory, with its place.
type Piece = (u32, Arc<[u8]>);

/// The picture of a mod.
#[derive(Debug, PartialEq, Eq)]
pub struct Picture {
    /// The digest of the interpreter that made it.
    pub interpreter: Sha256,
    /// The pages of the memory.
    pub pages: u32,
    /// What is other than in an interpreter that read nothing, with the place of each piece.
    pub pieces: Vec<Piece>,
}

/// The digest of the interpreter that made the picture with these bytes.
///
/// # Errors
///
/// Returns why this is no picture.
pub fn made_by(bytes: &[u8]) -> Result<Sha256, String> {
    let rest = bytes.strip_prefix(&MARK).ok_or(NONE)?;
    let digest = rest.first_chunk::<DIGEST>().ok_or(DAMAGED)?;
    Ok(Sha256::from(*digest))
}

impl Picture {
    /// The picture of a memory that was `before` when the interpreter was new and is `after` now.
    /// Memory only grows, and what comes to it is empty.
    pub fn between(interpreter: Sha256, before: &[u8], after: &[u8]) -> Self {
        let mut found: Vec<(usize, usize)> = Vec::new();
        for (place, now) in after.chunks(BLOCK).enumerate() {
            let start = place * BLOCK;
            let end = start + now.len();
            let same = match before.get(start..end) {
                Some(then) => then == now,
                None => now.iter().all(|byte| *byte == 0),
            };
            match found.last_mut() {
                _ if same => {}
                Some((_, last)) if start - *last < GAP => *last = end,
                _ => found.push((start, end)),
            }
        }
        let number = |number: usize| u32::try_from(number).unwrap_or(u32::MAX);
        let pieces = found.into_iter();
        let pieces = pieces.map(|(start, end)| (number(start), after[start..end].into()));
        Self {
            interpreter,
            pages: number(after.len() / PAGE),
            pieces: pieces.collect(),
        }
    }

    /// The picture as it is kept.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = MARK.to_vec();
        bytes.extend(self.interpreter.as_bytes());
        let mut number = |number: usize, more: &[u8]| {
            let number = u32::try_from(number).unwrap_or(u32::MAX);
            bytes.extend(number.to_le_bytes());
            bytes.extend(more);
        };
        number(self.pages as usize, &[]);
        number(self.pieces.len(), &[]);
        for (at, piece) in &self.pieces {
            number(*at as usize, &[]);
            number(piece.len(), piece);
        }
        let digest = Sha256::of(&bytes);
        bytes.extend(digest.as_bytes());
        bytes
    }

    /// Reads a picture of at most so many bytes.
    ///
    /// # Errors
    ///
    /// Returns why it is refused.
    pub fn open(bytes: &[u8], most: usize) -> Result<Self, String> {
        let interpreter = made_by(bytes)?;
        if bytes.len() > most {
            return Err(format!("its picture has more than {most} bytes"));
        }
        let (all, digest) = bytes.split_last_chunk::<DIGEST>().ok_or(DAMAGED)?;
        if Sha256::of(all) != Sha256::from(*digest) {
            return Err(DAMAGED.to_owned());
        }
        let rest = all.get(MARK.len() + DIGEST..).ok_or(DAMAGED)?;
        let (pages, pieces) = pieces(rest).ok_or(DAMAGED)?;
        Ok(Self {
            interpreter,
            pages,
            pieces,
        })
    }

    /// The steps for laying it into a memory, without those that the interpreter takes itself.
    pub fn price(&self) -> u64 {
        let pieces = self.pieces.iter();
        let each = pieces.map(|(_, piece)| CALLS * CALL_STEPS + price(piece.len() as u64));
        each.sum()
    }
}

/// The pages and the pieces, when they are what the format says: each piece is behind the one before
/// it and inside the memory, and nothing comes after the last one.
fn pieces(bytes: &[u8]) -> Option<(u32, Vec<Piece>)> {
    fn number(rest: &mut &[u8]) -> Option<u32> {
        let (number, behind) = rest.split_first_chunk()?;
        *rest = behind;
        Some(u32::from_le_bytes(*number))
    }
    let mut rest = bytes;
    let pages = number(&mut rest)?;
    if pages > MOST_PAGES {
        return None;
    }
    let memory = u64::from(pages) * PAGE as u64;
    let count = number(&mut rest)?;
    let mut free = 0;
    // The count is what the file says, so no room is made for it.
    let mut pieces = Vec::new();
    for _ in 0..count {
        let at = number(&mut rest)?;
        let length = usize::try_from(number(&mut rest)?).ok()?;
        let (piece, behind) = rest.split_at_checked(length)?;
        let end = u64::from(at) + length as u64;
        if piece.is_empty() || u64::from(at) < free || end > memory {
            return None;
        }
        (rest, free) = (behind, end);
        pieces.push((at, piece.into()));
    }
    rest.is_empty().then_some((pages, pieces))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOST: usize = 1024 * 1024;

    fn maker() -> Sha256 {
        Sha256::of(b"a made-up interpreter")
    }

    fn made() -> Picture {
        let mut after = vec![0; 2 * PAGE];
        after[10] = 1;
        after[500] = 2;
        after[70_000..70_100].fill(3);
        Picture::between(maker(), &vec![0; PAGE], &after)
    }

    /// The same with other pieces and a digest that is right.
    fn with(pages: u32, pieces: &[(u32, &[u8])]) -> Result<Picture, String> {
        let pieces = pieces.iter().map(|(at, piece)| (*at, (*piece).into()));
        let picture = Picture {
            interpreter: maker(),
            pages,
            pieces: pieces.collect(),
        };
        Picture::open(&picture.to_bytes(), MOST)
    }

    #[test]
    fn a_picture_has_what_is_other_and_nothing_else() {
        let picture = made();
        let places: Vec<_> = picture.pieces.iter().map(|(at, _)| *at).collect();
        // The first two are so near that they are one piece.
        assert_eq!((picture.pages, places), (2, vec![0, 69_952]));
        assert_eq!(picture.pieces[0].1.len(), 512);
        assert_eq!(picture.price(), 2 * 128 + (512 + 192) / 8);
        assert_eq!(Picture::open(&picture.to_bytes(), MOST), Ok(picture));
        // What was there before and is empty now is a change too.
        let (full, empty) = (vec![7; PAGE], vec![0; PAGE]);
        let emptied = Picture::between(maker(), &full, &empty);
        assert_eq!(emptied.pieces, [(0, empty.into())]);
        let same = Picture::between(maker(), &full, &full);
        assert_eq!(Picture::open(&same.to_bytes(), MOST).unwrap().pieces, []);
    }

    #[test]
    fn a_picture_that_changed_or_ends_too_early_is_damaged() {
        let whole = made().to_bytes();
        for at in MARK.len()..whole.len() {
            let mut other = whole.clone();
            other[at] ^= 1;
            assert_eq!(Picture::open(&other, MOST), Err(DAMAGED.to_owned()), "{at}");
            let short = Picture::open(&whole[..at], MOST);
            assert_eq!(short, Err(DAMAGED.to_owned()), "{at}");
        }
        for none in [&b""[..], &whole[1..], &whole[..MARK.len() - 1], b"return 1"] {
            assert_eq!(Picture::open(none, MOST), Err(NONE.to_owned()));
        }
        let most = whole.len() - 1;
        let large = format!("its picture has more than {most} bytes");
        assert_eq!(Picture::open(&whole, most), Err(large));
        assert_eq!(made_by(&whole), Ok(maker()));
    }

    /// A stranger can write the right digest under anything.
    #[test]
    fn a_picture_whose_pieces_do_not_fit_is_damaged_with_the_right_digest_too() {
        let last = u32::try_from(PAGE).unwrap() - 1;
        assert!(with(1, &[(0, b"ab"), (2, b"c"), (last, b"d")]).is_ok());
        assert!(with(0, &[]).is_ok());
        for (pages, pieces) in [
            (1, &[(last, &b"ab"[..])][..]),
            (0, &[(0, b"a")]),
            (1, &[(4, b"ab"), (5, b"c")]),
            (1, &[(4, b"ab"), (0, b"c")]),
            (1, &[(0, b"")]),
            (MOST_PAGES, &[(u32::MAX, b"ab")]),
            (MOST_PAGES + 1, &[(0, b"a")]),
        ] {
            assert_eq!(with(pages, pieces), Err(DAMAGED.to_owned()), "{pieces:?}");
        }
        // A count that is not true, and bytes behind the last piece.
        let whole = with(1, &[(0, b"ab")]).unwrap().to_bytes();
        let count = MARK.len() + DIGEST + 4;
        for (count_now, more) in [(2, &b""[..]), (u32::MAX, b""), (0, b""), (1, b"x")] {
            let mut bytes = whole[..whole.len() - DIGEST].to_vec();
            bytes[count..count + 4].copy_from_slice(&u32::to_le_bytes(count_now));
            bytes.extend(more);
            let digest = Sha256::of(&bytes);
            bytes.extend(digest.as_bytes());
            assert_eq!(Picture::open(&bytes, MOST), Err(DAMAGED.to_owned()));
        }
    }
}
