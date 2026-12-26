// SPDX-License-Identifier: GPL-3.0-only

//! The material of the game: how one part of a model looks, in plain fields that say what they mean.
//!
//! It holds everything that the file says and that is known to matter for the picture. It does not say
//! how a picture is made of it: that is the work of a backend, which turns it into a material of its
//! own. What a backend does not draw yet is a [`Feature`], and the [report](crate::AssetReport) counts
//! the parts that have it.
//!
//! What the fields rest on is in `specs/nif/surfaces.md`.

mod feature;

use bevy::asset::Handle;
use bevy::image::Image;
use bevy::math::Affine3A;
use nvdata_nif::model::ModelPart;
pub use nvdata_nif::surface::{
    Changes, Compare, Factor, MaterialColour, ShaderFlag, ShaderFlags, Sides, Stencil,
    SurfaceMotion, TextureChange, Timing, Turns, VertexRole,
};

use crate::texture::TextureKind;
pub use feature::{DrawnFeatures, Feature, Features};

/// How a part of a model looks.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // Each is a switch of the file with a name of its own.
pub struct Material {
    /// Which of the ways of the game to make a picture it asks for.
    pub shading: Shading,
    /// Its textures, each for one thing.
    pub textures: Vec<MaterialTexture>,
    /// The spot that a light makes on it, when it has one.
    pub gloss: Option<Gloss>,
    /// Its own light.
    pub glow: Glow,
    /// How far it hides what is behind it, from 0 to 1, for a part that is mixed or cut.
    pub alpha: f32,
    /// Only its own light is seen, and none that falls on it.
    pub glow_only: bool,
    /// What the colours of the vertices do, when the mesh has them.
    pub vertices: Option<VertexUse>,
    /// How it is mixed with what is behind it. Without one it covers that.
    pub mixture: Option<Mixture>,
    /// Where it is drawn at all.
    pub cut: Option<Cut>,
    /// It is drawn where it stands in the file and not by its distance, when it is mixed.
    pub unsorted: bool,
    /// Which sides are seen. It is never [`Sides::Usual`].
    pub sides: Sides,
    /// How it hides others and is hidden.
    pub depth: DepthUse,
    /// The rule of a stencil, when that is on. The numbers are those of the file.
    pub stencil: Option<Stencil>,
    /// How it mirrors what is around it.
    pub mirror: Option<Mirror>,
    /// How deep it looks.
    pub parallax: Option<Parallax>,
    /// How it moves the picture of what is behind it.
    pub refraction: Option<Refraction>,
    /// It lies on something else, at the same place.
    pub decal: Option<Decal>,
    /// How its alpha changes with the angle at which it is seen.
    pub fade: Option<Fade>,
    /// Only the edges of its triangles are seen.
    pub wireframe: bool,
    /// Every triangle has one brightness.
    pub flat: bool,
    /// How it turns with the camera.
    pub facing: Option<Facing>,
    /// What changes with the time. The values are those of the file.
    pub motions: Vec<SurfaceMotion>,
    /// The number of the shader and its flags in the file, for what no field says.
    pub number: u32,
    /// The flags.
    pub flags: ShaderFlags,
}

impl Default for Material {
    /// Something in the light, without a texture.
    fn default() -> Self {
        Self {
            shading: Shading::Lit,
            textures: Vec::new(),
            gloss: None,
            glow: Glow::default(),
            alpha: 1.0,
            glow_only: false,
            vertices: None,
            mixture: None,
            cut: None,
            unsorted: false,
            sides: Sides::Front,
            depth: DepthUse::default(),
            stencil: None,
            mirror: None,
            parallax: None,
            refraction: None,
            decal: None,
            fade: None,
            wireframe: false,
            flat: false,
            facing: None,
            motions: Vec::new(),
            number: 1,
            flags: ShaderFlags::default(),
        }
    }
}

/// A way in which the game makes a picture of a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Shading {
    /// Colours in the light.
    #[default]
    Lit,
    /// Colours as they are.
    Unlit,
    /// A part of the sky, with its number in the file: 0 a texture, 1 the glare of the sun, 2 the
    /// sky, 3 clouds, 5 stars, 7 the mask of the moon.
    Sky(u32),
    /// Water.
    Water,
    /// Grass that is taller than a person's knee.
    TallGrass,
    /// Hair.
    Hair,
    /// Skin.
    Skin,
    /// A picture of the menus.
    Tile,
    /// Land, buildings or trees far away.
    Distant,
    /// Fog in a room.
    Fog,
}

