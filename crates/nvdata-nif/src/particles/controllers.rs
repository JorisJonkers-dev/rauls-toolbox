// SPDX-License-Identifier: GPL-3.0-only
//! What changes a system with the time.

use super::pass::Pass;
use crate::motion::Movement;
use crate::surface::Timing;

/// Something of a system that changes.
#[derive(Debug, Clone, PartialEq)]
pub struct Controller {
    /// When.
    pub timing: Timing,
    /// What.
    pub drives: Drives,
}

/// What a controller of a system changes. A modifier is found by its [name](super::System::named) (claim C34). A
/// movement is nothing when the file has no curve there, or one that a sequence of the file gives, or one that does not
/// read, which is then left out by name.
#[derive(Debug, Clone, PartialEq)]
#[allow(
    clippy::large_enum_variant,
    reason = "a system has a few of them, and a movement is what most of them are"
)]
pub enum Drives {
    /// `NiPSysUpdateCtlr`: it keeps the system going (claim C37).
    Update,
    /// `NiPSysResetOnLoopCtlr`: it lets the system begin anew when its time does (claim C37).
    Reset,
    /// `NiPSysEmitterCtlr` and `BSPSysMultiTargetEmitterCtlr`: how many particles an emitter makes (claim C35).
    Births {
        /// The name of the emitter.
        modifier: String,
        /// How many it makes.
        rate: Option<Movement>,
        /// Whether it makes any.
        runs: Option<Movement>,
        /// What only the second type has.
        targets: Option<Targets>,
    },
    /// `NiPSysModifierActiveCtlr`: whether a modifier does anything.
    Active {
        /// The name of the modifier.
        modifier: String,
        /// Whether it does.
        movement: Option<Movement>,
    },
    /// A number of a modifier (claim C36).
    Number {
        /// The name of the modifier.
        modifier: String,
        /// Which number.
        number: Driven,
        /// What it is.
        movement: Option<Movement>,
    },
}

/// Many places for one emitter (claim C35).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Targets {
    /// The most of them.
    pub most: u16,
    /// The number of the object with the list of the systems.
    pub master: Option<usize>,
}

/// A number of a modifier that a controller changes (claim C36).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Driven {
    /// [`Emitter::speed`](super::Emitter::speed).
    Speed,
    /// [`Emitter::declination`](super::Emitter::declination).
    Declination,
    /// [`Emitter::declination_variation`](super::Emitter::declination_variation).
    DeclinationVariation,
    /// [`Emitter::planar_angle`](super::Emitter::planar_angle).
    PlanarAngle,
    /// [`Emitter::planar_angle_variation`](super::Emitter::planar_angle_variation).
    PlanarAngleVariation,
    /// [`Emitter::radius`](super::Emitter::radius).
    Radius,
    /// [`Emitter::life`](super::Emitter::life).
    Life,
    /// The strength of [`ModifierKind::Gravity`](super::ModifierKind::Gravity).
    GravityStrength,
    /// The magnitude of a [`ModifierKind::Field`](super::ModifierKind::Field).
    FieldMagnitude,
    /// Its attenuation.
    FieldAttenuation,
    /// Its end.
    FieldEnd,
    /// The friction of [`Field::Air`](super::Field::Air).
    AirFriction,
    /// How much of a speed it adds.
    AirInherited,
    /// How much wider it becomes.
    AirSpread,
    /// The speed of [`ModifierKind::Rotation`](super::ModifierKind::Rotation).
    TurnSpeed,
    /// Its variation.
    TurnSpeedVariation,
    /// Its angle.
    TurnAngle,
    /// Its variation.
    TurnAngleVariation,
}

