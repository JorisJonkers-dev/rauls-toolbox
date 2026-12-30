// SPDX-License-Identifier: GPL-3.0-only

//! [`Places`]: where people sit and lie, from the models and the animations of a game, and what a condition asks of it.

use std::collections::BTreeMap;
use std::f32::consts::TAU;
use std::sync::Arc;

use nvdata_nif::furniture::{self, Furniture};
use nvdata_nif::motion::{Motion, Movement, Pose, Sequence};
use nvdata_resolve::FormId;
use nvsim_actors::forms::looks::{Look, RaceLook, worn};
use nvsim_ai::forms::furniture::Furniture as Piece;
use nvsim_ai::forms::list::means;
use nvsim_ai::stores::seats::SEATS;
use nvsim_ai::{Idles, Luck, Mark, Seat, Spot, heading};
use nvsim_conditions::{Question, Unanswered};
use nvsim_core::{Change, Forms, Projection as _, Tick};
use nvsim_world::forms::reference::find;
use nvsim_world::forms::size::size_of;
use nvsim_world::rows::reference::ReferenceRow;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::stores::turns::{TURNS, turn_of};
use nvsim_world::{Stand, Turn};

use crate::Event;
use crate::models::Models;
use crate::parts::Parts;

mod postures;

use postures::Begins;
pub use postures::posture_in;

/// What the node is called whose movement is not that of the body over the ground, behind the name of the root.
const NOT_THE_ROOT: &str = " NonAccum";

/// The places on the furniture of a game.
#[derive(Debug)]
pub struct Places {
    models: Arc<Models>,
}

/// What the files say about these places, each file read once, however many people sit there.
///
/// It is no state, for the reasons that [`Models`] gives, which keeps it. A piece of furniture is read when somebody has to
/// go there first, and an animation when somebody sits down with it first, when nobody has read them beforehand.
#[derive(Debug, Default)]
pub struct OfFiles {
    /// The marks of the models, by the path in small letters.
    marks: BTreeMap<String, Arc<[furniture::Mark]>>,
    /// What the animations do with the body, by the path in small letters. Nothing for one that cannot be read.
    ends: BTreeMap<String, Option<(Ends, Arc<Begins>)>>,
}

/// How an animation begins and ends, as far as the body as a whole goes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ends {
    /// How far the root of the skeleton goes, to the right and ahead. Nothing when the animation does not move it.
    to: Option<[f32; 2]>,
    /// The turn of the node below the root at the start and at the end, when the animation turns it.
    turns: Option<[[f32; 4]; 2]>,
}

/// Where an animation brings a body that begins it at the origin and looks along +Y.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Way {
    /// To the right, and ahead.
    to: [f32; 2],
    /// Where its +Y points in the end. The length says nothing.
    ahead: [f64; 2],
}

impl Places {
    /// The places in the files that these models come from.
    pub const fn new(models: Arc<Models>) -> Self {
        Self { models }
    }

    /// The marks of a piece of furniture as it stands now, in the order of its model.
    pub fn marks(&self, change: &Change<'_, Event>, furniture: FormId) -> Vec<Mark> {
        let forms = change.forms();
        let stands = || {
            let position = change.read(POSITIONS).get(furniture)?;
            let space = space_of(forms, change.read(SPACES), furniture)?;
            let model = ReferenceRow::row(furniture, position, forms).model?;
            Some((position.xyz(), space, model))
        };
        let Some((at, space, model)) = stands() else {
            return Vec::new();
        };
        let axes = turn_of(forms, change.read(TURNS), furniture).axes();
        let size = size_of(forms, furniture).times();
        let marks = marks_of(&self.models, &model, true);
        let mark = |mark: &furniture::Mark| {
            let place = mark.node.point(mark.at).map(|along| along * size);
            let ahead = turned(axes, mark.node.direction(ahead_of(mark.turn)));
            let place = turned(axes, place);
            Mark {
                kind: mark.number,
                spot: Spot {
                    space,
                    at: [0, 1, 2].map(|axis| at[axis] + place[axis]),
                },
                look: heading(ahead[0].into(), ahead[1].into()),
            }
        };
        marks.iter().map(mark).collect()
    }

