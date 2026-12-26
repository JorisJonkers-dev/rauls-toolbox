// SPDX-License-Identifier: GPL-3.0-only
//! The shapes that a mesh can take (`.egm`).
//!
//! A shape is the mesh of the `.tri` or `.nif` file beside it, plus each mode as often as the numbers of a face say
//! (C4). The first modes change a face the most.

use crate::io::{Moves, Reader, put_count, put_u32, read_back};
use crate::{FaceError, MAX_MODES, MAX_VERTICES, Result};

const MAGIC: &str = "FREGM002";
const RESERVED: usize = 40;

/// The shapes that a mesh can take.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shapes {
    /// How many vertices each mode moves: those of the mesh, and behind them the ones that its expressions go to
    /// ([`Target`](crate::tri::Target)).
    pub vertices: usize,
    /// The modes that are the same on both sides of a face.
    pub symmetric: Vec<Moves>,
    /// The modes that make the two sides differ.
    pub asymmetric: Vec<Moves>,
    /// Numbers of a face fit only files with the same one.
    pub basis: u32,
    /// How many bytes follow what is described. None in a file as its maker describes it.
    pub trailing: usize,
}

impl Shapes {
    /// Reads a whole file.
    ///
    /// # Errors
    /// When the bytes are no such file, end too early, or have a number that is none. The error says where.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let reader = &mut Reader::of(bytes, MAGIC)?;
        let vertices = reader.limited("vertices", MAX_VERTICES)?;
        let symmetric = reader.limited("symmetric modes", MAX_MODES)?;
        let asymmetric = reader.limited("asymmetric modes", MAX_MODES)?;
        let basis = reader.u32()?;
        reader.take(RESERVED)?;
        let size = 4 + 6 * vertices;
        let mode = |reader: &mut Reader<'_>| Moves::read(reader, vertices);
        Ok(Self {
            vertices,
            symmetric: reader.many("symmetric modes", symmetric, size, mode)?,
            asymmetric: reader.many("asymmetric modes", asymmetric, size, mode)?,
            basis,
            trailing: reader.left(),
        })
    }

    /// Writes a file, for tests and made-up worlds.
    ///
    /// # Errors
    /// When a mode has another number of vertices than [`Self::vertices`], or there are bytes behind the end. What
    /// [`Self::read`] refuses is refused with the same error.
    pub fn write(&self) -> Result<Vec<u8>> {
        if self.trailing != 0 {
            return Err(FaceError::CannotWrite("what follows the end is not known"));
        }
        let mut out = MAGIC.as_bytes().to_vec();
        put_count(&mut out, self.vertices)?;
        put_count(&mut out, self.symmetric.len())?;
        put_count(&mut out, self.asymmetric.len())?;
        put_u32(&mut out, self.basis);
        out.extend_from_slice(&[0; RESERVED]);
        for mode in self.symmetric.iter().chain(&self.asymmetric) {
            mode.write(&mut out, self.vertices)?;
        }
        read_back(self, out, Self::read)
    }
}
