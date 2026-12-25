// SPDX-License-Identifier: GPL-3.0-only

//! What the players who do not lead would choose.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;

use crate::rows::talk::TalkRow;

/// The votes on the answers of the conversation that goes on.
///
/// They only show the leader what the others think (P9 in `docs/design/README.md`), so they are no state: no command, no
/// hash and no save has one. The machines of a session send them to each other and each keeps its own `Votes`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Votes {
    /// The one who speaks and the turn to which the votes belong.
    on: Option<(FormId, u32)>,
    by: BTreeMap<FormId, FormId>,
}

impl Votes {
    /// A player votes for a topic of a turn in the conversation that goes on, `talk`, which stands under `speaker`. His
    /// last vote counts. One for another turn, for no answer that is open, and one of the leader does not count, and the
    /// answer is then `false`.
    pub fn vote(
        &mut self,
        (speaker, talk): (FormId, &TalkRow),
        player: FormId,
        turn: u32,
        topic: FormId,
    ) -> bool {
        self.follow(speaker, talk);
        let is_open = talk.answers.iter().any(|answer| answer.topic == topic);
        let counts = turn == talk.turn && is_open && talk.leader != Some(player);
        if counts {
            self.by.insert(player, topic);
        }
        counts
    }

    /// Follows the conversation: votes of another turn or another one who speaks are gone. Call it for every row that is
    /// new, because a conversation with the same person begins again at the first turn.
    pub fn follow(&mut self, speaker: FormId, talk: &TalkRow) {
        let on = Some((speaker, talk.turn));
        if self.on != on {
            self.on = on;
            self.by.clear();
        }
    }

    /// Who votes for a topic, in the order of the ids of their characters.
    pub fn of(&self, topic: FormId) -> impl Iterator<Item = FormId> {
        let votes = self.by.iter().filter(move |(_, own)| **own == topic);
        votes.map(|(player, _)| *player)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Answer;
    use crate::testing::{ANN, BOB, CAT, COOK, SMITH, of};

    #[test]
    fn the_last_vote_of_each_counts_until_the_turn_is_over() {
        let [one, other] = [0x100, 0x200].map(of);
        let answers = [one, other].map(|topic| Answer { topic, line: topic });
        let mut talk = TalkRow {
            leader: Some(of(ANN)),
            turn: 3,
            is_waiting: false,
            line: None,
            answers: answers.to_vec(),
            enough: Vec::new(),
        };
        let mut votes = Votes::default();
        let speaker = of(SMITH);
        assert!(votes.vote((speaker, &talk), of(CAT), 3, one));
        assert!(votes.vote((speaker, &talk), of(BOB), 3, one));
        assert!(votes.vote((speaker, &talk), of(CAT), 3, other));
        assert!(
            !votes.vote((speaker, &talk), of(ANN), 3, one),
            "she chooses"
        );
        assert!(
            !votes.vote((speaker, &talk), of(BOB), 2, other),
            "it comes too late"
        );
        assert!(
            !votes.vote((speaker, &talk), of(BOB), 3, of(0x300)),
            "it is not open"
        );
        let of_topic = |votes: &Votes, topic| votes.of(topic).collect::<Vec<_>>();
        assert_eq!(of_topic(&votes, one), [of(BOB)]);
        assert_eq!(of_topic(&votes, other), [of(CAT)]);
        talk.turn = 4;
        votes.follow(speaker, &talk);
        assert_eq!(of_topic(&votes, one), []);
        assert!(votes.vote((speaker, &talk), of(BOB), 4, one));
        votes.follow(of(COOK), &talk);
        assert_eq!(
            of_topic(&votes, one),
            [],
            "the next conversation has the same turn"
        );
    }
}
