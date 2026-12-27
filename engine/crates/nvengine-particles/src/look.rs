// SPDX-License-Identifier: GPL-3.0-only

//! How a particle looks at its age: its size, its colour, its turn and its picture.
//!
//! What a modifier has is `[documented]` in `specs/nif/particles.md`, and what it does to a particle is a `[hypothesis]` that
//! stands in one function here.

use nvdata_nif::motion::{Channel, Curve};
use nvdata_nif::particles::{Driven, Frames, Modifier, ModifierKind, System};

use crate::chance::{For, Key};
use crate::clock::{Number, Switched};

/// The modifiers of a system that change how a particle looks.
#[derive(Debug, Clone, PartialEq)]
pub struct Looks {
    changes: Vec<(Switched, Look)>,
    /// How many pictures the texture has.
    pictures: u16,
    /// With what the alpha of every particle is multiplied.
    alpha: Number,
}

#[derive(Debug, Clone, PartialEq)]
enum Look {
    /// How long a particle grows and shrinks, in seconds, each with the generation that does, and the share of its size that it has
    /// at both ends.
    GrowAndFade([(f32, u16); 2], f32),
    /// Its size along its life.
    Scale(Vec<f32>),
    Colour(Channel<4>),
    Colours(Colours),
    Turns {
        angle: [Number; 2],
        speed: [Number; 2],
        either_way: bool,
    },
    Pictures(Frames),
}

/// Three colours and when one goes over into the next, as parts of a life.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Colours {
    fade_in: f32,
    fade_out: f32,
    changes: [[f32; 2]; 2],
    each: [[f32; 4]; 3],
}

/// What is known of a particle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aged {
    pub key: Key,
    /// When it was born, as the age of its system in seconds.
    pub born: f64,
    pub age: f32,
    pub life: f32,
    pub generation: u16,
    pub radius: f32,
    pub colour: [f32; 4],
}

/// How a particle looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seen {
    pub size: f32,
    pub colour: [f32; 4],
    pub angle: f32,
    pub picture: u16,
}

impl Looks {
    /// Those of a system without modifiers.
    pub fn of(system: &System) -> Self {
        let count = system.data.as_ref().map_or(0, |data| data.frames.len());
        Self {
            changes: Vec::new(),
            pictures: u16::try_from(count).unwrap_or(u16::MAX),
            alpha: Number::alpha(system),
        }
    }

    pub fn add(&mut self, modifier: &Modifier, system: &System) {
        let driven = |number, rest| Number::of(system, &modifier.name, number, rest);
        let look = match &modifier.kind {
            ModifierKind::GrowAndFade {
                grow,
                grow_generation,
                fade,
                fade_generation,
                scale,
            } => Look::GrowAndFade(
                [(*grow, *grow_generation), (*fade, *fade_generation)],
                *scale,
            ),
            ModifierKind::Scale { scales } => Look::Scale(scales.clone()),
            ModifierKind::Colour { curve: Some(curve) } => Look::Colour(channel(curve)),
            ModifierKind::SimpleColour {
                fade_in,
                fade_out,
                first_end,
                first_start,
                second_end,
                second_start,
                colours,
            } => {
                // Which of the two numbers is the earlier one is not said, so the smaller one is.
                let in_order = |a: f32, b: f32| [a.min(b), a.max(b)];
                Look::Colours(Colours {
                    fade_in: *fade_in,
                    fade_out: *fade_out,
                    changes: [
                        in_order(*first_end, *first_start),
                        in_order(*second_end, *second_start),
                    ],
                    each: *colours,
                })
            }
            ModifierKind::Rotation {
                speed,
                speed_variation,
                angle,
                angle_variation,
                either_way,
                ..
            } => Look::Turns {
                angle: [
                    driven(Driven::TurnAngle, *angle),
                    driven(Driven::TurnAngleVariation, *angle_variation),
                ],
                speed: [
                    driven(Driven::TurnSpeed, *speed),
                    driven(Driven::TurnSpeedVariation, *speed_variation),
                ],
                either_way: *either_way,
            },
            ModifierKind::Frames(frames) => Look::Pictures(*frames),
            _ => return,
        };
        let is_on = Switched::modifier(system, &modifier.name, modifier.active);
        self.changes.push((is_on, look));
    }

