// SPDX-License-Identifier: GPL-3.0-only

//! What a script function gets of this domain.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, Refusal};
use nvsim_script::CallError;
use nvsim_script::capabilities::Quests;

use crate::stores::progress::{
    QUESTS, has_mark, highest_stage, mark_objective, mark_quest, no_objective, no_stage, set_stage,
};
use crate::stores::scripts::set_delay;
use crate::{Mark, ObjectiveMark, QuestEvent};

/// The bridge of the capability `quests`: a script changes the quests with the same functions as a command, through the
/// change of the tick in which it runs.
///
/// The numbers of a script are wider than those of a record. One that no stage and no objective can have is refused
/// like one that the quest does not have.
#[derive(Clone, Copy)]
pub struct ScriptQuests<'s, 'a, E>(&'s RefCell<Change<'a, E>>);

impl<'s, 'a, E> ScriptQuests<'s, 'a, E> {
    /// The bridge of a script that writes through this change.
    #[must_use]
    pub const fn new(script: &'s RefCell<Change<'a, E>>) -> Self {
        Self(script)
    }

    fn has(&self, quest: FormId, objective: i64, mark: ObjectiveMark) -> Result<bool, CallError> {
        let change = self.0.borrow();
        let has = objective_number(quest, objective).and_then(|number| {
            let of = (quest, number);
            has_mark(change.read(QUESTS), change.forms(), of, mark)
        });
        has.map_err(told)
    }
}

impl<E: From<QuestEvent>> ScriptQuests<'_, '_, E> {
    fn mark(
        &self,
        quest: FormId,
        objective: i64,
        mark: ObjectiveMark,
        on: bool,
    ) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        let done = objective_number(quest, objective)
            .and_then(|number| mark_objective(change, quest, number, mark, on));
        done.map_err(told)
    }
}

impl<E: From<QuestEvent>> Quests for ScriptQuests<'_, '_, E> {
    fn stage(&self, quest: FormId) -> Result<Option<i64>, CallError> {
        let change = self.0.borrow();
        let stage = highest_stage(change.read(QUESTS), change.forms(), quest);
        stage.map(|stage| stage.map(i64::from)).map_err(told)
    }

    fn set_stage(
        &mut self,
        quest: FormId,
        stage: i64,
        acting: Option<FormId>,
    ) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        let number = i16::try_from(stage).map_err(|_| no_stage(quest, stage));
        let done = number.and_then(|number| set_stage(change, quest, number, acting));
        done.map(|_| ()).map_err(told)
    }

    fn run(&mut self, quest: FormId, runs: bool) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        mark_quest(change, quest, Mark::Running, runs).map_err(told)
    }

    fn is_shown(&self, quest: FormId, objective: i64) -> Result<bool, CallError> {
        self.has(quest, objective, ObjectiveMark::Shown)
    }

    fn is_completed(&self, quest: FormId, objective: i64) -> Result<bool, CallError> {
        self.has(quest, objective, ObjectiveMark::Completed)
    }

    fn show(&mut self, quest: FormId, objective: i64, on: bool) -> Result<(), CallError> {
        self.mark(quest, objective, ObjectiveMark::Shown, on)
    }

    fn complete(&mut self, quest: FormId, objective: i64, on: bool) -> Result<(), CallError> {
        self.mark(quest, objective, ObjectiveMark::Completed, on)
    }

    fn set_delay(&mut self, quest: FormId, seconds: f32) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        set_delay(change, quest, seconds).map_err(told)
    }
}

fn objective_number(quest: FormId, objective: i64) -> Result<i32, Refusal> {
    i32::try_from(objective).map_err(|_| no_objective(quest, objective))
}

/// A script is told what the sender of a command is told.
#[allow(clippy::needless_pass_by_value)]
fn told(refusal: Refusal) -> CallError {
    CallError::Failed(refusal.to_string())
}