    /// Where somebody is after the animation `comes`, who begins it at a mark and rests in the pose `rests` then.
    ///
    /// Both parts are `[observed]` in the files: claim C7 of `specs/nif/furniture.md`. The first animation moves the root of
    /// the skeleton over the ground, and the pose has no way of its own. Between the end of the one and the start of the
    /// other the node below the root is turned, about the upright, by as much as the body turned while it sat down.
    pub fn after(&self, mark: &Mark, comes: &str, rests: &str) -> Option<(Spot, u16)> {
        let Way { to, ahead } = self.way(comes, rests)?;
        let axes = Turn::new([0.0, 0.0, f32::from(mark.look) / 65_536.0 * TAU]);
        let axes = axes.ok()?.axes();
        let along = turned(axes, [to[0], to[1], 0.0]);
        let at = [0, 1, 2].map(|axis| mark.spot.at[axis] + along[axis]);
        let look = mark.look.wrapping_add(heading(ahead[0], ahead[1]));
        Some((Spot { at, ..mark.spot }, look))
    }

    fn way(&self, comes: &str, rests: &str) -> Option<Way> {
        let ends = |path| ends_in(&self.models, path, true);
        way_of(&ends(comes)?, &ends(rests)?)
    }
}

/// The files that the places on furniture can ask for: the models of all furniture, and the animations of everybody who sits
/// or lies. Whoever reads each of them beforehand with [`Models::warm_place`] leaves none for a tick.
#[must_use]
pub fn files_of_places(forms: Forms<'_>) -> Vec<Arc<str>> {
    let mut files = Idles::of(forms).files(forms);
    let pieces = forms
        .ids_of::<Piece>()
        .filter_map(|id| forms.get::<Piece>(id));
    files.extend(pieces.filter_map(|piece| piece.model.clone()));
    files.into_iter().collect()
}

/// Reads one of these files. One that is there already costs nothing.
pub fn warm(models: &Models, path: &str) {
    if path.to_ascii_lowercase().ends_with(".kf") {
        ends_in(models, path, false);
    } else {
        marks_of(models, path, false);
    }
}

/// The marks of the model with this path.
fn marks_of(models: &Models, path: &str, is_late: bool) -> Arc<[furniture::Mark]> {
    let path = path.to_ascii_lowercase();
    if let Some(known) = models.places().marks.get(&path) {
        return Arc::clone(known);
    }
    let read = read(models, &path, is_late, "its marks", |bytes| {
        Furniture::read(bytes)
    });
    let marks = read.map_or_else(Arc::default, |it| it.marks.into());
    Arc::clone(models.places().marks.entry(path).or_insert(marks))
}

/// What the animation with this path does with the body.
fn ends_in(models: &Models, path: &str, is_late: bool) -> Option<Ends> {
    motion_in(models, path, is_late).map(|(ends, _)| ends)
}

/// Where the animation with this path has the nodes of a skeleton in its first moment. Whoever asks says it when he is late.
fn begins_in(models: &Models, path: &str) -> Option<Arc<Begins>> {
    motion_in(models, path, false).map(|(_, begins)| begins)
}

/// What is kept of the animation with this path.
fn motion_in(models: &Models, path: &str, is_late: bool) -> Option<(Ends, Arc<Begins>)> {
    let path = path.to_ascii_lowercase();
    if let Some(known) = models.places().ends.get(&path) {
        return known.clone();
    }
    let motion = read(models, &path, is_late, "the way of its body", |bytes| {
        Motion::read(bytes)
    });
    let of = |sequence: &Sequence| (ends_of(sequence), Arc::new(Begins::of(sequence)));
    let ends = motion.and_then(|motion| motion.sequences.first().map(of));
    let mut places = models.places();
    places.ends.entry(path).or_insert(ends).clone()
}

