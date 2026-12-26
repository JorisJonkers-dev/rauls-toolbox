// SPDX-License-Identifier: GPL-3.0-only

//! What a body may ask of the outside: one small trait in one file for each capability.
//!
//! Each file holds the trait, a null fake for a run in which nobody listens, a recording fake for tests, and the one
//! bridge to the real thing. The bridges of [`Ui`] and [`Sound`] write a [`ScriptEvent`](crate::ScriptEvent) into the
//! event log, where the engine reads it, so they need no engine and a server without a window has the same ones. The
//! bridge of [`Log`] writes to the run log of the program and comes with the program that runs scripts.

mod inventory;
mod light;
mod log;
mod quests;
mod sound;
mod ui;
mod weather;
mod world;

use nvdata_script::Capability;

pub use inventory::{Inventory, NullInventory, RecordingInventory};
pub use light::{Light, Lit, NullLight, RecordingLight};
pub use log::{Log, NullLog, RecordingLog};
pub use quests::{NullQuests, Quests, RecordingQuests};
pub use sound::{EventSound, NullSound, RecordingSound, Sound, SoundPlayed};
pub use ui::{EventUi, MessageShown, NullUi, RecordingUi, Ui};
pub use weather::{
    Asker, ListedWeather, NullWeather, RecordingWeather, Sky, SkyOrder, Weather, WeatherField,
};
pub use world::{NullWorld, RecordingWorld, World};

/// Every capability that has a trait here. A program that hands its bodies the bridges offers all of them.
pub const WITH_A_TRAIT: [Capability; 8] = [
    Capability::Log,
    Capability::Ui,
    Capability::Sound,
    Capability::World,
    Capability::Inventory,
    Capability::Quests,
    Capability::Light,
    Capability::Weather,
];

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use nvdata_resolve::FormId;
    use nvsim_core::{Change, EventLog, EventSeq, Origin, Stores, Tick};

    use super::*;
    use crate::{BodyCtx, Recording, ScriptEvent, Value};

    /// The event of a made-up game.
    #[derive(Debug, Clone, PartialEq)]
    enum Event {
        Moved,
        Script(ScriptEvent),
    }

    impl From<ScriptEvent> for Event {
        fn from(event: ScriptEvent) -> Self {
            Self::Script(event)
        }
    }

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    /// What a body shows and plays here.
    fn shows_and_plays(mut ctx: BodyCtx<'_>) {
        let args = [Value::Int(3)];
        ctx.sound().unwrap().play(id(1), Some(id(9)));
        ctx.ui().unwrap().show_message(&[id(3)], id(2), &args);
        ctx.sound().unwrap().play(id(1), None);
    }

    #[test]
    fn the_bridges_write_one_event_for_each_call_in_their_order_with_the_script_as_origin() {
        let (mut stores, mut events) = (Stores::new(), EventLog::new(1, EventSeq(0)));
        let system = Origin::System(nvsim_core::SystemId("test.scripts"));
        let mut change = Change::new(&mut stores, &mut events, Tick(4), system);
        let script = RefCell::new(change.for_script(id(7)));
        let origin = script.borrow().origin().clone();
        let (mut ui, mut sound) = (EventUi::new(&script), EventSound::new(&script));
        let mut log = NullLog;
        let ctx = BodyCtx::new(&mut log, &origin);
        shows_and_plays(ctx.with_ui(&mut ui).with_sound(&mut sound));
        // What the script changes in the world stands in the same order.
        script.borrow_mut().emit(Event::Moved);
        drop(script);

        let records: Vec<_> = events.since(EventSeq(0)).unwrap().collect();
        let script = Origin::Script(id(7));
        assert!(records.iter().all(|record| record.origin == script));
        let happened: Vec<_> = records.iter().map(|record| record.event.clone()).collect();
        let played = |at| {
            let sound = id(1);
            Event::Script(ScriptEvent::SoundPlayed(SoundPlayed { sound, at }))
        };
        let (to, message, args) = (vec![id(3)], id(2), vec![Value::Int(3)]);
        let shown = ScriptEvent::MessageShown(MessageShown { to, message, args });
        let order = [
            played(Some(id(9))),
            Event::Script(shown),
            played(None),
            Event::Moved,
        ];
        assert_eq!(happened, order);
    }

    #[test]
    fn the_recording_fakes_keep_what_the_null_fakes_drop() {
        let origin = Origin::Script(id(7));
        let mut asked = Recording::new(origin.clone());
        shows_and_plays(asked.ctx());
        let sounds: Vec<_> = asked.sound.sounds.iter().map(|played| played.at).collect();
        assert_eq!(sounds, [Some(id(9)), None]);
        assert_eq!(asked.ui.messages.len(), 1);

        let (mut log, mut ui, mut sound) = (NullLog, NullUi, NullSound);
        let ctx = BodyCtx::new(&mut log, &origin);
        let mut ctx = ctx.with_ui(&mut ui).with_sound(&mut sound);
        ctx.log("nobody reads this");
        shows_and_plays(ctx);
    }

    #[test]
    fn a_context_with_everything_has_every_capability_that_has_a_trait() {
        let mut asked = Recording::new(Origin::Script(id(7)));
        let ctx = asked.ctx();
        let has: Vec<_> = Capability::ALL
            .iter()
            .filter(|word| ctx.has(**word))
            .collect();
        assert_eq!(has, WITH_A_TRAIT.iter().collect::<Vec<_>>());
        assert_eq!(
            format!("{ctx:?}"),
            format!(
                "BodyCtx {{ origin: Script({:?}), has: [Log, Ui, Sound, World, Inventory, Quests, Light, Weather], .. }}",
                id(7)
            )
        );
    }
}
