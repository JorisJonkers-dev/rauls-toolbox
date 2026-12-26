// SPDX-License-Identifier: GPL-3.0-only
//! What a system does to its particles, one modifier after the other.

use super::emitters::{Emitter, EmitterShape};
use super::forces::{Collider, Field};
use super::pass::Pass;
use crate::motion::Curve;

/// One modifier of a system (claim C10).
#[derive(Debug, Clone, PartialEq)]
pub struct Modifier {
    /// Its name, by which a controller finds it. It can be empty.
    pub name: String,
    /// Its place in the order in which the modifiers of a system are applied (claim C11).
    pub order: u32,
    /// Whether it does anything.
    pub active: bool,
    /// What it does.
    pub kind: ModifierKind,
}

/// What a modifier does, with the fields that only its type has. A variation is how far a value may be from the number
/// before it. Three numbers are a direction in the space of the object beside them.
#[derive(Debug, Clone, PartialEq)]
pub enum ModifierKind {
    /// It makes particles.
    Emitter(Emitter),
    /// `NiPSysAgeDeathModifier`: it lets particles grow old and die (claim C12).
    AgeAndDeath {
        /// Whether new ones come from one that dies.
        spawns: bool,
        /// The modifier of this system that makes them.
        spawner: Option<usize>,
    },
    /// `NiPSysSpawnModifier`: it makes new particles from old ones, when another modifier asks for it (claim C13).
    Spawn(Spawn),
    /// `NiPSysBombModifier`: it pushes particles away (claim C14).
    Bomb {
        /// From where.
        object: Option<usize>,
        /// To where.
        axis: [f32; 3],
        /// How it gets weaker with the distance.
        decay: f32,
        /// How strong it is.
        speed: f32,
        /// By which rule it gets weaker, by [`Decay::ALL`].
        rule: u32,
        /// Which form it has, by [`Symmetry::ALL`].
        symmetry: u32,
    },
    /// `NiPSysDragModifier`: it slows particles down (claim C15).
    Drag {
        /// Around what.
        object: Option<usize>,
        /// In which direction.
        axis: [f32; 3],
        /// By how much, where 1 is all.
        share: f32,
        /// Up to where it is whole. Nothing for no end.
        range: Option<f32>,
        /// Where it is gone. Nothing for no end.
        end: Option<f32>,
    },
    /// `NiPSysGravityModifier`: it pulls particles (claim C16).
    Gravity {
        /// From where.
        object: Option<usize>,
        /// To where.
        axis: [f32; 3],
        /// How it gets weaker with the distance.
        decay: f32,
        /// How strong it is.
        strength: f32,
        /// Which form it has, by [`Force::ALL`]. 2 has no known meaning.
        force: u32,
        /// How much chance there is in it.
        turbulence: f32,
        /// The size of that.
        turbulence_scale: f32,
        /// Whether its direction is one of the world. Files below stream 17 do not say it.
        in_world: bool,
    },
    /// `NiPSysGrowFadeModifier`: it lets particles grow at first and shrink at last (claim C17).
    GrowAndFade {
        /// How long they grow, in seconds.
        grow: f32,
        /// Which generation does.
        grow_generation: u16,
        /// How long they shrink, in seconds.
        fade: f32,
        /// Which generation does.
        fade_generation: u16,
        /// What their size is multiplied with. Files below stream 34 do not say it, and then it is 1.
        scale: f32,
    },
    /// `NiPSysRotationModifier`: it turns particles (claim C18).
    Rotation {
        /// How fast, in radians for each second.
        speed: f32,
        /// Its variation.
        speed_variation: f32,
        /// How far one is turned at first, in radians.
        angle: f32,
        /// Its variation.
        angle_variation: f32,
        /// Whether some turn the other way.
        either_way: bool,
        /// Whether each has an axis of its own.
        any_axis: bool,
        /// The axis of all, when they have not.
        axis: [f32; 3],
    },
    /// `NiPSysColorModifier`: it changes the colour with the age (claim C19).
    Colour {
        /// The colour in the life of a particle.
        curve: Option<Curve<4>>,
    },
    /// `BSPSysSimpleColorModifier`: the same with three colours (claim C20). The times are parts of a life, from 0 to 1.
    SimpleColour {
        /// Until when a particle appears.
        fade_in: f32,
        /// From when on it vanishes.
        fade_out: f32,
        /// Where the first colour ends.
        first_end: f32,
        /// Where it begins to.
        first_start: f32,
        /// Where the second colour ends.
        second_end: f32,
        /// Where it begins to.
        second_start: f32,
        /// The colours, each red, green, blue and alpha.
        colours: [[f32; 4]; 3],
    },
    /// `BSPSysSubTexModifier`: it shows one picture of the texture after the other (claim C21).
    Frames(Frames),
    /// `NiPSysPositionModifier`: it moves particles by their speed (claim C22).
    Position,
    /// `NiPSysBoundUpdateModifier`: it works out what space the system takes (claim C22).
    BoundUpdate {
        /// How many particles there are for each one that is looked at.
        skip: u16,
    },
    /// `NiPSysMeshUpdateModifier`: its particles are models (claim C23).
    MeshUpdate {
        /// The models.
        models: Vec<usize>,
    },
    /// `BSPSysHavokUpdateModifier`: the same with solid ones (claim C23).
    SolidUpdate {
        /// The models.
        models: Vec<usize>,
        /// Another modifier of this system.
        modifier: Option<usize>,
    },
    /// `BSPSysInheritVelocityModifier`: particles take over the speed of something (claim C24).
    InheritSpeed {
        /// Of what.
        object: Option<usize>,
        /// How many of a hundred do.
        chance: f32,
        /// How much of it.
        share: f32,
        /// Its variation.
        variation: f32,
    },
    /// `BSParentVelocityModifier`: the same from the node above the system (claim C24).
    ParentSpeed {
        /// How much of it gets lost, or is taken over.
        damping: f32,
    },
    /// `BSWindModifier`: the wind of the weather moves particles (claim C25).
    Wind {
        /// How much.
        strength: f32,
    },
    /// `BSPSysRecycleBoundModifier`: a box that particles do not leave (claim C25).
    Recycle {
        /// Its middle.
        offset: [f32; 3],
        /// Its size.
        extent: [f32; 3],
        /// Around what.
        object: Option<usize>,
    },
    /// `BSPSysLODModifier`: fewer and other particles far away (claim C25).
    Distance {
        /// Where it begins.
        begin: f32,
        /// Where it ends.
        end: f32,
        /// How many of the particles are born there, where 1 is all.
        end_births: f32,
        /// How large they are there.
        end_size: f32,
    },
    /// `BSPSysScaleModifier`: the size of a particle in its life (claim C25).
    Scale {
        /// The sizes.
        scales: Vec<f32>,
    },
    /// `BSPSysStripUpdateModifier`: it moves strips (claim C25).
    StripUpdate {
        /// The time of one step, in seconds.
        step: f32,
    },
    /// `NiPSysColliderManager`: things that particles bump into (claim C27).
    Colliders {
        /// The things, in the order of their chain.
        colliders: Vec<Collider>,
    },
    /// A field of a force (claim C26).
    Field {
        /// Around what.
        object: Option<usize>,
        /// How strong it is.
        magnitude: f32,
        /// How it gets weaker with the distance.
        attenuation: f32,
        /// Whether it ends somewhere.
        ends: bool,
        /// Where. Nothing for a number without an end.
        end: Option<f32>,
        /// Which force.
        field: Field,
    },
}

