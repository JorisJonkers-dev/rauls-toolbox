// SPDX-License-Identifier: GPL-3.0-only
//! Reads the properties of a shape and their controllers.

use super::motion::Home;
use super::{
    AlphaRule, Changes, Depth, Edges, Fade, Lighting, Material, MaterialColour, Shader,
    ShaderFlags, ShaderKind, Stencil, Surface, SurfaceMotion, TextureChange, Timing, VertexColours,
};
use crate::block::{Body, read_net};
use crate::error::NifError;
use crate::io::Reader;
use crate::links::{Links, Result, Wrong, wrong};
use crate::model::{ModelError, Why};
use crate::motion::{LARGEST, read::movement};
use crate::object::MAX_TEXTURE_PATH;

/// The slots of a set (claim C15). What a file has behind them is left out.
const SLOTS: usize = 6;

/// The most controllers of one property. There is one for each thing that changes, and a chain could be a circle.
const MAX_CONTROLLERS: usize = 64;

/// The fields that every controller of a surface has (claim C40), in bytes.
const CONTROLLER: usize = 26;

/// What the properties of a shape say.
#[derive(Default)]
pub(crate) struct Look {
    pub surface: Surface,
    /// The paths of its textures, by their slot.
    pub textures: Vec<String>,
    /// The kinds of the properties that were read. All shaders are of one kind.
    kinds: Vec<Vec<u8>>,
}

impl Look {
    /// Takes over what a property says. One that is not known, does not have all its fields, or is of a kind that was
    /// read before, is left out by name.
    pub(crate) fn read(&mut self, links: &mut Links<'_>, block: usize) -> Result<()> {
        let kind = links.kind(block);
        let kind = shader_kind(kind).map_or(kind, |_| b"a shader").to_vec();
        if self.kinds.contains(&kind) {
            links.leave_out(block, Why::Property);
            return Ok(());
        }
        self.kinds.push(kind);
        let surface = &mut self.surface;
        let (home, controller) = match links.body(block) {
            Body::AlphaProperty(property) => {
                let rule = AlphaRule {
                    flags: property.flags,
                    threshold: property.threshold,
                };
                if rule.mixture().is_some_and(|both| both.contains(&None)) {
                    links.leave_out(block, Why::Damaged);
                }
                surface.alpha = Some(rule);
                (Home::Alpha, property.net.controller)
            }
            Body::ZBufferProperty(property) => {
                surface.depth = Some(Depth {
                    flags: property.flags,
                });
                (Home::Other, property.net.controller)
            }
            Body::MaterialProperty(property) => {
                let usual = Material::default();
                let mut sound = true;
                let old = links.profile().user_version2 < 26;
                let mut colour = |one: [f32; 3], usual| one.map(|n| number(n, usual, &mut sound));
                let mut material = Material {
                    ambient_and_diffuse: old
                        .then(|| [property.ambient, property.diffuse].map(|one| colour(one, 1.0))),
                    specular: colour(property.specular, 1.0),
                    glow: colour(property.emissive, 0.0),
                    ..usual
                };
                material.glossiness = number(property.glossiness, usual.glossiness, &mut sound);
                material.alpha = number(property.alpha, usual.alpha, &mut sound);
                material.glow_scale = number(property.emissive_mult, usual.glow_scale, &mut sound);
                surface.material = Some(material);
                if !sound {
                    links.leave_out(block, Why::Damaged);
                }
                (Home::Material, property.net.controller)
            }
            body => {
                let read = match body {
                    Body::Opaque(bytes) => self.opaque(links, block, bytes)?,
                    _ => None,
                };
                let Some(read) = read else {
                    links.leave_out(block, Why::Property);
                    return Ok(());
                };
                read
            }
        };
        controllers(links, block, controller, home, &mut self.surface.motions);
        Ok(())
    }

    /// Puts the motions in the order of their properties, once all are read.
    pub(crate) fn sort(&mut self) {
        let motions = &mut self.surface.motions;
        motions.sort_by_key(|motion| motion.changes.home());
    }

