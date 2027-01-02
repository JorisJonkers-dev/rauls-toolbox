// SPDX-License-Identifier: GPL-3.0-only

//! How far every quest is, and everything that changes it.
//!
//! Commands and scripts call the same functions. Each looks at everything first and writes after that, so it happens whole
//! or not at all. The claims are those of `specs/quests/stages-and-objectives.md`.

use std::fmt::Display;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Forms, Refusal, Start, Store, StoreKey};

use crate::events::{objective, quest, stage};
use crate::forms::quest::{Quest, quest as quest_form};
use crate::stores::players::if_here;
use crate::stores::scripts::running_changed;
use crate::stores::waiting::{Due, WAITING, Waiting, waiting, with_waiting};
use crate::{Mark, ObjectiveMark, Progress, QuestEvent};

/// Every quest that the game has met. One without an entry is as its plugin has it.
pub const QUESTS: StoreKey<Progress> = StoreKey::new("quests.progress");

/// How many stages can follow from one, each set by the script of the one before, when a quest repeats its stages. Without
/// it a stage that sets itself would never end. A quest that does not repeat them ends by itself, because each stage is
/// reached once.
const DEEPEST: u32 = 100;

/// How many stages can wait at once.
const MOST_WAITING: usize = 10_000;

/// How many of them can be stages of one quest, so that a quest that floods the others does not stop them.
const MOST_OF_QUEST: usize = 1_000;

/// Adds the store of this file. The build calls it. A quest with the mark Start Game Enabled runs from the start, also in
/// a saved game that did not have the quest: claim C2.
pub fn register(start: &mut Start<'_>) {
    let forms = start.forms();
    let met = forms.ids_of::<Quest>().filter_map(|id| {
        let quest = quest_form(forms, id)?;
        quest.marks.has(Mark::Running).then(|| (id, met(quest)))
    });
    let met: Vec<_> = met.collect();
    start.store(QUESTS, met);
}

/// A quest that the game meets now.
fn met(quest: &Quest) -> Progress {
    Progress {
        marks: quest.marks,
        ..Progress::default()
    }
}

/// How far a quest is, also when the game has not met it yet. Nothing when there is no such quest.
#[must_use]
pub fn progress(quests: &Store<Progress>, forms: Forms<'_>, quest: FormId) -> Option<Progress> {
    let form = quest_form(forms, quest)?;
    Some(quests.get(quest).cloned().unwrap_or_else(|| met(form)))
}

/// Whether a quest runs, also when the game has not met it yet. One that is not there does not.
#[must_use]
pub fn is_running(quests: &Store<Progress>, forms: Forms<'_>, quest: FormId) -> bool {
    quests.get(quest).map_or_else(
        || quest_form(forms, quest).is_some_and(|form| form.marks.has(Mark::Running)),
        Progress::is_running,
    )
}

/// The highest stage of a quest that was ever set: claim C14. Nothing when none was.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such quest.
pub fn highest_stage(
    quests: &Store<Progress>,
    forms: Forms<'_>,
    quest: FormId,
) -> Result<Option<i16>, Refusal> {
    match quests.get(quest) {
        Some(now) => Ok(now.stage()),
        None if quest_form(forms, quest).is_some() => Ok(None),
        None => Err(no_quest(quest)),
    }
}

/// Whether an objective is shown, or whether it is completed. One that nobody has touched is neither.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such quest or objective.
pub fn has_mark(
    quests: &Store<Progress>,
    forms: Forms<'_>,
    (quest, objective): (FormId, i32),
    mark: ObjectiveMark,
) -> Result<bool, Refusal> {
    let form = quest_form(forms, quest).ok_or_else(|| no_quest(quest))?;
    if !form.objectives.contains_key(&objective) {
        return Err(no_objective(quest, objective));
    }
    let now = quests
        .get(quest)
        .and_then(|now| now.objectives.get(&objective));
    Ok(now.is_some_and(|now| now.has(mark)))
}

/// Sets a mark of a quest or takes it away. This is how a quest is started, stopped, completed and failed.
///
/// A quest that is completed or failed goes on running until somebody stops it: claim C7, which another page contradicts
/// (claim C8), with the request `quest-complete-stage`. Failing does not complete it as well: no page says it (claim C9).
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such quest.
pub fn mark_quest<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    quest: FormId,
    mark: Mark,
    on: bool,
) -> Result<(), Refusal> {
    let mut now = need(change, quest)?;
    if now.marks.has(mark) != on {
        now.set(mark, on);
        change.write(QUESTS).insert(quest, now);
        if mark == Mark::Running {
            running_changed(change, quest, on);
        }
        say(change, quest::Event { quest, mark, on });
    }
    Ok(())
}

