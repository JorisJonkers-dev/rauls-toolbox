// SPDX-License-Identifier: GPL-3.0-only

//! Which line is said, and what the player can answer.

use std::collections::{BTreeMap, BTreeSet};

use nvbase_digest::Sha256Hasher;
use nvdata_resolve::FormId;
use nvsim_conditions::{Asked, Condition, Doubt};
use nvsim_core::Change;
use nvsim_quests::forms::quest::Quest;
use nvsim_quests::holds_for;
use nvsim_quests::stores::progress::{QUESTS, is_running};

use crate::events::passed::Why;
use crate::forms::line::{Line, LineMark};
use crate::forms::topic::Topic;
use crate::lines::{HOME, LINES};
use crate::stores::said::SAID;
use crate::{Answer, Talking};

/// The most answers that are open at once. A mod can give a line any number of choices, and nobody reads more.
const MOST_ANSWERS: usize = 256;

/// How many reasons are kept of one look for a line. Without a limit a list of topics with a function that nobody knows
/// would fill the event log.
const MOST_REASONS: usize = 32;

/// A look at the lines, for one conversation at one moment.
pub(crate) struct Look<'l, 'c, A: Talking> {
    pub around: &'l A,
    pub change: &'l Change<'c, A::Event>,
    pub speaker: FormId,
    pub leader: Option<FormId>,
    /// Whether the conditions of a quest hold. Every line of the quest needs it.
    quests: BTreeMap<FormId, bool>,
    /// The lines that nobody can judge.
    pub passed: Vec<(FormId, Why)>,
}

impl<'l, 'c, A: Talking> Look<'l, 'c, A> {
    pub const fn new(
        around: &'l A,
        change: &'l Change<'c, A::Event>,
        speaker: FormId,
        leader: Option<FormId>,
    ) -> Self {
        Self {
            around,
            change,
            speaker,
            leader,
            quests: BTreeMap::new(),
            passed: Vec::new(),
        }
    }

    /// The line of a topic that is said now: the one whose text the player has chosen, when it still can be said, or else
    /// one that can. `None` when there is none.
    pub fn line(&mut self, topic: FormId, offered: Option<FormId>) -> Option<FormId> {
        if let Some(id) = offered
            && let Some(line) = self.change.forms().get::<Line>(id)
            && self.can_be_said(id, line)
        {
            return offered;
        }
        let passing = self.passing(topic);
        if passing.len() < 2 {
            return passing.first().copied();
        }
        let place = self.draw(topic, passing.len());
        passing.get(place).copied()
    }

    /// What the player can answer after a line, in the order in which he sees it.
    ///
    /// The answers are the choices of the line, or the top-level topics when it has none (claim C23 of
    /// `specs/dialogue/conditions-and-topics.md`). One is open when a line of it would be said (C24). The one with the
    /// highest priority comes first, and of two with one priority the one that the line names first: `[hypothesis]`,
    /// because C26 does not say which end comes first. When a line has choices and none is open, the top-level topics
    /// are offered: `[hypothesis]`, no page says it.
    pub fn answers(&mut self, line: FormId) -> Vec<Answer> {
        let forms = self.change.forms();
        let named = forms
            .get::<Line>(line)
            .map_or(&[][..], |line| &line.choices);
        let mut seen = BTreeSet::new();
        let choices = named.iter().filter(|choice| seen.insert(**choice));
        let mut choices: Vec<FormId> = choices.copied().collect();
        let priority = |topic: &FormId| forms.get::<Topic>(*topic).map_or(0.0, |it| it.priority);
        choices.sort_by(|a, b| priority(b).total_cmp(&priority(a)));
        let open = self.open(&choices);
        if !open.is_empty() {
            return open;
        }
        let change = self.change;
        let lines = change.read(LINES).get(HOME);
        self.open(lines.map_or(&[], |lines| &lines.top_level))
    }

