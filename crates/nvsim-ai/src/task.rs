// SPDX-License-Identifier: GPL-3.0-only

//! [`Task`]: something that a person does, and [`choose`]: which one of a list it is.

use nvdata_resolve::FormId;
use nvsim_conditions::{Condition, Doubt};
use nvsim_time::Clock;

use crate::schedule::Schedule;

/// Something that a person does, as a record has it.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// What it is.
    pub kind: Kind,
    /// When.
    pub schedule: Schedule,
    /// What has to hold besides.
    pub conditions: Vec<Condition>,
    /// Where.
    pub place: Place,
}

/// What a person does in a task: `[documented]`, claim C14 of `specs/actors/tasks-of-a-person.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Eats at a place. A first version does it only at a piece of furniture: claims C32 and C33 of
    /// `specs/actors/tasks-of-a-person.md`.
    Eat,
    /// Sleeps at a place. A first version does it only at a piece of furniture: the same claims.
    Sleep,
    /// Walks about in a place, and stands in one that has no width.
    Wander,
    /// Goes to a place.
    Travel,
    /// Uses something at a place. A first version does it only at a piece of furniture, and nothing is
    /// held or used there yet: the same claims.
    UseItemAt,
    /// Goes from marker to marker.
    Patrol,
    /// Nobody can do this yet. It is the number of the record.
    Other(u8),
}

/// Where a task is done: `[documented]`, claim C11 of the same page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// What is in its middle.
    pub near: Near,
    /// How far it reaches from there.
    pub radius: f32,
}

/// What is in the middle of a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Near {
    /// This reference.
    Reference(FormId),
    /// This cell, which is the whole place.
    Cell(FormId),
    /// Where the person is when the task begins.
    Here,
    /// Where he was put first.
    Home,
    /// His linked reference.
    Linked,
    /// Nobody finds this yet: a thing of some base form or of some type, or the place of the task itself. It is the number
    /// of the record.
    Other(i64),
}

/// What a person does from now on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Choice {
    /// The task. Without one the person stands where he is.
    pub task: Option<FormId>,
    /// The tasks before it whose turn it was, and that nobody can do yet.
    pub left_out: Vec<LeftOut>,
}

/// A task whose turn it was, and that was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftOut {
    /// The task.
    pub task: FormId,
    /// Why.
    pub why: WhyNot,
}

/// Why a task was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhyNot {
    /// No plugin has it, or its record is damaged.
    Missing,
    /// Nobody can do a task of this kind yet.
    Kind(u8),
    /// Nobody can find a place of this kind yet.
    Place(i64),
    /// A task to eat, to sleep or to use something is taken only when its place is a piece of furniture,
    /// and this one is not: claim C33 of `specs/actors/tasks-of-a-person.md`.
    NoFurniture,
    /// A task to eat, to sleep or to use something is taken only when its piece has a mark that can be used, and this
    /// one has none: no model that can be read, or all of its marks are switched off.
    NoMark,
    /// The reference that is its place is not there: its plugin is gone, the person has no linked reference,
    /// or it is switched off.
    Nowhere,
    /// Nobody can say whether its conditions hold.
    Doubt(Doubt),
}