    /// The same for a block that the container does not know. Nothing when it is not known here either.
    fn opaque(
        &mut self,
        links: &mut Links<'_>,
        block: usize,
        bytes: &[u8],
    ) -> Result<Option<(Home, i32)>> {
        let kind = links.kind(block);
        let mut f = Fields::new(bytes);
        let controller = f.or(-1, |r| Ok(read_net(r)?.controller));
        let small = match kind {
            b"NiSpecularProperty" => Some(&mut self.surface.specular),
            b"NiWireframeProperty" => Some(&mut self.surface.wireframe),
            b"NiDitherProperty" => Some(&mut self.surface.dither),
            b"NiShadeProperty" => Some(&mut self.surface.shade),
            _ => None,
        };
        let (mut home, mut wrong) = (Home::Other, false);
        if let Some(small) = small {
            *small = Some(f.or(0, Reader::u16));
        } else if kind == b"NiVertexColorProperty" {
            // Claim C36: what counts without the property.
            let flags = f.or(0x28, Reader::u16);
            let colours = VertexColours { flags };
            wrong = colours.role().is_none();
            self.surface.vertex_colours = Some(colours);
        } else if kind == b"NiStencilProperty" {
            let usual = Stencil::default();
            self.surface.stencil = Some(Stencil {
                flags: f.or(usual.flags, Reader::u16),
                reference: f.or(usual.reference, Reader::u32),
                mask: f.or(usual.mask, Reader::u32),
            });
        } else if let Some(shader) = shader_kind(kind) {
            home = Home::Shader;
            self.shader(links, block, shader, &mut f)?;
        } else {
            return Ok(None);
        }
        if wrong || !f.ended() {
            links.leave_out(block, Why::Damaged);
        }
        Ok(Some((home, controller)))
    }

    // source: nif-no-lighting-property-layout
    /// Claims C4 to C8.
    fn shader(
        &mut self,
        links: &mut Links<'_>,
        block: usize,
        mut kind: ShaderKind,
        f: &mut Fields<'_>,
    ) -> Result<()> {
        let stream = links.profile().user_version2;
        let mut shader = Shader {
            shade: f.or(1, Reader::u16),
            number: f.or(1, Reader::u32),
            flags: ShaderFlags {
                first: f.or(0, Reader::u32),
                second: f.or(0, Reader::u32),
            },
            environment_scale: f.number(1.0),
            kind,
        };
        match &mut kind {
            ShaderKind::Lighting(own) | ShaderKind::Lighting30(own) => {
                own.edges = Edges(f.or(3, Reader::u32));
                let set = f.or(-1, Reader::i32);
                f.needed(block)?;
                self.textures = match links.link(block, set)? {
                    Some(set) => texture_set(links, set)?,
                    None => Vec::new(),
                };
                if stream > 14 {
                    own.refraction_strength = f.number(0.0);
                    own.refraction_period = f.or(0, Reader::i32);
                }
                if stream > 24 {
                    own.parallax_passes = f.number(own.parallax_passes);
                    own.parallax_scale = f.number(own.parallax_scale);
                }
            }
            ShaderKind::NoLighting(edges, fade) => {
                *edges = Edges(f.or(3, Reader::u32));
                self.textures = vec![f.or(String::new(), path)];
                f.needed(block)?;
                if stream > 26 {
                    *fade = Fade {
                        start: f.number(fade.start),
                        stop: f.number(fade.stop),
                        start_alpha: f.number(fade.start_alpha),
                        stop_alpha: f.number(fade.stop_alpha),
                    };
                }
            }
            ShaderKind::Sky(edges, object) => {
                *edges = Edges(f.or(3, Reader::u32));
                self.textures = vec![f.or(String::new(), path)];
                *object = f.or(0, Reader::u32);
            }
            ShaderKind::Tile(edges) => {
                *edges = Edges(f.or(3, Reader::u32));
                self.textures = vec![f.or(String::new(), path)];
            }
            ShaderKind::TallGrass => self.textures = vec![f.or(String::new(), path)],
            _ => self.textures.clear(),
        }
        shader.kind = kind;
        self.surface.shader = Some(shader);
        Ok(())
    }
}