/// How new particles come from an old one (claim C13).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spawn {
    /// How many times this can go on. A particle whose generation is as high or higher has no children.
    pub generations: u16,
    /// How likely it is for each particle, where 1 is always.
    pub share: f32,
    /// The fewest new ones for an old one.
    pub least: u16,
    /// The most new ones for an old one.
    pub most: u16,
    /// How far the speed of a new one is from that of the old one.
    pub speed_variation: f32,
    /// How far its way is from that of the old one.
    pub direction_variation: f32,
    /// How long it lives, in seconds.
    pub life: f32,
    /// Its variation.
    pub life_variation: f32,
}

/// Which pictures a particle shows one after the other (claim C21). The pictures are those of
/// [`Data::frames`](super::Data::frames).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frames {
    /// The first one.
    pub start: f32,
    /// Its variation.
    pub start_variation: f32,
    /// The last one.
    pub end: f32,
    /// Where it begins again after the last one.
    pub loop_start: f32,
    /// Its variation.
    pub loop_start_variation: f32,
    /// How many there are, in a time that no source names.
    pub count: f32,
    /// Its variation.
    pub count_variation: f32,
}

/// How a bomb gets weaker, by its number (claim C14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decay {
    /// It does not.
    None,
    /// Evenly.
    Linear,
    /// By a power.
    Exponential,
}