/// Reads a file, or says what is left out of it.
fn read<T, E: std::fmt::Display>(
    models: &Models,
    path: &str,
    is_late: bool,
    what: &str,
    of: impl FnOnce(&[u8]) -> Result<T, E>,
) -> Option<T> {
    let bytes = models.bytes(path)?;
    if is_late {
        models.is_late();
    }
    let bytes = bytes.map_err(|error| error.to_string());
    let read = bytes.and_then(|bytes| of(&bytes).map_err(|error| error.to_string()));
    let left_out = |error| models.leave_out(path, format!("{what} cannot be read: {error}"));
    read.map_err(left_out).ok()
}

/// Where +Y points after a turn about Z by so many radians, clockwise as seen from above.
fn ahead_of(radians: f32) -> [f32; 3] {
    // The angle of a file is a number, so there is a turn.
    let turn = Turn::new([0.0, 0.0, radians]).unwrap_or(Turn::NONE);
    turn.axes()[1]
}

/// A direction of a thing with these axes, in the world.
fn turned(axes: [[f32; 3]; 3], along: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|to| axes[0][to] * along[0] + axes[1][to] * along[1] + axes[2][to] * along[2])
}

/// What a sequence does with the body.
fn ends_of(sequence: &Sequence) -> Ends {
    let pose = |name: &str, time| -> Option<Pose> {
        let mut tracks = sequence.tracks.iter();
        let track = tracks.find(|track| track.target.node.eq_ignore_ascii_case(name))?;
        match track.movement.as_ref()? {
            Movement::Transform(track) => Some(track.at(time)),
            _ => None,
        }
    };
    let root = &sequence.accumulation_root;
    // Not every animation begins at the origin: that of a stool begins 41 units behind it.
    let root = |time| pose(root, time)?.translation;
    let to = root(sequence.start).zip(root(sequence.stop));
    let below = format!("{}{NOT_THE_ROOT}", sequence.accumulation_root);
    let turn = |time| pose(&below, time)?.rotation;
    let turns = turn(sequence.start).zip(turn(sequence.stop));
    Ends {
        to: to.map(|(from, to)| [0, 1].map(|axis| to[axis] - from[axis])),
        turns: turns.map(<[_; 2]>::from),
    }
}

/// The way of a body from the start of one animation to the start of the next one.
fn way_of(comes: &Ends, rests: &Ends) -> Option<Way> {
    let to = comes.to?;
    // What the node has more at the end than at the start of the pose. Whatever leans in it leans in both.
    let more = comes.turns.zip(rests.turns);
    let ahead = more.map_or([0.0, 1.0], |([_, end], [start, _])| {
        let (end, start) = (end.map(f64::from), start.map(f64::from));
        let part = |of: usize, by: usize| end[of] * start[by];
        // The cosine and the sine of half the angle, against the clock.
        let cosine = part(0, 0) + part(1, 1) + part(2, 2) + part(3, 3);
        let sine = part(3, 0) - part(0, 3) + part(2, 1) - part(1, 2);
        [-2.0 * cosine * sine, cosine * cosine - sine * sine]
    });
    let is_sound = to.iter().all(|along| along.is_finite());
    is_sound.then_some(Way { to, ahead })
}

/// Which way this is in the numbers of a plugin.
pub fn stand(spot: Spot, look: u16) -> Stand {
    let radians = f32::from(look) / 65_536.0 * TAU;
    Stand::turned(spot.at, [0.0, 0.0, radians])
}

/// What a function gives that asks whether something is so.
fn yes(is_so: bool) -> f32 {
    u8::from(is_so).into()
}

/// Where the one sits on whom a condition runs.
fn seat<'c>(
    change: &'c Change<'_, Event>,
    question: &Question,
) -> Result<Option<&'c Seat>, Unanswered> {
    let on = question.on.ok_or(Unanswered::Nobody)?;
    Ok(change.read(SEATS).get(on))
}