/// The type of a shader property, with what its own fields are before they are read.
fn shader_kind(kind: &[u8]) -> Option<ShaderKind> {
    let edges = Edges::REPEAT;
    let all = [
        ShaderKind::Lighting(Lighting::default()),
        ShaderKind::Lighting30(Lighting::default()),
        ShaderKind::NoLighting(edges, Fade::default()),
        ShaderKind::Sky(edges, 0),
        ShaderKind::Tile(edges),
        ShaderKind::TallGrass,
        ShaderKind::Water,
        ShaderKind::Hair,
        ShaderKind::DistantLod,
        ShaderKind::DistantTree,
        ShaderKind::VolumetricFog,
        ShaderKind::Plain,
    ];
    all.into_iter().find(|one| one.block().as_bytes() == kind)
}

/// The fields of a block that may be damaged: what is not there, or is no number, is what is usual there.
struct Fields<'a> {
    r: Reader<'a>,
    /// All was there up to here, and every number was one.
    sound: bool,
    /// All was there up to here.
    whole: bool,
}

impl<'a> Fields<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            r: Reader::new(bytes),
            sound: true,
            whole: true,
        }
    }

    fn or<T>(
        &mut self,
        usual: T,
        read: impl FnOnce(&mut Reader<'a>) -> crate::error::Result<T>,
    ) -> T {
        // Behind a field that is not there, nothing is at its place.
        if self.whole {
            if let Ok(read) = read(&mut self.r) {
                return read;
            }
            (self.whole, self.sound) = (false, false);
        }
        usual
    }

    fn number(&mut self, usual: f32) -> f32 {
        let read = self.or(usual, Reader::f32);
        number(read, usual, &mut self.sound)
    }

    /// Whether every field was there and sound, and nothing is behind them.
    fn ended(&self) -> bool {
        self.sound && self.r.remaining() == 0
    }

    /// Refuses the file when a field was not there.
    fn needed(&self, block: usize) -> Result<()> {
        if self.whole {
            Ok(())
        } else {
            Err(Wrong::from(NifError::Inconsistent("a property")).at(block))
        }
    }
}

/// The number, or what is usual when it is none or too large to be meant.
fn number(read: f32, usual: f32, sound: &mut bool) -> f32 {
    if read.abs() <= LARGEST {
        return read;
    }
    *sound = false;
    usual
}

/// The paths of a texture set, the empty ones at the end left out.
///
/// source: nif-texture-set
fn texture_set(links: &mut Links<'_>, block: usize) -> Result<Vec<String>> {
    let bytes = match links.body(block) {
        Body::Opaque(bytes) if links.kind(block) == b"BSShaderTextureSet" => bytes,
        _ => return Err(wrong(block, "is no set of textures")),
    };
    let mut r = Reader::new(bytes);
    let mut read = || {
        let count = r.count32("texture paths", 4)?;
        (0..count.min(SLOTS))
            .map(|_| path(&mut r))
            .collect::<crate::error::Result<Vec<_>>>()
    };
    let mut paths =
        read().map_err(|_| wrong(block, "has no texture paths where they should be"))?;
    if bytes[r.pos()..].iter().any(|byte| *byte != 0) {
        links.leave_out(block, Why::Damaged);
    }
    while paths.last().is_some_and(String::is_empty) {
        paths.pop();
    }
    Ok(paths)
}

/// Reads the path of a texture. Some programs write the zero at its end into the file.
fn path(r: &mut Reader<'_>) -> crate::error::Result<String> {
    let bytes = r.sized_string("bytes of a texture path")?;
    if bytes.len() > MAX_TEXTURE_PATH {
        return Err(NifError::Inconsistent("a texture path"));
    }
    let end = bytes.iter().position(|byte| *byte == 0);
    Ok(String::from_utf8_lossy(&bytes[..end.unwrap_or(bytes.len())]).into_owned())
}

