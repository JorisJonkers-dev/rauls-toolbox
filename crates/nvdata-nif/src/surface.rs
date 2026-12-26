// SPDX-License-Identifier: GPL-3.0-only
//! How the surface of a shape looks, as its file says it: the shader with its flags, the material, the alpha, the
//! sides, the depth, and what of them changes with the time.
//!
//! What is known of these blocks is in `specs/nif/surfaces.md`, and the claims C1 to C50 here are its claims. The
//! numbers are those of the file: what they mean is in the methods, and a number without a known meaning gives none.
//! The paths of the textures are in [`ModelPart::textures`](crate::model::ModelPart::textures).

mod flags;
mod motion;
pub(crate) mod read;
pub(crate) mod write;

use crate::model::{Alpha, AlphaTest, ModelPart, Transform};
pub use flags::{ShaderFlag, ShaderFlags};
pub use motion::{Changes, MaterialColour, SurfaceMotion, TextureChange, Timing};

/// All that the properties of a shape say. What the file does not have is nothing here.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Surface {
    /// The property for the light and the textures.
    pub shader: Option<Shader>,
    /// `NiMaterialProperty`.
    pub material: Option<Material>,
    /// `NiAlphaProperty`.
    pub alpha: Option<AlphaRule>,
    /// `NiStencilProperty`.
    pub stencil: Option<Stencil>,
    /// `NiVertexColorProperty`.
    pub vertex_colours: Option<VertexColours>,
    /// `NiZBufferProperty`.
    pub depth: Option<Depth>,
    /// `NiSpecularProperty`: 1 for on (claim C39).
    pub specular: Option<u16>,
    /// `NiWireframeProperty`: 1 for on.
    pub wireframe: Option<u16>,
    /// `NiDitherProperty`: 1 for on.
    pub dither: Option<u16>,
    /// `NiShadeProperty`: 1 for smooth.
    pub shade: Option<u16>,
    /// What changes with the time.
    pub motions: Vec<SurfaceMotion>,
}

/// The property that says how light and textures make the picture (claim C4).
#[derive(Debug, Clone, PartialEq)]
pub struct Shader {
    /// 1 for smooth, 0 for flat.
    pub shade: u16,
    /// The number of the shader (claim C5).
    pub number: u32,
    /// Its flags (claims C11 and C12).
    pub flags: ShaderFlags,
    /// How strong the picture of the surroundings is.
    pub environment_scale: f32,
    /// Its type, with the fields that only this type has.
    pub kind: ShaderKind,
}

impl Default for Shader {
    fn default() -> Self {
        Self {
            shade: 1,
            number: 1,
            flags: ShaderFlags {
                first: 1 << 31,
                second: 1,
            },
            environment_scale: 1.0,
            kind: ShaderKind::Lighting(Lighting::default()),
        }
    }
}

/// The type of a shader property.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShaderKind {
    /// `BSShaderPPLightingProperty`: light and up to six textures.
    Lighting(Lighting),
    /// `Lighting30ShaderProperty`, with the same fields.
    Lighting30(Lighting),
    /// `BSShaderNoLightingProperty`: one texture without light.
    NoLighting(Edges, Fade),
    /// `SkyShaderProperty`: one texture, and what it is of the sky (claim C8).
    Sky(Edges, u32),
    /// `TileShaderProperty`: one texture.
    Tile(Edges),
    /// `TallGrassShaderProperty`: one texture.
    TallGrass,
    /// `WaterShaderProperty`.
    Water,
    /// `HairShaderProperty`.
    Hair,
    /// `DistantLODShaderProperty`.
    DistantLod,
    /// `BSDistantTreeShaderProperty`.
    DistantTree,
    /// `VolumetricFogShaderProperty`.
    VolumetricFog,
    /// `BSShaderProperty`, which has nothing but the fields that all have.
    Plain,
}