/// The form of a bomb, by its number (claim C14).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Symmetry {
    /// From a point.
    Ball,
    /// From a line.
    Cylinder,
    /// From a plane.
    Plane,
}

/// The form of a pull, by its number (claim C16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Force {
    /// The same everywhere, along the axis.
    Plane,
    /// To a point.
    Ball,
}

impl Decay {
    /// All, by their numbers.
    pub const ALL: [Self; 3] = [Self::None, Self::Linear, Self::Exponential];
}

impl Symmetry {
    /// All, by their numbers.
    pub const ALL: [Self; 3] = [Self::Ball, Self::Cylinder, Self::Plane];
}

impl Force {
    /// All with a meaning, by their numbers.
    pub const ALL: [Self; 2] = [Self::Plane, Self::Ball];
}

/// How many numbers the description has for the form of a pull, the last without a meaning.
const FORCES: usize = 3;

const X: [f32; 3] = [1.0, 0.0, 0.0];
pub(super) const NOWHERE: [f32; 3] = [0.0; 3];

impl Spawn {
    pub(super) const BLOCK: &'static str = "NiPSysSpawnModifier";

    fn fields(&mut self, p: &mut impl Pass) {
        p.short(&mut self.generations);
        p.number(&mut self.share);
        p.short(&mut self.least);
        p.short(&mut self.most);
        p.number(&mut self.speed_variation);
        p.number(&mut self.direction_variation);
        p.number(&mut self.life);
        p.number(&mut self.life_variation);
    }
}

impl Default for Spawn {
    fn default() -> Self {
        Self {
            generations: 0,
            share: 1.0,
            least: 1,
            most: 1,
            speed_variation: 0.0,
            direction_variation: 0.0,
            life: 0.0,
            life_variation: 0.0,
        }
    }
}

impl Frames {
    fn fields(&mut self, p: &mut impl Pass) {
        p.number(&mut self.start);
        p.number(&mut self.start_variation);
        p.number(&mut self.end);
        p.number(&mut self.loop_start);
        p.number(&mut self.loop_start_variation);
        p.number(&mut self.count);
        p.number(&mut self.count_variation);
    }
}

impl Default for Frames {
    fn default() -> Self {
        Self {
            start: 0.0,
            start_variation: 64.0,
            end: 63.0,
            loop_start: 0.0,
            loop_start_variation: 0.0,
            count: 30.0,
            count_variation: 0.0,
        }
    }
}

impl Modifier {
    pub(super) const fn new(kind: ModifierKind) -> Self {
        Self {
            name: String::new(),
            // That of most types.
            order: 3000,
            active: true,
            kind,
        }
    }
}

