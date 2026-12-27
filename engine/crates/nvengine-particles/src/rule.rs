// SPDX-License-Identifier: GPL-3.0-only

//! A system of particles, made ready from what its file says.

use nvdata_nif::model::Transform;
use nvdata_nif::particles::{
    DataKind, Driven, Drives, Emitter, Modifier, ModifierKind, Particles, Spawn, System, SystemKind,
};

use crate::births::Births;
use crate::chance::{For, Key};
use crate::clock::{Number, Switched, round, runs};
use crate::forces::{Acting, TICK};
use crate::look::{Aged, Looks, pictures};
use crate::maths::{Vector, add, direction, length, narrow, times};
use crate::shape::Shape;

/// One system of a file.
///
/// Everything in it is in the space of the model, with the axes and the units of the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub(crate) sources: Vec<Source>,
    pub(crate) acts: Vec<Acting>,
    pub(crate) looks: Looks,
    spawns: Vec<Option<Spawn>>,
    /// The modifier that makes new ones from one that dies.
    pub(crate) after_death: Option<usize>,
    /// How long a step is, in seconds.
    pub(crate) step: f32,
    /// How long a particle can live, together with all that come from it.
    pub(crate) longest: f64,
    /// After how many seconds the system begins anew.
    pub(crate) again: Option<f64>,
    /// How much of the wind its particles take.
    pub(crate) wind: f32,
    /// The box that particles do not leave: its smallest corner and its size.
    pub(crate) stays_in: Option<[Vector; 2]>,
    /// How many times its speed a strip is long, in seconds.
    pub(crate) trail: f32,
    /// How many times larger its particles are than their file says.
    pub(crate) scale: f32,
    /// The system and all that is above it.
    shown: Vec<Switched>,
    pictures: Vec<[f32; 4]>,
    kind: SystemKind,
    most: u32,
    largest: f32,
}

/// An emitter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Source {
    pub births: Births,
    is_on: Switched,
    shape: Shape,
    speed: [Number; 2],
    declination: [Number; 2],
    planar: [Number; 2],
    radius: [Number; 2],
    life: [Number; 2],
    colour: [f32; 4],
}

/// A particle at its birth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Birth {
    pub looks: Aged,
    pub place: Vector,
    pub speed: Vector,
}

/// A particle lives for so many steps at most. One that lives longer than that many [`TICK`]s gets longer steps.
const MOST_STEPS: f32 = 1024.0;
/// How many generations come from one particle at most, and how many children from one.
const GENERATIONS: u16 = 4;
const CHILDREN: u16 = 32;
/// A system whose file has no data for its particles has so many.
const WITHOUT_DATA: u16 = 256;

/// The place of each object of a file in the space of its model, in the order of [`Particles::objects`].
#[must_use]
pub fn places(particles: &Particles) -> Vec<Transform> {
    let mut places: Vec<Transform> = Vec::new();
    for object in &particles.objects {
        // What is above comes first.
        let above = object.parent.and_then(|parent| places.get(parent));
        let place = above.map_or(object.transform, |above| above.after(&object.transform));
        places.push(place);
    }
    places
}

