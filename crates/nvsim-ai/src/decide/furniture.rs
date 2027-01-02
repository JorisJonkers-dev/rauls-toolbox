// SPDX-License-Identifier: GPL-3.0-only

//! What [`Decide`] does with somebody whose place is a piece of furniture.

use std::fmt;
use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_actors::{Look, Wish};
use nvsim_core::Change;

use super::{Decide, Next, Why, want};
use crate::AiEvent;
use crate::area::Area;
use crate::around::{Around, Mark, Person};
use crate::doing::Doing;
use crate::events::sat_down;
use crate::forms::furniture::furniture_of;
use crate::grounds::Spot;
use crate::idles::PoseLeftOut;
use crate::lines::{length, point};
use crate::numbers::{MOVED, SEAT};
use crate::seat::{Act, Seat};
use crate::stores::seats::{SEATS, taken};

/// Why somebody is not on the piece of furniture that is his place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyNoMark {
    /// The piece has no mark: it has no model, or one that nobody can read, or its record switches all of them off.
    None,
    /// Somebody is on every one.
    Taken,
}

impl fmt::Display for WhyNoMark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::None => "a piece of furniture has no mark",
            Self::Taken => "every mark of a piece of furniture is taken",
        })
    }
}

/// A mark that nobody has.
#[derive(Clone, Copy)]
pub(super) struct Free {
    furniture: FormId,
    /// Its number in the list of the model.
    number: u8,
    mark: Mark,
    lies: bool,
}