/// Sets a stage for all players, and starts the quest when it does not run (claim C5). What the stage starts is done
/// later in the same tick, with `acting` as the player whose action led to it.
///
/// Returns whether that changed anything. A stage that was reached already is not reached again (claim C15), so of two
/// players who do it in one tick the second changes nothing. In a quest with the mark for it, a stage is reached again
/// each time.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such quest or stage, when stages of this quest set each other without
/// an end, or when too many stages wait. Nothing is changed then.
pub fn set_stage<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    quest: FormId,
    stage: i16,
    acting: Option<FormId>,
) -> Result<bool, Refusal> {
    let mut now = need(change, quest)?;
    let form = quest_form(change.forms(), quest);
    let entries = form.and_then(|form| form.stages.get(&stage));
    let Some(entries) = entries.map(Vec::len) else {
        return Err(no_stage(quest, stage));
    };
    let again = now.reached.contains(&stage);
    if again && !now.marks.has(Mark::RepeatsStages) {
        return Ok(false);
    }
    let due = waiting(change.read(WAITING));
    let depth = due.map_or(0, |due| due.running);
    if again && depth >= DEEPEST {
        let reason = format!("stages of the quest {quest} set each other without an end");
        return Err(impossible(reason));
    }
    let is_full = |due: &Waiting| {
        let own = || due.stages.iter().filter(|due| due.quest == quest).count();
        // They are counted only when there are enough of all quests.
        due.stages.len() >= MOST_WAITING
            || (due.stages.len() >= MOST_OF_QUEST && own() >= MOST_OF_QUEST)
    };
    if due.is_some_and(is_full) {
        return Err(impossible("too many stages wait already".to_owned()));
    }
    let acting = if_here(change, acting);
    let starts = !now.is_running();
    now.set(Mark::Running, true);
    now.reached.insert(stage);
    change.write(QUESTS).insert(quest, now);
    if starts {
        running_changed(change, quest, true);
        let (mark, on) = (Mark::Running, true);
        say(change, quest::Event { quest, mark, on });
    }
    say(
        change,
        stage::Event {
            quest,
            stage,
            acting,
        },
    );
    if entries > 0 {
        let due = Due {
            quest,
            stage,
            entry: 0,
            acting,
            depth: depth.saturating_add(1),
        };
        with_waiting(change, |waiting| waiting.stages.push_back(due));
    }
    Ok(true)
}

/// Shows an objective, hides it, completes it or takes that back. The two marks do not touch each other: the request
/// `quest-objective-states`.
///
/// Showing one starts the quest (claim C5) and puts it on the player's list of quests (`[hypothesis]`, claim C24, with
/// the same request).
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such quest or objective.
pub fn mark_objective<E: From<QuestEvent>>(
    change: &mut Change<'_, E>,
    quest: FormId,
    objective: i32,
    mark: ObjectiveMark,
    on: bool,
) -> Result<(), Refusal> {
    let mut now = need(change, quest)?;
    let form = quest_form(change.forms(), quest);
    if form.is_none_or(|form| !form.objectives.contains_key(&objective)) {
        return Err(no_objective(quest, objective));
    }
    let entry = now.objectives.entry(objective).or_default();
    if entry.has(mark) == on {
        return Ok(());
    }
    match mark {
        ObjectiveMark::Shown => entry.is_shown = on,
        ObjectiveMark::Completed => entry.is_completed = on,
    }
    // They are asked for anew, later in this tick.
    entry.targets = None;
    let mut sets = Vec::new();
    if mark == ObjectiveMark::Shown && on {
        sets = vec![Mark::Running, Mark::Listed];
        sets.retain(|mark| !now.marks.has(*mark));
    }
    for mark in &sets {
        now.set(*mark, true);
    }
    change.write(QUESTS).insert(quest, now);
    for mark in sets {
        let on = true;
        if mark == Mark::Running {
            running_changed(change, quest, true);
        }
        say(change, quest::Event { quest, mark, on });
    }
    let event = objective::Event {
        quest,
        objective,
        mark,
        on,
    };
    say(change, event);
    Ok(())
}

fn need<E>(change: &Change<'_, E>, quest: FormId) -> Result<Progress, Refusal> {
    let now = progress(change.read(QUESTS), change.forms(), quest);
    now.ok_or_else(|| no_quest(quest))
}

pub(crate) fn no_quest(quest: FormId) -> Refusal {
    impossible(format!("there is no quest {quest}"))
}

/// The number can be one that no stage can have.
pub(crate) fn no_stage(quest: FormId, stage: impl Display) -> Refusal {
    impossible(format!("the quest {quest} has no stage {stage}"))
}

/// The number can be one that no objective can have.
pub(crate) fn no_objective(quest: FormId, objective: impl Display) -> Refusal {
    impossible(format!("the quest {quest} has no objective {objective}"))
}

