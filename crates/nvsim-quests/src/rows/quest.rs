// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a quest.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::forms::quest::quest as quest_form;
use crate::stores::progress::QUESTS;
use crate::{Marks, Progress};

/// A quest that the game has met. The texts are in the form of the quest, by the same numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestRow {
    /// Its marks. [`Mark::Listed`](crate::Mark::Listed) says whether it is on the player's list.
    pub marks: Marks,
    /// Every stage that was reached, from the lowest number to the highest.
    pub reached: Vec<i16>,
    /// The objectives that were shown or completed, in the order of their numbers.
    pub objectives: Vec<ObjectiveRow>,
}

/// An objective of a [`QuestRow`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveRow {
    /// Its number.
    pub number: i32,
    /// Whether the player sees it.
    pub is_shown: bool,
    /// Whether it is done.
    pub is_completed: bool,
    /// Where it leads now.
    pub targets: Vec<TargetRow>,
}

/// Where a marker belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetRow {
    /// The placed object or person.
    pub reference: FormId,
    /// Whether the marker on the compass ignores locks.
    pub ignores_locks: bool,
}

impl Projection for QuestRow {
    type Value = Progress;
    type Row = Self;

    const STORE: StoreKey<Progress> = QUESTS;

    fn row(id: FormId, progress: &Progress, forms: Forms<'_>) -> Self {
        let form = quest_form(forms, id);
        let objectives = progress.objectives.iter().map(|(number, objective)| {
            let goal = form.and_then(|form| form.objectives.get(number));
            let targets = objective.targets.iter().flatten().filter_map(|place| {
                let target = goal?.targets.get(usize::try_from(*place).ok()?)?;
                Some(TargetRow {
                    reference: target.reference,
                    ignores_locks: target.ignores_locks,
                })
            });
            ObjectiveRow {
                number: *number,
                is_shown: objective.is_shown,
                is_completed: objective.is_completed,
                targets: targets.collect(),
            }
        });
        Self {
            marks: progress.marks,
            reached: progress.reached.iter().copied().collect(),
            objectives: objectives.collect(),
        }
    }
}