impl<A> Decide<A> {
    /// What comes next for somebody whose place is this reference. Nothing when that is no piece of furniture.
    ///
    /// Whoever is new begins on the mark. That the game has it so is a `[hypothesis]`: claim C30 of
    /// `specs/actors/tasks-of-a-person.md`, with the request `actor-task-unloaded`.
    pub(super) fn next_on<E>(
        &self,
        change: &Change<'_, E>,
        person: &Person,
        furniture: FormId,
        is_new: bool,
    ) -> Option<Result<Next, Why>>
    where
        A: Around<E>,
    {
        let piece = furniture_of(change.forms(), furniture)?;
        let marks = self.around.marks(change, furniture);
        let seat = change.read(SEATS).get(person.id);
        let seat = seat.filter(|seat| seat.furniture == furniture);
        let on_his_mark = seat.and_then(|seat| {
            let mark = marks.get(usize::from(seat.mark))?;
            Some((seat, mark))
        });
        // He stays only while his mark is where it was when he took it and he is near it still: a piece that was
        // moved lets him up.
        if on_his_mark.is_some_and(|(seat, mark)| !moved(seat, mark) && is_on(mark, person)) {
            return Some(Ok(Next::Stays));
        }
        let marks = (0..=u8::MAX).zip(marks);
        let marks: Vec<_> = marks
            .filter(|(at, _)| piece.uses(usize::from(*at)))
            .collect();
        if marks.is_empty() {
            return Some(Err(Why::NoMark(furniture, WhyNoMark::None)));
        }
        let taken = taken(change, furniture, person.id);
        let far = |mark: &Mark| {
            let is_near = mark.spot.space == person.spot.space;
            is_near.then(|| length(point(mark.spot.at), point(person.spot.at)))
        };
        let free = marks.into_iter().filter(|(at, _)| !taken.contains(at));
        let far = |mark: &Mark| far(mark).unwrap_or(f64::INFINITY);
        let nearest = free.min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)));
        let Some((number, mark)) = nearest else {
            return Some(Err(Why::NoMark(furniture, WhyNoMark::Taken)));
        };
        if !is_new {
            let area = Area::round(&self.grounds, mark.spot, 0.0);
            if !area.holds(&self.grounds, person.spot) {
                let (goal, radius) = area.goal(&self.grounds)?;
                return Some(Ok(Next::Goes(goal, radius)));
            }
        }
        Some(Ok(Next::Sits(Free {
            furniture,
            number,
            mark,
            lies: piece.is_to_lie_on(),
        })))
    }

    /// Lets somebody sit down who has come to a marker of his patrol, when it is a piece of furniture at which he waits.
    pub(super) fn sits_at_marker<E: From<AiEvent>>(
        &self,
        change: &mut Change<'_, E>,
        person: &Person,
        doing: &Doing,
    ) where
        A: Around<E>,
    {
        let marker = doing.mark.map(|(mark, _)| mark);
        let marker = marker.filter(|mark| super::waits_at(change.forms(), *mark) > 0);
        // A piece that is switched off stands where it stood, but nobody sits on it.
        let marker = marker.filter(|mark| self.around.is_on(change, *mark));
        let next = marker.and_then(|marker| self.next_on(change, person, marker, true));
        if let Some(Ok(Next::Sits(free))) = next {
            self.sits(change, person, free);
        }
    }

    /// Puts somebody onto a mark, in the pose that the files have for it.
    ///
    /// There is no way there yet: he sits at once. The mark is where he begins to sit down, and the animation of that
    /// brings him to the place where he rests (claim C6 of `specs/nif/furniture.md`), so its end counts here.
    pub(super) fn sits<E: From<AiEvent>>(
        &self,
        change: &mut Change<'_, E>,
        person: &Person,
        free: Free,
    ) where
        A: Around<E>,
    {
        let Free {
            furniture,
            number,
            mark,
            lies,
        } = free;
        let seat = |act, pose| Seat {
            furniture,
            mark: number,
            kind: mark.kind,
            lies,
            act,
            pose,
            mark_at: Some(mark.spot),
        };
        // The files ask how far he is, and so does everybody who answers them.
        change
            .write(SEATS)
            .insert(person.id, seat(Act::Rests, None));
        let mut left_out = Vec::new();
        let pose = self.pose(change, person.id, &mut left_out);
        let end = pose.as_ref().and_then(|(_, rests)| {
            change
                .write(SEATS)
                .insert(person.id, seat(Act::Comes, None));
            let (_, comes) = self.pose(change, person.id, &mut left_out)?;
            self.around.after(&mark, &comes, rests)
        });
        let seat = seat(Act::Stays, pose.map(|(id, _)| id));
        change.write(SEATS).insert(person.id, seat);
        let (spot, look) = end.unwrap_or((mark.spot, mark.look));
        self.around.put(change, person.id, spot, look);
        want(change, person.id, Wish::stand(Look::level(look)));
        let event = sat_down::Event {
            person: person.id,
            seat,
            left_out,
        };
        change.emit(AiEvent::from(event).into());
    }

    /// The animation that the files give somebody who sits or lies, as he is now.
    fn pose<E>(
        &self,
        change: &Change<'_, E>,
        person: FormId,
        left_out: &mut Vec<PoseLeftOut>,
    ) -> Option<(FormId, Arc<str>)>
    where
        A: Around<E>,
    {
        let holds = |conditions: &[_]| self.around.holds(change, person, conditions);
        self.idles.pick(change.forms(), holds, left_out)
    }

    /// Lets somebody stand who sits, at the mark at which he sat down, and gives where he is then. Whoever was put elsewhere
    /// by now stays there, and so does one whose piece is gone.
    pub(super) fn gets_up<E>(&self, change: &mut Change<'_, E>, person: &Person) -> Spot
    where
        A: Around<E>,
    {
        let Some(seat) = change.read(SEATS).get(person.id).copied() else {
            return person.spot;
        };
        change.write(SEATS).remove(person.id);
        let marks = self.around.marks(change, seat.furniture);
        let mark = marks.get(usize::from(seat.mark));
        // A mark that was moved since he took it does not pull him to its new place: he stays where he is.
        let mark = mark.filter(|mark| !moved(&seat, mark) && is_on(mark, person));
        let mark = mark.filter(|mark| self.around.put(change, person.id, mark.spot, mark.look));
        mark.map_or(person.spot, |mark| mark.spot)
    }
}

/// Whether somebody who has this mark is there, or a way of sitting down from it.
fn is_on(mark: &Mark, person: &Person) -> bool {
    let far = length(point(mark.spot.at), point(person.spot.at));
    mark.spot.space == person.spot.space && far <= SEAT
}

/// Whether the mark is not where it was when somebody took it: in another space, or farther than [`MOVED`]. One whose
/// place was not kept, as in a save from before version 2, counts as not moved, so that nobody stands up for that.
fn moved(seat: &Seat, mark: &Mark) -> bool {
    let Some(was) = seat.mark_at else {
        return false;
    };
    was.space != mark.spot.space || length(point(was.at), point(mark.spot.at)) > MOVED
}

#[cfg(test)]
mod tests;
