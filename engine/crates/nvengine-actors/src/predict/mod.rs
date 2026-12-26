// SPDX-License-Identifier: GPL-3.0-only

//! Where the player's own body will be when the simulation has heard all that the player wants.
//!
//! On the machine of a guest the simulation hears a wish late, because the host has to put it into a batch first. Until
//! then the body is moved here, by the function of the simulation and from its last answer. Nothing of it goes back to
//! the simulation. [`Ahead`] knows no Bevy, no clock and no network: rows, answers, wishes and a [`Mover`] go in, and rows
//! that are not there yet come out.

#[cfg(test)]
pub mod made;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, VecDeque};
use std::fmt;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{Velocity, Walk};
use nvsim_physics::{Body, CellKey, Motion, Rules, Solids, step_body};
use nvsim_world::Position;

use crate::wish::Wish;

/// How many wishes without an answer move the body. After that it stands still until the simulation answers. It is as much
/// as `Numbers::max_delay` of `nvsim-coop` at first, half a second at the usual rate.
const MOST: usize = 30;
/// How many wishes are kept at most: those of ten seconds, after which a session goes on without a machine that is silent.
/// Whoever gets no answer for longer sees what the simulation says.
const KEPT: usize = 600;

/// The solids of a cell and of those around it, as [`SolidsCache::around`](nvsim_physics::SolidsCache::around) gives them.
pub type Near = Vec<Arc<Solids>>;

/// How the simulation would move the player's body if it made a tick now.
///
/// Everything in it has to be what the simulation itself uses. Otherwise the two disagree at the first wall.
pub struct Mover<'a> {
    /// What the place of the body counts in: a worldspace, or a cell that is a room of its own.
    pub space: FormId,
    /// Whether the space is such a room, which has no grid.
    pub room: bool,
    /// The numbers of a body.
    pub rules: Rules,
    /// How long a tick is, in seconds.
    pub seconds: f32,
    /// What is solid in a cell and around it now.
    pub solids: Box<dyn Fn(CellKey) -> Near + 'a>,
}

impl fmt::Debug for Mover<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Mover")
            .field("space", &self.space)
            .field("room", &self.room)
            .field("rules", &self.rules)
            .field("seconds", &self.seconds)
            .finish_non_exhaustive()
    }
}

impl Mover<'_> {
    /// Where the body is one tick later, as the system `physics.move` works it out. `near` has the solids that were asked
    /// for already.
    fn step(&self, body: Body, wish: Wish, near: &mut BTreeMap<CellKey, Near>) -> Body {
        // Where the grid ends there is nothing that could hold a body.
        let Some(cell) = CellKey::at(self.space, self.room, body.at) else {
            return body;
        };
        let solids = near.entry(cell).or_insert_with(|| (self.solids)(cell));
        step_body(body, moves(wish), &self.rules, self.seconds, solids)
    }
}

/// What the mover gets of a wish: the same as in the simulation, which makes it of the command.
fn moves(wish: Wish) -> nvsim_physics::Wish {
    let Wish {
        direction,
        share,
        look,
        jump,
    } = wish;
    let walk = Walk { direction, share };
    let walk = nvsim_actors::Wish { walk, look, jump }.over_ground();
    nvsim_physics::Wish { walk, jump }
}

/// The body of a row. A row has all that the next step needs.
fn body_of(row: &PersonRow) -> Body {
    let motion = Motion {
        speed: row.velocity.xyz(),
        on_ground: row.on_ground,
    };
    let at = row.position.xyz();
    Body { at, motion }
}

/// A wish that the simulation has not answered.
#[derive(Debug, Clone, Copy)]
struct Asked {
    /// The number of its command.
    number: u64,
    wish: Wish,
    /// Where the body is after it, when that was worked out.
    after: Option<Body>,
    /// No picture has shown it yet.
    is_new: bool,
}

/// The player's own body, moved on by every wish that the simulation has not answered.
///
/// When the simulation answers one, its row is compared with what was worked out for that wish. They are the same to the
/// bit as long as nothing came in between, and then nothing is worked out again.
#[derive(Debug, Clone)]
pub struct Ahead {
    /// The row after the last tick.
    newest: PersonRow,
    /// The body after the last tick that answered a wish. The first that waits goes on from here.
    from: Body,
    waiting: VecDeque<Asked>,
}

impl Ahead {
    /// A body that has just come. Nothing waits.
    pub fn new(row: &PersonRow) -> Self {
        Self {
            newest: *row,
            from: body_of(row),
            waiting: VecDeque::new(),
        }
    }

    /// The player wants this in one more tick. The simulation will answer with this number.
    pub fn ask(&mut self, number: u64, wish: Wish) {
        if self.waiting.len() == KEPT {
            self.waiting.clear();
            self.from = body_of(&self.newest);
        }
        self.waiting.push_back(Asked {
            number,
            wish,
            after: None,
            is_new: true,
        });
    }

    /// The simulation made a tick, after which the body has this row. `answered` is the highest number of this player that
    /// the tick answered. Gives how many times the picture goes on by a tick with this row.
    ///
    /// A tick without an answer says nothing new about a wish that waits: the host had nothing of this player and let the
    /// last wish go on. So it is passed over.
    pub fn tick(&mut self, row: &PersonRow, answered: Option<u64>) -> usize {
        self.newest = *row;
        let now = body_of(row);
        if self.waiting.is_empty() {
            self.from = now;
            return 1;
        }
        let Some(answered) = answered else {
            return 0;
        };
        let is_answered = |asked: &Asked| asked.number <= answered;
        let done = self.waiting.partition_point(is_answered);
        let (mut wanted, mut new) = (Some(self.from), 0);
        for asked in self.waiting.drain(..done) {
            wanted = asked.after;
            new += usize::from(asked.is_new);
        }
        if wanted == Some(now) {
            self.from = now;
        } else {
            self.go_from(now);
        }
        new
    }

    /// Everything that waits is to be worked out again, from here.
    fn go_from(&mut self, body: Body) {
        self.from = body;
        for asked in &mut self.waiting {
            asked.after = None;
        }
    }

    /// Whether the simulation has not answered something.
    pub fn waits(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Moves the body on by every wish that waits.
    /// Gives the row after each wish that is new, the oldest first.
    pub fn go(&mut self, mover: &Mover<'_>) -> Vec<PersonRow> {
        let mut near = BTreeMap::new();
        let mut at = self.from;
        let mut rows = Vec::new();
        for (number, asked) in self.waiting.iter_mut().enumerate() {
            if number < MOST {
                let after = asked.after;
                at = after.unwrap_or_else(|| mover.step(at, asked.wish, &mut near));
                asked.after = Some(at);
            } else {
                at.motion.speed = [0.0; 3];
            }
            if std::mem::take(&mut asked.is_new) {
                rows.push(with(&self.newest, at));
            }
        }
        rows
    }
}

/// A row with the body somewhere else.
fn with(row: &PersonRow, Body { at, motion }: Body) -> PersonRow {
    let mut row = *row;
    // What the mover gives is a place and a speed.
    row.position = Position::new(at).unwrap_or(row.position);
    row.velocity = Velocity::new(motion.speed).unwrap_or(row.velocity);
    row.on_ground = motion.on_ground;
    row
}
