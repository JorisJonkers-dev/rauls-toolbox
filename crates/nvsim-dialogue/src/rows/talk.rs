// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of a conversation.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::stores::talks::TALKS;
use crate::talk::{Answer, Now, Talk};

/// A conversation, under the one who speaks. Every player is in it and gets the same, whoever leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TalkRow {
    /// The player who leads and chooses.
    pub leader: Option<FormId>,
    /// The number that belongs to an answer, a vote and the end of a line.
    pub turn: u32,
    /// Whether it begins only when the one that goes on is over. A menu passes over it.
    pub is_waiting: bool,
    /// The line that is being said.
    pub line: Option<FormId>,
    /// What the player can answer, in the order in which a menu shows it. [`Answer::text`] has the text.
    pub answers: Vec<Answer>,
    /// The players who want it to end although they do not lead it.
    pub enough: Vec<FormId>,
}

impl Projection for TalkRow {
    type Value = Talk;
    type Row = Self;

    const STORE: StoreKey<Talk> = TALKS;

    fn row(_: FormId, talk: &Talk, _: Forms<'_>) -> Self {
        let (line, answers) = match &talk.now {
            Now::Waiting { .. } | Now::Looking { .. } => (None, Vec::new()),
            Now::Saying { line, .. } => (Some(*line), Vec::new()),
            Now::Open(answers) => (None, answers.clone()),
        };
        Self {
            leader: talk.leader,
            turn: talk.turn,
            is_waiting: matches!(talk.now, Now::Waiting { .. }),
            line,
            answers,
            enough: talk.enough.iter().copied().collect(),
        }
    }
}