impl ModifierKind {
    /// The name of its block, for one who counts them.
    #[must_use]
    pub const fn block(&self) -> &'static str {
        match self {
            Self::Emitter(emitter) => emitter.shape.block(),
            Self::AgeAndDeath { .. } => "NiPSysAgeDeathModifier",
            Self::Spawn(_) => Spawn::BLOCK,
            Self::Bomb { .. } => "NiPSysBombModifier",
            Self::Drag { .. } => "NiPSysDragModifier",
            Self::Gravity { .. } => "NiPSysGravityModifier",
            Self::GrowAndFade { .. } => "NiPSysGrowFadeModifier",
            Self::Rotation { .. } => "NiPSysRotationModifier",
            Self::Colour { .. } => "NiPSysColorModifier",
            Self::SimpleColour { .. } => "BSPSysSimpleColorModifier",
            Self::Frames(_) => "BSPSysSubTexModifier",
            Self::Position => "NiPSysPositionModifier",
            Self::BoundUpdate { .. } => "NiPSysBoundUpdateModifier",
            Self::MeshUpdate { .. } => "NiPSysMeshUpdateModifier",
            Self::SolidUpdate { .. } => "BSPSysHavokUpdateModifier",
            Self::InheritSpeed { .. } => "BSPSysInheritVelocityModifier",
            Self::ParentSpeed { .. } => "BSParentVelocityModifier",
            Self::Wind { .. } => "BSWindModifier",
            Self::Recycle { .. } => "BSPSysRecycleBoundModifier",
            Self::Distance { .. } => "BSPSysLODModifier",
            Self::Scale { .. } => "BSPSysScaleModifier",
            Self::StripUpdate { .. } => "BSPSysStripUpdateModifier",
            Self::Colliders { .. } => "NiPSysColliderManager",
            Self::Field { field, .. } => field.block(),
        }
    }

    /// What is usual for one of this type. Nothing for a type that is not known.
    pub(super) fn usual(kind: &[u8]) -> Option<Self> {
        let emitters = EmitterShape::usual().into_iter().map(Emitter::new);
        let fields = Field::usual().into_iter().map(|field| Self::Field {
            object: None,
            magnitude: 0.0,
            attenuation: 0.0,
            ends: false,
            end: Some(0.0),
            field,
        });
        emitters
            .map(Self::Emitter)
            .chain(Self::plain())
            .chain(fields)
            .find(|one| one.block().as_bytes() == kind)
    }

    /// All but the emitters and the fields, as they usually are.
    fn plain() -> [Self; 22] {
        [
            Self::AgeAndDeath {
                spawns: false,
                spawner: None,
            },
            Self::Spawn(Spawn::default()),
            Self::Bomb {
                object: None,
                axis: NOWHERE,
                decay: 0.0,
                speed: 0.0,
                rule: 0,
                symmetry: 0,
            },
            Self::Drag {
                object: None,
                axis: X,
                share: 0.05,
                range: None,
                end: None,
            },
            Self::Gravity {
                object: None,
                axis: X,
                decay: 0.0,
                strength: 1.0,
                force: 0,
                turbulence: 0.0,
                turbulence_scale: 1.0,
                in_world: false,
            },
            Self::GrowAndFade {
                grow: 0.0,
                grow_generation: 0,
                fade: 0.0,
                fade_generation: 0,
                scale: 1.0,
            },
            Self::Rotation {
                speed: 0.0,
                speed_variation: 0.0,
                angle: 0.0,
                angle_variation: 0.0,
                either_way: false,
                any_axis: true,
                axis: X,
            },
            Self::Colour { curve: None },
            Self::SimpleColour {
                fade_in: 0.1,
                fade_out: 0.9,
                first_end: 0.0,
                first_start: 0.0,
                second_end: 0.0,
                second_start: 1.0,
                colours: [[0.0; 4]; 3],
            },
            Self::Frames(Frames::default()),
            Self::Position,
            Self::BoundUpdate { skip: 0 },
            Self::MeshUpdate { models: Vec::new() },
            Self::SolidUpdate {
                models: Vec::new(),
                modifier: None,
            },
            Self::InheritSpeed {
                object: None,
                chance: 100.0,
                share: 0.5,
                variation: 0.0,
            },
            Self::ParentSpeed { damping: 0.0 },
            Self::Wind { strength: 0.25 },
            Self::Recycle {
                offset: NOWHERE,
                extent: NOWHERE,
                object: None,
            },
            Self::Distance {
                begin: 0.1,
                end: 0.7,
                end_births: 0.2,
                end_size: 1.0,
            },
            Self::Scale { scales: Vec::new() },
            Self::StripUpdate { step: 0.033_333 },
            Self::Colliders {
                colliders: Vec::new(),
            },
        ]
    }

    /// The fields behind those of every modifier (claims C12 to C30).
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each type, in the order of its fields"
    )]
    pub(super) fn fields(&mut self, p: &mut impl Pass) {
        match self {
            Self::Emitter(emitter) => emitter.fields(p),
            Self::AgeAndDeath { spawns, spawner } => {
                p.switch(spawns);
                p.modifier(spawner, true);
            }
            Self::Spawn(spawn) => spawn.fields(p),
            Self::Bomb {
                object,
                axis,
                decay,
                speed,
                rule,
                symmetry,
            } => {
                p.object(object);
                p.numbers(axis);
                p.number(decay);
                p.number(speed);
                p.choice(rule, Decay::ALL.len());
                p.choice(symmetry, Symmetry::ALL.len());
            }
            Self::Drag {
                object,
                axis,
                share,
                range,
                end,
            } => {
                p.object(object);
                p.numbers(axis);
                p.number(share);
                p.far(range);
                p.far(end);
            }
            Self::Gravity {
                object,
                axis,
                decay,
                strength,
                force,
                turbulence,
                turbulence_scale,
                in_world,
            } => {
                p.object(object);
                p.numbers(axis);
                p.number(decay);
                p.number(strength);
                p.choice(force, FORCES);
                p.number(turbulence);
                p.number(turbulence_scale);
                if p.stream() > 16 {
                    p.switch(in_world);
                }
            }
            Self::GrowAndFade {
                grow,
                grow_generation,
                fade,
                fade_generation,
                scale,
            } => {
                p.number(grow);
                p.short(grow_generation);
                p.number(fade);
                p.short(fade_generation);
                if p.stream() >= 34 {
                    p.number(scale);
                }
            }
            Self::Rotation {
                speed,
                speed_variation,
                angle,
                angle_variation,
                either_way,
                any_axis,
                axis,
            } => {
                p.number(speed);
                p.number(speed_variation);
                p.number(angle);
                p.number(angle_variation);
                p.switch(either_way);
                p.switch(any_axis);
                p.numbers(axis);
            }
            Self::Colour { curve } => p.colours(curve),
            Self::SimpleColour {
                fade_in,
                fade_out,
                first_end,
                first_start,
                second_end,
                second_start,
                colours,
            } => {
                p.number(fade_in);
                p.number(fade_out);
                p.number(first_end);
                p.number(first_start);
                p.number(second_end);
                p.number(second_start);
                p.numbers(colours.as_flattened_mut());
            }
            Self::Frames(frames) => frames.fields(p),
            Self::Position => {}
            Self::BoundUpdate { skip } => p.short(skip),
            Self::MeshUpdate { models } => p.models(models),
            Self::SolidUpdate { models, modifier } => {
                p.models(models);
                p.modifier(modifier, false);
            }
            Self::InheritSpeed {
                object,
                chance,
                share,
                variation,
            } => {
                p.object(object);
                p.number(chance);
                p.number(share);
                p.number(variation);
            }
            Self::ParentSpeed { damping } => p.number(damping),
            Self::Wind { strength } => p.number(strength),
            Self::Recycle {
                offset,
                extent,
                object,
            } => {
                p.numbers(offset);
                p.numbers(extent);
                p.object(object);
            }
            Self::Distance {
                begin,
                end,
                end_births,
                end_size,
            } => {
                p.number(begin);
                p.number(end);
                p.number(end_births);
                p.number(end_size);
            }
            Self::Scale { scales } => p.many(scales),
            Self::StripUpdate { step } => p.number(step),
            Self::Colliders { colliders } => p.colliders(colliders),
            Self::Field {
                object,
                magnitude,
                attenuation,
                ends,
                end,
                field,
            } => {
                p.object(object);
                p.number(magnitude);
                p.number(attenuation);
                p.switch(ends);
                p.far(end);
                field.fields(p);
            }
        }
    }
}