/// The first task of a list whose schedule and whose conditions hold. The tasks behind it are not looked at.
///
/// That is a `[hypothesis]`: claim C3 of `specs/actors/tasks-of-a-person.md`, with the request `actor-task-choice`. When
/// none holds, the person stands (claim C5, the same request).
///
/// A task that nobody can do yet is left out by its name, and the next one is asked. A person then does something that comes
/// later in his list, which is better than nothing and can be told apart from it. `has_place` says why a task whose turn it
/// was is not taken, when its place is nowhere, no piece of furniture, or a piece without a mark that can be used.
pub fn choose<'t>(
    list: &[FormId],
    task: impl Fn(FormId) -> Option<&'t Task>,
    clock: &Clock,
    mut holds: impl FnMut(&[Condition]) -> Result<bool, Doubt>,
    has_place: impl Fn(&Task) -> Result<(), WhyNot>,
) -> Choice {
    let mut left_out = Vec::new();
    for &id in list {
        let why = match task(id) {
            None => WhyNot::Missing,
            Some(task) if !task.schedule.holds(clock) => continue,
            Some(task) => match holds(&task.conditions) {
                Ok(false) => continue,
                Err(doubt) => WhyNot::Doubt(doubt),
                Ok(true) => match (task.kind, task.place.near) {
                    (Kind::Other(kind), _) => WhyNot::Kind(kind),
                    (_, Near::Other(place)) => WhyNot::Place(place),
                    _ => {
                        if let Err(why) = has_place(task) {
                            why
                        } else {
                            return Choice {
                                task: Some(id),
                                left_out,
                            };
                        }
                    }
                },
            },
        };
        left_out.push(LeftOut { task: id, why });
    }
    let task = None;
    Choice { task, left_out }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use nvsim_conditions::Unanswered;
    use nvsim_testkit::id;

    use super::*;

    /// A task whose list of conditions is as long as `asks` says.
    fn task(kind: Kind, near: Near, hour: i8) -> Task {
        Task {
            kind,
            schedule: Schedule {
                hour,
                hours: 1,
                ..Schedule::ALWAYS
            },
            conditions: Vec::new(),
            place: Place { near, radius: 0.0 },
        }
    }

    fn list(tasks: &[(u32, Task)]) -> BTreeMap<FormId, Task> {
        let tasks = tasks.iter();
        tasks
            .map(|(local, task)| (id(0, *local), task.clone()))
            .collect()
    }

    /// What is chosen in the first hour. The conditions of the tasks are asked in their order.
    fn chosen(tasks: &[(u32, Task)], answers: &[Result<bool, Doubt>]) -> Choice {
        let list = list(tasks);
        let mut answers = answers.iter().copied();
        // One that is on the list and that no plugin has.
        let ids: Vec<_> = std::iter::once(id(0, 1))
            .chain(list.keys().copied())
            .collect();
        let holds = |_: &[Condition]| answers.next().expect("asked too often");
        let has_place = |task: &Task| {
            if matches!(task.place.near, Near::Reference(gone) if gone == id(0, 0x99)) {
                Err(WhyNot::Nowhere)
            } else {
                Ok(())
            }
        };
        let choice = choose(
            &ids,
            |id| list.get(&id),
            &Clock::default(),
            holds,
            has_place,
        );
        assert_eq!(answers.next(), None, "asked too seldom");
        choice
    }

    fn left_out(local: u32, why: WhyNot) -> LeftOut {
        let task = id(0, local);
        LeftOut { task, why }
    }

    #[test]
    fn the_first_task_that_holds_is_taken_and_nobody_looks_behind_it() {
        let tasks = [
            (2, task(Kind::Travel, Near::Here, 5)),
            (3, task(Kind::Wander, Near::Here, 0)),
            (4, task(Kind::Patrol, Near::Linked, 0)),
            (5, task(Kind::Other(3), Near::Here, 0)),
        ];
        // The first is for a later hour, so it is not asked for its conditions.
        let choice = chosen(&tasks, &[Ok(false), Ok(true)]);
        assert_eq!(choice.task, Some(id(0, 4)));
        assert_eq!(choice.left_out, [left_out(1, WhyNot::Missing)]);
    }

    #[test]
    fn what_nobody_can_do_yet_is_left_out_by_name_when_it_is_its_turn() {
        let doubt = Doubt {
            place: 1,
            function: 9,
            why: Unanswered::UnknownFunction,
        };
        let tasks = [
            (2, task(Kind::Other(12), Near::Here, 0)),
            (3, task(Kind::Other(3), Near::Here, 7)),
            (4, task(Kind::Travel, Near::Other(5), 0)),
            (5, task(Kind::Travel, Near::Here, 0)),
            (6, task(Kind::Travel, Near::Home, 0)),
        ];
        let choice = chosen(&tasks, &[Ok(true), Ok(true), Err(doubt), Ok(true)]);
        let expected = [
            left_out(1, WhyNot::Missing),
            left_out(2, WhyNot::Kind(12)),
            left_out(4, WhyNot::Place(5)),
            left_out(5, WhyNot::Doubt(doubt)),
        ];
        assert_eq!(choice.left_out, expected);
        assert_eq!(choice.task, Some(id(0, 6)));
    }

    #[test]
    fn when_no_task_holds_there_is_none() {
        let tasks = [(2, task(Kind::Wander, Near::Here, 0))];
        assert_eq!(chosen(&tasks, &[Ok(false)]).task, None);
        assert_eq!(chosen(&[], &[]).task, None);
    }

    #[test]
    fn a_task_whose_place_is_no_piece_of_furniture_is_left_out_with_that_reason() {
        // A Sleep whose place is where he stands: has_place says why, and the next task is asked.
        let tasks = [
            (2, task(Kind::Sleep, Near::Here, 0)),
            (3, task(Kind::Travel, Near::Here, 0)),
        ];
        let list = list(&tasks);
        let mut answers = [Ok(true), Ok(true)].into_iter();
        let holds = |_: &[Condition]| answers.next().expect("asked too often");
        let has_place = |task: &Task| match task.kind {
            Kind::Sleep => Err(WhyNot::NoFurniture),
            _ => Ok(()),
        };
        let ids: Vec<_> = list.keys().copied().collect();
        let choice = choose(
            &ids,
            |id| list.get(&id),
            &Clock::default(),
            holds,
            has_place,
        );
        assert_eq!(choice.task, Some(id(0, 3)));
        assert_eq!(choice.left_out, [left_out(2, WhyNot::NoFurniture)]);
    }
}
