// SPDX-License-Identifier: GPL-3.0-only
//! A place in the bytes of a file, and the parts that several kinds of file share. All numbers are little endian (C1).

use crate::{FaceError, LARGEST, MAX_NAMED, Result};

/// The bytes from a place on. Every count is compared with the bytes that are left before anything is made for it.
pub(crate) struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    /// The bytes after the eight letters that a file of this kind starts with.
    pub(crate) fn of(data: &'a [u8], magic: &'static str) -> Result<Self> {
        if data.starts_with(magic.as_bytes()) {
            let at = magic.len();
            Ok(Self { data, at })
        } else {
            Err(FaceError::BadMagic { expected: magic })
        }
    }

    pub(crate) fn at(&self) -> usize {
        self.at
    }

    pub(crate) fn left(&self) -> usize {
        self.data.len() - self.at
    }

    pub(crate) fn take(&mut self, needed: usize) -> Result<&'a [u8]> {
        let at = self.at;
        let end = at.checked_add(needed);
        let bytes = end.and_then(|end| self.data.get(at..end));
        let bytes = bytes.ok_or(FaceError::Truncated { at, needed })?;
        self.at += needed;
        Ok(bytes)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let mut out = [0; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(crate) fn u32s<const N: usize>(&mut self) -> Result<[u32; N]> {
        let mut out = [0; N];
        for number in &mut out {
            *number = self.u32()?;
        }
        Ok(out)
    }

    fn i16(&mut self) -> Result<i16> {
        self.array().map(i16::from_le_bytes)
    }

    pub(crate) fn f32(&mut self, what: &'static str) -> Result<f32> {
        let at = self.at;
        let number = f32::from_le_bytes(self.array()?);
        if number.abs() <= LARGEST {
            Ok(number)
        } else {
            Err(FaceError::BadNumber { what, at })
        }
    }

    pub(crate) fn floats<const N: usize>(&mut self, what: &'static str) -> Result<[f32; N]> {
        let mut out = [0.0; N];
        for number in &mut out {
            *number = self.f32(what)?;
        }
        Ok(out)
    }

    /// A count of a thing that has a limit of its own.
    pub(crate) fn limited(&mut self, what: &'static str, limit: usize) -> Result<usize> {
        within(what, self.u32()?, limit)
    }

    /// `count` as a number of things that start here, when each has `size` bytes or more.
    pub(crate) fn room_for(&self, what: &'static str, count: u32, size: usize) -> Result<usize> {
        let room = self.left().checked_div(size).unwrap_or(usize::MAX);
        let fits = usize::try_from(count).ok().filter(|count| *count <= room);
        fits.ok_or(FaceError::BadCount {
            what,
            count,
            at: self.at,
            room,
        })
    }

    /// That many things of `size` bytes or more, one after the other.
    pub(crate) fn many<T>(
        &mut self,
        what: &'static str,
        count: usize,
        size: usize,
        mut read: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let count = u32::try_from(count).unwrap_or(u32::MAX);
        let count = self.room_for(what, count, size)?;
        (0..count).map(|_| read(self)).collect()
    }

    /// Things that have a name of their own, so that each takes more memory than bytes in the file.
    pub(crate) fn named<T>(
        &mut self,
        what: &'static str,
        count: u32,
        size: usize,
        read: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let count = within(what, count, MAX_NAMED)?;
        self.many(what, count, size, read)
    }

    /// Numbers of things of which there are `of`.
    pub(crate) fn numbers<const N: usize>(
        &mut self,
        what: &'static str,
        of: usize,
    ) -> Result<[u32; N]> {
        let mut out = [0; N];
        for slot in &mut out {
            let at = self.at;
            let number = self.u32()?;
            if usize::try_from(number).map_or(true, |number| number >= of) {
                return Err(FaceError::NotThere {
                    what,
                    number,
                    at,
                    of,
                });
            }
            *slot = number;
        }
        Ok(out)
    }

    /// The length of a name, and the name without the zeros at its end (C10). `wide` names have letters of two bytes.
    pub(crate) fn name(&mut self, wide: bool) -> Result<String> {
        let letters = self.u32()?;
        let size = if wide { 2 } else { 1 };
        let letters = self.room_for("letters of a name", letters, size)?;
        let bytes = self.take(letters * size)?;
        let name = if wide {
            let (pairs, _) = bytes.as_chunks::<2>();
            let letters: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
            String::from_utf16_lossy(&letters)
        } else {
            String::from_utf8_lossy(bytes).into_owned()
        };
        Ok(name.trim_end_matches('\0').to_owned())
    }
}