/// Goes along the controllers of a property. Whatever is wrong with them, the property itself is there.
fn controllers(
    links: &mut Links<'_>,
    property: usize,
    first: i32,
    home: Home,
    motions: &mut Vec<SurfaceMotion>,
) {
    let (mut from, mut link, mut seen) = (property, first, Vec::new());
    for _ in 0..MAX_CONTROLLERS {
        let block = match links.link(from, link) {
            Ok(Some(block)) => block,
            Ok(None) => return,
            Err(_) => return links.leave_out(from, Why::Damaged),
        };
        let kind = links.kind(block);
        if !kind.ends_with(b"Controller") || seen.contains(&block) {
            return links.leave_out(from, Why::Damaged);
        }
        // Many shapes can name one property.
        if links.spend(block, size_of::<SurfaceMotion>()).is_err() {
            return links.leave_out(block, Why::Damaged);
        }
        seen.push(block);
        // Every controller has these fields, so the way goes on behind one that is not known.
        let Ok(bytes) = links.bytes(block) else {
            return links.leave_out(block, Why::Damaged);
        };
        let mut f = Fields::new(bytes);
        let next = f.or(-1, Reader::i32);
        let timing = timing(&mut f);
        if !f.whole {
            return links.leave_out(block, Why::Damaged);
        }
        match changes(kind, home, bytes) {
            Ok((changes, interpolator)) => {
                if !f.sound {
                    links.leave_out(block, Why::Damaged);
                }
                let movement = curve(links, block, interpolator);
                motions.push(SurfaceMotion {
                    changes,
                    timing,
                    movement,
                });
            }
            Err(why) => links.leave_out(block, why),
        }
        (from, link) = (block, next);
    }
    links.leave_out(property, Why::Damaged);
}

/// Claim C40.
fn timing(f: &mut Fields<'_>) -> Timing {
    let usual = Timing::default();
    // The largest and the lowest number stand for what nobody set.
    let end = |f: &mut Fields<'_>| {
        let time = f.or(0.0, Reader::f32);
        f.sound &= time.is_finite();
        Some(time).filter(|time| time.abs() <= LARGEST)
    };
    let timing = Timing {
        flags: f.or(usual.flags, Reader::u16),
        frequency: f.number(usual.frequency),
        phase: f.number(usual.phase),
        start: end(f),
        stop: end(f),
    };
    f.or(-1, Reader::i32); // the property
    timing
}

/// What a controller changes and the link to its curve (claim C41), or why it is left out.
fn changes(kind: &[u8], home: Home, bytes: &[u8]) -> std::result::Result<(Changes, i32), Why> {
    let mut r = Reader::new(bytes.get(CONTROLLER..).unwrap_or_default());
    let interpolator = r.i32().ok();
    let changes = match (home, kind) {
        (Home::Shader, b"NiTextureTransformController") => texture(&mut r),
        (Home::Shader, b"BSRefractionStrengthController") => Some(Changes::RefractionStrength),
        (Home::Shader, b"BSRefractionFirePeriodController") => Some(Changes::RefractionPeriod),
        (Home::Material, b"NiMaterialColorController") => colour(&mut r),
        (Home::Material, b"NiAlphaController") => Some(Changes::Alpha),
        (Home::Material, b"BSMaterialEmittanceMultController") => Some(Changes::GlowScale),
        (Home::Alpha, b"BSNiAlphaPropertyTestRefController") => Some(Changes::AlphaThreshold),
        _ => return Err(Why::Movement),
    };
    let read = changes.zip(interpolator).filter(|_| r.remaining() == 0);
    read.ok_or(Why::Damaged)
}

fn texture(r: &mut Reader<'_>) -> Option<Changes> {
    let of_shader = r.u8().ok()? != 0;
    let slot = r.u32().ok()?;
    let change = usize::try_from(r.u32().ok()?).ok()?;
    Some(Changes::Texture {
        of_shader,
        slot,
        change: *TextureChange::ALL.get(change)?,
    })
}

fn colour(r: &mut Reader<'_>) -> Option<Changes> {
    let colour = usize::from(r.u16().ok()?);
    MaterialColour::ALL
        .get(colour)
        .copied()
        .map(Changes::Colour)
}

/// The curve of a controller. One that does not read is left out by name.
fn curve(links: &mut Links<'_>, from: usize, link: i32) -> Option<crate::motion::Movement> {
    let Ok(block) = links.link(from, link) else {
        links.leave_out(from, Why::Damaged);
        return None;
    };
    let block = block?;
    if links.kind(block).starts_with(b"NiBlend") {
        // A sequence of the file gives its value.
        links.leave_out(block, Why::Movement);
        return None;
    }
    movement(links, block).unwrap_or_else(|error| {
        let damaged = match error {
            ModelError::Block { block, .. } => block,
            _ => block,
        };
        links.leave_out(damaged, Why::Damaged);
        None
    })
}