impl ShaderKind {
    /// The name of the type of its block.
    #[must_use]
    pub const fn block(&self) -> &'static str {
        match self {
            Self::Lighting(_) => "BSShaderPPLightingProperty",
            Self::Lighting30(_) => "Lighting30ShaderProperty",
            Self::NoLighting(..) => "BSShaderNoLightingProperty",
            Self::Sky(..) => "SkyShaderProperty",
            Self::Tile(_) => "TileShaderProperty",
            Self::TallGrass => "TallGrassShaderProperty",
            Self::Water => "WaterShaderProperty",
            Self::Hair => "HairShaderProperty",
            Self::DistantLod => "DistantLODShaderProperty",
            Self::DistantTree => "BSDistantTreeShaderProperty",
            Self::VolumetricFog => "VolumetricFogShaderProperty",
            Self::Plain => "BSShaderProperty",
        }
    }

    /// How its textures go on beyond their edges. A type without that number repeats them.
    #[must_use]
    pub const fn edges(&self) -> Edges {
        match self {
            Self::Lighting(lighting) | Self::Lighting30(lighting) => lighting.edges,
            Self::NoLighting(edges, _) | Self::Sky(edges, _) | Self::Tile(edges) => *edges,
            _ => Edges::REPEAT,
        }
    }

    /// Whether light falls on it (claim C10).
    #[must_use]
    pub const fn is_lit(&self) -> bool {
        !matches!(self, Self::NoLighting(..) | Self::Sky(..))
    }

    /// How many textures its block has.
    const fn textures(&self) -> Textures {
        match self {
            Self::Lighting(_) | Self::Lighting30(_) => Textures::Set,
            Self::NoLighting(..) | Self::Sky(..) | Self::Tile(_) | Self::TallGrass => Textures::One,
            _ => Textures::None,
        }
    }
}

/// How a block names its textures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Textures {
    /// By a link to a set.
    Set,
    /// By one path.
    One,
    None,
}

/// The fields of a shader with light (claim C6).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lighting {
    /// How its textures go on beyond their edges.
    pub edges: Edges,
    /// How far refraction moves what is behind it, from 0 to 1.
    pub refraction_strength: f32,
    /// The period of a refraction as of fire.
    pub refraction_period: i32,
    /// The most steps of the parallax.
    pub parallax_passes: f32,
    /// How deep the parallax is.
    pub parallax_scale: f32,
}

impl Default for Lighting {
    fn default() -> Self {
        Self {
            edges: Edges::REPEAT,
            refraction_strength: 0.0,
            refraction_period: 0,
            parallax_passes: 4.0,
            parallax_scale: 1.0,
        }
    }
}

/// Whether a texture repeats beyond its edges (claim C14), as the number of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Edges(pub u32);

impl Edges {
    /// It repeats both ways.
    pub const REPEAT: Self = Self(3);

    /// Whether it repeats to the left and the right.
    #[must_use]
    pub const fn across(self) -> bool {
        self.0 & 2 != 0
    }

    /// Whether it repeats up and down.
    #[must_use]
    pub const fn down(self) -> bool {
        self.0 & 1 != 0
    }
}

impl Default for Edges {
    fn default() -> Self {
        Self::REPEAT
    }
}

/// How a surface without light becomes clearer by the angle at which it is seen (claims C7 and C9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// The cosine of the angle at which it begins.
    pub start: f32,
    /// The one at which it ends.
    pub stop: f32,
    /// What the alpha is multiplied with at the start.
    pub start_alpha: f32,
    /// What it is multiplied with at the end.
    pub stop_alpha: f32,
}

impl Default for Fade {
    /// None at all. It is that of a file that is too old to have the numbers.
    fn default() -> Self {
        Self {
            start: 1.0,
            stop: 0.0,
            start_alpha: 1.0,
            stop_alpha: 1.0,
        }
    }
}