/// Says what happened.
pub(crate) fn say<E: From<QuestEvent>>(change: &mut Change<'_, E>, event: impl Into<QuestEvent>) {
    change.emit(event.into().into());
}

pub(crate) fn impossible(reason: String) -> Refusal {
    Refusal::Impossible { reason }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{mark_objective, mark_quest, set_stage};
    use crate::testing::{Game, bare, of, stage as begin};

    const STARTS: u32 = 0x10;
    const LATER: u32 = 0x11;
    const EMPTY: u32 = 0x12;

    fn game() -> Game {
        let quest = |local, marks| bare(*b"QUST", local).sub(b"DATA", &[marks, 0]);
        let later = begin(begin(quest(LATER, 0), 5), 9).sub(b"QOBJ", &1_i32.to_le_bytes());
        Game::of(&[begin(quest(STARTS, 1), 1), later, quest(EMPTY, 0)])
    }

    fn marks(quest: u32, mark: Mark, on: bool) -> mark_quest::Command {
        let quest = of(quest);
        mark_quest::Command { quest, mark, on }
    }

    fn sets(quest: u32, stage: i16) -> set_stage::Command {
        let quest = of(quest);
        let acting = None;
        set_stage::Command {
            quest,
            stage,
            acting,
        }
    }

    fn objective(
        quest: u32,
        objective: i32,
        mark: ObjectiveMark,
        on: bool,
    ) -> mark_objective::Command {
        let quest = of(quest);
        mark_objective::Command {
            quest,
            objective,
            mark,
            on,
        }
    }

    #[test]
    fn a_quest_that_starts_with_the_game_runs_and_the_others_wait_for_somebody() {
        let mut game = game();
        assert_eq!(game.stores().get(QUESTS).len(), 1);
        assert!(game.has(STARTS, Mark::Running) && game.has(STARTS, Mark::StartsAtReset));
        assert_eq!(game.progress(STARTS).stage(), None);
        game.does(sets(LATER, 9)).unwrap();
        assert!(game.has(LATER, Mark::Running), "a stage starts it");
        assert!(
            !game.has(LATER, Mark::Listed),
            "only an objective puts it on the list"
        );
        game.does(sets(LATER, 5)).unwrap();
        assert_eq!(
            game.progress(LATER).stage(),
            Some(9),
            "the highest one counts"
        );
        game.does(marks(LATER, Mark::Completed, true)).unwrap();
        game.does(marks(LATER, Mark::Running, false)).unwrap();
        let now = game.progress(LATER);
        assert!(!now.is_running() && now.is_over());
        // A stage that was reached already does not start it again.
        game.does(sets(LATER, 5)).unwrap();
        assert!(!game.has(LATER, Mark::Running));
        let before = game.sim.world().events().end();
        game.does(marks(LATER, Mark::Running, false)).unwrap();
        assert_eq!(
            game.sim.world().events().end(),
            before,
            "nothing changed, so nothing is said"
        );
    }

    #[test]
    fn the_two_marks_of_an_objective_do_not_touch_each_other() {
        use ObjectiveMark::{Completed, Shown};
        let mut game = game();
        game.does(objective(LATER, 1, Completed, true)).unwrap();
        assert!(!game.has(LATER, Mark::Running) && !game.has(LATER, Mark::Listed));
        game.does(objective(LATER, 1, Shown, true)).unwrap();
        assert!(game.has(LATER, Mark::Running) && game.has(LATER, Mark::Listed));
        game.does(objective(LATER, 1, Shown, false)).unwrap();
        let now = &game.progress(LATER).objectives[&1];
        assert!(now.is_completed && !now.is_shown);
        assert!(
            game.has(LATER, Mark::Listed),
            "hiding it leaves the quest on the list"
        );
    }

    #[test]
    fn what_is_not_there_is_refused_with_the_reason_and_changes_nothing() {
        let mut game = game();
        let refusals = [
            (
                game.does(sets(EMPTY, 1)),
                "the quest 00000012 has no stage 1",
            ),
            (game.does(sets(LATER, 6)), "has no stage 6"),
            (game.does(sets(0x99, 1)), "there is no quest 00000099"),
            (
                game.does(marks(0x99, Mark::Running, true)),
                "there is no quest",
            ),
            (
                game.does(objective(LATER, 2, ObjectiveMark::Shown, true)),
                "has no objective 2",
            ),
        ];
        for (refusal, told) in refusals {
            let refusal = refusal.unwrap_err();
            assert!(refusal.contains(told), "{refusal}");
        }
        assert_eq!(game.sim.world().events().end(), nvsim_core::EventSeq(0));
        assert_eq!(game.stores().get(QUESTS).len(), 1);
    }
}