impl Rule {
    /// A system of a file, by its number in [`Particles::systems`]. Nothing when there is none with that number.
    #[must_use]
    pub fn of(particles: &Particles, number: usize) -> Option<Self> {
        let system = particles.systems.get(number)?;
        let places = places(particles);
        let place = places.get(system.object)?;
        // Claim C11: from the lowest number to the highest, and those with the same one in the order of the list.
        let listed = system.modifiers.iter().take(system.listed);
        let mut modifiers: Vec<&Modifier> = listed.collect();
        modifiers.sort_by_key(|modifier| modifier.order);

        let mut sources: Vec<Source> = Vec::new();
        let mut looks = Looks::of(system);
        let (mut after_death, mut wind, mut stays_in) = (None, 0.0, None);
        for modifier in &modifiers {
            match &modifier.kind {
                ModifierKind::Emitter(emitter) => {
                    sources.push(Source::of(modifier, emitter, system, particles, &places));
                }
                ModifierKind::AgeAndDeath { spawns, spawner } if modifier.active => {
                    after_death = spawner.filter(|_| *spawns);
                }
                ModifierKind::Wind { strength } if modifier.active => wind += strength,
                ModifierKind::Recycle {
                    offset,
                    extent,
                    object,
                } if modifier.active => {
                    let from = places[object.unwrap_or(system.object)].point(*offset);
                    let size = extent.map(f32::abs);
                    stays_in = Some([add(from, times(size, -0.5)), size]);
                }
                _ => looks.add(modifier, system),
            }
        }
        let first = sources.iter().map(Source::longest_life);
        let first = first.fold(0.0, f32::max);
        let most = system.data.as_ref().map_or(WITHOUT_DATA, |data| data.most);
        let spawns = spawns(system, u32::from(most));
        let family = family(&spawns, first);
        let step = TICK.max(family.life / MOST_STEPS);
        let acts = modifiers.iter();
        let acts = acts.filter_map(|modifier| Acting::of(modifier, system, &places, step));

        // What the most particles do when the births ask for more is an open question of `specs/nif/particles.md`. Here
        // fewer are born, evenly, so that there are never more.
        let asked: f64 = sources
            .iter()
            .map(|one| one.births.most_in(f64::from(first)))
            .sum();
        let asked = asked.ceil() * family.size;
        let share = (f64::from(most) / asked).min(1.0);
        let trail = trail(system);
        let scale = place.scale.abs();
        let mut radii = sources.iter().flat_map(|one| &one.radius);
        let largest = if trail > 0.0 || radii.any(Number::is_driven) {
            f32::INFINITY
        } else {
            let radii = sources.iter().map(|one| {
                let [radius, variation] = &one.radius;
                radius.largest() + variation.largest().abs()
            });
            radii.fold(0.0, f32::max) * looks.largest() * scale
        };
        if first <= 0.0 {
            // Nobody would live.
            sources.clear();
        }
        if share < 1.0 {
            for source in &mut sources {
                source.births = source.births.clone().times(share);
            }
        }
        Some(Self {
            acts: acts.collect(),
            sources,
            looks,
            spawns,
            after_death,
            step,
            longest: family.longest,
            again: again(system),
            wind,
            stays_in,
            trail,
            scale,
            shown: shown(particles, system),
            pictures: pictures(system.data.as_ref().map_or(&[], |data| &data.frames)),
            kind: system.kind,
            most: whole(asked.min(f64::from(most))),
            largest,
        })
    }

    /// What its particles are.
    #[must_use]
    pub const fn kind(&self) -> SystemKind {
        self.kind
    }

    /// The most particles that it can have at once.
    #[must_use]
    pub const fn most(&self) -> u32 {
        self.most
    }

    /// How far a particle can reach from its middle at most, in the units of the file. There is no limit for one with a trail,
    /// because the length of that hangs on its speed, and for one whose size a controller changes.
    #[must_use]
    pub const fn largest(&self) -> f32 {
        self.largest
    }

    /// The pictures in its texture, each as its left and its upper edge, its width and its height, from 0 to 1. Without
    /// one a particle shows the whole texture.
    #[must_use]
    pub fn pictures(&self) -> &[[f32; 4]] {
        &self.pictures
    }

    /// Whether it is shown at this age. Particles are born all the same while it is not, which is an open question of
    /// `specs/nif/particles.md`.
    #[must_use]
    pub fn is_shown(&self, age: f64) -> bool {
        self.shown.iter().all(|one| one.is_on(age))
    }

    /// How new ones come from old ones by the modifier with this number.
    pub(crate) fn spawn(&self, modifier: Option<usize>) -> Option<&Spawn> {
        self.spawns.get(modifier?)?.as_ref()
    }

    /// How many times the system began anew before this age, and how old it is since then.
    pub(crate) fn since(&self, age: f64) -> (u64, f64) {
        let Some(again) = self.again else {
            return (0, age);
        };
        let times = (age / again).floor();
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "an age is not below 0"
        )]
        (times as u64, age - times * again)
    }
}

