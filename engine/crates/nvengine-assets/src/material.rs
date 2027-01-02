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
use nvdata_nif::motion::{Movement, Repeat, Value};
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

/// Whether a motion moves a texture in a way that a backend can draw: it runs by the time of the
/// game, and it gives one number for the one channel that its file names (claims C41 to C43 of
/// `specs/nif/surfaces.md`). One that a sequence of the file moves has no time of its own, and one
/// whose curve gives something else than a number is named in the report and not drawn.
#[must_use]
pub fn moves_a_texture(motion: &SurfaceMotion) -> bool {
    matches!(motion.changes, Changes::Texture { .. })
        && motion.timing.is_active()
        && !motion.timing.is_of_a_sequence()
        && matches!(motion.movement, Some(Movement::Number(_)))
}

/// Where a place in the texture goes after all that moves it, as two rows of three numbers: the
/// first number of a row multiplies the first place in the texture, the second multiplies the second
/// one, and the third is added. The motions are composed in the order of the file, and one that
/// turns or scales has its fixed point in the middle of the texture (claim C43 of
/// `specs/nif/surfaces.md`, a `[hypothesis]`; the angle of a turn is taken as radians).
///
/// The time is taken in 64 bits, and whole rounds of a motion go before it becomes 32 bits, because
/// seconds of 32 bits would jump by steps after days of play, as `clock` of `nvengine-particles`
/// says of its controllers. A motion without both a start and a stop has no round, so its seconds
/// become 32 bits whole: past 2^24 seconds, about 194 days of play, they jump by steps of a second
/// or more. That limit is stated here rather than built around, because a curve keeps the value of
/// its last key past its end (claim C25 of `specs/nif/skins-and-animations.md`), so the steps change
/// what is drawn only while the time is still among the keys of the curve.
#[must_use]
pub fn moved_by(motions: &[SurfaceMotion], seconds: f64) -> [[f32; 3]; 2] {
    let mut out = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    for motion in motions.iter().filter(|motion| moves_a_texture(motion)) {
        let Changes::Texture { change, .. } = motion.changes else {
            continue;
        };
        let round = round(motion.timing).filter(|_| motion.timing.repeat() != Repeat::Stay);
        let seconds = narrow(round.map_or(seconds, |round| seconds % round));
        let Some(Value::Number(value)) = motion.at(seconds) else {
            continue;
        };
        // Nothing says what the channel is, so it stays as it is: no move and no turn, a scale of 1.
        let still = matches!(
            change,
            TextureChange::ScaleAcross | TextureChange::ScaleDown
        );
        let value = value.unwrap_or(if still { 1.0 } else { 0.0 });
        out = apply(out, change, value);
    }
    out
}

/// How many seconds a motion takes until it begins again. Nothing for one that never ends. One that
/// stays at its end is left out by the caller, where the time is clamped and no round goes first.
fn round(timing: Timing) -> Option<f64> {
    let length = f64::from(timing.stop?) - f64::from(timing.start?);
    let there_and_back = if timing.repeat() == Repeat::BackAndForth {
        2.0
    } else {
        1.0
    };
    let round = length * there_and_back / f64::from(timing.frequency.abs());
    (round.is_finite() && round > 0.0).then_some(round)
}

/// A 64-bit number as one of 32 bits.
#[allow(
    clippy::cast_possible_truncation,
    reason = "the last bits are rounded, and that is meant"
)]
fn narrow(wide: f64) -> f32 {
    wide as f32
}

/// Composes one channel of a texture motion onto what moves the texture so far. Each row of the
/// result is `[a, b, c]`, meaning that a place `(u, v)` goes to `(a * u + b * v + c, …)`.
fn apply(out: [[f32; 3]; 2], change: TextureChange, value: f32) -> [[f32; 3]; 2] {
    let (mut across, mut down) = ([1.0, 0.0], [0.0, 1.0]);
    let mut added = [0.0; 2];
    match change {
        TextureChange::MoveAcross => added[0] = value,
        TextureChange::MoveDown => added[1] = value,
        TextureChange::Turn => {
            let (sin, cos) = value.sin_cos();
            across = [cos, -sin];
            down = [sin, cos];
        }
        TextureChange::ScaleAcross => across[0] = value,
        TextureChange::ScaleDown => down[1] = value,
    }
    if !matches!(change, TextureChange::MoveAcross | TextureChange::MoveDown) {
        // A turn and a scale have their fixed point in the middle of the texture.
        added[0] = 0.5 - across[0].midpoint(across[1]);
        added[1] = 0.5 - down[0].midpoint(down[1]);
    }
    let [[m00, m01, m02], [m10, m11, m12]] = out;
    let [a00, a01] = across;
    let [a10, a11] = down;
    [
        [
            a00 * m00 + a01 * m10,
            a00 * m01 + a01 * m11,
            a00 * m02 + a01 * m12 + added[0],
        ],
        [
            a10 * m00 + a11 * m10,
            a10 * m01 + a11 * m11,
            a10 * m02 + a11 * m12 + added[1],
        ],
    ]
}

#[cfg(test)]
mod tests {
    use nvdata_nif::motion::{Channel, Curve, Key};

    use super::*;

    /// A motion that moves the texture across, once in four seconds, and then begins again.
    fn across() -> SurfaceMotion {
        SurfaceMotion {
            changes: Changes::Texture {
                of_shader: true,
                slot: 0,
                change: TextureChange::MoveAcross,
            },
            timing: Timing {
                start: Some(0.0),
                stop: Some(4.0),
                ..Timing::default()
            },
            movement: Some(Movement::Number(Channel {
                rest: Some([0.0]),
                curve: Some(Curve::Linear(vec![
                    Key {
                        time: 0.0,
                        value: [0.0],
                    },
                    Key {
                        time: 4.0,
                        value: [1.0],
                    },
                ])),
            })),
            pictures: Vec::new(),
        }
    }

    #[test]
    fn a_motion_after_200_days_is_where_its_round_says() {
        // Two hundred days and a second. A second of 32 bits is two steps wide there, so without
        // whole rounds going first the motion would be seen at the start of its round, not a
        // quarter through it.
        let days = 200.0 * 24.0 * 60.0 * 60.0;
        let [row, _] = moved_by(&[across()], days + 1.0);
        assert_eq!(row, [1.0, 0.0, 0.25]);
        let [row, _] = moved_by(&[across()], days + 2.0);
        assert_eq!(row, [1.0, 0.0, 0.5]);
        // Before the days the same numbers come out as they did.
        let [row, _] = moved_by(&[across()], 1.0);
        assert_eq!(row, [1.0, 0.0, 0.25]);
    }
}
