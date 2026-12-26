// SPDX-License-Identifier: GPL-3.0-only
//! The blocks of a surface, for a file that is being made.

use super::motion::Home;
use super::{
    AlphaRule, Changes, Material, Shader, ShaderKind, Surface, SurfaceMotion, Textures, Timing,
};
use crate::block::{Body, NiAlphaProperty, NiMaterialProperty, NiZBufferProperty, names};
use crate::error::{NifError, Result};
use crate::io::{put_f32s, put_i32, put_i32s_counted, put_sized_string, put_u16, put_u32};
use crate::model::Alpha;
use crate::model::write::{Blocks, net};
use crate::motion::write::add_movement;

// source: nif-alpha-flags
/// The usual flags for what a part says of its alpha.
pub(super) fn alpha_rule(alpha: Alpha) -> AlphaRule {
    // Mixed by its alpha (bit 0): the source by it (6 in bits 1 to 4), and what is behind by the rest (7 in bits 5 to 8).
    let blend = if alpha.blend { 0x00ed } else { 0 };
    // Cut off by its alpha (bit 9), with the function in bits 10 to 12. No two of these fields share a bit.
    let test = alpha
        .test
        .map_or(0, |test| 0x0200 + (u16::from(test.function & 7) << 10));
    AlphaRule {
        flags: blend + test,
        threshold: alpha.test.map_or(0, |test| test.threshold),
    }
}