    /// How many times as large as at its birth a particle can be at most.
    pub fn largest(&self) -> f32 {
        let times = self.changes.iter().map(|(_, look)| match look {
            // It can grow and fade at once.
            Look::GrowAndFade(_, ends) => ends.max(1.0).powi(2),
            Look::Scale(scales) => scales.iter().copied().fold(1.0, f32::max),
            _ => 1.0,
        });
        times.product()
    }

    /// How a particle looks now.
    pub fn at(&self, one: &Aged) -> Seen {
        let mut seen = Seen {
            size: one.radius,
            colour: one.colour,
            angle: 0.0,
            picture: any_picture(self.pictures, one.key),
        };
        let now = one.born + f64::from(one.age);
        let along = (one.age / one.life).clamp(0.0, 1.0);
        for (is_on, look) in &self.changes {
            if is_on.is_on(now) {
                look.change(&mut seen, one, along, self.pictures);
            }
        }
        seen.colour[3] *= self.alpha.at(now).clamp(0.0, 1.0);
        seen
    }
}

/// A curve without a value beside it.
fn channel(curve: &Curve<4>) -> Channel<4> {
    Channel {
        rest: None,
        curve: Some(curve.clone()),
    }
}

/// How far something is that takes so long. What takes no time is done.
fn part(time: f32, length: f32) -> f32 {
    if length > 0.0 {
        (time / length).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

impl Look {
    fn change(&self, seen: &mut Seen, one: &Aged, along: f32, pictures: u16) {
        match self {
            // Claim C47: the size goes from this share of it up to the whole, and back again.
            Self::GrowAndFade([(grow, first), (fade, last)], ends) => {
                let share = |part: f32| ends + (1.0 - ends) * part;
                if one.generation == *first {
                    seen.size *= share(part(one.age, *grow));
                }
                if one.generation == *last {
                    seen.size *= share(part(one.life - one.age, *fade));
                }
            }
            Self::Scale(scales) => seen.size *= in_a_row(scales, along).unwrap_or(1.0),
            // The curve goes over a life from 0 to 1, and its colour takes the place of the first one.
            Self::Colour(channel) => {
                if let Some(colour) = channel.at(along) {
                    seen.colour = colour;
                }
            }
            Self::Colours(colours) => seen.colour = colours.at(along),
            Self::Turns {
                angle,
                speed,
                either_way,
            } => {
                let spread = |[value, variation]: &[Number; 2], what| {
                    let [value, variation] = [value, variation].map(|number| number.at(one.born));
                    one.key.spread(value, variation, what)
                };
                let speed = spread(speed, For::TurnSpeed);
                let goes_back = *either_way && one.key.share(For::TurnSide) < 0.5;
                let speed = if goes_back { -speed } else { speed };
                seen.angle = spread(angle, For::Angle) + speed * one.age;
            }
            Self::Pictures(frames) => {
                if let Some(last) = pictures.checked_sub(1) {
                    seen.picture = picture(frames, last, one);
                }
            }
        }
    }
}

/// The number so far along a list, where the way from one to the next is straight.
fn in_a_row(numbers: &[f32], along: f32) -> Option<f32> {
    let last = numbers.len().checked_sub(1)?;
    #[allow(clippy::cast_precision_loss, reason = "a file has few sizes")]
    let at = along * last as f32;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to the length of the list"
    )]
    let from = (at.floor() as usize).min(last);
    let to = (from + 1).min(last);
    Some(numbers[from] + (numbers[to] - numbers[from]) * at.fract())
}

impl Colours {
    /// `[hypothesis]` of claim C51 of `specs/nif/particles.md`: the alphas go over into each other while a particle appears and
    /// while it vanishes, and the other three numbers at the times of the two changes.
    fn at(&self, along: f32) -> [f32; 4] {
        let [first, second, third] = self.each;
        let over = |[from, to]: [f32; 2]| {
            if along < from {
                0.0
            } else {
                part(along - from, to - from)
            }
        };
        let [one, mut two] = self.changes.map(over);
        // A second change that is over before anything began is one that nobody set.
        if self.changes[1][1] <= 0.0 {
            two = 0.0;
        }
        let shares = [
            [one, two],
            [over([0.0, self.fade_in]), over([self.fade_out, 1.0])],
        ];
        std::array::from_fn(|at| {
            let [one, two] = shares[at / 3];
            let mix = |a: f32, b: f32, share: f32| a + (b - a) * share;
            mix(mix(first[at], second[at], one), third[at], two)
        })
    }
}