impl Fade {
    /// Whether the alpha changes at all. The plain files of [`Model::to_file`](crate::model::Model::to_file) have -1 for
    /// all four numbers, and one below 0 is no share of an alpha.
    #[must_use]
    pub fn is_there(self) -> bool {
        let alphas = [self.start_alpha, self.stop_alpha];
        let whole = |alpha: &f32| (alpha - 1.0).abs() < f32::EPSILON;
        !alphas.iter().all(whole) && alphas.iter().all(|alpha| *alpha >= 0.0)
    }
}

/// The colours of a surface (claim C26).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material {
    /// Its colours in the light around it and in direct light, which only files below stream 26 have.
    pub ambient_and_diffuse: Option<[[f32; 3]; 2]>,
    /// The colour of the spot of a light.
    pub specular: [f32; 3],
    /// The colour of its own light.
    pub glow: [f32; 3],
    /// How sharp the spot of a light is.
    pub glossiness: f32,
    /// How far it hides what is behind it.
    pub alpha: f32,
    /// What the glow is multiplied with.
    pub glow_scale: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            ambient_and_diffuse: None,
            specular: [1.0; 3],
            glow: [0.0; 3],
            glossiness: 10.0,
            alpha: 1.0,
            glow_scale: 1.0,
        }
    }
}

/// What the alpha of a surface does (claim C31).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AlphaRule {
    /// The flags.
    pub flags: u16,
    /// What the alpha is compared with. 255 stands for 1.
    pub threshold: u8,
}

impl AlphaRule {
    /// What the surface and what is behind it are multiplied with before they are added, when it is mixed.
    #[must_use]
    pub fn mixture(self) -> Option<[Option<Factor>; 2]> {
        let factor = |at: u32| Factor::ALL.get(usize::from(self.flags >> at & 15)).copied();
        (self.flags & 1 != 0).then(|| [factor(1), factor(5)])
    }

    /// How its alpha has to compare with the threshold for it to be drawn, when it is tested.
    #[must_use]
    pub fn test(self) -> Option<Compare> {
        (self.flags >> 9 & 1 != 0).then(|| Compare::of(self.flags >> 10))
    }

    /// Whether it is left where it is when mixed parts are put in order.
    #[must_use]
    pub const fn unsorted(self) -> bool {
        self.flags >> 13 & 1 != 0
    }
}

/// What a colour is multiplied with (claim C31). The shape is what is drawn, and behind it is what was there before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Factor {
    /// 1.
    One,
    /// 0.
    Zero,
    /// The colour of the shape.
    Colour,
    /// 1 less the colour of the shape.
    NotColour,
    /// The colour behind.
    BehindColour,
    /// 1 less the colour behind.
    NotBehindColour,
    /// The alpha of the shape.
    Alpha,
    /// 1 less the alpha of the shape.
    NotAlpha,
    /// The alpha behind.
    BehindAlpha,
    /// 1 less the alpha behind.
    NotBehindAlpha,
    /// The smaller one of the alpha of the shape and 1 less that behind.
    AlphaSaturated,
}

impl Factor {
    /// All, by their numbers.
    pub const ALL: [Self; 11] = [
        Self::One,
        Self::Zero,
        Self::Colour,
        Self::NotColour,
        Self::BehindColour,
        Self::NotBehindColour,
        Self::Alpha,
        Self::NotAlpha,
        Self::BehindAlpha,
        Self::NotBehindAlpha,
        Self::AlphaSaturated,
    ];
}

/// A comparison of a number with another one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Compare {
    /// It holds always.
    Always,
    /// Smaller.
    Less,
    /// The same.
    Equal,
    /// Smaller or the same.
    LessOrEqual,
    /// Larger.
    Greater,
    /// Not the same.
    NotEqual,
    /// Larger or the same.
    GreaterOrEqual,
    /// It never holds.
    Never,
}

impl Compare {
    /// The one of the lowest three bits, by the numbers of the alpha and of the depth (claims C31 and C37).
    #[must_use]
    pub const fn of(number: u16) -> Self {
        match number & 7 {
            0 => Self::Always,
            1 => Self::Less,
            2 => Self::Equal,
            3 => Self::LessOrEqual,
            4 => Self::Greater,
            5 => Self::NotEqual,
            6 => Self::GreaterOrEqual,
            _ => Self::Never,
        }
    }
}

