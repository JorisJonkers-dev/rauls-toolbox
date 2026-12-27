// SPDX-License-Identifier: GPL-3.0-only

//! The player whose picture this is: which body is theirs, where they look, and where the picture is seen from.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

#[cfg(test)]
mod late;

use std::collections::BTreeMap;
use std::fmt;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::math::Vec3;
use nvdata_resolve::FormId;
use nvengine_input::{Acts, send};
use nvengine_loop::{Deltas, Frame, RunningGame};
use nvengine_mirror::RowHistory;
use nvengine_render::CameraState;
use nvengine_settings::Settings;
use nvengine_world::axes::{direction_to_bevy, to_bevy};
use nvengine_world::{CameraSpace, ReferenceMirror};
use nvsim_actors::commands::steer;
use nvsim_actors::rows::person::PersonRow;
use nvsim_actors::{ActorCommand, FIRST, Look, Walk, player_of};
use nvsim_core::{Answer, Answered, PeerId, ProjectionDelta, Tick};
use nvsim_game::Command;
use nvsim_world::Space;

use crate::eyes::Eyes;
use crate::predict::{Ahead, Mover};
use crate::settings::{FIELD_OF_VIEW, HEIGHT_OF_EYES, Speeds, number, seconds_of_a_tick};
use crate::view::View;
use crate::wish::{Steering, Wish};

/// The number of the player whose picture this is. It is that of a player who is alone, which is also that of a host. A
/// machine that joins a session sets it to the number that it got there.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
// state: presentation
pub struct Me(pub PeerId);

impl Default for Me {
    fn default() -> Self {
        Self(FIRST)
    }
}

/// The picture is seen from this place in this space, and not through the eyes of the player: a view, a flight, a photograph.
/// The body stays in the world and does what the player wants, so whoever sets this decides when the player walks again.
///
/// It counts in the frame in which it is set before [`CameraSystems`](nvengine_world::CameraSystems), and until it is taken
/// away.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
// state: presentation
pub struct FreeCamera(pub Option<(CameraState, Space)>);

/// How a [`Wish`] becomes a command of the simulation.
///
/// The default is the command `steer` of `nvsim-actors`. A test puts another one here.
#[derive(Resource, Clone, Copy)]
// state: presentation
pub struct WishCommand(pub fn(Wish) -> Option<Command>);

impl fmt::Debug for WishCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WishCommand")
    }
}

impl Default for WishCommand {
    fn default() -> Self {
        Self(
            |Wish {
                 direction,
                 share,
                 look,
                 jump,
             }| {
                let (walk, around, up) = (Walk { direction, share }, look.around(), look.up());
                Some(
                    ActorCommand::from(steer::Command {
                        walk,
                        around,
                        up,
                        jump,
                    })
                    .into(),
                )
            },
        )
    }
}

/// Asks the simulation how it would move a body if it made a tick now. The answer is nothing when it would not: there is no
/// such body, or the world rests.
///
/// It exists because `nvsim-game` cannot answer yet. Until it can, the default gives nothing, and a body is where the
/// simulation has it. The README says what the answer has to be. Whoever is alone never needs it.
#[derive(Resource, Clone, Copy)]
// state: presentation
pub struct MoverOf(pub fn(&RunningGame, FormId) -> Option<Mover<'_>>);

impl fmt::Debug for MoverOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MoverOf")
    }
}

impl Default for MoverOf {
    fn default() -> Self {
        Self(|_, _| None)
    }
}

/// What the player wants in each tick of this frame. It is written before the ticks are made and holds for the rest of the
/// frame. A frame without a tick has none, and neither has a player without a body.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct Wishes(pub Vec<(Tick, Wish)>);

/// The player's own body in this picture, and where they look.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct OwnBody {
    /// Where the player looks. It is known before the simulation knows it.
    steering: Steering,
    body: Option<Mine>,
    /// The row of everybody whom a player plays, whichever player that is.
    played: BTreeMap<FormId, PersonRow>,
    /// The tick of the last delivery.
    seen: Tick,
}

/// The body of the player, as the last delivery had it.
#[derive(Debug, Clone)]
struct Mine {
    id: FormId,
    /// Where the picture has it.
    eyes: Eyes,
    /// What the simulation has not answered yet.
    ahead: Ahead,
}