/// A number from 0 up as a whole one.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a number that is too large becomes the largest one"
)]
const fn whole(number: f64) -> u32 {
    number as u32
}

/// What makes new particles from old ones, by the number of the modifier, with as many of them as are kept.
fn spawns(system: &System, most: u32) -> Vec<Option<Spawn>> {
    let one = |modifier: &Modifier| {
        let ModifierKind::Spawn(spawn) = &modifier.kind else {
            return None;
        };
        let children = spawn.most.max(spawn.least).min(CHILDREN);
        let mut generations = 0;
        let mut all = 1;
        while generations < spawn.generations.min(GENERATIONS) {
            all *= u32::from(children);
            if all > most {
                break;
            }
            generations += 1;
        }
        let is_there = modifier.active && children > 0 && generations > 0;
        is_there.then_some(Spawn {
            generations,
            least: spawn.least.min(children),
            most: children,
            ..*spawn
        })
    };
    system.modifiers.iter().map(one).collect()
}

/// What the particles are that come from the first ones.
struct Family {
    /// How long a particle lives at most, and how long together with all that come from it.
    life: f32,
    longest: f64,
    /// How many it is at most together with them.
    size: f64,
}

/// Every particle makes new ones once when it bumps into something and once when it dies, at most.
fn family(spawns: &[Option<Spawn>], first: f32) -> Family {
    let mut generations = 0;
    let (mut life, mut children) = (first, 0.0);
    for spawn in spawns.iter().flatten() {
        let own = child_life(spawn, first);
        life = life.max(own);
        generations = generations.max(spawn.generations);
        // They live beside those of the births around them, for as long as their own life takes.
        children += f64::from(spawn.most) * f64::from((own / first.max(TICK)).max(1.0));
    }
    let (mut size, mut generation) = (1.0, 1.0);
    for _ in 0..generations {
        generation *= children;
        size += generation;
    }
    Family {
        life,
        longest: f64::from(first) + f64::from(generations) * f64::from(life),
        size,
    }
}

/// The longest life of a child. One whose modifier gives it none lives as long as the first ones.
fn child_life(spawn: &Spawn, first: f32) -> f32 {
    let life = spawn.life + spawn.life_variation.abs();
    if life > 0.0 && life.is_finite() {
        life
    } else {
        first
    }
}

/// Claim C37: the system begins anew when the time of this controller does.
fn again(system: &System) -> Option<f64> {
    let mut all = system.controllers.iter();
    let resets = all.find(|one| one.drives == Drives::Reset && runs(one.timing))?;
    round(resets.timing)
}

/// How long the strips of a system are, as the time in which a particle comes that far.
fn trail(system: &System) -> f32 {
    let Some(DataKind::Strips { points, .. }) = system.data.as_ref().map(|data| &data.kind) else {
        return 0.0;
    };
    let mut steps = system.modifiers.iter().filter_map(|one| match one.kind {
        ModifierKind::StripUpdate { step } => Some(step),
        _ => None,
    });
    f32::from(*points) * steps.next().unwrap_or(TICK)
}

/// The system and all that is above it, each with what shows and hides it.
fn shown(particles: &Particles, system: &System) -> Vec<Switched> {
    let mut all = Vec::new();
    let mut next = Some(system.object);
    while let Some(number) = next {
        let object = &particles.objects[number];
        all.push(Switched::object(object.hidden, &object.shown));
        next = object.parent.filter(|parent| *parent < number);
    }
    // What always shows says nothing.
    all.retain(|one| *one != Switched::default());
    all
}

