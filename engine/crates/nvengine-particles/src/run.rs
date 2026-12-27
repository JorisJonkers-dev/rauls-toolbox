// SPDX-License-Identifier: GPL-3.0-only

//! The particles of one system that are there now.

use std::sync::Arc;

use crate::chance::{For, Key, rank};
use crate::forces::{Moment, Motion};
use crate::look::blown;
use crate::maths::{STILL, Turn, Vector, add, between, less, times};
use crate::rule::{Birth, Rule, age_of, children};

/// A particle, in the space of the model, with the axes and the units of the file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    /// Its middle.
    pub place: [f32; 3],
    /// How far its sides are from its middle.
    pub size: f32,
    /// Red, green, blue and alpha, as the file has them.
    pub colour: [f32; 4],
    /// How far it is turned about the line of sight, in radians.
    pub angle: f32,
    /// Its picture, by its number in [`Rule::pictures`].
    pub picture: u16,
    /// From its place to the end of its trail. Only strips have one.
    pub trail: [f32; 3],
}

/// The particles of a system, for whoever shows them frame after frame.
///
/// Which there are, and where, is a function of the rule, the seed, the age and the share, and not of the ages before. What was
/// there already only saves the way to it.
#[derive(Debug, Clone)]
pub struct Run {
    rule: Arc<Rule>,
    seed: u64,
    from_world: Turn,
    now: Option<Now>,
    living: Vec<Living>,
}

/// The moment up to which everybody has come.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Now {
    /// How many times the system began anew.
    times: u64,
    age: f64,
    share: f32,
}

/// A particle on its way. Its way has steps of one length from its birth on, and between two of them it is straight.
#[derive(Debug, Clone, PartialEq)]
struct Living {
    /// It with its life, its place and its speed at the step before now.
    from: Birth,
    /// The same one step later.
    to: Motion,
    /// The number of the step before now.
    step: u32,
    /// It bumped into something of which it dies, so it makes no step any more.
    ends: bool,
    /// It made new ones when it bumped into something. It does so once, so that one that lies on the ground does not go on.
    is_parent: bool,
    /// Where it is in the order in which particles go when there are too many.
    rank: f32,
}

impl Run {
    /// The particles of a system that nobody looked at yet. Two with one rule and one seed are alike.
    #[must_use]
    pub const fn new(rule: Arc<Rule>, seed: u64) -> Self {
        Self {
            rule,
            seed,
            from_world: STILL,
            now: None,
            living: Vec::new(),
        }
    }

    /// The same for a model that is turned in the world: the rows of the turn from the directions of the world to those of the
    /// model. A force that pulls down in the world does so in every model then.
    #[must_use]
    pub const fn turned(mut self, from_world: [[f32; 3]; 3]) -> Self {
        self.from_world = from_world;
        self
    }

    /// Turns the model of particles that are on their way already. They go on from where they are, so this is the one thing by
    /// which the ages before count.
    pub const fn turn(&mut self, from_world: [[f32; 3]; 3]) {
        self.from_world = from_world;
    }

    /// Goes to an age in seconds, with a share of the particles from 0 to 1. A smaller share has some of those of a larger one,
    /// each at the same place.
    pub fn go(&mut self, age: f64, share: f32) {
        let age = if age.is_finite() { age.max(0.0) } else { 0.0 };
        let rule = Arc::clone(&self.rule);
        let (times, age) = rule.since(age);
        let share = share.clamp(0.0, 1.0);
        let next = Now { times, age, share };
        let begins = (age - rule.longest * 1.001 - 0.01).max(0.0);
        // Whoever was born up to there is on the way already, or did not live long enough to be seen now.
        let known = self
            .now
            .filter(|now| now.times == times && now.age <= age && now.age >= begins);
        if known.is_none() {
            self.living.clear();
        }
        let system = Key::new(self.seed).with(times);
        for (number, source) in (0_u64..).zip(&rule.sources) {
            let emitter = system.with(number);
            let offset = f64::from(emitter.share(For::Offset));
            let count = |seconds: f64| whole((source.births.until(seconds) + offset).floor());
            let last = count(age);
            let mut be_born = |numbers: std::ops::RangeInclusive<u64>, ranks: [f32; 2]| {
                for number in numbers {
                    let rank = rank(number);
                    if rank < ranks[0] || rank >= ranks[1] {
                        continue;
                    }
                    let birth = source
                        .births
                        .when(precise(number) - offset)
                        .and_then(|born| source.birth(emitter.with(number), born));
                    if let Some(birth) = birth {
                        self.living.push(Living::new(birth, rank));
                    }
                }
            };
            match known {
                None => be_born(count(begins) + 1..=last, [0.0, share]),
                Some(known) => {
                    let before = count(known.age);
                    if share > known.share {
                        be_born(count(begins) + 1..=before, [known.share, share]);
                    }
                    be_born(before + 1..=last, [0.0, share]);
                }
            }
        }
        self.living.retain(|one| one.rank < share);
        self.now = Some(next);
        self.live(&rule, age);
    }