/// `NiStencilProperty` (claim C34).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stencil {
    /// The flags.
    pub flags: u16,
    /// The number to compare with.
    pub reference: u32,
    /// Which bits are compared.
    pub mask: u32,
}

impl Default for Stencil {
    /// As the description has it: it is off, and both sides are drawn.
    fn default() -> Self {
        Self {
            flags: 0x4d80,
            reference: 0,
            mask: u32::MAX,
        }
    }
}

impl Stencil {
    /// Whether the stencil is on.
    #[must_use]
    pub const fn is_on(self) -> bool {
        self.flags & 1 != 0
    }

    /// Which sides are drawn.
    #[must_use]
    pub const fn sides(self) -> Sides {
        match self.flags >> 10 & 3 {
            0 => Sides::Usual,
            1 => Sides::Front,
            2 => Sides::Back,
            _ => Sides::Both,
        }
    }

    /// How the number has to compare with what the stencil has.
    #[must_use]
    pub const fn test(self) -> Compare {
        // The same comparisons as elsewhere, with the first and the last exchanged.
        match self.flags >> 12 & 7 {
            0 => Compare::Never,
            7 => Compare::Always,
            number => Compare::of(number),
        }
    }
}

/// The sides of a triangle that are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sides {
    /// As the program chooses (claim C35).
    Usual,
    /// The front.
    Front,
    /// The back.
    Back,
    /// Both.
    Both,
}

/// `NiVertexColorProperty` (claim C36).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VertexColours {
    /// The flags.
    pub flags: u16,
}

impl VertexColours {
    /// Whether only the glow counts, and no light that falls on it.
    #[must_use]
    pub const fn glow_only(self) -> bool {
        self.flags >> 3 & 1 == 0
    }

    /// What the colours of the vertices are for. The number 3 has no meaning.
    #[must_use]
    pub const fn role(self) -> Option<VertexRole> {
        match self.flags >> 4 & 3 {
            0 => Some(VertexRole::Nothing),
            1 => Some(VertexRole::Glow),
            2 => Some(VertexRole::Light),
            _ => None,
        }
    }
}

/// What of the material the colours of the vertices replace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VertexRole {
    /// They do not count.
    Nothing,
    /// The glow.
    Glow,
    /// The colour in the light.
    Light,
}

/// `NiZBufferProperty` (claim C37).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Depth {
    /// The flags.
    pub flags: u16,
}

impl Depth {
    /// Whether nearer things hide it.
    #[must_use]
    pub const fn is_hidden(self) -> bool {
        self.flags & 1 != 0
    }

    /// Whether it hides what is behind it.
    #[must_use]
    pub const fn hides(self) -> bool {
        self.flags >> 1 & 1 != 0
    }

    /// How its depth has to compare with that of what is there.
    #[must_use]
    pub const fn test(self) -> Compare {
        Compare::of(self.flags >> 2)
    }
}

/// A node that turns with the camera, and all below it (claims C44 to C46).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Billboard {
    /// How it turns.
    pub kind: BillboardKind,
    /// From the space of the node to that of the model, before it turns.
    pub place: Transform,
    /// From the space of the part to that of the node. The place of the part is the first of the two after this one.
    pub part: Transform,
}

/// The kind of such a node, with its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BillboardKind {
    /// `NiBillboardNode` with its mode.
    Node(u16),
    /// `BSValueNode` with its flags, of which the first is on.
    Value(u8),
}

/// How something turns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Turns {
    /// In all directions.
    AllWays,
    /// About the axis that is up.
    AboutUp,
    /// About its own Z axis.
    AboutItsZ,
}

