// SPDX-License-Identifier: GPL-3.0-only

//! Where the particles of a model are: fire, smoke, steam, sparks and dust, after so many seconds.
//!
//! A [`Rule`] is one system of a file, made ready. A [`Run`] has its particles at an age. They follow from the rule, a seed and
//! the age and from nothing else, with the same bits on every machine. Nothing here knows a clock, a camera or a graphics card.
//!
//! What the file says is `[documented]` in `specs/nif/particles.md`. How particles move by it is said by no page, so each such
//! reading is a `[hypothesis]` that stands in one function.
//!
//! | File | Holds |
//! | --- | --- |
//! | `idle.rs` | The particles of a file, with the sequence that plays by itself |
//! | `rule.rs` | A system with its emitters, what follows from its births and lives, and its children |
//! | `births.rs` | When the particle with a number is born |
//! | `shape.rs` | Where on its emitter it begins, and which way |
//! | `forces.rs` | What moves it: gravity, drag, fields, bombs, and what it bumps into |
//! | `look.rs` | Its size, its colour, its turn and its picture at an age |
//! | `run.rs` | Who is there now |
//! | `reach.rs` | The box that all of them stay in, at every age |
//! | `clock.rs`, `chance.rs`, `maths.rs` | Numbers that controllers change, chance, and functions that are the same on every machine |

#![forbid(unsafe_code)]

mod births;
mod chance;
mod clock;
mod forces;
mod idle;
mod look;
mod maths;
mod reach;
mod rule;
mod run;
mod shape;

pub use idle::idle;
pub use rule::{Rule, places};
pub use run::{Particle, Run};

/// The smallest and the largest corner of the box around particles, with their whole size. Nothing when there is none.
#[must_use]
pub fn bounds(particles: &[Particle]) -> Option<[[f32; 3]; 2]> {
    /// A square that is turned reaches so much farther than its sides.
    const CORNER: f32 = std::f32::consts::SQRT_2;
    let first = particles.first()?.place;
    let mut all = [first; 2];
    for one in particles {
        for axis in 0..3 {
            let ends = [one.place[axis], one.place[axis] + one.trail[axis]];
            for end in ends {
                all[0][axis] = all[0][axis].min(end - one.size * CORNER);
                all[1][axis] = all[1][axis].max(end + one.size * CORNER);
            }
        }
    }
    Some(all)
}