/// The number of `GetSitting` or `GetSleeping`: claim C5 of `specs/actors/idles-of-a-person.md`.
fn act(change: &Change<'_, Event>, question: &Question, lies: bool) -> Result<f32, Unanswered> {
    let seat = seat(change, question)?.filter(|seat| seat.lies == lies);
    Ok(seat.map_or(0, |seat| seat.act.number()).into())
}

/// How the one looks on whom a condition runs.
fn look<'c>(
    change: &'c Change<'_, Event>,
    question: &Question,
) -> Result<Option<Look<'c>>, Unanswered> {
    let on = question.on.ok_or(Unanswered::Nobody)?;
    let forms = change.forms();
    let base = find(forms, on).map(|form| form.base);
    Ok(base.and_then(|base| Look::of(forms, base, on.as_u64())))
}

/// A whole number from 0 to 99 for somebody in a tick. Every machine gives the same, and nothing of it is kept. Whoever is
/// asked twice in one tick has the same number both times.
fn percent(tick: Tick, on: FormId) -> f32 {
    let mut luck = Luck::new([tick.0, on.as_u64(), 77]);
    u8::try_from(luck.below(100)).unwrap_or_default().into()
}

/// Adds the answers for the conditions of those who sit and lie.
pub fn answer(parts: &mut Parts) {
    parts.answer([
        ("GetSleeping", 49, |change, question| {
            act(change, question, true)
        }),
        ("GetSitting", 159, |change, question| {
            act(change, question, false)
        }),
        ("GetFurnitureMarkerID", 160, |change, question| {
            Ok(seat(change, question)?.map_or(0, |seat| seat.kind).into())
        }),
        ("IsCurrentFurnitureRef", 162, |change, question| {
            let named = question.parameters[0].form;
            let seat = seat(change, question)?;
            Ok(yes(seat.is_some_and(|seat| Some(seat.furniture) == named)))
        }),
        ("IsCurrentFurnitureObj", 163, |change, question| {
            let named = question.parameters[0].form;
            let piece =
                seat(change, question)?.and_then(|seat| find(change.forms(), seat.furniture));
            let on = piece.zip(named);
            Ok(yes(on.is_some_and(|(piece, named)| {
                means(change.forms(), named, piece.base)
            })))
        }),
        // 0 stands for a man and 1 for a woman: `[hypothesis]`, claim C6 of `specs/actors/idles-of-a-person.md`.
        ("GetIsSex", 70, |change, question| {
            let wanted = question.parameters[0].raw;
            let look = look(change, question)?;
            Ok(yes(look.is_some_and(|look| {
                u32::from(look.person.is_female) == wanted
            })))
        }),
        ("GetIsID", 72, |change, question| {
            let on = question.on.ok_or(Unanswered::Nobody)?;
            let is = find(change.forms(), on).zip(question.parameters[0].form);
            Ok(yes(is.is_some_and(|(is, named)| {
                means(change.forms(), named, is.base)
            })))
        }),
        ("GetRandomPercent", 77, |change, question| {
            let on = question.on.unwrap_or(FormId::MAX);
            Ok(percent(change.tick(), on))
        }),
        // Nobody can take a weapon into his hands yet, and nobody can kill somebody who sleeps.
        ("IsWeaponOut", 101, |_, question| {
            question.on.map(|_| 0.0).ok_or(Unanswered::Nobody)
        }),
        ("GetSandman", 226, |_, question| {
            question.on.map(|_| 0.0).ok_or(Unanswered::Nobody)
        }),
        ("GetEquipped", 182, |change, question| {
            let (look, named) = (look(change, question)?, question.parameters[0].form);
            let forms = change.forms();
            Ok(yes(look.zip(named).is_some_and(|(look, named)| {
                let (garments, _) = worn(forms, look.things(forms));
                garments.iter().any(|(on, _)| means(forms, named, *on))
            })))
        }),
        ("IsChild", 365, |change, question| {
            let race = look(change, question)?.and_then(|look| look.person.race);
            let race = race.and_then(|race| change.forms().get::<RaceLook>(race));
            Ok(yes(race.is_some_and(|race| race.is_child)))
        }),
    ]);
}

#[cfg(test)]
mod tests;
