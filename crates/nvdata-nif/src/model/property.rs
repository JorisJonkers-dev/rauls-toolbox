// SPDX-License-Identifier: GPL-3.0-only
//! What the properties of a shape say about how it looks.

use super::{Alpha, AlphaTest};
use crate::block::{Body, read_net};
use crate::error::{NifError, Result};
use crate::io::Reader;
use crate::object::MAX_TEXTURE_PATH;

/// The slots of a set (claim M5). What a file has behind them is left out.
const SLOTS: usize = 6;

/// The bit of the second shader flags that says that the colours of the vertices count (claim M6).
const VERTEX_COLOURS: u32 = 1 << 5;

/// How a shape looks.
#[derive(Default)]
pub(super) struct Look {
    pub textures: Vec<String>,
    pub coloured: bool,
    pub unlit: bool,
    pub double_sided: bool,
    pub alpha: Alpha,
}

/// What came of one property.
pub(super) enum Read {
    /// It is in the [`Look`].
    Whole,
    /// It is not known.
    Unknown,
    /// It is in the [`Look`], but for the textures, which are in the block of this link.
    TextureSet(i32),
}

impl Look {
    /// Takes over what a property says.
    pub(super) fn read(&mut self, kind: &[u8], body: &Body) -> Result<Read> {
        let bytes = match body {
            Body::AlphaProperty(property) => {
                self.alpha = alpha(property.flags, property.threshold);
                return Ok(Read::Whole);
            }
            Body::Opaque(bytes) => bytes,
            _ => return Ok(Read::Unknown),
        };
        let mut r = Reader::new(bytes);
        match kind {
            // source: nif-no-lighting-property-layout
            // Claims M5 and M6.
            b"BSShaderPPLightingProperty" | b"Lighting30ShaderProperty" => {
                self.coloured = shader(&mut r)?;
                Ok(Read::TextureSet(r.i32()?))
            }
            b"BSShaderNoLightingProperty" => {
                self.coloured = shader(&mut r)?;
                self.unlit = true;
                self.textures = vec![path(&mut r)?];
                Ok(Read::Whole)
            }
            // claim M7
            b"NiStencilProperty" => {
                read_net(&mut r)?;
                self.double_sided = r.u16()? >> 10 & 3 == 3;
                Ok(Read::Whole)
            }
            _ => Ok(Read::Unknown),
        }
    }
}

/// Reads the fields that the shader blocks share, and says whether the colours of the vertices count.
fn shader(r: &mut Reader<'_>) -> Result<bool> {
    read_net(r)?;
    r.u16()?; // flags
    r.u32()?; // the type of the shader
    r.u32()?; // the first shader flags
    let flags = r.u32()?;
    r.f32()?; // the scale of the environment map
    r.u32()?; // how a texture goes on at its edges
    Ok(flags & VERTEX_COLOURS != 0)
}

/// source: nif-alpha-flags
const fn alpha(flags: u16, threshold: u8) -> Alpha {
    let test = AlphaTest {
        function: (flags >> 10 & 7) as u8,
        threshold,
    };
    Alpha {
        blend: flags & 1 != 0,
        test: if flags >> 9 & 1 != 0 {
            Some(test)
        } else {
            None
        },
    }
}

/// The paths of a texture set, the empty ones at the end left out.
///
/// source: nif-texture-set
pub(super) fn texture_set(
    kind: &[u8],
    body: &Body,
) -> std::result::Result<Vec<String>, &'static str> {
    let Body::Opaque(bytes) = body else {
        return Err("is no set of textures");
    };
    if kind != b"BSShaderTextureSet" {
        return Err("is no set of textures");
    }
    let mut r = Reader::new(bytes);
    let mut read = || {
        let count = r.count32("texture paths", 4)?;
        (0..count.min(SLOTS))
            .map(|_| path(&mut r))
            .collect::<Result<Vec<_>>>()
    };
    let mut paths = read().map_err(|_| "has no texture paths where they should be")?;
    while paths.last().is_some_and(String::is_empty) {
        paths.pop();
    }
    Ok(paths)
}

/// Reads the path of a texture. Some programs write the zero at its end into the file.
fn path(r: &mut Reader<'_>) -> Result<String> {
    let bytes = r.sized_string("bytes of a texture path")?;
    if bytes.len() > MAX_TEXTURE_PATH {
        return Err(NifError::Inconsistent("a texture path"));
    }
    let end = bytes.iter().position(|byte| *byte == 0);
    Ok(String::from_utf8_lossy(&bytes[..end.unwrap_or(bytes.len())]).into_owned())
}
