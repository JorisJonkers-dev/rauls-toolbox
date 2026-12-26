// SPDX-License-Identifier: GPL-3.0-only
//! Fields of a force, and what particles bump into.

use super::modifiers::NOWHERE;
use super::pass::Pass;

/// A field of a force, with the fields that only its type has (claim C26).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field {
    /// `NiPSysVortexFieldModifier`: around an axis.
    Vortex {
        /// The axis.
        direction: [f32; 3],
    },
    /// `NiPSysGravityFieldModifier`: to one side.
    Gravity {
        /// Which one.
        direction: [f32; 3],
    },
    /// `NiPSysDragFieldModifier`: it slows down.
    Drag {
        /// Whether only in one direction.
        one_way: bool,
        /// Which one.
        direction: [f32; 3],
    },
    /// `NiPSysTurbulenceFieldModifier`: to any side.
    Turbulence {
        /// How many times it changes in a second.
        frequency: f32,
    },
    /// `NiPSysAirFieldModifier`: as from a fan. The numbers are from 0 to 1.
    Air {
        /// To where it blows.
        direction: [f32; 3],
        /// How soon particles are as fast as the air.
        friction: f32,
        /// How much of the speed of its object it adds.
        inherited: f32,
        /// Whether the turn of its object counts too.
        inherits_turn: bool,
        /// Whether only the part of the speed in its direction counts.
        along_only: bool,
        /// Whether it becomes wider.
        spreads: bool,
        /// How much.
        spread: f32,
    },
    /// `NiPSysRadialFieldModifier`: to one point.
    Radial {
        /// How it gets weaker. 0 is not at all.
        rule: f32,
    },
}

/// Something that particles bump into (claim C27).
#[derive(Debug, Clone, PartialEq)]
pub struct Collider {
    /// How much of its speed a particle keeps, where 1 is all.
    pub bounce: f32,
    /// Whether new ones come from one that bumps into it.
    pub spawns: bool,
    /// Whether one that bumps into it dies.
    pub dies: bool,
    /// The modifier of this system that makes the new ones.
    pub spawner: Option<usize>,
    /// The thing whose place and turn it has.
    pub object: Option<usize>,
    /// Its form.
    pub shape: ColliderShape,
}

/// The form of a [`Collider`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColliderShape {
    /// `NiPSysPlanarCollider`: a flat piece.
    Plane {
        /// Its size along its first axis.
        width: f32,
        /// Its size along its second axis.
        height: f32,
        /// Its first axis.
        across: [f32; 3],
        /// Its second axis.
        along: [f32; 3],
    },
    /// `NiPSysSphericalCollider`: a ball.
    Ball {
        /// How wide it is, from its middle.
        radius: f32,
    },
}

impl Field {
    pub(super) const fn block(&self) -> &'static str {
        match self {
            Self::Vortex { .. } => "NiPSysVortexFieldModifier",
            Self::Gravity { .. } => "NiPSysGravityFieldModifier",
            Self::Drag { .. } => "NiPSysDragFieldModifier",
            Self::Turbulence { .. } => "NiPSysTurbulenceFieldModifier",
            Self::Air { .. } => "NiPSysAirFieldModifier",
            Self::Radial { .. } => "NiPSysRadialFieldModifier",
        }
    }

    pub(super) const fn usual() -> [Self; 6] {
        [
            Self::Vortex { direction: NOWHERE },
            Self::Gravity {
                direction: [0.0, -1.0, 0.0],
            },
            Self::Drag {
                one_way: false,
                direction: NOWHERE,
            },
            Self::Turbulence { frequency: 0.0 },
            Self::Air {
                direction: [-1.0, 0.0, 0.0],
                friction: 0.0,
                inherited: 0.0,
                inherits_turn: false,
                along_only: false,
                spreads: false,
                spread: 0.0,
            },
            Self::Radial { rule: 0.0 },
        ]
    }

    pub(super) fn fields(&mut self, p: &mut impl Pass) {
        match self {
            Self::Vortex { direction } | Self::Gravity { direction } => p.numbers(direction),
            Self::Drag { one_way, direction } => {
                p.switch(one_way);
                p.numbers(direction);
            }
            Self::Turbulence { frequency } => p.number(frequency),
            Self::Air {
                direction,
                friction,
                inherited,
                inherits_turn,
                along_only,
                spreads,
                spread,
            } => {
                p.numbers(direction);
                p.number(friction);
                p.number(inherited);
                p.switch(inherits_turn);
                p.switch(along_only);
                p.switch(spreads);
                p.number(spread);
            }
            Self::Radial { rule } => p.number(rule),
        }
    }
}

impl Collider {
    /// What is usual for one of this type.
    pub(super) fn usual(kind: &[u8]) -> Option<Self> {
        let plane = ColliderShape::Plane {
            width: 0.0,
            height: 0.0,
            across: NOWHERE,
            along: NOWHERE,
        };
        let shapes = [plane, ColliderShape::Ball { radius: 0.0 }];
        let mut shapes = shapes.into_iter();
        let shape = shapes.find(|shape| shape.block().as_bytes() == kind)?;
        Some(Self {
            bounce: 1.0,
            spawns: false,
            dies: false,
            spawner: None,
            object: None,
            shape,
        })
    }

    /// The fields before the links to its modifier and to the next one.
    pub(super) fn before(&mut self, p: &mut impl Pass) {
        p.number(&mut self.bounce);
        p.switch(&mut self.spawns);
        p.switch(&mut self.dies);
        p.modifier(&mut self.spawner, true);
    }

    /// The fields behind them.
    pub(super) fn behind(&mut self, p: &mut impl Pass) {
        p.object(&mut self.object);
        match &mut self.shape {
            ColliderShape::Plane {
                width,
                height,
                across,
                along,
            } => {
                p.number(width);
                p.number(height);
                p.numbers(across);
                p.numbers(along);
            }
            ColliderShape::Ball { radius } => p.number(radius),
        }
    }
}

impl ColliderShape {
    pub(super) const fn block(&self) -> &'static str {
        match self {
            Self::Plane { .. } => "NiPSysPlanarCollider",
            Self::Ball { .. } => "NiPSysSphericalCollider",
        }
    }
}