/// What a texture is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureRole {
    /// The colours, with how far each spot hides what is behind it in the alpha.
    Colour,
    /// The directions of the surface, with the gloss in the alpha.
    Direction,
    /// The colours of its own light.
    Glow,
    /// The skin under the first texture.
    Skin,
    /// The layer of hair over the first texture.
    Hair,
    /// The height.
    Height,
    /// The picture of the surroundings, with six sides.
    Surroundings,
    /// How strongly each spot mirrors.
    MirrorMask,
}

/// A texture of a material.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialTexture {
    /// What it is for.
    pub role: TextureRole,
    /// Its path in the game, as the file has it.
    pub path: String,
    /// How it is read: with or without the curve of colours, with which edges, with how many sides.
    pub kind: TextureKind,
    /// The picture. Nothing as long as the backend does not draw what it is for, because it is not
    /// asked for then.
    pub image: Option<Handle<Image>>,
}

/// The spot of a light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gloss {
    /// Its colour, in linear light.
    pub colour: [f32; 3],
    /// How sharp it is.
    pub sharpness: f32,
}

/// The light that a surface gives by itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Glow {
    /// Its colour, in linear light. The texture for it, when there is one, is multiplied with it.
    pub colour: [f32; 3],
    /// What the colour is multiplied with.
    pub strength: f32,
    /// The colour comes from the place in the world.
    pub from_outside: bool,
}

impl Default for Glow {
    fn default() -> Self {
        Self {
            colour: [0.0; 3],
            strength: 1.0,
            from_outside: false,
        }
    }
}

/// What the colours of the vertices do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexUse {
    /// What their colour is for.
    pub role: VertexRole,
    /// Whether their alpha counts too.
    pub alpha: bool,
}

/// What the part and what is behind it are multiplied with before they are added.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mixture {
    /// For the part.
    pub own: Factor,
    /// For what is behind it.
    pub behind: Factor,
}

impl Mixture {
    /// The part by its alpha, and what is behind it by the rest.
    pub const USUAL: Self = Self {
        own: Factor::Alpha,
        behind: Factor::NotAlpha,
    };
}

/// Where the alpha compares so with this number, the part is drawn, and nowhere else.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    /// How it has to compare.
    pub test: Compare,
    /// The number, from 0 to 1.
    pub threshold: f32,
}

/// How a part hides others and is hidden.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthUse {
    /// What is nearer hides it.
    pub hidden: bool,
    /// It hides what is behind it.
    pub hides: bool,
    /// How its distance has to compare with what is there for it to be drawn.
    pub test: Compare,
}

impl Default for DepthUse {
    fn default() -> Self {
        Self {
            hidden: true,
            hides: true,
            test: Compare::LessOrEqual,
        }
    }
}

/// How a part mirrors what is around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mirror {
    /// Like what.
    pub like: MirrorLike,
    /// How strongly, where 1 is as it is.
    pub strength: f32,
    /// It mirrors less in the dark.
    pub fades_in_the_dark: bool,
}

/// What a mirroring part is like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MirrorLike {
    /// Metal and the like.
    Metal,
    /// The glass of a window.
    Window,
    /// An eye.
    Eye,
}

/// How deep a surface looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parallax {
    /// The most steps in which the depth is looked for.
    pub steps: f32,
    /// How deep it is, where 1 is usual.
    pub depth: f32,
    /// Higher spots hide lower ones.
    pub hides_itself: bool,
}

/// How a part moves the picture of what is behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refraction {
    /// How far, from 0 to 1.
    pub strength: f32,
    /// It flickers like the air over a fire, with this period.
    pub flicker: Option<i32>,
    /// The part keeps its colour.
    pub tinted: bool,
}

/// The kind of a part that lies on something else.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decal {
    /// One that belongs to the model.
    Fixed,
    /// One that is put there while playing.
    Dynamic,
}

/// How the alpha changes with the angle at which a part is seen: even from the first cosine to the
/// second one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// The two cosines of the angle between the surface and the way to the camera.
    pub cosines: [f32; 2],
    /// What the alpha is multiplied with at each of them.
    pub alphas: [f32; 2],
}

/// How a part turns with the camera. Its mesh has the place that it has before that.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Facing {
    /// About what. Nothing when the number of the file has no known meaning.
    pub turns: Option<Turns>,
    /// The place of what turns, in the space of the model: it turns about its origin.
    pub place: Affine3A,
}

impl Material {
    /// The material of a part that was read, with every texture and none of the pictures.
    #[must_use]
    pub fn of(part: &ModelPart) -> Self {
        crate::convert::material(part)
    }

    /// The texture for something, when there is one.
    #[must_use]
    pub fn texture(&self, role: TextureRole) -> Option<&MaterialTexture> {
        self.textures.iter().find(|texture| texture.role == role)
    }
}
