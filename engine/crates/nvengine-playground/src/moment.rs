// SPDX-License-Identifier: GPL-3.0-only

//! Everything that can be seen of the world after a tick, as text, so that two runs can be compared.

use std::collections::BTreeMap;
use std::fmt::Debug;

use nvbase_digest::Sha256;
use nvsim_core::{EventRecord, Precision, StoreId, StoreKey};
use nvsim_items::stores::held::HELD;
use nvsim_light::stores::lamps::{LAMPS, RADII};
use nvsim_light::stores::rooms::{CELLS, TEMPLATES};
use nvsim_moddata::{Each, kept};
use nvsim_script::ScriptEvent;
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::stores::variables::VARIABLES;
use nvsim_world::stores::disabled::DISABLED;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::SPACES;
use nvsim_world::stores::turns::TURNS;

use crate::Playground;
use crate::came::in_words;
use crate::event::Event;
use crate::values::{to_guest, to_guest_form};

/// What there is to see, under its name.
pub type Facts = BTreeMap<String, String>;

/// How often each thing happened.
pub type Times = BTreeMap<String, u32>;

/// One tick of a run.
#[derive(Debug, Clone)]
pub struct Moment {
    pub tick: u64,
    /// One digest of all state.
    pub hash: Sha256,
    /// The digest of every store.
    pub stores: BTreeMap<StoreId, Sha256>,
    /// The world as the tick found it, with what the test did before.
    pub before: Facts,
    /// The world as the tick left it.
    pub after: Facts,
    /// How often everything happened that can be seen, since the tick before.
    pub events: Times,
    /// What only the mod and the scripts know: what they keep, and what they say about themselves.
    pub own: Facts,
}

impl Playground {
    /// The world as it is now, without what the mod and the scripts keep to themselves.
    pub(crate) fn seen(&self) -> Facts {
        let stores = self.world.stores();
        let mut facts = Facts::new();
        self.each(&mut facts, POSITIONS, "the place", |at| {
            format!("{:?}", at.xyz())
        });
        self.each(&mut facts, TURNS, "the turn", shown);
        self.each(&mut facts, SPACES, "the room", shown);
        self.each(&mut facts, DISABLED, "switched off", |_| "yes".to_owned());
        self.each(&mut facts, RADII, "the radius", shown);
        self.each(&mut facts, LAMPS, "the light", shown);
        self.each(&mut facts, CELLS, "the light", shown);
        self.each(&mut facts, TEMPLATES, "the light", shown);
        self.each(&mut facts, GLOBALS, "the global", shown);
        for (holder, contents) in stores.get(HELD).iter() {
            for (thing, count) in contents.stacks() {
                let (holder, thing) = (self.word(holder), self.word(thing.base));
                // Two stacks of one thing differ in how good they are.
                let all: &mut String = facts
                    .entry(format!("what {holder} holds of {thing}"))
                    .or_default();
                if !all.is_empty() {
                    all.push_str(" and ");
                }
                all.push_str(&count.to_string());
            }
        }
        facts
    }

    /// What the scripts and the mod keep to themselves.
    pub(crate) fn kept(&self) -> Facts {
        let stores = self.world.stores();
        let mut facts = Facts::new();
        self.each(&mut facts, VARIABLES, "the variables", shown);
        let data = self.id().and_then(|id| kept(stores).of(id));
        for (name, field) in data.into_iter().flat_map(|data| data.schema().fields()) {
            let about: Vec<_> = match field.each {
                Each::Game => vec![None],
                Each::Form => self.things().map(Some).collect(),
            };
            for about in about {
                let about = about.map(to_guest_form);
                let kept = self.try_value(name, about);
                if let Ok(kept) = kept.as_ref()
                    && *kept.value() != crate::Value::Nothing
                {
                    facts.insert(kept.asked.clone(), in_words(kept.value()));
                }
            }
        }
        facts
    }

    fn each<T: 'static>(
        &self,
        facts: &mut Facts,
        key: StoreKey<T>,
        what: &str,
        shown: impl Fn(&T) -> String,
    ) {
        let rows = self.world.stores().get(key).iter();
        facts.extend(rows.map(|(id, row)| (format!("{what} of {}", self.word(id)), shown(row))));
    }

    /// How often each thing happened. What only the mod and the scripts know goes to `own`.
    pub(crate) fn happened(&self, happened: &[EventRecord<Event>], own: &mut Facts) -> Times {
        let (mut seen, mut hidden) = (Times::new(), Times::new());
        for record in happened {
            let (is_own, what) = self.event(&record.event);
            let times = if is_own { &mut hidden } else { &mut seen };
            *times.entry(format!("the event {what}")).or_default() += 1;
        }
        own.extend(hidden.into_iter().map(|(what, count)| (what, times(count))));
        seen
    }

    /// An event as text, and whether nobody but the mod or a script has to do with it.
    fn event(&self, event: &Event) -> (bool, String) {
        let is_own = matches!(
            event,
            Event::Data(_) | Event::Script(ScriptEvent::Stopped(_) | ScriptEvent::Waits(_))
        );
        let (name, about, values) = match (event.told(), event) {
            (Some(told), _) => (event.name(), told.about, told.values),
            (None, Event::Script(ScriptEvent::MessageShown(shown))) => {
                ("message", Some(shown.message), shown.args.clone())
            }
            _ => return (is_own, format!("{event:?}")),
        };
        let about = about.map_or_else(String::new, |about| format!(" of {}", self.word(about)));
        let values = values.into_iter().map(|value| match value {
            nvsim_script::Value::Form(Some(form)) => self.word(form),
            value => in_words(&to_guest(value)),
        });
        let values = values.collect::<Vec<_>>().join(", ");
        (is_own, format!("`{name}`{about} ({values})"))
    }

    /// The digest of every store.
    pub(crate) fn digests(&self) -> BTreeMap<StoreId, Sha256> {
        let stores = self.world.stores();
        let digest = |id| Some((id, stores.digest_of(id, Precision::Exact)?));
        stores.ids().filter_map(digest).collect()
    }
}

/// So often, in words.
pub fn times(count: u32) -> String {
    match count {
        1 => "once".to_owned(),
        count => format!("{count} times"),
    }
}

fn shown<T: Debug>(row: &T) -> String {
    format!("{row:?}")
}