impl BillboardKind {
    /// The name of its block.
    pub(crate) const fn block(self) -> &'static str {
        match self {
            Self::Node(_) => "NiBillboardNode",
            Self::Value(_) => "BSValueNode",
        }
    }

    /// How it turns, when its number is known.
    #[must_use]
    pub const fn turns(self) -> Option<Turns> {
        match self {
            Self::Node(0 | 2 | 3 | 4) => Some(Turns::AllWays),
            Self::Node(1 | 9) | Self::Value(_) => Some(Turns::AboutUp),
            Self::Node(5) => Some(Turns::AboutItsZ),
            Self::Node(_) => None,
        }
    }
}

/// What the plain fields of a [`ModelPart`] say about a surface.
#[derive(Debug, PartialEq)]
pub(crate) struct Short {
    pub unlit: bool,
    pub double_sided: bool,
    pub alpha: Alpha,
}

impl Surface {
    /// The surface of a part that has only the plain fields.
    fn plain(part: &ModelPart) -> Self {
        let mut shader = Shader {
            kind: ShaderKind::Lighting(Lighting {
                parallax_passes: 8.0,
                ..Lighting::default()
            }),
            ..Shader::default()
        };
        if part.unlit {
            let none = Fade {
                start: -1.0,
                stop: -1.0,
                start_alpha: -1.0,
                stop_alpha: -1.0,
            };
            shader.number = 33;
            shader.kind = ShaderKind::NoLighting(Edges::REPEAT, none);
        }
        if part.colours.is_some() {
            shader.flags = shader.flags.with(ShaderFlag::VERTEX_COLOURS);
        }
        Self {
            shader: Some(shader),
            alpha: (part.alpha != Alpha::default()).then(|| write::alpha_rule(part.alpha)),
            stencil: part.double_sided.then(|| Stencil {
                flags: 3 << 10,
                ..Stencil::default()
            }),
            ..Self::default()
        }
    }

    pub(crate) fn short(&self) -> Short {
        let rule = self.alpha.unwrap_or_default();
        Short {
            unlit: self
                .shader
                .as_ref()
                .is_some_and(|shader| !shader.kind.is_lit()),
            double_sided: self
                .stencil
                .is_some_and(|stencil| stencil.sides() == Sides::Both),
            alpha: Alpha {
                blend: rule.mixture().is_some(),
                test: rule.test().map(|_| AlphaTest {
                    function: (rule.flags >> 10 & 7) as u8,
                    threshold: rule.threshold,
                }),
            },
        }
    }

    /// Whether the colours of the vertices count (claim C13).
    pub(crate) fn is_coloured(&self) -> bool {
        self.shader
            .as_ref()
            .is_some_and(|shader| shader.flags.has(ShaderFlag::VERTEX_COLOURS))
    }

    /// The names of the types of its properties, for one who counts them.
    #[must_use]
    pub fn blocks(&self) -> Vec<&'static str> {
        let shader = self.shader.as_ref().map(|shader| shader.kind.block());
        let others = [
            (self.material.is_some(), "NiMaterialProperty"),
            (self.alpha.is_some(), "NiAlphaProperty"),
            (self.stencil.is_some(), "NiStencilProperty"),
            (self.vertex_colours.is_some(), "NiVertexColorProperty"),
            (self.depth.is_some(), "NiZBufferProperty"),
            (self.specular.is_some(), "NiSpecularProperty"),
            (self.wireframe.is_some(), "NiWireframeProperty"),
            (self.dither.is_some(), "NiDitherProperty"),
            (self.shade.is_some(), "NiShadeProperty"),
        ];
        let others = others
            .into_iter()
            .filter_map(|(there, name)| there.then_some(name));
        shader.into_iter().chain(others).collect()
    }
}

impl ModelPart {
    /// Its surface. A part that was made without one gets a plain one from its other fields, the same that
    /// [`Model::to_file`](crate::model::Model::to_file) writes for it.
    #[must_use]
    pub fn whole_surface(&self) -> Surface {
        self.surface.clone().unwrap_or_else(|| Surface::plain(self))
    }
}

#[cfg(test)]
mod tests;