impl Blocks {
    /// Adds the properties of a surface and gives the links to them.
    pub(crate) fn surface(&mut self, surface: &Surface, textures: &[String]) -> Result<Vec<i32>> {
        let mut added = Vec::new();
        if let Some(shader) = &surface.shader {
            let property = self.shader(shader, textures)?;
            added.push(self.property(shader.kind.block(), property, Home::Shader, surface)?);
        } else if !textures.is_empty() {
            return Err(NifError::Inconsistent("textures without a shader"));
        }
        if let Some(rule) = surface.alpha {
            let property = NiAlphaProperty {
                net: net(-1),
                flags: rule.flags,
                threshold: rule.threshold,
            };
            let property = Body::AlphaProperty(property);
            added.push(self.property("NiAlphaProperty", property, Home::Alpha, surface)?);
        }
        if let Some(stencil) = surface.stencil {
            let mut out = shared();
            put_u16(&mut out, stencil.flags);
            put_u32(&mut out, stencil.reference);
            put_u32(&mut out, stencil.mask);
            added.push(self.add(b"NiStencilProperty", Body::Opaque(out))?);
        }
        if let Some(material) = surface.material {
            let property = Body::MaterialProperty(material_property(material)?);
            added.push(self.property("NiMaterialProperty", property, Home::Material, surface)?);
        }
        if let Some(depth) = surface.depth {
            let property = NiZBufferProperty {
                net: net(-1),
                flags: depth.flags,
            };
            added.push(self.add(names::Z_BUFFER_PROPERTY, Body::ZBufferProperty(property))?);
        }
        let small: [(&'static [u8], Option<u16>); 5] = [
            (
                b"NiVertexColorProperty",
                surface.vertex_colours.map(|colours| colours.flags),
            ),
            (b"NiSpecularProperty", surface.specular),
            (b"NiWireframeProperty", surface.wireframe),
            (b"NiDitherProperty", surface.dither),
            (b"NiShadeProperty", surface.shade),
        ];
        for (kind, flags) in small {
            if let Some(flags) = flags {
                let mut out = shared();
                put_u16(&mut out, flags);
                added.push(self.add(kind, Body::Opaque(out))?);
            }
        }
        let homeless = |motion: &SurfaceMotion| match motion.changes.home() {
            Home::Shader => surface.shader.is_none(),
            Home::Alpha => surface.alpha.is_none(),
            Home::Material => surface.material.is_none(),
            Home::Other => true,
            // The shape adds those.
            Home::Shape => false,
        };
        if surface.motions.iter().any(homeless) {
            return Err(NifError::Inconsistent(
                "a motion of a property that is not there",
            ));
        }
        Ok(added)
    }

    /// Adds a property and the controllers that hang from it.
    fn property(
        &mut self,
        kind: &'static str,
        body: Body,
        home: Home,
        surface: &Surface,
    ) -> Result<i32> {
        let property = self.add(kind.as_bytes(), body)?;
        let place = self.list.len() - 1;
        let motions = surface.motions.iter();
        let motions = motions.filter(|motion| motion.changes.home() == home);
        // The last one first, because each names the next.
        let mut next = -1;
        for motion in motions.rev() {
            next = self.controller(motion, property, next)?;
        }
        match &mut self.list[place].body {
            Body::AlphaProperty(NiAlphaProperty { net, .. })
            | Body::MaterialProperty(NiMaterialProperty { net, .. }) => net.controller = next,
            // The link is the last of the fields that all have.
            Body::Opaque(bytes) => bytes[8..12].copy_from_slice(&next.to_le_bytes()),
            _ => {}
        }
        Ok(property)
    }

    // source: nif-no-lighting-property-layout, game-lod-object-block-nif, nif-texture-set
    fn shader(&mut self, shader: &Shader, textures: &[String]) -> Result<Body> {
        let mut out = shared();
        put_u16(&mut out, shader.shade);
        put_u32(&mut out, shader.number);
        put_u32(&mut out, shader.flags.first);
        put_u32(&mut out, shader.flags.second);
        put_f32s(&mut out, &[shader.environment_scale]);
        let one = match (shader.kind.textures(), textures) {
            (Textures::One, [path]) => path.as_bytes(),
            (Textures::One, _) => {
                return Err(NifError::Inconsistent(
                    "a part without light, or of the sky and the like, has one texture",
                ));
            }
            (Textures::None, [_, ..]) => {
                return Err(NifError::Inconsistent("textures of a shader that has none"));
            }
            _ => b"",
        };
        match shader.kind {
            ShaderKind::Lighting(own) | ShaderKind::Lighting30(own) => {
                put_u32(&mut out, own.edges.0);
                let set = self.texture_set(textures)?;
                put_i32(&mut out, set);
                put_f32s(&mut out, &[own.refraction_strength]);
                put_i32(&mut out, own.refraction_period);
                put_f32s(&mut out, &[own.parallax_passes, own.parallax_scale]);
            }
            ShaderKind::NoLighting(edges, fade) => {
                put_u32(&mut out, edges.0);
                put_sized_string(&mut out, one, "texture path")?;
                put_f32s(&mut out, &[fade.start, fade.stop]);
                put_f32s(&mut out, &[fade.start_alpha, fade.stop_alpha]);
            }
            ShaderKind::Sky(edges, object) => {
                put_u32(&mut out, edges.0);
                put_sized_string(&mut out, one, "texture path")?;
                put_u32(&mut out, object);
            }
            ShaderKind::Tile(edges) => {
                put_u32(&mut out, edges.0);
                put_sized_string(&mut out, one, "texture path")?;
            }
            ShaderKind::TallGrass => put_sized_string(&mut out, one, "texture path")?,
            _ => {}
        }
        Ok(Body::Opaque(out))
    }

    fn texture_set(&mut self, textures: &[String]) -> Result<i32> {
        if textures.is_empty() {
            return Ok(-1);
        }
        let mut set = Vec::new();
        let count = textures.len().max(6);
        put_u32(&mut set, u32::try_from(count).unwrap_or(u32::MAX));
        for slot in 0..count {
            let path = textures.get(slot).map_or("", String::as_str);
            put_sized_string(&mut set, path.as_bytes(), "texture path")?;
        }
        self.add(b"BSShaderTextureSet", Body::Opaque(set))
    }

    /// Adds what shows and hides something, and gives the link to the first controller.
    pub(crate) fn shown(&mut self, motions: &[SurfaceMotion], of: i32) -> Result<i32> {
        let motions = motions.iter().rev();
        let mut motions = motions.filter(|motion| motion.changes == Changes::Shown);
        motions.try_fold(-1, |next, motion| self.controller(motion, of, next))
    }

    /// The pictures of a row (claim C43 of the particles).
    fn pictures(&mut self, paths: &[String]) -> Result<Vec<i32>> {
        let mut links = Vec::new();
        for path in paths {
            if path.is_empty() {
                links.push(-1);
                continue;
            }
            let mut out = shared();
            out.push(1);
            put_i32(&mut out, self.text(path)?);
            put_i32(&mut out, -1);
            // The usual kind of picture.
            for ask in [6, 2, 3] {
                put_u32(&mut out, ask);
            }
            out.extend([1, 1, 0]);
            links.push(self.add(b"NiSourceTexture", Body::Opaque(out))?);
        }
        Ok(links)
    }

    /// Claims C40 and C41.
    fn controller(&mut self, motion: &SurfaceMotion, property: i32, next: i32) -> Result<i32> {
        let row = matches!(motion.changes, Changes::Picture { .. });
        if !row && !motion.pictures.is_empty() {
            return Err(NifError::Inconsistent("pictures of what is no row of them"));
        }
        let interpolator = match &motion.movement {
            Some(movement) => add_movement(self, movement)?,
            None => -1,
        };
        let mut out = controller(next, motion.timing, property);
        put_i32(&mut out, interpolator);
        let kind: &[u8] = match motion.changes {
            Changes::Texture {
                of_shader,
                slot,
                change,
            } => {
                out.push(u8::from(of_shader));
                put_u32(&mut out, slot);
                put_u32(&mut out, change as u32);
                b"NiTextureTransformController"
            }
            Changes::Colour(colour) => {
                put_u16(&mut out, colour as u16);
                b"NiMaterialColorController"
            }
            Changes::Picture { slot } => {
                put_u32(&mut out, slot);
                put_i32s_counted(&mut out, &self.pictures(&motion.pictures)?, "pictures")?;
                b"NiFlipController"
            }
            Changes::Shown => b"NiVisController",
            Changes::RefractionStrength => b"BSRefractionStrengthController",
            Changes::RefractionPeriod => b"BSRefractionFirePeriodController",
            Changes::Alpha => b"NiAlphaController",
            Changes::GlowScale => b"BSMaterialEmittanceMultController",
            Changes::AlphaThreshold => b"BSNiAlphaPropertyTestRefController",
        };
        self.add(kind, Body::Opaque(out))
    }
}

/// The fields that every controller begins with (claim C40).
pub(crate) fn controller(next: i32, time: Timing, of: i32) -> Vec<u8> {
    let mut out = Vec::new();
    put_i32(&mut out, next);
    put_u16(&mut out, time.flags);
    put_f32s(&mut out, &[time.frequency, time.phase]);
    put_f32s(&mut out, &[time.start.unwrap_or(f32::MAX)]);
    put_f32s(&mut out, &[time.stop.unwrap_or(f32::MIN)]);
    put_i32(&mut out, of);
    out
}

/// The fields that every property begins with, all empty.
fn shared() -> Vec<u8> {
    let mut out = Vec::new();
    put_i32(&mut out, -1);
    put_u32(&mut out, 0);
    put_i32(&mut out, -1);
    out
}

fn material_property(material: Material) -> Result<NiMaterialProperty> {
    if material.ambient_and_diffuse.is_some() {
        return Err(NifError::Inconsistent(
            "colours of a material that only older files have",
        ));
    }
    Ok(NiMaterialProperty {
        net: net(-1),
        ambient: [1.0; 3],
        diffuse: [1.0; 3],
        specular: material.specular,
        emissive: material.glow,
        glossiness: material.glossiness,
        alpha: material.alpha,
        emissive_mult: material.glow_scale,
    })
}