impl OwnBody {
    /// The reference that is the body. There is none before the player has joined and after they left.
    #[must_use]
    pub fn id(&self) -> Option<FormId> {
        self.body.as_ref().map(|mine| mine.id)
    }

    /// Where the player looks, as the next wish would say it.
    #[must_use]
    pub fn look(&self) -> Look {
        self.steering.view().look()
    }

    /// The player wants this in one more tick, and it was sent with this number.
    fn ask(&mut self, number: u64, wish: Wish) {
        if let Some(mine) = &mut self.body {
            mine.ahead.ask(number, wish);
        }
    }

    /// Takes in what one tick changed, or what is there when a reader starts anew. `answered` is the highest number of
    /// this player that the tick answered.
    fn follow(
        &mut self,
        me: PeerId,
        delta: &ProjectionDelta<PersonRow>,
        answered: Option<u64>,
        seconds: f32,
    ) {
        self.seen = delta.tick;
        if delta.full {
            self.forget();
        }
        for id in &delta.removed {
            self.played.remove(id);
        }
        for (id, row) in delta.added.iter().chain(&delta.changed) {
            if row.player.is_some() {
                self.played.insert(*id, *row);
            } else {
                self.played.remove(id);
            }
        }
        if let Some(Mine { id, eyes, ahead }) = &mut self.body {
            // A form that is gone and there again in one delivery is another body.
            if delta.removed.contains(id) || delta.added.iter().any(|(added, _)| added == id) {
                self.body = None;
            } else if let Some(row) = self.played.get(id) {
                for _ in 0..ahead.tick(row, answered, seconds) {
                    eyes.tick(row, seconds);
                }
            }
        }
        self.choose(me);
    }

    /// Takes the body that has this number, unless the one that the player has still has it.
    fn choose(&mut self, me: PeerId) {
        let is_mine = |row: &PersonRow| row.player == Some(me);
        let id = self.id();
        if id.is_some_and(|id| self.played.get(&id).is_some_and(is_mine)) {
            return;
        }
        let mine = self.played.iter().find(|(_, row)| is_mine(row));
        self.body = mine.map(|(id, row)| {
            // The body may have been away for long, so the player looks where it looks.
            self.steering = Steering::at_rest(row.look);
            Mine {
                id: *id,
                eyes: Eyes::new(row),
                ahead: Ahead::new(row),
            }
        });
    }

    /// Another game goes on. What is there is known with its first delivery.
    fn forget(&mut self) {
        self.played.clear();
        self.body = None;
    }

    /// Moves the body on by every wish that the simulation has not answered, so that it answers at once. When there is none,
    /// as with whoever is alone, nobody is asked for a mover.
    fn go_ahead<'a>(&mut self, mover: impl FnOnce(FormId) -> Option<Mover<'a>>, seconds: f32) {
        let Some(Mine { id, eyes, ahead }) = &mut self.body else {
            return;
        };
        if !ahead.waits() {
            return;
        }
        let steps = ahead.go(mover(*id).as_ref());
        for row in &steps.rows {
            if steps.at_once {
                *eyes = Eyes::new(row);
            } else {
                eyes.tick(row, seconds);
            }
        }
    }

    /// Where the feet are for the eyes and where the player looks, this far after the last tick.
    fn shown(&self, fraction: f32, seconds: f32) -> Option<(Vec3, View)> {
        let Mine { eyes, .. } = self.body.as_ref()?;
        Some((eyes.feet(fraction, seconds), self.steering.shown(fraction)))
    }
}

