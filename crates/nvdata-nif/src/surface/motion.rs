// SPDX-License-Identifier: GPL-3.0-only
//! What of a surface changes with the time.

use crate::motion::{Movement, Repeat, Value};

/// Something of a surface that changes (claim C40), or whether it is seen at all.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceMotion {
    /// What changes.
    pub changes: Changes,
    /// When.
    pub timing: Timing,
    /// How. Nothing when the file has no curve here, or one that a sequence of the file gives, or one that does not
    /// read, which is then left out by name.
    pub movement: Option<Movement>,
    /// The paths of a row of [pictures](Changes::Picture), and nothing for every other change. One that does not read
    /// is empty and named, so the others keep their numbers.
    pub pictures: Vec<String>,
}

/// What a controller of a surface changes (claim C41).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Changes {
    /// Where a texture lies: `NiTextureTransformController`.
    Texture {
        /// Whether the slot is one of the shader.
        of_shader: bool,
        /// The number of the slot.
        slot: u32,
        /// What changes.
        change: TextureChange,
    },
    /// How far refraction moves what is behind: `BSRefractionStrengthController`.
    RefractionStrength,
    /// The period of the refraction: `BSRefractionFirePeriodController`.
    RefractionPeriod,
    /// A colour of the material: `NiMaterialColorController`.
    Colour(MaterialColour),
    /// The alpha of the material: `NiAlphaController`.
    Alpha,
    /// What the glow is multiplied with: `BSMaterialEmittanceMultController`.
    GlowScale,
    /// What the alpha is compared with: `BSNiAlphaPropertyTestRefController`.
    AlphaThreshold,
    /// Which of [`SurfaceMotion::pictures`] a texture is: `NiFlipController` (claims C41 to C43 of
    /// `specs/nif/particles.md`). Its number is the number of the picture, from 0 on.
    Picture {
        /// The number of the slot, 0 for the first texture.
        slot: u32,
    },
    /// Whether the part is seen: `NiVisController` of the part itself, or of a node above it (claims C39 and C40 of
    /// `specs/nif/particles.md`). The outermost comes first, and the part is seen when all of them say so.
    Shown,
}

/// The property that a controller hangs from, in the order in which their motions are listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Home {
    Shader,
    Material,
    Alpha,
    /// One that nothing is known to change.
    Other,
    /// None: the controller hangs from the shape.
    Shape,
}

impl Changes {
    pub(super) const fn home(self) -> Home {
        match self {
            Self::Texture { .. }
            | Self::RefractionStrength
            | Self::RefractionPeriod
            | Self::Picture { .. } => Home::Shader,
            Self::Colour(_) | Self::Alpha | Self::GlowScale => Home::Material,
            Self::AlphaThreshold => Home::Alpha,
            Self::Shown => Home::Shape,
        }
    }
}

/// How a texture is moved on its surface (claims C41 and C43), by its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureChange {
    /// To the side.
    MoveAcross,
    /// Up or down.
    MoveDown,
    /// About its middle.
    Turn,
    /// Its width.
    ScaleAcross,
    /// Its height.
    ScaleDown,
}

/// A colour of a material, by its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialColour {
    /// That in the light around it.
    Ambient,
    /// That in direct light.
    Diffuse,
    /// That of the spot of a light.
    Specular,
    /// That of its own light.
    Glow,
}

impl TextureChange {
    /// All, by their numbers.
    pub const ALL: [Self; 5] = [
        Self::MoveAcross,
        Self::MoveDown,
        Self::Turn,
        Self::ScaleAcross,
        Self::ScaleDown,
    ];
}

impl MaterialColour {
    /// All, by their numbers.
    pub const ALL: [Self; 4] = [Self::Ambient, Self::Diffuse, Self::Specular, Self::Glow];
}

/// The time of a controller (claims C40 and C42). All times are in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timing {
    /// The flags.
    pub flags: u16,
    /// How fast it runs.
    pub frequency: f32,
    /// How far it is ahead.
    pub phase: f32,
    /// Where its curve begins, when the file says it.
    pub start: Option<f32>,
    /// Where it ends.
    pub stop: Option<f32>,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            // It repeats, and is active.
            flags: 1 << 3,
            frequency: 1.0,
            phase: 0.0,
            start: None,
            stop: None,
        }
    }
}

impl Timing {
    /// What comes after the end. The number 3 has no meaning, and stays.
    #[must_use]
    pub const fn repeat(self) -> Repeat {
        match self.flags >> 1 & 3 {
            0 => Repeat::Loop,
            1 => Repeat::BackAndForth,
            _ => Repeat::Stay,
        }
    }

    /// Whether it runs.
    #[must_use]
    pub const fn is_active(self) -> bool {
        self.flags >> 3 & 1 != 0
    }

    /// Whether it runs from its end to its start.
    #[must_use]
    pub const fn is_backwards(self) -> bool {
        self.flags >> 4 & 1 != 0
    }

    /// Whether a sequence of the file moves it, so that it has no time of its own.
    #[must_use]
    pub const fn is_of_a_sequence(self) -> bool {
        self.flags >> 5 & 1 != 0
    }

    /// The time in its curve after this many seconds of the game.
    #[must_use]
    pub fn at(self, seconds: f32) -> f32 {
        let time = seconds * self.frequency + self.phase;
        let (Some(start), Some(stop)) = (self.start, self.stop) else {
            return time;
        };
        let length = stop - start;
        if !length.is_finite() || length <= 0.0 {
            return start;
        }
        let along = time - start;
        let along = match self.repeat() {
            Repeat::Loop => along.rem_euclid(length),
            Repeat::BackAndForth => length - (along.rem_euclid(2.0 * length) - length).abs(),
            Repeat::Stay => along.clamp(0.0, length),
        };
        if self.is_backwards() {
            stop - along
        } else {
            start + along
        }
    }
}

impl SurfaceMotion {
    /// What it gives after this many seconds of the game. Nothing when it does not run, or not by itself.
    #[must_use]
    pub fn at(&self, seconds: f32) -> Option<Value> {
        let runs = self.timing.is_active() && !self.timing.is_of_a_sequence();
        let movement = self.movement.as_ref().filter(|_| runs)?;
        Some(movement.at(self.timing.at(seconds)))
    }
}
