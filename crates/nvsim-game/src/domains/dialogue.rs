// SPDX-License-Identifier: GPL-3.0-only

//! The conversations.

pub use nvsim_dialogue::{DialogueCommand as Command, DialogueEvent as Event};

use nvdata_resolve::FormId;
use nvsim_conditions::Unanswered;
use nvsim_core::{Change, Start};
use nvsim_dialogue::forms::line::Line;
use nvsim_dialogue::{DialogueSection, Talking, Talks, TopicOf};

use super::quests::ByGame;
use crate::Parts;
use crate::parts::{Given, Kept, Phase};

const TOPIC_OF: TopicOf = |forms, line| forms.get::<Line>(line)?.topic;

impl Talking for ByGame {
    fn challenge(
        &self,
        _: &Change<'_, crate::Event>,
        _: FormId,
        _: Option<FormId>,
        _: u8,
    ) -> Result<bool, Unanswered> {
        Err(Unanswered::UnknownFunction)
    }
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_dialogue::forms::register(&mut parts.kinds);
    let stores = |start: &mut Start<'_>| nvsim_dialogue::register(start, TOPIC_OF);
    parts.stores.push(stores);
    let talks = |given: Given<'_>| Some(Box::new(Talks(ByGame::of(given))) as Box<_>);
    parts.systems_from.push((Phase::Quests, talks));
    parts.sections.push(Kept {
        // The one who speaks can be made in play, and then he has to be there first.
        comes_last: true,
        ..Kept::of::<DialogueSection>()
    });
}