/// Makes one wish for each tick that this frame will make, between the stages `Input` and `Step`.
pub fn steer(
    acts: Res<'_, Acts>,
    me: Res<'_, Me>,
    settings: Res<'_, Settings>,
    command: Res<'_, WishCommand>,
    game: Option<ResMut<'_, RunningGame>>,
    mut own: ResMut<'_, OwnBody>,
    mut wishes: ResMut<'_, Wishes>,
) {
    wishes.0.clear();
    let next = game.as_ref().map(|game| game.next_tick());
    if next.is_some_and(|next| next != own.seen.next()) {
        // Another game goes on since the last picture, such as after a load.
        own.forget();
    }
    // The player can get another number without a tick.
    own.choose(me.0);
    if own.body.is_none() {
        return;
    }
    let speeds = Speeds::of(&settings);
    let heard = acts.0.iter();
    let made = heard.filter_map(|act| own.steering.hear(act, speeds));
    wishes.0.extend(made);
    let Some(mut game) = game else {
        return;
    };
    for (tick, wish) in &wishes.0 {
        let Some(command) = (command.0)(*wish) else {
            continue;
        };
        if let Some(number) = send(&mut game, *tick, command) {
            own.ask(number, *wish);
        }
    }
}

/// The highest number of this player that was answered up to this tick, from the answers of a frame that nobody has taken
/// yet. An answer that names no tick counts with those before it.
fn answered_by<'a>(
    tick: Tick,
    answers: &mut std::iter::Peekable<impl Iterator<Item = &'a Answered>>,
) -> Option<u64> {
    let is_later =
        |answer: &Answer| matches!(answer, Answer::Applied { tick: at, .. } if *at > tick);
    let next = || answers.next_if(|answered| !is_later(&answered.answer));
    std::iter::from_fn(next).last().map(|answered| answered.seq)
}

/// Takes in what the simulation did in this frame and which wishes it answered, after the stage `Mirror`.
pub fn hear_back(
    deltas: Res<'_, Deltas<PersonRow>>,
    me: Res<'_, Me>,
    frame: Res<'_, Frame>,
    settings: Res<'_, Settings>,
    mut own: ResMut<'_, OwnBody>,
) {
    let seconds = seconds_of_a_tick(&settings);
    let answers = frame.answers.iter();
    let mut answers = answers
        .filter(|answered| player_of(&answered.source) == Some(me.0))
        .peekable();
    for delta in deltas.start.iter().chain(&deltas.ticks) {
        let answered = answered_by(delta.tick, &mut answers);
        own.follow(me.0, delta, answered, seconds);
    }
}

/// Puts the camera where the eyes of the player are, or where the [`FreeCamera`] is, after [`hear_back`] and before the stage
/// `Present`. Without either it stays where it is.
pub fn see(
    frame: Res<'_, Frame>,
    settings: Res<'_, Settings>,
    mover: Res<'_, MoverOf>,
    free: Res<'_, FreeCamera>,
    game: Option<Res<'_, RunningGame>>,
    mut own: ResMut<'_, OwnBody>,
    mut camera: ResMut<'_, CameraState>,
) {
    let seconds = seconds_of_a_tick(&settings);
    own.go_ahead(|id| (mover.0)(game.as_deref()?, id), seconds);
    let of_the_body = |(feet, view): (Vec3, View)| {
        let height = number(settings.get(HEIGHT_OF_EYES)) / 100.0;
        CameraState {
            place: to_bevy(feet.into()) + direction_to_bevy([0.0, 0.0, 1.0]) * height,
            rotation: view.rotation(),
            field_of_view: number(settings.get(FIELD_OF_VIEW)).to_radians(),
        }
    };
    let free = free.0.map(|(seen, _)| seen);
    let shown = || own.shown(frame.fraction, seconds).map(of_the_body);
    let Some(seen) = free.or_else(shown) else {
        return;
    };
    if *camera != seen {
        *camera = seen;
    }
}

/// Says that the picture is seen from the worldspace or the inner cell in which the own body or the [`FreeCamera`] is, after
/// [`see`]. Without both it is seen from nowhere, so another game does not begin in the room of the last one. When nobody
/// knows where the body is, it stays the last one.
pub fn be_there(
    own: Res<'_, OwnBody>,
    free: Res<'_, FreeCamera>,
    rows: Option<Res<'_, RowHistory<ReferenceMirror>>>,
    mut space: ResMut<'_, CameraSpace>,
) {
    let row = |id| rows.as_ref()?.current(id);
    let is = match (free.0, own.id()) {
        (Some((_, space)), _) => Some(space),
        (None, Some(id)) => row(id).and_then(|row| row.space).or(space.0),
        (None, None) => None,
    };
    if space.0 != is {
        space.0 = is;
    }
}
