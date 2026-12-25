// SPDX-License-Identifier: GPL-3.0-only
//! The colours that a picture of skin can take (`.egt`).
//!
//! The colour of a pixel is that of the picture itself, plus each mode as often as the numbers of a face say (C6).

use crate::io::{Reader, put_count, put_f32s, put_u32, read_back};
use crate::{FaceError, MAX_MODES, MAX_SIDE, Result};

const MAGIC: &str = "FREGT003";
const RESERVED: usize = 36;

/// The colours that a picture can take.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Colours {
    /// How many rows of pixels each mode has.
    pub rows: usize,
    /// How many pixels a row has.
    pub columns: usize,
    /// The modes that are the same on both sides of a face.
    pub symmetric: Vec<Shade>,
    /// The modes that make the two sides differ. No page says how many the games have.
    pub asymmetric: Vec<Shade>,
    /// Numbers of a face fit only files with the same one.
    pub basis: u32,
    /// How many bytes follow what is described. None in a file as its maker describes it.
    pub trailing: usize,
}

/// A change of the colour of every pixel, in whole steps. The pixels go from left to right, then from top to bottom.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Shade {
    /// How much one step is, where 255 is a full colour.
    pub scale: f32,
    /// The steps of red.
    pub red: Vec<i8>,
    /// The steps of green.
    pub green: Vec<i8>,
    /// The steps of blue.
    pub blue: Vec<i8>,
}

impl Shade {
    /// How much red, green and blue one pixel gets when the whole change is made. None when there is no such pixel.
    #[must_use]
    pub fn of(&self, pixel: usize) -> Option<[f32; 3]> {
        let one = |steps: &[i8]| Some(self.scale * f32::from(*steps.get(pixel)?));
        Some([one(&self.red)?, one(&self.green)?, one(&self.blue)?])
    }

    fn read(reader: &mut Reader<'_>, pixels: usize) -> Result<Self> {
        let scale = reader.f32("the scale of a colour")?;
        let mut steps = || -> Result<Vec<i8>> {
            let bytes = reader.take(pixels)?;
            Ok(bytes.iter().map(|byte| byte.cast_signed()).collect())
        };
        Ok(Self {
            scale,
            red: steps()?,
            green: steps()?,
            blue: steps()?,
        })
    }

    fn write(&self, out: &mut Vec<u8>, pixels: usize) -> Result<()> {
        put_f32s(out, &[self.scale]);
        for steps in [&self.red, &self.green, &self.blue] {
            if steps.len() != pixels {
                return Err(FaceError::CannotWrite(
                    "a colour has another number of pixels than the picture",
                ));
            }
            out.extend(steps.iter().map(|step| step.cast_unsigned()));
        }
        Ok(())
    }
}

impl Colours {
    /// Reads a whole file.
    ///
    /// # Errors
    /// When the bytes are no such file, end too early, or have a number that is none. The error says where.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        let reader = &mut Reader::of(bytes, MAGIC)?;
        let rows = reader.limited("rows of pixels", MAX_SIDE)?;
        let columns = reader.limited("columns of pixels", MAX_SIDE)?;
        let symmetric = reader.limited("symmetric modes", MAX_MODES)?;
        let asymmetric = reader.limited("asymmetric modes", MAX_MODES)?;
        let basis = reader.u32()?;
        reader.take(RESERVED)?;
        let pixels = rows * columns;
        let size = 4 + 3 * pixels;
        let mode = |reader: &mut Reader<'_>| Shade::read(reader, pixels);
        Ok(Self {
            rows,
            columns,
            symmetric: reader.many("symmetric modes", symmetric, size, mode)?,
            asymmetric: reader.many("asymmetric modes", asymmetric, size, mode)?,
            basis,
            trailing: reader.left(),
        })
    }

    /// Writes a file, for tests and made-up worlds.
    ///
    /// # Errors
    /// When a mode has another number of pixels than the picture, or there are bytes behind the end. What
    /// [`Self::read`] refuses is refused with the same error.
    pub fn write(&self) -> Result<Vec<u8>> {
        if self.trailing != 0 {
            return Err(FaceError::CannotWrite("what follows the end is not known"));
        }
        let mut out = MAGIC.as_bytes().to_vec();
        put_count(&mut out, self.rows)?;
        put_count(&mut out, self.columns)?;
        put_count(&mut out, self.symmetric.len())?;
        put_count(&mut out, self.asymmetric.len())?;
        put_u32(&mut out, self.basis);
        out.extend_from_slice(&[0; RESERVED]);
        for mode in self.symmetric.iter().chain(&self.asymmetric) {
            mode.write(&mut out, self.rows * self.columns)?;
        }
        read_back(self, out, Self::read)
    }
}
