// SPDX-License-Identifier: GPL-3.0-only

//! What a material asks for beyond a plain picture, and what of it a backend draws.

use bevy::ecs::resource::Resource;

use super::{
    Compare, Cut, DepthUse, Material, Mixture, ShaderFlags, Shading, Sides, TextureRole,
    VertexRole, moves_a_texture,
};

macro_rules! features {
    ($($name:ident: $text:literal,)*) => {
        /// Something that a material asks for beyond a plain picture.
        ///
        /// A plain picture has the colours of the texture and of the vertices, in the light or without it,
        /// from one side or from both, covered, cut where the alpha is too small, or mixed by its alpha.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[repr(u8)]
        pub enum Feature {
            $(#[doc = concat!("It is ", $text, ".")] $name,)*
        }

        impl Feature {
            /// All of them.
            pub const ALL: &[Self] = &[$(Self::$name,)*];

            /// What it is, for the report.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$name => $text,)*
                }
            }
        }
    };
}

features! {
    Directions: "directions by a texture",
    Gloss: "the spot of a light",
    Glow: "light of its own",
    GlowOnly: "its own light alone",
    OutsideGlow: "light of its own by the place",
    UnlitGlow: "a colour of its own light where no light falls on it",
    Blank: "nothing to see: no light, no texture and no colours",
    Sky: "the sky",
    Water: "water",
    TallGrass: "tall grass",
    Hair: "hair",
    Skin: "skin",
    Tile: "a picture of the menus",
    Distant: "something far away",
    Fog: "fog in a room",
    Mirror: "a picture of the surroundings",
    Parallax: "a look of depth",
    Refraction: "a view through it that is moved",
    Decal: "something that lies on another thing",
    Alpha: "an alpha of the whole part",
    Mixture: "a mixture other than by its alpha",
    Cut: "a cut other than of a small alpha",
    CutAndMixture: "a cut and a mixture",
    Unsorted: "a place in the order of what is mixed",
    BackOnly: "the back alone",
    Depth: "a rule of its own for what hides what",
    Stencil: "a stencil",
    ViewFade: "an alpha that changes with the angle",
    VertexRole: "colours of the vertices for another purpose",
    VertexNoAlpha: "colours of the vertices without their alpha",
    Wireframe: "the edges of triangles",
    Flat: "one brightness for each triangle",
    Facing: "something that turns with the camera",
    FacingUnknown: "a way of turning with the camera that is not known",
    MovingTexture: "a texture that moves",
    ChangingValue: "a value that changes with the time",
    OtherShader: "a flag or a number of the shader that nothing uses",
}

/// A set of features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Features(u64);

impl Features {
    /// Every feature.
    #[must_use]
    pub fn all() -> Self {
        Feature::ALL.iter().copied().collect()
    }

    /// Whether it has this one.
    #[must_use]
    pub const fn has(self, feature: Feature) -> bool {
        self.0 >> feature as u8 & 1 != 0
    }

    /// Adds one.
    pub const fn add(&mut self, feature: Feature) {
        self.0 |= 1 << feature as u8;
    }

    /// Those that another set does not have.
    #[must_use]
    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Whether there is none.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// One after the other.
    pub fn iter(self) -> impl Iterator<Item = Feature> {
        Feature::ALL
            .iter()
            .copied()
            .filter(move |feature| self.has(*feature))
    }
}

impl FromIterator<Feature> for Features {
    fn from_iter<I: IntoIterator<Item = Feature>>(features: I) -> Self {
        let mut set = Self::default();
        features.into_iter().for_each(|feature| set.add(feature));
        set
    }
}

/// Resource: what the backend draws of the features. It sets this before the first model is loaded. By
/// default it is nothing, which is what a plain picture is.
///
/// The textures of a feature that is not in it are not loaded, and the
/// [report](crate::AssetReport::gaps) counts the parts that have the feature.
#[derive(Resource, Debug, Clone, Copy, Default)]
// state: presentation
pub struct DrawnFeatures(pub Features);

/// The flags that a field of the material says, and those that change nothing in a picture without
/// shadows and without a fade in the distance: skinned, alpha of the texture, the four for shadows,
/// textures that change, does not fade, the three for the kinds of light, one scale, the ones for the
/// local map and for V.A.T.S., and no smoothing of edges by alpha.
const KNOWN: ShaderFlags = ShaderFlags {
    first: bits(&[
        0, 1, 3, 6, 7, 8, 10, 11, 13, 15, 16, 17, 18, 20, 21, 23, 25, 26, 27, 28, 29, 30, 31,
    ]),
    second: bits(&[0, 1, 2, 3, 4, 5, 7, 8, 9, 11, 13, 15, 16, 17, 18, 21, 22]),
};

/// The numbers of shaders with a known meaning. 15 has none.
const NUMBERS: [u32; 8] = [0, 1, 10, 14, 17, 29, 32, 33];

const fn bits(numbers: &[u8]) -> u32 {
    let (mut all, mut at) = (0, 0);
    while at < numbers.len() {
        all |= 1 << numbers[at];
        at += 1;
    }
    all
}

