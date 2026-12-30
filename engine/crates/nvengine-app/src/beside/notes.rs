// SPDX-License-Identifier: GPL-3.0-only

//! Short notes about what happened: a new task, a thing that somebody got, a save.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::time::Duration;

use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Res, ResMut};
use bevy::time::{Real, Time};
use nvdata_resolve::FormId;
use nvengine_loop::{Frame, RunningGame};
use nvsim_actors::FIRST;
use nvsim_actors::stores::players::{PLAYERS, body_of};
use nvsim_core::Forms;
use nvsim_game::Event;
use nvsim_items::ItemEvent;
use nvsim_quests::forms::quest::Quest;
use nvsim_quests::{Mark, ObjectiveMark, QuestEvent, Text};

use crate::Names;

/// How long a note stays, by the time of the player: it goes on while the world rests.
const STAYS: Duration = Duration::from_secs(6);
/// How many are there at once. The oldest go first.
const MOST: usize = 5;

/// The notes that the player sees, the oldest first.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
// state: presentation
pub struct Notes(Vec<Note>);

#[derive(Debug, Clone, PartialEq, Eq)]
struct Note {
    text: String,
    left: Duration,
}

impl Notes {
    /// Tells the player this. When it is there already, it is there once and stays as long as a new one.
    pub fn tell(&mut self, text: impl Into<String>) {
        let text = text.into();
        self.0.retain(|note| note.text != text);
        if self.0.len() == MOST {
            self.0.remove(0);
        }
        self.0.push(Note { text, left: STAYS });
    }

    /// Forgets all of them: another game goes on now, or none.
    pub fn forget(&mut self) {
        self.0.clear();
    }

    /// What they say.
    pub fn texts(&self) -> impl ExactSizeIterator<Item = &str> {
        self.0.iter().map(|note| note.text.as_str())
    }

    fn pass(&mut self, time: Duration) {
        for note in &mut self.0 {
            note.left = note.left.saturating_sub(time);
        }
        self.0.retain(|note| !note.left.is_zero());
    }
}

/// Lets the old ones go.
pub fn pass(time: Res<'_, Time<Real>>, mut notes: ResMut<'_, Notes>) {
    if !notes.0.is_empty() {
        notes.pass(time.delta());
    }
}

/// Makes notes of what happened in the ticks of this frame.
pub fn hear(
    frame: Res<'_, Frame>,
    game: Option<Res<'_, RunningGame>>,
    names: Res<'_, Names>,
    mut notes: ResMut<'_, Notes>,
) {
    let Some(game) = game else {
        return;
    };
    let stores = game.world().stores();
    let me = body_of(stores.get(PLAYERS), FIRST);
    for record in &frame.events {
        let note = match &record.event {
            Event::Quests(event) => of_a_quest(event, stores.forms()),
            Event::Items(event) => of_a_thing(event, me, &names),
            _ => None,
        };
        if let Some(note) = note {
            notes.tell(note);
        }
    }
}

/// What a note says of a quest: a task that begins, one that is done, and the end.
fn of_a_quest(event: &QuestEvent, forms: Forms<'_>) -> Option<String> {
    let said = |text: Option<&Text>| text.map(|text| text.as_str().trim().to_owned());
    match event {
        QuestEvent::Objective(event) if event.on => {
            let quest = forms.get::<Quest>(event.quest)?;
            let goal = quest.objectives.get(&event.objective)?;
            let text = said(goal.text.as_ref()).filter(|text| !text.is_empty())?;
            Some(match event.mark {
                ObjectiveMark::Shown => text,
                ObjectiveMark::Completed => format!("Done: {text}"),
            })
        }
        QuestEvent::Quest(event) if event.on && event.mark == Mark::Completed => {
            let name = said(forms.get::<Quest>(event.quest)?.name.as_ref());
            let name = name.filter(|name| !name.is_empty())?;
            Some(format!("Completed: {name}"))
        }
        _ => None,
    }
}

/// What a note says of a thing that the player got or has no more. One without a name is not worth a note.
fn of_a_thing(event: &ItemEvent, me: Option<FormId>, names: &Names) -> Option<String> {
    let (does, holder, base, count) = match event {
        ItemEvent::Taken(event) => ("Taken", event.by, event.thing.base, event.count),
        ItemEvent::Added(event) if !event.quiet => {
            ("Added", event.holder, event.thing.base, event.count)
        }
        ItemEvent::Removed(event) if !event.quiet => {
            ("Removed", event.holder, event.thing.base, event.count)
        }
        _ => return None,
    };
    let name = Some(names.of(base)).filter(|name| !name.is_empty())?;
    if Some(holder) != me {
        return None;
    }
    Some(if count == 1 {
        format!("{does}: {name}")
    } else {
        format!("{does}: {name} ({count})")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_goes_after_its_time_and_the_oldest_when_there_are_many() {
        let mut notes = Notes::default();
        notes.tell("one");
        notes.pass(STAYS / 2);
        notes.tell("two");
        assert_eq!(notes.texts().collect::<Vec<_>>(), ["one", "two"]);
        notes.pass(STAYS / 2);
        assert_eq!(notes.texts().collect::<Vec<_>>(), ["two"]);
        for number in 0..MOST {
            notes.tell(number.to_string());
        }
        assert_eq!(notes.texts().collect::<Vec<_>>(), ["0", "1", "2", "3", "4"]);
    }

    #[test]
    fn a_note_that_comes_again_is_there_once_and_stays_as_long_as_a_new_one() {
        let mut notes = Notes::default();
        notes.tell("saved");
        notes.tell("two");
        notes.pass(STAYS / 2);
        notes.tell("saved");
        assert_eq!(notes.texts().collect::<Vec<_>>(), ["two", "saved"]);
        notes.pass(STAYS / 2);
        assert_eq!(notes.texts().collect::<Vec<_>>(), ["saved"]);
    }
}
