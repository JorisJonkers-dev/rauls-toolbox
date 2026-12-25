// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share.

use std::fmt::{Debug, Write as _};
use std::sync::{Arc, Mutex};

use nvdata_resolve::FormId;
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Command, Setup, Simulation};
use nvsim_testkit::{Plugins, id, placed, schema, systems};
use nvsim_world::WorldCommand;
use nvsim_world::commands::move_;
use tracing::field::{Field, Visit};
use tracing::{Event, Metadata, Subscriber, span};

/// The one reference of [`simulation`].
pub fn there() -> FormId {
    id(0, 0x10)
}

/// A simulation with one reference, in which the lab may do everything and nobody else anything.
/// The reference moves by itself in every tick when it is `busy`.
pub fn simulation(busy: bool) -> Simulation {
    let plugins = Plugins::new(&[("Base.esm", &[], &[placed(0x10, 7, [70.0, 0.0, 0.0])])]);
    let setup = Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        plan_digest: [7; 32].into(),
        mods: Vec::new(),
        grants: Grants::new().with_everything(CommandSource::Lab),
        systems: if busy { systems(None) } else { Vec::new() },
    };
    let started = Simulation::start(setup, |plugin| plugins.open(plugin));
    started.unwrap().0
}

/// A command that moves a reference.
pub fn moved(reference: FormId, to: [f32; 3]) -> Command {
    WorldCommand::from(move_::Command { reference, to }).into()
}

/// The lines that `work` writes to the log, each as the text of its fields.
pub fn logged(work: impl FnOnce()) -> Vec<String> {
    let lines = Lines::default();
    tracing::subscriber::with_default(lines.clone(), work);
    let lines = lines.0.lock().unwrap();
    lines.clone()
}

#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<String>>>);

impl Visit for Lines {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let mut lines = self.0.lock().unwrap();
        write!(lines.last_mut().unwrap(), "{field}={value:?};").unwrap();
    }
}

impl Subscriber for Lines {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn event(&self, event: &Event<'_>) {
        self.0.lock().unwrap().push(String::new());
        event.record(&mut self.clone());
    }
    fn enter(&self, _: &span::Id) {}
    fn exit(&self, _: &span::Id) {}
}
