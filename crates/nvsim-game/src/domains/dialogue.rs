// SPDX-License-Identifier: GPL-3.0-only

//! The conversations.

pub use nvsim_dialogue::{DialogueCommand as Command, DialogueEvent as Event};

use nvdata_resolve::FormId;
use nvsim_actors::{ActorValue, People, Used};
use nvsim_conditions::Unanswered;
use nvsim_core::{Change, Refusal, Start};
use nvsim_dialogue::forms::line::Line;
use nvsim_dialogue::stores::talks::start;
use nvsim_dialogue::{DialogueSection, Talking, Talks, TopicOf};
use nvsim_items::stores::held::look;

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

/// A player talks to a person, who greets them first. It leads the conversation.
fn talk(change: &mut Change<'_, crate::Event>, used: Used) -> Result<(), Refusal> {
    let person = used.thing;
    let health = People::during(change).now(person, ActorValue::HEALTH);
    // Nobody knows yet what dying is, but whoever has no health left says nothing.
    if health.is_ok_and(|health| health <= 0.0) {
        let reason = format!("{person} is dead");
        return Err(Refusal::Impossible { reason });
    }
    start(change, person, Some(used.body), None)?;
    // What the person has is worked out now, so a line that asks for it has an answer. A person can hold things.
    let _ = look(change, person);
    Ok(())
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_dialogue::forms::register(&mut parts.kinds);
    let stores = |start: &mut Start<'_>| nvsim_dialogue::register(start, TOPIC_OF);
    parts.stores.push(stores);
    let talks = |given: Given<'_>| Some(Box::new(Talks(ByGame::of(given))) as Box<_>);
    parts.systems_from.push((Phase::Quests, talks));
    parts.used_as([*b"NPC_"], talk);
    parts.sections.push(Kept {
        // The one who speaks can be made in play, and then he has to be there first.
        comes_last: true,
        ..Kept::of::<DialogueSection>()
    });
}
