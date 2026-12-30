// SPDX-License-Identifier: GPL-3.0-only

//! The particles of one system in the world, and as the numbers that the shader reads.

use std::sync::Arc;

use bevy::math::{Mat3, Quat, Vec3};
use nvengine_particles::{Particle, Rule, Run, bounds};
use nvengine_render::place::{EmitterState, WindState};
use nvengine_world::axes::{direction_to_bevy, to_bevy, to_plugin};

/// How many bytes a particle has in the buffer.
pub const BYTES: usize = 64;

/// The speed of the strongest wind in metres for each second. `[hypothesis]`: a record states the wind from 0 to 1 and no page
/// says how fast 1 is.
const STRONGEST_WIND: f32 = 12.0;

/// What was there before anybody looked has burned for so long already.
const BURNED: f64 = 120.0;

/// The particles of one system of one emitter.
#[derive(Debug)]
pub struct Batch {
    rule: Arc<Rule>,
    run: Run,
    /// Whether they are mixed with what is behind them, so that the farthest one has to come first.
    is_sorted: bool,
    found: Vec<Particle>,
    /// How far each is from the camera, with its number.
    order: Vec<(f32, u32)>,
    /// The particles as the shader reads them.
    pub bytes: Vec<u8>,
    /// The middle of the box around them, and half of its size.
    pub around: Option<[Vec3; 2]>,
}

/// What a batch has to know of a frame.
#[derive(Debug, Clone, Copy)]
pub struct Now {
    /// The time of the place, in seconds.
    pub seconds: f64,
    pub camera: Vec3,
    pub wind: Option<WindState>,
}

impl Batch {
    pub fn new(rule: &Arc<Rule>, state: &EmitterState, is_sorted: bool) -> Self {
        Self {
            rule: Arc::clone(rule),
            run: Run::new(Arc::clone(rule), state.seed).turned(from_world(state.rotation)),
            is_sorted,
            found: Vec::new(),
            order: Vec::new(),
            bytes: Vec::new(),
            around: None,
        }
    }

    /// How far one can reach from its middle at most, in metres.
    pub fn largest(&self, state: &EmitterState) -> f32 {
        self.rule.largest() * metre(state)
    }

    /// Its model was moved or turned. What is on its way goes along, and what pulls it down in the world does so from now on.
    pub fn follow(&mut self, before: &EmitterState, now: &EmitterState) {
        if now.rotation != before.rotation {
            self.run.turn(from_world(now.rotation));
        }
        if let Some([middle, _]) = &mut self.around {
            *middle += now.place - before.place;
        }
    }

    /// How many particles there are.
    pub const fn count(&self) -> usize {
        self.bytes.len() / BYTES
    }

    /// Goes to this moment with a share of the particles, and writes them down.
    pub fn go(&mut self, state: &EmitterState, share: f32, now: Now) {
        self.found.clear();
        self.bytes.clear();
        self.around = None;
        let burned = if state.born.is_zero() { BURNED } else { 0.0 };
        let age = now.seconds - state.born.as_secs_f64() + burned;
        if !self.rule.is_shown(age) || state.size <= 0.0 {
            return;
        }
        self.run.go(age, share);
        let back = state.rotation.inverse();
        let wind = now.wind.map_or(Vec3::ZERO, |wind| {
            let strength = wind.strength * STRONGEST_WIND;
            Vec3::new(wind.direction.x, 0.0, wind.direction.y) * strength
        });
        self.run
            .particles(to_plugin(back * wind / state.size), &mut self.found);
        let Some(corners) = bounds(&self.found) else {
            return;
        };
        self.around = Some(around(corners, state));
        let place =
            |one: &Particle| state.place + state.rotation * (to_bevy(one.place) * state.size);
        self.order.clear();
        let numbers = (0_u32..).zip(&self.found);
        if self.is_sorted {
            let away = |one: &Particle| place(one).distance_squared(now.camera);
            self.order
                .extend(numbers.map(|(number, one)| (away(one), number)));
            self.order
                .sort_unstable_by(|one, other| other.0.total_cmp(&one.0).then(one.1.cmp(&other.1)));
        } else {
            self.order.extend(numbers.map(|(number, _)| (0.0, number)));
        }
        let pictures = self.rule.pictures();
        let metre = metre(state);
        self.bytes.reserve(self.found.len() * BYTES);
        for (_, number) in &self.order {
            let one = &self.found[*number as usize];
            let whole = [0.0, 0.0, 1.0, 1.0];
            let picture = pictures.get(usize::from(one.picture)).unwrap_or(&whole);
            let trail = state.rotation * (to_bevy(one.trail) * state.size);
            let numbers = [
                place(one).extend(one.size * metre).to_array(),
                one.colour,
                *picture,
                trail.extend(one.angle).to_array(),
            ];
            let mut bytes = [0; BYTES];
            let (four, _) = bytes.as_chunks_mut::<4>();
            for (four, number) in four.iter_mut().zip(numbers.as_flattened()) {
                *four = number.to_le_bytes();
            }
            self.bytes.extend_from_slice(&bytes);
        }
    }
}

/// How many metres of the scene a unit of the file is.
fn metre(state: &EmitterState) -> f32 {
    to_bevy([1.0, 0.0, 0.0]).x * state.size
}

/// The directions of the world in those of a model that is turned so, with the axes of the file on both sides. Each row is an axis
/// of the model.
fn from_world(rotation: Quat) -> [[f32; 3]; 3] {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    axes.map(|axis| {
        let there = rotation * direction_to_bevy(axis);
        axes.map(|along| there.dot(direction_to_bevy(along)))
    })
}

