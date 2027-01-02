// SPDX-License-Identifier: GPL-3.0-only

//! The quests, and what quests and conversations ask of the game around them.

pub use nvsim_quests::{QuestCommand as Command, QuestEvent as Event};

use std::sync::Arc;

use nvdata_resolve::FormId;
use nvsim_conditions::{Question, Reach, Unanswered};
use nvsim_core::Change;
use nvsim_quests::stores::progress::{QUESTS, progress};
use nvsim_quests::{
    Around, Mark, ObjectiveMark, Progress, QuestScripts, Quests, QuestsSection, Script,
};
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::{FunctionTable, Players, run_once, run_quest};

use super::script::References;
use crate::Parts;
use crate::parts::{Answers, Given, Kept, Phase};

/// The game, for quests and conversations.
pub(super) struct ByGame {
    answers: Arc<Answers>,
    functions: Arc<FunctionTable>,
}

impl ByGame {
    pub(super) fn of(given: Given<'_>) -> Self {
        Self {
            answers: Arc::clone(given.answers),
            functions: Arc::clone(given.functions),
        }
    }
}

impl Around for ByGame {
    type Event = crate::Event;

    fn ask(
        &self,
        change: &Change<'_, crate::Event>,
        question: &Question,
    ) -> Result<f32, Unanswered> {
        let answer = self.answers.get(&question.function);
        answer.ok_or(Unanswered::UnknownFunction)?(change, question)
    }

    fn global(&self, change: &Change<'_, crate::Event>, global: FormId) -> Option<f32> {
        change.read(GLOBALS).get(global).copied()
    }

    fn reach(
        &self,
        _: &Change<'_, crate::Event>,
        _: FormId,
        _: Reach,
    ) -> Result<Option<FormId>, Unanswered> {
        Err(Unanswered::UnknownFunction)
    }

    fn run(&self, change: &mut Change<'_, crate::Event>, script: &Script) -> Result<(), String> {
        let (owner, players) = (&script.owner, script.who_plays());
        let ran = run_once::<References>(change, &self.functions, owner, script.on, &players);
        ran.map_err(|stop| stop.to_string())
    }

    fn ticks_per_second(&self, change: &Change<'_, crate::Event>) -> u32 {
        nvsim_time::stores::rate::rate(change).per_second().get()
    }

    fn run_quest_script(
        &self,
        change: &mut Change<'_, crate::Event>,
        quest: FormId,
        players: &Players,
    ) -> u32 {
        run_quest::<References>(change, &self.functions, quest, players)
    }
}

/// How far the quest is that a condition names first. One that no plugin has did not begin.
fn named(change: &Change<'_, crate::Event>, question: &Question) -> Progress {
    let quest = question.parameters[0].form;
    let found = quest.and_then(|quest| progress(change.read(QUESTS), change.forms(), quest));
    found.unwrap_or_default()
}

/// Whether the stage was reached that a condition names second.
fn is_stage_done(change: &Change<'_, crate::Event>, question: &Question) -> bool {
    let stage = i16::try_from(question.parameters[1].raw);
    let reached = named(change, question).reached;
    stage.is_ok_and(|stage| reached.contains(&stage))
}

/// Whether the objective has a mark whose number a condition names second.
fn objective_is(
    change: &Change<'_, crate::Event>,
    question: &Question,
    mark: ObjectiveMark,
) -> bool {
    let number = question.parameters[1].raw.cast_signed();
    let objectives = named(change, question).objectives;
    let objective = objectives.get(&number);
    objective.is_some_and(|objective| objective.has(mark))
}

/// What a function gives that asks whether something is so.
pub(super) const fn yes(is_so: bool) -> f32 {
    if is_so { 1.0 } else { 0.0 }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_quests::functions::register(&mut parts.functions);
    nvsim_quests::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_quests::stores::register);
    let quests = |given: Given<'_>| Some(Box::new(Quests(ByGame::of(given))) as Box<_>);
    parts.systems_from.push((Phase::Quests, quests));
    // The scripts of the quests run in the phase of the scripts of the world, after them. There is no system when no
    // quest names a script, and then the scripts of the world are there, because a quest script is a script.
    let scripts = |given: Given<'_>| {
        QuestScripts::of(ByGame::of(given), given.forms).map(|system| Box::new(system) as Box<_>)
    };
    parts.systems_from.push((Phase::Scripts, scripts));
    parts.answer([
        ("GetQuestRunning", 56, |change, question| {
            Ok(yes(named(change, question).is_running()))
        }),
        ("GetStage", 58, |change, question| {
            // No page says what a quest gives that reached no stage; 0 is a `[hypothesis]`.
            Ok(named(change, question).stage().unwrap_or_default().into())
        }),
        ("GetStageDone", 59, |change, question| {
            Ok(yes(is_stage_done(change, question)))
        }),
        ("GetObjectiveCompleted", 420, |change, question| {
            let mark = ObjectiveMark::Completed;
            Ok(yes(objective_is(change, question, mark)))
        }),
        ("GetObjectiveDisplayed", 421, |change, question| {
            let mark = ObjectiveMark::Shown;
            Ok(yes(objective_is(change, question, mark)))
        }),
        ("GetQuestCompleted", 546, |change, question| {
            Ok(yes(named(change, question).marks.has(Mark::Completed)))
        }),
    ]);
    parts.sections.push(Kept {
        // The character of a player can be made in play, and then it has to be there first.
        comes_last: true,
        ..Kept::of::<QuestsSection>()
    });
}