impl Source {
    fn of(
        modifier: &Modifier,
        emitter: &Emitter,
        system: &System,
        particles: &Particles,
        places: &[Transform],
    ) -> Self {
        let name = &modifier.name;
        let driven = |number, rest| Number::of(system, name, number, rest);
        let mut controllers = system.controllers.iter();
        let births = controllers.find_map(|one| match &one.drives {
            Drives::Births {
                modifier,
                rate,
                runs: is_on,
                ..
            } if modifier == name && runs(one.timing) => {
                Some(Births::of(one.timing, rate.as_ref(), is_on.as_ref()))
            }
            _ => None,
        });
        let births = births.unwrap_or_else(Births::none);
        Self {
            births,
            is_on: Switched::modifier(system, name, modifier.active),
            shape: Shape::of(&emitter.shape, system.object, particles, places),
            speed: [
                driven(Driven::Speed, emitter.speed),
                Number::fixed(emitter.speed_variation),
            ],
            declination: [
                driven(Driven::Declination, emitter.declination),
                driven(Driven::DeclinationVariation, emitter.declination_variation),
            ],
            planar: [
                driven(Driven::PlanarAngle, emitter.planar_angle),
                driven(Driven::PlanarAngleVariation, emitter.planar_angle_variation),
            ],
            radius: [
                driven(Driven::Radius, emitter.radius),
                Number::fixed(emitter.radius_variation),
            ],
            life: [
                driven(Driven::Life, emitter.life),
                Number::fixed(emitter.life_variation),
            ],
            colour: emitter.colour,
        }
    }

    fn longest_life(&self) -> f32 {
        let [life, variation] = &self.life;
        let longest = life.largest() + variation.largest().abs();
        if longest.is_finite() {
            longest.max(0.0)
        } else {
            0.0
        }
    }

    /// The particle that is born at this age of the system. Nothing when the emitter is off then, or it would not live.
    pub fn birth(&self, key: Key, born: f64) -> Option<Birth> {
        if !self.is_on.is_on(born) {
            return None;
        }
        let spread = |[value, variation]: &[Number; 2], what| {
            key.spread(value.at(born), variation.at(born), what)
        };
        let life = spread(&self.life, For::Life);
        if life <= 0.0 || !life.is_finite() {
            return None;
        }
        let beginning = self.shape.begin(key);
        let way = beginning.way(
            spread(&self.declination, For::Declination),
            spread(&self.planar, For::PlanarAngle),
        );
        Some(Birth {
            looks: Aged {
                key,
                born,
                age: 0.0,
                life,
                generation: 0,
                radius: spread(&self.radius, For::Radius).max(0.0),
                colour: self.colour,
            },
            place: beginning.place,
            speed: times(way, spread(&self.speed, For::Speed)),
        })
    }
}

/// The children of a particle that is here at the end of its life, or bumped into something.
///
/// How far their speed and their way are from those of the old one is claim C13. That the first is a share of the speed and the
/// second the length of a step to any side is a `[hypothesis]`.
pub(crate) fn children(spawn: &Spawn, parent: &Birth, when: f64) -> Vec<Birth> {
    let key = parent.looks.key.with(when.to_bits());
    let generation = parent.looks.generation + 1;
    if generation > spawn.generations || key.share(For::Children) >= spawn.share {
        return Vec::new();
    }
    let room = f32::from(spawn.most - spawn.least.min(spawn.most)) + 1.0;
    let number = f32::from(spawn.least) + (key.share(For::Numbers) * room).floor();
    let number = whole(f64::from(number)).min(u32::from(spawn.most));
    let children = (0..number).filter_map(|number| {
        let key = key.with(u64::from(number));
        let life = key.spread(spawn.life, spawn.life_variation, For::Life);
        let has_none = spawn.life <= 0.0 && spawn.life_variation == 0.0;
        let life = if has_none { parent.looks.life } else { life };
        let speed = length(parent.speed) * key.spread(1.0, spawn.speed_variation, For::Speed);
        let ahead = direction(parent.speed).unwrap_or([0.0; 3]);
        let aside = times(
            key.any_way([For::Way, For::WayAround]),
            spawn.direction_variation,
        );
        let way = direction(add(ahead, aside)).unwrap_or(ahead);
        (life > 0.0 && life.is_finite()).then_some(Birth {
            looks: Aged {
                key,
                born: when,
                age: 0.0,
                life,
                generation,
                ..parent.looks
            },
            place: parent.place,
            speed: times(way, speed),
        })
    });
    children.collect()
}

/// The age as a number of 32 bits, never below 0.
pub(crate) fn age_of(born: f64, now: f64) -> f32 {
    narrow((now - born).max(0.0))
}
