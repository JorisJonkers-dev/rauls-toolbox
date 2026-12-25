// SPDX-License-Identifier: GPL-3.0-only

//! One conversation.

use std::collections::BTreeSet;

use nvdata_resolve::FormId;
use nvsim_core::{Forms, HashState, StateHash};
use nvsim_quests::Text;

use crate::forms::line::Line;
use crate::forms::topic::Topic;

/// Something that the player can say now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer {
    /// The topic.
    pub topic: FormId,
    /// Its line that would be said, which can have a text of its own for the player.
    pub line: FormId,
}

impl Answer {
    /// What the player reads: the prompt of the line, or else the text of the topic. Claim C25 of
    /// `specs/dialogue/conditions-and-topics.md`.
    #[must_use]
    pub fn text<'f>(&self, forms: Forms<'f>) -> Option<&'f Text> {
        let prompt = forms.get::<Line>(self.line)?.prompt.as_ref();
        prompt.or_else(|| forms.get::<Topic>(self.topic)?.text.as_ref())
    }
}

/// Where a conversation stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Now {
    /// Another conversation goes on, and this one begins after it.
    Waiting {
        /// Its first topic.
        topic: FormId,
        /// The lowest one is next.
        place: u32,
    },
    /// A line of this topic is looked for. The system does it in the same tick, when there is still time.
    Looking {
        /// The topic.
        topic: FormId,
        /// The line whose text the player has chosen. It is said when it still can be.
        offered: Option<FormId>,
    },
    /// A line is being said, until somebody says that it is over.
    Saying {
        /// The topic from which it comes.
        topic: FormId,
        /// The line.
        line: FormId,
        /// Whether it is over. The system then does what comes after it.
        is_over: bool,
    },
    /// The player can choose one of these. There is at least one.
    Open(Vec<Answer>),
}

/// A conversation. It stands under the one who speaks, and every player who is here is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Talk {
    /// The player who leads it and chooses. While there is none, the first player who chooses becomes it (P17 in
    /// `docs/design/README.md`).
    pub leader: Option<FormId>,
    /// Counts what was said and offered. A player answers with the number that he sees, so a late answer does not hit
    /// something else.
    pub turn: u32,
    /// Where it stands.
    pub now: Now,
    /// The players who want it to end although they do not lead it. When all of them do, it ends without a choice, so a
    /// leader who has gone away holds nobody (P21). Whatever the leader does takes it back.
    pub enough: BTreeSet<FormId>,
}

impl HashState for Answer {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.topic);
        hash.put(&self.line);
    }
}

impl HashState for Talk {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.leader);
        hash.put(&self.turn);
        hash.len(self.enough.len());
        for player in &self.enough {
            hash.put(player);
        }
        match &self.now {
            Now::Looking { topic, offered } => {
                hash.put(&0_u32);
                hash.put(topic);
                hash.put(offered);
            }
            Now::Saying {
                topic,
                line,
                is_over,
            } => {
                hash.put(&1_u32);
                hash.put(topic);
                hash.put(line);
                hash.put(is_over);
            }
            Now::Waiting { topic, place } => {
                hash.put(&3_u32);
                hash.put(topic);
                hash.put(place);
            }
            Now::Open(answers) => {
                hash.put(&2_u32);
                hash.len(answers.len());
                for answer in answers {
                    hash.put(answer);
                }
            }
        }
    }
}