    /// Those of these topics that the player can choose.
    fn open(&mut self, topics: &[FormId]) -> Vec<Answer> {
        let answers = topics.iter().filter_map(|&topic| {
            let line = self.line(topic, None)?;
            Some(Answer { topic, line })
        });
        answers.take(MOST_ANSWERS).collect()
    }

    /// The lines of a topic from which one is said: the first one that can be said, or all of its group that can.
    ///
    /// The lines come in the order of [`Lines`](crate::Lines). A line marked Random and those after it, up to the one
    /// marked Random End, are one group: claim C27. A group also ends where the lines of another quest begin, and before
    /// a line with neither mark: `[hypothesis]`, for what a plugin should not have.
    fn passing(&mut self, topic: FormId) -> Vec<FormId> {
        let change = self.change;
        let lines = change.read(LINES).get(HOME);
        let lines = lines.map_or(&[][..], |lines| lines.of_topic(topic));
        let mut passing = Vec::new();
        // The quest of the group that is open.
        let mut group = None;
        for &id in lines {
            let Some(line) = change.forms().get::<Line>(id) else {
                continue;
            };
            let is_last = line.has(LineMark::RandomEnd);
            let is_random = line.has(LineMark::Random) || is_last;
            let goes_on = is_random && group == Some(line.quest);
            if !(passing.is_empty() || goes_on) {
                break;
            }
            if self.can_be_said(id, line) {
                passing.push(id);
            }
            if !passing.is_empty() && (is_last || !is_random) {
                break;
            }
            group = Some(line.quest);
        }
        passing
    }

    /// Whether a line can be said: it was not said already when it is said once (claim C20), its quest runs and the
    /// conditions of the quest hold (C28), and its own conditions hold (C19).
    fn can_be_said(&mut self, id: FormId, line: &Line) -> bool {
        let change = self.change;
        if line.has(LineMark::SayOnce) && change.read(SAID).get(id).is_some() {
            return false;
        }
        let quest = line.quest;
        if !is_running(change.read(QUESTS), change.forms(), quest) {
            return false;
        }
        let of_quest = if let Some(known) = self.quests.get(&quest) {
            *known
        } else {
            let form = change.forms().get::<Quest>(quest);
            let conditions = form.map_or(&[][..], |form| &form.conditions);
            let holds = self.holds(id, conditions, Why::Quest);
            self.quests.insert(quest, holds);
            holds
        };
        of_quest && self.holds(id, &line.conditions, Why::Line)
    }

    /// Whether conditions hold for whom this conversation is with. A list that nobody can judge does not, and the reason
    /// is kept.
    fn holds(&mut self, line: FormId, conditions: &[Condition], why: fn(Doubt) -> Why) -> bool {
        let speaker = Some(self.speaker);
        let holds = holds_for(
            self.around,
            self.change,
            conditions,
            self.leader,
            |player| {
                // Claim C7. The page says it for a conversation, and that the conditions of the quest are asked like those of
                // the line is a `[hypothesis]`.
                Asked {
                    subject: speaker,
                    target: player,
                }
            },
        );
        holds.unwrap_or_else(|doubt| {
            if self.passed.len() < MOST_REASONS {
                self.passed.push((line, why(doubt)));
            }
            false
        })
    }

    /// Draws one of `count`. The number comes from the tick, the speaker and the topic, so every machine draws the same,
    /// and a game that was saved does as well.
    fn draw(&self, topic: FormId, count: usize) -> usize {
        let mut hasher = Sha256Hasher::new();
        for number in [self.change.tick().0, self.speaker.as_u64(), topic.as_u64()] {
            hasher.update(&number.to_le_bytes());
        }
        let digest = hasher.finish();
        let [a, b, c, d, ..] = *digest.as_bytes();
        let drawn = u64::from(u32::from_le_bytes([a, b, c, d]));
        // Both are 32 bits at most, so the product fits and the result is less than `count`.
        let count = u64::from(u32::try_from(count).unwrap_or(u32::MAX));
        usize::try_from((drawn * count) >> 32).unwrap_or(0)
    }
}
