// SPDX-License-Identifier: GPL-3.0-only
//! The flags of a shader and their names.

/// The two times 32 flags of a shader, as the file has them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct ShaderFlags {
    /// The first 32 (claim C11).
    pub first: u32,
    /// The second 32 (claim C12).
    pub second: u32,
}

/// One of the flags: from 0 to 31 a bit of the first 32, from 32 to 63 one of the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShaderFlag(u8);

/// What each flag is for, by its number. An empty one is not known.
const NAMES: [&str; 64] = [
    "specular light",
    "skinned",
    "low detail",
    "alpha of the vertices",
    "",
    "single pass",
    "fades by the angle",
    "environment map",
    "alpha of the texture",
    "",
    "face",
    "parallax",
    "",
    "no projected shadows",
    "",
    "refraction",
    "refraction as of fire",
    "environment map of an eye",
    "hair",
    "dynamic alpha",
    "hides a secret on the local map",
    "environment map of a window",
    "billboard of a tree",
    "shadow by a frustum",
    "several textures",
    "textures that change",
    "decal",
    "dynamic decal",
    "parallax with occlusion",
    "glow from outside",
    "shadow map",
    "test of the depth",
    "writes its depth",
    "land far away",
    "building far away",
    "does not fade",
    "refraction with a tint",
    "colours of the vertices",
    "",
    "first light is a point",
    "second light",
    "third light",
    "light by vertex",
    "one scale",
    "follows the slope",
    "billboard and environment map fade by light",
    "no blending with land far away",
    "environment map fades by light",
    "wireframe",
    "selection of V.A.T.S.",
    "shown on the local map",
    "colours multiplied with alpha",
    "no normal map",
    "decal with alpha",
    "no smoothing of edges by alpha",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
];

impl ShaderFlag {
    /// Specular light.
    pub const SPECULAR: Self = Self(0);
    /// The alpha of the vertices counts.
    pub const VERTEX_ALPHA: Self = Self(3);
    /// The angle at which it is seen counts for its alpha. The description of the format has no use for this bit, so that is a
    /// `[hypothesis]` (claim C53).
    pub const FADES_BY_ANGLE: Self = Self(6);
    /// It mirrors its surroundings, by the scale of the shader.
    pub const ENVIRONMENT: Self = Self(7);
    /// The first texture is a face, with a skin in the third.
    pub const FACE: Self = Self(10);
    /// Parallax.
    pub const PARALLAX: Self = Self(11);
    /// It moves what is behind it.
    pub const REFRACTION: Self = Self(15);
    /// The same, as the air over a fire.
    pub const FIRE_REFRACTION: Self = Self(16);
    /// It mirrors as an eye does, without a scale and in the dark too.
    pub const EYE_ENVIRONMENT: Self = Self(17);
    /// Hair, with its texture in the third place.
    pub const HAIR: Self = Self(18);
    /// It mirrors as a window does.
    pub const WINDOW_ENVIRONMENT: Self = Self(21);
    /// It lies on something else.
    pub const DECAL: Self = Self(26);
    /// The same, for one that is put there while playing.
    pub const DYNAMIC_DECAL: Self = Self(27);
    /// Parallax with occlusion.
    pub const PARALLAX_OCCLUSION: Self = Self(28);
    /// Its glow comes from the place in the world.
    pub const OUTSIDE_GLOW: Self = Self(29);
    /// Nearer things hide it.
    pub const DEPTH_TEST: Self = Self(31);
    /// It hides what is behind it.
    pub const DEPTH_WRITE: Self = Self(32);
    /// Land far away.
    pub const DISTANT_LAND: Self = Self(33);
    /// A building far away.
    pub const DISTANT_BUILDING: Self = Self(34);
    /// Refraction with the colour of the surface.
    pub const REFRACTION_TINT: Self = Self(36);
    /// The colours of the vertices count. Hardly a file of the games has it, and they count without it (claim C13).
    pub const VERTEX_COLOURS: Self = Self(37);
    /// Billboards and environment maps fade in the dark.
    pub const BILLBOARD_LIGHT_FADE: Self = Self(45);
    /// Environment maps fade in the dark.
    pub const ENVIRONMENT_LIGHT_FADE: Self = Self(47);
    /// Only the edges of its triangles.
    pub const WIREFRAME: Self = Self(48);
    /// Its colours are already multiplied with their alpha.
    pub const PREMULTIPLIED: Self = Self(51);
    /// It has no normal map.
    pub const NO_NORMAL_MAP: Self = Self(52);
    /// A decal that is mixed.
    pub const ALPHA_DECAL: Self = Self(53);

    /// The flag with a number below 64.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number < 64 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// Its number, from 0 to 63.
    #[must_use]
    pub const fn number(self) -> u8 {
        self.0
    }

    /// What it is for, when that is known.
    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        let name = NAMES.get(usize::from(self.0)).copied()?;
        (!name.is_empty()).then_some(name)
    }
}

impl ShaderFlags {
    const fn all(self) -> u64 {
        self.first as u64 | (self.second as u64) << 32
    }

    /// Whether a flag is on.
    #[must_use]
    pub const fn has(self, flag: ShaderFlag) -> bool {
        self.all() >> flag.0 & 1 != 0
    }

    /// Whether one of several flags is on.
    #[must_use]
    pub fn any(self, flags: &[ShaderFlag]) -> bool {
        flags.iter().any(|flag| self.has(*flag))
    }

    /// The same flags with one more.
    #[must_use]
    pub const fn with(mut self, flag: ShaderFlag) -> Self {
        if flag.0 < 32 {
            self.first |= 1 << flag.0;
        } else {
            self.second |= 1 << (flag.0 - 32);
        }
        self
    }

    /// The flags that are on.
    pub fn iter(self) -> impl Iterator<Item = ShaderFlag> {
        (0..64).map(ShaderFlag).filter(move |flag| self.has(*flag))
    }
}