impl TextureRole {
    /// The feature that looks at the texture. A plain picture looks at the colours.
    #[must_use]
    pub const fn feature(self) -> Option<Feature> {
        match self {
            Self::Colour => None,
            Self::Direction => Some(Feature::Directions),
            Self::Glow => Some(Feature::Glow),
            Self::Skin => Some(Feature::Skin),
            Self::Hair => Some(Feature::Hair),
            Self::Height => Some(Feature::Parallax),
            Self::Surroundings | Self::MirrorMask => Some(Feature::Mirror),
        }
    }
}

impl Material {
    /// Whether it looks at its texture for this. The height and the surroundings are for a feature that
    /// can be off although the file names a texture.
    #[must_use]
    pub const fn looks_at(&self, role: TextureRole) -> bool {
        match role {
            TextureRole::Height => self.parallax.is_some(),
            TextureRole::Surroundings | TextureRole::MirrorMask => self.mirror.is_some(),
            _ => true,
        }
    }

    /// What it asks for beyond a plain picture.
    #[must_use]
    pub fn features(&self) -> Features {
        let shading = match self.shading {
            Shading::Lit | Shading::Unlit => None,
            Shading::Sky(_) => Some(Feature::Sky),
            Shading::Water => Some(Feature::Water),
            Shading::TallGrass => Some(Feature::TallGrass),
            Shading::Hair => Some(Feature::Hair),
            Shading::Skin => Some(Feature::Skin),
            Shading::Tile => Some(Feature::Tile),
            Shading::Distant => Some(Feature::Distant),
            Shading::Fog => Some(Feature::Fog),
        };
        let roles = self.textures.iter().map(|texture| texture.role);
        let textures = roles.filter(|role| self.looks_at(*role));
        let textures = textures.filter_map(TextureRole::feature);
        let glows = self.glow.strength * self.glow.colour.iter().copied().fold(0.0, f32::max);
        let shows_alpha = self.mixture.is_some() || self.cut.is_some();
        let depth = DepthUse::default();
        let unknown = self.flags.first & !KNOWN.first != 0
            || self.flags.second & !KNOWN.second != 0
            || !NUMBERS.contains(&self.number);
        let mut all: Features = shading.into_iter().chain(textures).collect();
        let mut ask = |feature, there: bool| {
            if there {
                all.add(feature);
            }
        };
        ask(Feature::Gloss, self.gloss.is_some());
        let unlit = self.shading == Shading::Unlit;
        ask(Feature::Glow, glows > 0.0 && !unlit);
        ask(Feature::UnlitGlow, glows > 0.0 && unlit);
        let coloured = self.vertices.is_some() || self.texture(TextureRole::Colour).is_some();
        ask(Feature::Blank, unlit && !coloured);
        ask(Feature::GlowOnly, self.glow_only);
        ask(Feature::OutsideGlow, self.glow.from_outside);
        ask(Feature::Mirror, self.mirror.is_some());
        ask(Feature::Parallax, self.parallax.is_some());
        ask(Feature::Refraction, self.refraction.is_some());
        ask(Feature::Decal, self.decal.is_some());
        ask(Feature::Alpha, shows_alpha && self.alpha < 1.0);
        let usual = [None, Some(Mixture::USUAL)].contains(&self.mixture);
        ask(Feature::Mixture, !usual);
        let small = |cut: Cut| matches!(cut.test, Compare::Greater | Compare::GreaterOrEqual);
        ask(Feature::Cut, self.cut.is_some_and(|cut| !small(cut)));
        ask(
            Feature::CutAndMixture,
            self.cut.is_some() && self.mixture.is_some(),
        );
        ask(Feature::Unsorted, self.unsorted && self.mixture.is_some());
        ask(Feature::BackOnly, self.sides == Sides::Back);
        // Something that is mixed does not hide others in a plain picture either.
        let hides = self.depth.hides || self.mixture.is_some();
        let own = (self.depth.hidden, self.depth.test) != (depth.hidden, depth.test);
        ask(Feature::Depth, own || !hides);
        ask(Feature::Stencil, self.stencil.is_some());
        ask(Feature::ViewFade, self.fade.is_some());
        if let Some(vertices) = self.vertices {
            ask(Feature::VertexRole, vertices.role != VertexRole::Light);
            ask(Feature::VertexNoAlpha, shows_alpha && !vertices.alpha);
        }
        ask(Feature::Wireframe, self.wireframe);
        ask(Feature::Flat, self.flat);
        if let Some(facing) = self.facing {
            // A way of turning that is known is drawn. One that is not is named and counted.
            ask(Feature::Facing, facing.turns.is_some());
            ask(Feature::FacingUnknown, facing.turns.is_none());
        }
        for motion in &self.motions {
            // A texture moved by the time of the game is drawn. Every other change with the time,
            // also one of a texture that this engine cannot drive, is named and counted.
            ask(Feature::MovingTexture, moves_a_texture(motion));
            ask(Feature::ChangingValue, !moves_a_texture(motion));
        }
        ask(Feature::OtherShader, unknown);
        all
    }
}
