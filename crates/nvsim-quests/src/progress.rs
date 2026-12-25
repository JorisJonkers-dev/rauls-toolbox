// SPDX-License-Identifier: GPL-3.0-only

//! How far a quest is.

use std::collections::{BTreeMap, BTreeSet};

use nvsim_core::{HashState, StateHash};
use nvsim_save::{SaveError, SectionReader, SectionWriter};

/// A mark of a quest. The numbers are those by which script functions name them: claim C1 of
/// `specs/quests/stages-and-objectives.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Mark {
    /// It runs.
    Running = 0,
    /// It was completed. It can still run: claim C7.
    Completed = 1,
    /// A topic can come back in a conversation between two people.
    RepeatsTopics = 2,
    /// Setting a stage again does everything again.
    RepeatsStages = 3,
    /// It is set running when the game is reset.
    StartsAtReset = 4,
    /// It is on the player's list of quests.
    Listed = 5,
    /// It has failed.
    Failed = 6,
}

impl Mark {
    const ALL: [Self; 7] = [
        Self::Running,
        Self::Completed,
        Self::RepeatsTopics,
        Self::RepeatsStages,
        Self::StartsAtReset,
        Self::Listed,
        Self::Failed,
    ];

    /// The mark with this number.
    #[must_use]
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }
}

/// The marks of a quest that are set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Marks(u8);

impl Marks {
    /// Whether this one is set.
    #[must_use]
    pub const fn has(self, mark: Mark) -> bool {
        self.0 & (1 << mark as u8) != 0
    }

    /// The same marks with this one set or not.
    #[must_use]
    pub const fn with(self, mark: Mark, on: bool) -> Self {
        let bit = 1 << mark as u8;
        Self(if on { self.0 | bit } else { self.0 & !bit })
    }
}

impl FromIterator<Mark> for Marks {
    fn from_iter<I: IntoIterator<Item = Mark>>(marks: I) -> Self {
        let marks = marks.into_iter();
        marks.fold(Self::default(), |marks, mark| marks.with(mark, true))
    }
}

/// A mark of an objective: claim C22.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ObjectiveMark {
    /// The player sees it.
    Shown = 0,
    /// It is done.
    Completed = 1,
}

/// How far an objective is. The two marks do not touch each other: the request `quest-objective-states`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Objective {
    /// Whether the player sees it.
    pub is_shown: bool,
    /// Whether it is done.
    pub is_completed: bool,
    /// The places in the list of the plugin of those targets whose conditions hold. Nothing when nobody has asked yet.
    pub targets: Option<Vec<u32>>,
}

impl Objective {
    /// Whether a mark is set.
    #[must_use]
    pub const fn has(&self, mark: ObjectiveMark) -> bool {
        match mark {
            ObjectiveMark::Shown => self.is_shown,
            ObjectiveMark::Completed => self.is_completed,
        }
    }

    /// Whether its targets are of use to anybody. That a completed one has none is a `[hypothesis]`: no page says it.
    #[must_use]
    pub const fn has_targets(&self) -> bool {
        self.is_shown && !self.is_completed
    }
}

/// How far a quest is, from the moment at which the game first meets it. Until then it is as its plugin has it.
///
/// The marks are here too, because a plugin that is changed later does not change them any more: claim C4.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Progress {
    /// Its marks.
    pub marks: Marks,
    /// Every stage that was reached.
    pub reached: BTreeSet<i16>,
    /// The objectives that were shown or completed.
    pub objectives: BTreeMap<i32, Objective>,
}

impl Progress {
    /// The stage as scripts read it: the highest that was ever set (claim C14). Nothing when none was, because no page
    /// says which number that is.
    #[must_use]
    pub fn stage(&self) -> Option<i16> {
        self.reached.last().copied()
    }

    /// Whether it runs.
    #[must_use]
    pub const fn is_running(&self) -> bool {
        self.marks.has(Mark::Running)
    }

    /// Sets a mark or takes it away. When the quest begins to run or stops, the targets of its objectives are asked for anew,
    /// because one that does not run leads nowhere.
    pub(crate) fn set(&mut self, mark: Mark, on: bool) {
        if mark == Mark::Running && self.is_running() != on {
            for objective in self.objectives.values_mut() {
                objective.targets = None;
            }
        }
        self.marks = self.marks.with(mark, on);
    }

    /// Whether it is over, well or badly. The test of a script for a completed quest gives this: claim C9.
    #[must_use]
    pub const fn is_over(&self) -> bool {
        self.marks.has(Mark::Completed) || self.marks.has(Mark::Failed)
    }

    /// Writes it into a save: the marks as `u8`, the stages, and the objectives with their two marks and their targets.
    pub(crate) fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.u8(self.marks.0);
        out.list(&self.reached, |out, stage| {
            out.i32(i32::from(*stage));
            Ok(())
        })?;
        out.list(&self.objectives, |out, (number, objective)| {
            out.i32(*number);
            out.bool(objective.is_shown);
            out.bool(objective.is_completed);
            out.bool(objective.targets.is_some());
            out.list(objective.targets.iter().flatten(), |out, place| {
                out.u32(*place);
                Ok(())
            })
        })
    }

    /// Reads what [`Progress::write`] wrote.
    pub(crate) fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let marks = input.u8()?;
        if marks >= 1 << Mark::ALL.len() {
            return Err(input.wrong("a quest has a mark that there is not"));
        }
        let reached = input.list(|input| {
            let stage = i16::try_from(input.i32()?);
            stage.map_err(|_| input.wrong("a stage has a number that is too large"))
        })?;
        let mut objectives = BTreeMap::new();
        input.list(|input| {
            let number = input.i32()?;
            let (is_shown, is_completed) = (input.bool()?, input.bool()?);
            let is_known = input.bool()?;
            let targets = input.list(SectionReader::u32)?;
            let objective = Objective {
                is_shown,
                is_completed,
                targets: is_known.then_some(targets),
            };
            if objectives.insert(number, objective).is_some() {
                return Err(input.wrong(format!("the objective {number} is there twice")));
            }
            Ok(())
        })?;
        Ok(Self {
            marks: Marks(marks),
            reached: reached.into_iter().collect(),
            objectives,
        })
    }
}

impl HashState for Progress {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.marks.0);
        hash.len(self.reached.len());
        for stage in &self.reached {
            hash.put(stage);
        }
        hash.len(self.objectives.len());
        for (number, objective) in &self.objectives {
            hash.put(number);
            hash.put(&objective.is_shown);
            hash.put(&objective.is_completed);
            hash.put(&objective.targets);
        }
    }
}
