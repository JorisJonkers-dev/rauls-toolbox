// SPDX-License-Identifier: GPL-3.0-only

//! What happens in this world, and what of it a mod can be told.

use nvdata_resolve::FormId;
use nvengine_codemod::{EventKind, Happened, Offered};
use nvsim_core::{Level, Permission};
use nvsim_items::ItemEvent;
use nvsim_moddata::ModDataEvent;
use nvsim_script::{ScriptEvent, Value};
use nvsim_world::WorldEvent;

/// Something that happened.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Somebody used a thing. The game itself has no such event yet.
    Activated {
        /// What was used.
        thing: FormId,
        /// Who did it.
        by: FormId,
    },
    World(WorldEvent),
    Items(ItemEvent),
    Script(ScriptEvent),
    Data(ModDataEvent),
}

macro_rules! from {
    ($($name:ident($event:ty))*) => {
        $(impl From<$event> for Event {
            fn from(event: $event) -> Self {
                Self::$name(event)
            }
        })*
    };
}

from!(World(WorldEvent) Items(ItemEvent) Script(ScriptEvent) Data(ModDataEvent));

const READ: Permission = Permission::new("world", Level::Read);

/// The kinds of events that a mod can subscribe to here. The place in this list is the number of a kind.
const KINDS: [&str; 4] = ["activated", "enabled", "moved", "placed"];

/// The same as the host wants them.
pub fn offered() -> Vec<Offered> {
    let permission = READ;
    KINDS.map(|name| Offered { name, permission }).to_vec()
}

impl Event {
    /// The word for its kind, when a mod can be told of it.
    pub fn name(&self) -> &'static str {
        let kind = self
            .told()
            .and_then(|told| usize::try_from(told.kind.0).ok());
        kind.map_or("other", |kind| KINDS[kind])
    }

    /// What a mod is told of it, when there is a word for its kind.
    pub fn told(&self) -> Option<Happened> {
        let (name, about, values) = match self {
            Self::Activated { thing, by } => ("activated", *thing, vec![Value::Form(Some(*by))]),
            Self::World(WorldEvent::Enabled(event)) => {
                let on = Value::Int(event.on.into());
                ("enabled", event.reference, vec![on])
            }
            Self::World(WorldEvent::Moved(event)) => {
                let to = event.to.xyz().map(|part| Value::Float(part.into()));
                ("moved", event.reference, to.to_vec())
            }
            Self::World(WorldEvent::Placed(event)) => {
                let base = Value::Form(Some(event.base));
                ("placed", event.reference, vec![base])
            }
            _ => return None,
        };
        let place = KINDS.iter().position(|kind| *kind == name)?;
        Some(Happened {
            kind: EventKind(u32::try_from(place).ok()?),
            about: Some(about),
            values,
        })
    }
}
