// SPDX-License-Identifier: GPL-3.0-only

//! Which lines a topic has, in the order in which they are tried.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use nvdata_resolve::FormId;
use nvsim_core::{Forms, HashState, StateHash, StoreKey};
use nvsim_quests::forms::quest::Quest;

use crate::forms::line::Line;
use crate::forms::topic::{Role, Topic};

/// To which topic a line belongs, when it is known. Only the group around the record in its plugin says it (claim C11 of
/// `specs/esm/group-hierarchy.md`), and a form cannot ask for that yet, so the game hands it over.
pub type TopicOf = fn(Forms<'_>, FormId) -> Option<FormId>;

/// The lines of every topic. They follow from the plugins and never change in play.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lines {
    of_topic: BTreeMap<FormId, Vec<FormId>>,
    /// The topics that are offered when a line has no choices, in the order of the player's list.
    pub(crate) top_level: Vec<FormId>,
    roles: [Option<FormId>; 3],
}

/// The lines of the topics. They belong to no form, so the store has one value.
pub const LINES: StoreKey<Lines> = StoreKey::new("dialogue.lines");

/// The id under which the one value stands. No form has it.
pub(crate) const HOME: FormId = FormId::MAX;

/// Nothing of it is state: machines with the same plugins have the same.
impl HashState for Lines {
    fn hash_state(&self, _: &mut StateHash) {}
}

impl Lines {
    /// Puts the lines of all plugins in order.
    ///
    /// Those of the quest with the highest priority come first: `[hypothesis]`, claim C27 of
    /// `specs/dialogue/conditions-and-topics.md`, with the request `dialogue-line-choice`. Of two quests with one
    /// priority the one with the lower id is first, and within a quest a line comes right after the one that it names.
    pub(crate) fn new(forms: Forms<'_>, topic_of: TopicOf) -> Self {
        let mut lines = Self::default();
        for id in forms.ids_of::<Topic>() {
            let Some(topic) = forms.get::<Topic>(id) else {
                continue;
            };
            lines.of_topic.insert(id, Vec::new());
            if topic.is_top_level {
                lines.top_level.push(id);
            }
            if let Some(role) = topic.role {
                // The name belongs to one topic. When a mod has another one with it, the first counts.
                lines.roles[role as usize].get_or_insert(id);
            }
        }
        let by_priority = |id: &FormId| forms.get::<Topic>(*id).map_or(0.0, |it| it.priority);
        let list = &mut lines.top_level;
        list.sort_by(|a, b| by_priority(b).total_cmp(&by_priority(a)));
        for id in forms.ids_of::<Line>() {
            let topic = topic_of(forms, id);
            if let Some(own) = topic.and_then(|topic| lines.of_topic.get_mut(&topic)) {
                own.push(id);
            }
        }
        for own in lines.of_topic.values_mut() {
            *own = chained(forms, own);
            own.sort_by_cached_key(|line| {
                let quest = forms.get::<Line>(*line).map(|line| line.quest);
                let form = quest.and_then(|quest| forms.get::<Quest>(quest));
                (Reverse(form.map_or(0, |quest| quest.priority)), quest)
            });
        }
        lines
    }

    /// The lines of a topic in the order in which they are tried. There are none when there is no such topic.
    #[must_use]
    pub fn of_topic(&self, topic: FormId) -> &[FormId] {
        self.of_topic.get(&topic).map_or(&[], Vec::as_slice)
    }

    /// The topic that the rules name so.
    #[must_use]
    pub const fn with_role(&self, role: Role) -> Option<FormId> {
        self.roles[role as usize]
    }
}

/// The lines of one topic, each right after the one that it names, when that is a line of the same quest. Of two that name
/// the same one, the one with the higher id comes first, as if the later plugin had put it in between. Lines that name each
/// other in a circle come last.
fn chained(forms: Forms<'_>, own: &[FormId]) -> Vec<FormId> {
    let all: BTreeSet<_> = own.iter().copied().collect();
    let mut after: BTreeMap<FormId, Vec<FormId>> = BTreeMap::new();
    let mut firsts = Vec::new();
    for line in &all {
        let quest_of = |line: FormId| forms.get::<Line>(line).map(|form| form.quest);
        let previous = forms.get::<Line>(*line).and_then(|form| form.previous);
        // The lines of a quest stay together, so one of another quest has no place to give.
        let is_beside =
            |previous: &FormId| all.contains(previous) && quest_of(*previous) == quest_of(*line);
        match previous.filter(is_beside) {
            Some(previous) => after.entry(previous).or_default().push(*line),
            None => firsts.push(*line),
        }
    }
    let mut ordered = Vec::with_capacity(all.len());
    let mut seen = BTreeSet::new();
    for first in firsts.into_iter().chain(all.iter().copied()) {
        let mut next = vec![first];
        while let Some(line) = next.pop() {
            if seen.insert(line) {
                ordered.push(line);
                // The last one is taken first.
                next.extend(after.get(&line).into_iter().flatten());
            }
        }
    }
    ordered
}

#[cfg(test)]
mod tests {
    use crate::testing::{Acts, GREETING, Game, line, line_of, of};
    use nvdata_testkit::plugin_file::RecordSpec;

    fn after(line: RecordSpec, previous: u32) -> RecordSpec {
        line.sub(b"PNAM", &previous.to_le_bytes())
    }

    #[test]
    fn a_line_comes_after_the_one_that_it_names_and_the_first_quest_before_the_others() {
        let [first, late, last, early] = [1, 2, 3, 4].map(|place| GREETING + place);
        let [other, one, two] = [5, 6, 7].map(|place| GREETING + place);
        let records = [
            // The second quest has the higher priority.
            RecordSpec::new(b"QUST", 0x11).sub(b"DATA", &[1, 60]),
            line(first, 0),
            after(line(late, 0), early),
            after(line(last, 0), first),
            after(line(early, 0), first),
            // It names a line of another quest, and a line of that quest names it.
            after(line_of(other, 0, 0x11), first),
            after(line(GREETING + 9, 0), other),
            // Two that name each other, and one that names a line of another topic.
            after(line(one, 0), two),
            after(line(two, 0), one),
            after(line(GREETING + 8, 0), 0x201),
            line(0x201, 0),
        ];
        let game = Game::of(&records, Acts::new());
        let expected = [
            other,
            first,
            early,
            late,
            last,
            GREETING + 8,
            GREETING + 9,
            one,
            two,
        ];
        assert_eq!(game.lines(GREETING), expected);
        assert!(
            game.lines(0x200).is_empty(),
            "there is no such topic, and nobody falls over it"
        );
        assert_eq!(game.problems, 0);
    }

    #[test]
    fn of_two_topics_with_one_name_the_first_counts() {
        let other = RecordSpec::new(b"DIAL", 0x700).sub(b"EDID", b"Greeting\0");
        let game = Game::of(&[other, line(GREETING + 1, 0)], Acts::new());
        let lines = game.stores().get(super::LINES).get(super::HOME).unwrap();
        let greeting = lines.with_role(super::Role::Greeting);
        assert_eq!(greeting, Some(of(GREETING)));
    }
}