/// The box around a box of the file, once it is in the world.
fn around(corners: [[f32; 3]; 2], state: &EmitterState) -> [Vec3; 2] {
    let [from, to] = corners.map(to_bevy);
    let middle = state.place + state.rotation * (from.midpoint(to) * state.size);
    let half = (to - from).abs() * 0.5 * state.size;
    let turn = Mat3::from_quat(Quat::normalize(state.rotation));
    let half = turn.x_axis.abs() * half.x + turn.y_axis.abs() * half.y + turn.z_axis.abs() * half.z;
    [middle, half]
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::math::Vec2;

    use super::*;
    use crate::effects::{camp_fire, flames, smoke};

    fn fire(rotation: Quat) -> EmitterState {
        EmitterState {
            model: "meshes\\made\\camp fire.nif".into(),
            place: Vec3::new(10.0, 2.0, -5.0),
            rotation,
            size: 2.0,
            seed: 7,
            born: Duration::ZERO,
            limit: None,
            share: 1.0,
        }
    }

    const NOW: Now = Now {
        seconds: 3.0,
        camera: Vec3::ZERO,
        wind: None,
    };

    fn batch(number: usize, state: &EmitterState, now: Now) -> Batch {
        let rule = Arc::new(Rule::of(&camp_fire(), number).unwrap());
        let mut batch = Batch::new(&rule, state, number == 1);
        batch.go(state, 1.0, now);
        batch
    }

    /// The first three numbers of each particle, which are its place.
    fn places(batch: &Batch) -> Vec<Vec3> {
        let all = batch.bytes.as_chunks::<BYTES>().0.iter();
        let number = |bytes: &[u8]| f32::from_le_bytes(bytes.try_into().unwrap());
        let place =
            |one: &[u8; BYTES]| Vec3::from_array([0, 4, 8].map(|at| number(&one[at..at + 4])));
        all.map(place).collect()
    }

    #[test]
    fn a_fire_stands_over_its_place_and_the_box_has_all_of_it() {
        let state = fire(Quat::from_rotation_y(1.0));
        for number in 0..3 {
            let batch = batch(number, &state, NOW);
            let places = places(&batch);
            assert_eq!(places.len(), batch.count());
            let [middle, half] = batch.around.unwrap();
            for place in &places {
                assert!((*place - middle).abs().cmple(half).all(), "{place}");
            }
            let mean =
                places.iter().sum::<Vec3>() / f32::from(u16::try_from(places.len()).unwrap());
            assert!(mean.y > state.place.y, "{mean}");
            assert!((mean - state.place).with_y(0.0).length() < 2.0, "{mean}");
            // Behind the place of each one is its size, in metres too.
            let sizes = batch.bytes.as_chunks::<BYTES>().0.iter().map(|one| {
                let size = one[12..16].try_into().unwrap();
                f32::from_le_bytes(size)
            });
            let largest = sizes.fold(0.0, f32::max);
            assert!(largest > 0.0 && batch.largest(&state) >= largest * 0.999);
        }
    }

    #[test]
    fn the_farthest_puff_of_smoke_comes_first() {
        let smoke = batch(1, &fire(Quat::IDENTITY), NOW);
        let away: Vec<f32> = places(&smoke).iter().map(|one| one.length()).collect();
        assert!(away.len() > 20 && away.is_sorted_by(|one, other| one >= other));
    }

    #[test]
    fn a_fire_that_was_there_burns_already_and_a_new_one_begins() {
        let old = fire(Quat::IDENTITY);
        let new = EmitterState {
            born: Duration::from_secs(3),
            ..old.clone()
        };
        assert!(batch(1, &old, NOW).count() > 30);
        assert_eq!(batch(1, &new, NOW).count(), 0);
        let later = Now {
            seconds: 4.0,
            ..NOW
        };
        assert!((1..15).contains(&batch(1, &new, later).count()));
    }

    #[test]
    fn the_wind_of_the_world_blows_through_a_model_that_is_turned() {
        let mean = |rotation, wind| {
            let batch = batch(1, &fire(rotation), Now { wind, ..NOW });
            batch.around.unwrap()[0]
        };
        let south = Some(WindState {
            direction: Vec2::Y,
            strength: 0.5,
        });
        for turn in [0.0, 1.0, 2.5] {
            let turn = Quat::from_rotation_y(turn);
            let way = mean(turn, south) - mean(turn, None);
            assert!(way.z > 1.0 && way.x.abs() < way.z * 0.35, "{way}");
        }
    }

    /// Down is down in the world, also in a model that lies on its side.
    #[test]
    fn what_rises_in_the_world_rises_in_every_model() {
        let file = crate::effects::file(&[(flames(10.0), 0.0), (smoke(5.0, 10.0, 10.0), 0.0)]);
        let rule = Arc::new(Rule::of(&file, 0).unwrap());
        let on_its_side = fire(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2));
        let mut batch = Batch::new(&rule, &on_its_side, false);
        batch.go(&on_its_side, 1.0, NOW);
        let [middle, _] = batch.around.unwrap();
        // The model points to the viewer, and the warm air goes up.
        assert!(middle.z > on_its_side.place.z + 0.2, "{middle}");
        assert!(middle.y > on_its_side.place.y + 0.1, "{middle}");
    }
}