/// The picture of a particle. `[hypothesis]`: the count is a number of pictures for each second. What it is about is an open
/// question of `specs/nif/particles.md`.
fn picture(frames: &Frames, last: u16, one: &Aged) -> u16 {
    let end = frames.end.clamp(0.0, f32::from(last)).floor();
    let start = one
        .key
        .spread(frames.start, frames.start_variation, For::Picture);
    let start = start.rem_euclid(end + 1.0).floor();
    let speed = one
        .key
        .spread(frames.count, frames.count_variation, For::PictureCount);
    let mut at = start + (speed.max(0.0) * one.age).floor();
    if at > end {
        let again = one.key.spread(
            frames.loop_start,
            frames.loop_start_variation,
            For::PictureLoop,
        );
        let again = again.clamp(0.0, end).floor();
        at = again + (at - end - 1.0).rem_euclid(end - again + 1.0);
    }
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to the last picture"
    )]
    let at = at as u16;
    at.min(last)
}

/// The picture of a particle that no modifier gives one: any of them, and always the same. `[hypothesis]`: 1,225 systems of the two
/// games have a texture with several pictures, and none has the modifier that chooses one (claim C21).
fn any_picture(count: u16, key: Key) -> u16 {
    let at = key.share(For::Picture) * f32::from(count);
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "it is from 0 to the number of pictures"
    )]
    let at = at as u16;
    at.min(count.saturating_sub(1))
}

/// Where a picture lies in its texture: its left and its upper edge, its width and its height, as parts of the whole. The file has
/// them in another order: claim C8 of `specs/nif/particles.md`.
pub fn pictures(frames: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let one = |&[left, width, upper, height]: &[f32; 4]| [left, upper, width, height];
    frames.iter().map(one).collect()
}

