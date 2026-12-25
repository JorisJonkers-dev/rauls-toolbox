// SPDX-License-Identifier: GPL-3.0-only

//! What a plugin says about a topic.

use nvdata_records::Value;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord};
use nvsim_quests::Text;

const EDITOR_ID: [u8; 4] = *b"EDID";
const TEXT: [u8; 4] = *b"FULL";
const DATA: [u8; 4] = *b"DATA";
const PRIORITY: [u8; 4] = *b"PNAM";
const TOP_LEVEL: u64 = 2;

/// A topic that the rules name. The editor calls it so: claims C18 and C33 of `specs/dialogue/conditions-and-topics.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// With this one everybody opens a conversation with the player.
    Greeting,
    /// It ends a conversation in which nothing else is left to say.
    Goodbye,
    /// It has the answers to a speech challenge that failed.
    Failure,
}

/// What a player can choose. Its lines name it, and it does not name them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Topic {
    /// Its text for the player, when the line has none: claim C25.
    pub text: Option<Text>,
    /// Whether it is offered when a line has no choices: claims C16 and C23.
    pub is_top_level: bool,
    /// Its place in the list of the player: claim C26.
    pub priority: f32,
    /// Whether the rules name it.
    pub role: Option<Role>,
}

impl Form for Topic {
    const KIND: FormKind = FormKind::new(*b"DIAL");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let data = record.value(DATA)?;
        let flags = match data.as_ref().and_then(|data| data.field("flags")) {
            Some(Value::Flags { value, .. }) => *value,
            _ => 0,
        };
        let role = Text::of(record, EDITOR_ID)?.and_then(|name| {
            let roles = [
                ("GREETING", Role::Greeting),
                ("GOODBYE", Role::Goodbye),
                ("SpeechChallengeFailure", Role::Failure),
            ];
            let named = |(role, _): &(&str, _)| name.as_str().eq_ignore_ascii_case(role);
            roles.into_iter().find(named).map(|(_, role)| role)
        });
        Ok(Self {
            text: Text::of(record, TEXT)?,
            is_top_level: flags & TOP_LEVEL != 0,
            priority: match record.value(PRIORITY)? {
                Some(Value::Float32(priority)) => priority,
                _ => 0.0,
            },
            role,
        })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Topic>();
}
