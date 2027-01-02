// SPDX-License-Identifier: GPL-3.0-only

//! The capability `quests`: the stages and the objectives of quests.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;

use crate::CallError;

/// Asks and changes the quests, for a script.
///
/// It exists so that a script changes a quest with the functions that a command uses, and with their checks (D13 of
/// `docs/design/README.md`): the domain of the quests implements it. A number that no quest can have names nothing, and
/// is refused like one that is not there.
///
/// Every function returns [`CallError::Failed`] with the reason when there is no such quest, stage or objective, and
/// when the quest refuses. Nothing is changed then.
#[allow(clippy::missing_errors_doc)]
pub trait Quests {
    /// The highest stage that was ever set, or nothing when none was.
    fn stage(&self, quest: FormId) -> Result<Option<i64>, CallError>;

    /// Sets a stage, with the player whose action led to it.
    fn set_stage(
        &mut self,
        quest: FormId,
        stage: i64,
        acting: Option<FormId>,
    ) -> Result<(), CallError>;

    /// Starts a quest, or stops it.
    fn run(&mut self, quest: FormId, runs: bool) -> Result<(), CallError>;

    /// Whether the player sees an objective.
    fn is_shown(&self, quest: FormId, objective: i64) -> Result<bool, CallError>;

    /// Whether an objective is done.
    fn is_completed(&self, quest: FormId, objective: i64) -> Result<bool, CallError>;

    /// Shows an objective, or hides it.
    fn show(&mut self, quest: FormId, objective: i64, on: bool) -> Result<(), CallError>;

    /// Completes an objective, or takes that back.
    fn complete(&mut self, quest: FormId, objective: i64, on: bool) -> Result<(), CallError>;

    /// Sets the delay of the script of a quest in seconds, as `SetQuestDelay` does. The number is kept as it is
    /// given, also 0 and a negative one.
    fn set_delay(&mut self, quest: FormId, seconds: f32) -> Result<(), CallError>;
}

/// Knows no stage and no objective, and refuses nothing.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct NullQuests;

impl Quests for NullQuests {
    fn stage(&self, _: FormId) -> Result<Option<i64>, CallError> {
        Ok(None)
    }

    fn set_stage(&mut self, _: FormId, _: i64, _: Option<FormId>) -> Result<(), CallError> {
        Ok(())
    }

    fn run(&mut self, _: FormId, _: bool) -> Result<(), CallError> {
        Ok(())
    }

    fn is_shown(&self, _: FormId, _: i64) -> Result<bool, CallError> {
        Ok(false)
    }

    fn is_completed(&self, _: FormId, _: i64) -> Result<bool, CallError> {
        Ok(false)
    }

    fn show(&mut self, _: FormId, _: i64, _: bool) -> Result<(), CallError> {
        Ok(())
    }

    fn complete(&mut self, _: FormId, _: i64, _: bool) -> Result<(), CallError> {
        Ok(())
    }

    fn set_delay(&mut self, _: FormId, _: f32) -> Result<(), CallError> {
        Ok(())
    }
}

/// Keeps what it was told, gives it back when it is asked, and refuses nothing.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RecordingQuests {
    /// The stages in the order in which they were set, each with the player whose action led to it.
    pub stages: Vec<(FormId, i64, Option<FormId>)>,
    /// The quests that were started, and those that were stopped.
    pub runs: BTreeMap<FormId, bool>,
    /// The objectives that were shown, and those that were hidden.
    pub shown: BTreeMap<(FormId, i64), bool>,
    /// The objectives that were completed, and those for which that was taken back.
    pub completed: BTreeMap<(FormId, i64), bool>,
    /// The delays that were set for the scripts of quests, by quest.
    pub delays: BTreeMap<FormId, f32>,
}

impl Quests for RecordingQuests {
    fn stage(&self, quest: FormId) -> Result<Option<i64>, CallError> {
        let of_it = self.stages.iter().filter(|(of, ..)| *of == quest);
        Ok(of_it.map(|(_, stage, _)| *stage).max())
    }

    fn set_stage(
        &mut self,
        quest: FormId,
        stage: i64,
        acting: Option<FormId>,
    ) -> Result<(), CallError> {
        self.stages.push((quest, stage, acting));
        Ok(())
    }

    fn run(&mut self, quest: FormId, runs: bool) -> Result<(), CallError> {
        self.runs.insert(quest, runs);
        Ok(())
    }

    fn is_shown(&self, quest: FormId, objective: i64) -> Result<bool, CallError> {
        Ok(self.shown.get(&(quest, objective)) == Some(&true))
    }

    fn is_completed(&self, quest: FormId, objective: i64) -> Result<bool, CallError> {
        Ok(self.completed.get(&(quest, objective)) == Some(&true))
    }

    fn show(&mut self, quest: FormId, objective: i64, on: bool) -> Result<(), CallError> {
        self.shown.insert((quest, objective), on);
        Ok(())
    }

    fn complete(&mut self, quest: FormId, objective: i64, on: bool) -> Result<(), CallError> {
        self.completed.insert((quest, objective), on);
        Ok(())
    }

    fn set_delay(&mut self, quest: FormId, seconds: f32) -> Result<(), CallError> {
        self.delays.insert(quest, seconds);
        Ok(())
    }
}
