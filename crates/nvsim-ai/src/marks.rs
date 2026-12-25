// SPDX-License-Identifier: GPL-3.0-only

//! [`Round`]: the markers of a patrol, in their order.

use nvdata_resolve::FormId;

use crate::numbers::MARKS_OF_A_PATROL;

/// The markers of a patrol, from the first to the last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Round {
    /// The markers. There is always one.
    marks: Vec<FormId>,
    /// To which of them the last one leads back.
    ring: Option<usize>,
}

impl Round {
    /// The markers that are linked to `mark` and to which it is linked. `next` is the linked reference of a marker, and
    /// `before` a marker that is linked to it.
    ///
    /// A person can be linked to any marker of his patrol: `[documented]`, claim C24 of
    /// `specs/actors/tasks-of-a-person.md`. So the first one is found by going back along the links.
    #[must_use]
    pub fn of(
        mark: FormId,
        next: impl Fn(FormId) -> Option<FormId>,
        before: impl Fn(FormId) -> Option<FormId>,
    ) -> Self {
        let mut back = Self::along(mark, before).marks;
        Self::along(back.pop().unwrap_or(mark), next)
    }

    /// From marker to marker, until there is none or one comes again.
    fn along(from: FormId, next: impl Fn(FormId) -> Option<FormId>) -> Self {
        let mut round = Self {
            marks: vec![from],
            ring: None,
        };
        let mut last = from;
        while let Some(mark) = next(last)
            && round.marks.len() < MARKS_OF_A_PATROL
        {
            round.ring = round.marks.iter().position(|known| *known == mark);
            if round.ring.is_some() {
                break;
            }
            round.marks.push(mark);
            last = mark;
        }
        round
    }

    /// The markers, from the first to the last.
    #[must_use]
    pub fn marks(&self) -> &[FormId] {
        &self.marks
    }

    /// The marker after this one, and whether the person goes back from there. `back` is whether he goes back now.
    ///
    /// When the last marker leads to an earlier one, he goes round. When it leads to none, he goes back through the same
    /// markers, and so on from end to end: `[documented]`, claim C26 of `specs/actors/tasks-of-a-person.md`. What the mark
    /// of the record for a patrol that repeats changes is not known, so every patrol does. The request is
    /// `actor-task-patrol`. A marker that is not among these leads to the first one.
    #[must_use]
    pub fn after(&self, mark: FormId, back: bool) -> (FormId, bool) {
        let last = self.marks.len() - 1;
        let at = self.marks.iter().position(|known| *known == mark);
        let (next, back) = match (at, self.ring) {
            (None, _) => (0, false),
            (Some(at), Some(first)) => (if at == last { first } else { at + 1 }, false),
            (Some(_), None) if last == 0 => (0, false),
            (Some(0), None) => (1, false),
            (Some(at), None) if back || at == last => (at - 1, true),
            (Some(at), None) => (at + 1, false),
        };
        (self.marks[next], back)
    }
}

#[cfg(test)]
mod tests {
    use nvsim_testkit::id;

    use super::*;

    /// The patrol from this marker, with these links from one marker to another.
    fn round(from: u32, links: &[(u32, u32)]) -> Round {
        let next = |mark| {
            links
                .iter()
                .find(|(a, _)| id(0, *a) == mark)
                .map(|it| id(0, it.1))
        };
        let before = |mark| {
            links
                .iter()
                .find(|(_, b)| id(0, *b) == mark)
                .map(|it| id(0, it.0))
        };
        Round::of(id(0, from), next, before)
    }

    /// Where a person goes from this marker, one after the other.
    fn walk(round: &Round, from: u32, count: usize) -> Vec<u32> {
        let (mut mark, mut back) = (id(0, from), false);
        let step = |()| {
            (mark, back) = round.after(mark, back);
            (1..99).find(|local| id(0, *local) == mark).unwrap()
        };
        std::iter::repeat_n((), count).map(step).collect()
    }

    #[test]
    fn a_ring_is_gone_round() {
        let links = [(1, 2), (2, 3), (3, 1)];
        for from in 1..=3 {
            assert_eq!(walk(&round(from, &links), 1, 5), [2, 3, 1, 2, 3]);
        }
    }

    #[test]
    fn a_row_is_walked_from_end_to_end_whichever_marker_the_person_names() {
        let links = [(1, 2), (2, 3), (3, 4)];
        for from in 1..=4 {
            let round = round(from, &links);
            assert_eq!(round.marks().len(), 4);
            assert_eq!(walk(&round, 2, 8), [3, 4, 3, 2, 1, 2, 3, 4]);
        }
    }

    #[test]
    fn a_way_in_is_walked_once() {
        let links = [(1, 2), (2, 3), (3, 4), (4, 3)];
        assert_eq!(walk(&round(1, &links), 1, 6), [2, 3, 4, 3, 4, 3]);
    }

    #[test]
    fn one_marker_alone_is_a_patrol_that_stays() {
        assert_eq!(walk(&round(5, &[]), 5, 2), [5, 5]);
        assert_eq!(walk(&round(5, &[(5, 5)]), 5, 2), [5, 5]);
        assert_eq!(
            walk(&round(5, &[(5, 6)]), 9, 2),
            [5, 6],
            "it is not among them"
        );
    }

    #[test]
    fn a_row_that_is_too_long_is_cut() {
        let next = |mark: FormId| {
            let number = u32::try_from(mark.as_u64() & 0xffff).unwrap();
            Some(id(0, number + 1))
        };
        let round = Round::of(id(0, 1), next, |_| None);
        assert_eq!(round.marks().len(), MARKS_OF_A_PATROL);
    }
}