/// What of the speed of the wind a particle has after so many seconds of its life: it takes the wind up slowly at first.
/// `[hypothesis]`: `BSWindModifier` has one number, and no page says what it does.
pub fn blown(strength: f32, age: f32) -> f32 {
    strength * age * age / (age + 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aged(age: f32) -> Aged {
        Aged {
            key: Key::new(1),
            born: 0.0,
            age,
            life: 4.0,
            generation: 0,
            radius: 2.0,
            colour: [1.0; 4],
        }
    }

    /// Those of a system without modifiers, with so many pictures.
    fn without(pictures: u16) -> Looks {
        Looks {
            changes: Vec::new(),
            pictures,
            alpha: Number::fixed(1.0),
        }
    }

    fn looks(look: Look) -> Looks {
        Looks {
            changes: vec![(Switched::default(), look)],
            ..without(0)
        }
    }

    #[test]
    fn a_particle_grows_at_first_and_shrinks_at_last() {
        let sizes = |ends| {
            let own = looks(Look::GrowAndFade([(1.0, 0), (2.0, 0)], ends));
            [0.0, 0.5, 1.0, 2.0, 3.0, 4.0].map(|age| own.at(&aged(age)).size)
        };
        assert_eq!(sizes(0.0), [0.0, 1.0, 2.0, 2.0, 1.0, 0.0]);
        // It begins and ends with half of its size.
        assert_eq!(sizes(0.5), [1.0, 1.5, 2.0, 2.0, 1.5, 1.0]);
        assert_eq!(sizes(1.0), [2.0; 6]);
        let of_children = looks(Look::GrowAndFade([(1.0, 1), (2.0, 1)], 1.0));
        assert_eq!(of_children.at(&aged(0.0)).size, 2.0);
    }

    #[test]
    fn three_colours_go_over_into_each_other() {
        let grey = |value, alpha| [value, value, value, alpha];
        let of = |fades: [f32; 2], changes, each: [[f32; 4]; 3]| {
            let own = looks(Look::Colours(Colours {
                fade_in: fades[0],
                fade_out: fades[1],
                changes,
                each,
            }));
            [0.0, 0.5, 1.5, 2.0, 2.5, 3.5].map(|age| {
                let [red, _, _, alpha] = own.at(&aged(age)).colour;
                [red, alpha]
            })
        };
        let each = [grey(0.0, 0.2), grey(1.0, 0.6), grey(3.0, 0.0)];
        // The life has four seconds. The colour changes from 1 to 2 and at once at 2, and the alpha until 1 and from 3 on.
        let colours = of([0.25, 0.75], [[0.25, 0.5], [0.5, 0.5]], each);
        let expected = [
            [0.0, 0.2],
            [0.0, 0.4],
            [0.5, 0.6],
            [3.0, 0.6],
            [3.0, 0.6],
            [3.0, 0.3],
        ];
        for (colour, expected) in colours.iter().flatten().zip(expected.iter().flatten()) {
            assert!((colour - expected).abs() < 1e-5, "{colours:?}");
        }
        // Without times the second colour stays, and so it does for one that appears at once.
        let colours = of([0.0, 1.0], [[0.0; 2]; 2], each);
        assert_eq!(colours, [[1.0, 0.6]; 6]);
    }

    #[test]
    fn the_sizes_of_a_list_go_over_a_life() {
        let own = looks(Look::Scale(vec![1.0, 3.0, 2.0]));
        let sizes = [0.0, 1.0, 2.0, 3.0, 4.0].map(|age| own.at(&aged(age)).size);
        assert_eq!(sizes, [2.0, 4.0, 6.0, 5.0, 4.0]);
        assert_eq!(looks(Look::Scale(Vec::new())).at(&aged(1.0)).size, 2.0);
    }

    #[test]
    fn the_pictures_of_a_texture_follow_each_other_and_begin_again() {
        let frames = Frames {
            start: 1.0,
            start_variation: 0.0,
            end: 5.0,
            loop_start: 3.0,
            loop_start_variation: 0.0,
            count: 1.0,
            count_variation: 0.0,
        };
        let shown = |last, age| picture(&frames, last, &aged(age));
        let long = [0.0, 1.5, 4.0, 5.0, 7.0, 8.0].map(|age| shown(9, age));
        assert_eq!(long, [1, 2, 5, 3, 5, 3]);
        // The texture has fewer pictures than the modifier says.
        let short = [0.0, 1.0, 2.0, 60.0].map(|age| shown(2, age));
        assert_eq!(short, [1, 2, 2, 2]);
    }

    #[test]
    fn a_picture_has_its_place_and_its_size() {
        // The second of two rows of two pictures, as the file has them.
        let file = [[0.0, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, 0.5]];
        assert_eq!(pictures(&file), [[0.0, 0.5, 0.5, 0.5], [0.5; 4]]);
        assert_eq!(pictures(&[[0.0, 1.0, 0.0, 1.0]]), [[0.0, 0.0, 1.0, 1.0]]);
        assert_eq!(
            pictures(&[[0.25, 0.125, 0.5, 1.0]])[0],
            [0.25, 0.5, 0.125, 1.0]
        );
    }

    #[test]
    fn without_a_modifier_each_particle_keeps_any_of_the_pictures() {
        let own = without(4);
        let mut seen = [0; 4];
        for number in 0..400 {
            let of = |age| {
                let one = Aged {
                    key: Key::new(number),
                    ..aged(age)
                };
                own.at(&one).picture
            };
            assert_eq!(of(0.0), of(3.0));
            seen[usize::from(of(0.0))] += 1;
        }
        assert!(
            seen.iter().all(|count| (70..130).contains(count)),
            "{seen:?}"
        );
        assert_eq!(without(0).at(&aged(1.0)).picture, 0);
    }

    #[test]
    fn the_alpha_of_the_material_counts_for_every_particle() {
        let own = Looks {
            alpha: Number::fixed(0.25),
            ..without(0)
        };
        let before = aged(1.0).colour;
        let seen = own.at(&aged(1.0)).colour;
        assert_eq!(seen[..3], before[..3]);
        assert_eq!(seen[3], before[3] * 0.25);
    }
}