impl Driven {
    /// All.
    pub const ALL: [Self; 18] = [
        Self::Speed,
        Self::Declination,
        Self::DeclinationVariation,
        Self::PlanarAngle,
        Self::PlanarAngleVariation,
        Self::Radius,
        Self::Life,
        Self::GravityStrength,
        Self::FieldMagnitude,
        Self::FieldAttenuation,
        Self::FieldEnd,
        Self::AirFriction,
        Self::AirInherited,
        Self::AirSpread,
        Self::TurnSpeed,
        Self::TurnSpeedVariation,
        Self::TurnAngle,
        Self::TurnAngleVariation,
    ];

    const fn block(self) -> &'static str {
        match self {
            Self::Speed => "NiPSysEmitterSpeedCtlr",
            Self::Declination => "NiPSysEmitterDeclinationCtlr",
            Self::DeclinationVariation => "NiPSysEmitterDeclinationVarCtlr",
            Self::PlanarAngle => "NiPSysEmitterPlanarAngleCtlr",
            Self::PlanarAngleVariation => "NiPSysEmitterPlanarAngleVarCtlr",
            Self::Radius => "NiPSysEmitterInitialRadiusCtlr",
            Self::Life => "NiPSysEmitterLifeSpanCtlr",
            Self::GravityStrength => "NiPSysGravityStrengthCtlr",
            Self::FieldMagnitude => "NiPSysFieldMagnitudeCtlr",
            Self::FieldAttenuation => "NiPSysFieldAttenuationCtlr",
            Self::FieldEnd => "NiPSysFieldMaxDistanceCtlr",
            Self::AirFriction => "NiPSysAirFieldAirFrictionCtlr",
            Self::AirInherited => "NiPSysAirFieldInheritVelocityCtlr",
            Self::AirSpread => "NiPSysAirFieldSpreadCtlr",
            Self::TurnSpeed => "NiPSysInitialRotSpeedCtlr",
            Self::TurnSpeedVariation => "NiPSysInitialRotSpeedVarCtlr",
            Self::TurnAngle => "NiPSysInitialRotAngleCtlr",
            Self::TurnAngleVariation => "NiPSysInitialRotAngleVarCtlr",
        }
    }
}

impl Drives {
    /// The name of its block, for one who counts them.
    #[must_use]
    pub const fn block(&self) -> &'static str {
        match self {
            Self::Update => "NiPSysUpdateCtlr",
            Self::Reset => "NiPSysResetOnLoopCtlr",
            Self::Births { targets: None, .. } => "NiPSysEmitterCtlr",
            Self::Births {
                targets: Some(_), ..
            } => "BSPSysMultiTargetEmitterCtlr",
            Self::Active { .. } => "NiPSysModifierActiveCtlr",
            Self::Number { number, .. } => number.block(),
        }
    }

    /// One of this type before its fields are read. Nothing for a type that is not known.
    pub(super) fn usual(kind: &[u8]) -> Option<Self> {
        let births = |targets| Self::Births {
            modifier: String::new(),
            rate: None,
            runs: None,
            targets,
        };
        let numbers = Driven::ALL.into_iter().map(|number| Self::Number {
            modifier: String::new(),
            number,
            movement: None,
        });
        let active = Self::Active {
            modifier: String::new(),
            movement: None,
        };
        let others = [
            Self::Update,
            Self::Reset,
            births(None),
            births(Some(Targets::default())),
            active,
        ];
        let mut all = others.into_iter().chain(numbers);
        all.find(|one| one.block().as_bytes() == kind)
    }

    /// The fields behind those of every controller (claims C34 to C37).
    pub(super) fn fields(&mut self, p: &mut impl Pass) {
        match self {
            Self::Update | Self::Reset => {}
            Self::Births {
                modifier,
                rate,
                runs,
                targets,
            } => {
                p.movement(rate);
                p.text(modifier);
                p.movement(runs);
                if let Some(targets) = targets {
                    p.short(&mut targets.most);
                    p.object(&mut targets.master);
                }
            }
            Self::Active { modifier, movement }
            | Self::Number {
                modifier, movement, ..
            } => {
                p.movement(movement);
                p.text(modifier);
            }
        }
    }
}