    /// Takes everybody to this age, and lets those go that are dead by then. Their children come behind them.
    fn live(&mut self, rule: &Rule, age: f64) {
        // Those from here on have not lived yet.
        let mut done = 0;
        while done < self.living.len() {
            let mut born = Vec::new();
            for one in &mut self.living[done..] {
                one.go(rule, &self.from_world, age, &mut born);
                if one.is_alive(age) {
                    continue;
                }
                if let Some(spawn) = rule.spawn(rule.after_death) {
                    let end = one.at(one.from.looks.life, rule.step);
                    let when = one.from.looks.born + f64::from(one.from.looks.life);
                    let children = children(spawn, &end, when).into_iter();
                    born.extend(children.map(|child| Living::new(child, one.rank)));
                }
            }
            self.living.retain(|one| one.is_alive(age));
            done = self.living.len();
            self.living.append(&mut born);
        }
    }

    /// Writes the particles behind those that are there already, the oldest first. The wind is that at the system now, in units
    /// for each second and with the directions of the model.
    pub fn particles(&mut self, wind: [f32; 3], to: &mut Vec<Particle>) {
        let Some(Now { age, .. }) = self.now else {
            return;
        };
        // Children come between others, and one that came later by a larger share does too.
        self.living.sort_by(|one, other| {
            let [one, other] = [one, other].map(|living| &living.from.looks);
            one.born
                .total_cmp(&other.born)
                .then(one.key.cmp(&other.key))
        });
        let rule = &*self.rule;
        for one in &self.living {
            if one.from.looks.born > age {
                continue;
            }
            let now = one.at(age_of(one.from.looks.born, age), rule.step);
            let seen = rule.looks.at(&now.looks);
            let size = seen.size * rule.scale;
            let carried = times(wind, blown(rule.wind, now.looks.age));
            let place = rule.kept_in(add(now.place, carried));
            let trail = times(now.speed, -rule.trail.min(now.looks.age));
            let is_sound = place
                .iter()
                .chain(&trail)
                .chain(&seen.colour)
                .all(|n| n.is_finite());
            if is_sound && size.is_finite() && size > 0.0 && seen.angle.is_finite() {
                to.push(Particle {
                    place,
                    size,
                    colour: seen.colour,
                    angle: seen.angle,
                    picture: seen.picture,
                    trail,
                });
            }
        }
    }
}

/// A number of particles from 0 up as a whole one.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a number that is too large becomes the largest one"
)]
const fn whole(number: f64) -> u64 {
    number as u64
}

#[allow(
    clippy::cast_precision_loss,
    reason = "no system has so many particles that this counts"
)]
const fn precise(number: u64) -> f64 {
    number as f64
}

impl Living {
    const fn new(birth: Birth, rank: f32) -> Self {
        let to = Motion {
            place: birth.place,
            speed: birth.speed,
        };
        // Before its first step both are the same, and `go` makes it.
        Self {
            from: birth,
            to,
            step: u32::MAX,
            ends: false,
            is_parent: false,
            rank,
        }
    }

    /// Takes every step up to the one behind this age of the system.
    fn go(&mut self, rule: &Rule, from_world: &Turn, age: f64, born: &mut Vec<Self>) {
        loop {
            let looks = self.from.looks;
            // The first step is always made, also for one that is born later than now.
            let is_new = self.step == u32::MAX;
            let done = if is_new { 0 } else { self.step + 1 };
            let until = age_of(looks.born, age).min(looks.life);
            if !is_new && (self.ends || f64::from(until) <= f64::from(done) * f64::from(rule.step))
            {
                return;
            }
            if !is_new {
                (self.from.place, self.from.speed) = (self.to.place, self.to.speed);
            }
            self.step = done;
            let seconds = looks.born + f64::from(done) * f64::from(rule.step);
            let moment = Moment {
                key: looks.key,
                number: done,
                seconds,
                step: rule.step,
                from_world,
            };
            for act in &rule.acts {
                let Some(bump) = act.act(&mut self.to, &moment) else {
                    continue;
                };
                let when = seconds + f64::from(rule.step);
                if let Some(spawn) = rule.spawn(bump.spawner).filter(|_| !self.is_parent) {
                    self.is_parent = true;
                    let here = Birth {
                        place: self.to.place,
                        speed: self.to.speed,
                        ..self.from
                    };
                    let children = children(spawn, &here, when);
                    born.extend(
                        children
                            .into_iter()
                            .map(|child| Self::new(child, self.rank)),
                    );
                }
                if bump.dies {
                    self.ends = true;
                    let lived = age_of(looks.born, when);
                    self.from.looks.life = lived.min(looks.life);
                }
            }
        }
    }

    fn is_alive(&self, age: f64) -> bool {
        self.from.looks.born + f64::from(self.from.looks.life) > age
    }

    /// It at an age between its last two steps.
    fn at(&self, age: f32, step: f32) -> Birth {
        #[allow(clippy::cast_precision_loss, reason = "a life has few steps")]
        let part = (age / step - self.step as f32).clamp(0.0, 1.0);
        let mut now = self.from;
        now.looks.age = age;
        now.place = between(self.from.place, self.to.place, part);
        now.speed = between(self.from.speed, self.to.speed, part);
        now
    }
}

impl Rule {
    /// The place in the box that particles do not leave: whoever goes out on one side comes in on the other. Claim C25 of
    /// `specs/nif/particles.md` names the box, and that this is what it does is a `[hypothesis]`.
    fn kept_in(&self, place: Vector) -> Vector {
        let Some([from, size]) = self.stays_in else {
            return place;
        };
        let inside = less(place, from);
        std::array::from_fn(|axis| {
            if size[axis] > 0.0 {
                from[axis] + inside[axis].rem_euclid(size[axis])
            } else {
                place[axis]
            }
        })
    }
}