fn within(what: &'static str, count: u32, limit: usize) -> Result<usize> {
    let fits = usize::try_from(count).ok().filter(|count| *count <= limit);
    fits.ok_or(FaceError::TooMany { what, count, limit })
}

/// A move of every vertex of a mesh, in whole steps of one length.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Moves {
    /// The length of one step.
    pub scale: f32,
    /// How many steps each vertex goes along x, y and z.
    pub steps: Vec<[i16; 3]>,
}

impl Moves {
    /// How far one vertex goes when the whole move is made. None when the mesh has no such vertex.
    #[must_use]
    pub fn of(&self, vertex: usize) -> Option<[f32; 3]> {
        let steps = self.steps.get(vertex)?;
        Some(steps.map(|step| self.scale * f32::from(step)))
    }

    pub(crate) fn read(reader: &mut Reader<'_>, vertices: usize) -> Result<Self> {
        let scale = reader.f32("the scale of a move")?;
        let steps = reader.many("moved vertices", vertices, 6, |reader| {
            Ok([reader.i16()?, reader.i16()?, reader.i16()?])
        })?;
        Ok(Self { scale, steps })
    }

    pub(crate) fn write(&self, out: &mut Vec<u8>, vertices: usize) -> Result<()> {
        if self.steps.len() != vertices {
            return Err(FaceError::CannotWrite(
                "a move has another number of vertices than the mesh",
            ));
        }
        put_f32s(out, &[self.scale]);
        for step in self.steps.as_flattened() {
            out.extend_from_slice(&step.to_le_bytes());
        }
        Ok(())
    }
}

/// The last step of every writer: a file is given out only when it reads back as what it was made of. So a writer refuses
/// what the reader refuses, with the same error and the place in the file that it would have been.
pub(crate) fn read_back<T: PartialEq>(
    made_of: &T,
    file: Vec<u8>,
    read: fn(&[u8]) -> Result<T>,
) -> Result<Vec<u8>> {
    if read(&file)? == *made_of {
        Ok(file)
    } else {
        Err(FaceError::CannotWrite("it would not read back as the same"))
    }
}

pub(crate) fn put_u32(out: &mut Vec<u8>, number: u32) {
    out.extend_from_slice(&number.to_le_bytes());
}

pub(crate) fn put_f32s(out: &mut Vec<u8>, numbers: &[f32]) {
    for number in numbers {
        out.extend_from_slice(&number.to_le_bytes());
    }
}

pub(crate) fn put_count(out: &mut Vec<u8>, count: usize) -> Result<()> {
    let count = u32::try_from(count)
        .map_err(|_| FaceError::CannotWrite("there are too many of a thing"))?;
    put_u32(out, count);
    Ok(())
}

/// The length and the letters. `end` puts a zero behind them.
pub(crate) fn put_name(out: &mut Vec<u8>, name: &str, end: bool) -> Result<()> {
    put_count(out, name.len() + usize::from(end))?;
    out.extend_from_slice(name.as_bytes());
    if end {
        out.push(0);
    }
    Ok(())
}

/// The same with letters of two bytes.
pub(crate) fn put_wide_name(out: &mut Vec<u8>, name: &str) -> Result<()> {
    put_count(out, name.encode_utf16().count())?;
    out.extend(name.encode_utf16().flat_map(u16::to_le_bytes));
    Ok(())
}
