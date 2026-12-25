// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: a game with two plugins in which mods keep data.

use std::collections::BTreeMap;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormKey, LoadOrder, LocalId, PluginKey};
use nvsim_core::{
    Change, CommandSource, EventLog, EventSeq, FormKinds, FormTable, ModId, Origin, Precision,
    Refusal, Start, Stores, Tick,
};
use nvsim_save::{SessionKeys, StableKey};
pub use nvsim_testkit::id;
use nvsim_testkit::{Plugins, placed, schema as records};

use crate::commands::{open, set};
use crate::{
    CameFrom, Data, DataLimits, DataValue, Each, Field, Kind, ModData, ModDataCommand,
    ModDataEvent, Place, Schema, Values, kept,
};

/// A game with the forms 0x10 to 0x12 in one plugin.
pub struct Play {
    plugins: Plugins,
    pub stores: Stores,
    events: EventLog<ModDataEvent>,
    seq: u64,
}

impl Play {
    pub fn new() -> Self {
        Self::with(&["Base.esm"])
    }

    /// A game with these plugins, each with the same three forms.
    pub fn with(names: &[&str]) -> Self {
        let forms = [0x10, 0x11, 0x12].map(|local| placed(local, 7, [0.0; 3]));
        let each: Vec<_> = names
            .iter()
            .map(|name| (*name, &[][..], &forms[..]))
            .collect();
        let plugins = Plugins::new(&each);
        let open = |plugin: &_| plugins.open(plugin);
        let kinds = FormKinds::new();
        let (table, _) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), records(), open).unwrap();
        let table = Arc::new(table);
        let mut start = Start::new(&table);
        crate::stores::register(&mut start);
        Self {
            stores: start.finish().unwrap(),
            events: EventLog::new(16, EventSeq(0)),
            plugins,
            seq: 0,
        }
    }

    pub fn keys(&self) -> SessionKeys<'_> {
        SessionKeys::new(self.plugins.order())
    }

    /// The key of a form that need not be there.
    pub fn key(local: u32) -> StableKey {
        let order = LoadOrder::from_names(["Base.esm"]).unwrap();
        SessionKeys::new(&order).to_stable(id(0, local)).unwrap()
    }

    pub fn stores_and_keys(&mut self) -> (&mut Stores, SessionKeys<'_>) {
        (&mut self.stores, SessionKeys::new(self.plugins.order()))
    }

    pub fn kept(&self) -> &ModData {
        kept(&self.stores)
    }

    pub fn data(&self, id: &str) -> Option<&Data> {
        self.kept().of(&mod_id(id))
    }

    pub fn digest(&self) -> Sha256 {
        self.stores.digest(Precision::Exact)
    }

    /// Applies a command, and gives the reason when it is refused.
    pub fn from(
        &mut self,
        source: CommandSource,
        command: impl Into<ModDataCommand>,
    ) -> Result<(), String> {
        self.seq += 1;
        let seq = self.seq;
        let origin = Origin::Command { source, seq };
        let mut change = Change::new(&mut self.stores, &mut self.events, Tick(seq), origin);
        match command.into().apply(&mut change) {
            Ok(made) => {
                assert_eq!(made, None);
                Ok(())
            }
            Err(Refusal::Impossible { reason }) => Err(reason),
            Err(other) => panic!("refused with {other:?}"),
        }
    }

    pub fn by(&mut self, id: &str, command: impl Into<ModDataCommand>) -> Result<(), String> {
        self.from(CommandSource::CodeMod(mod_id(id)), command)
    }

    /// The mod declares [`schema`] in version 1.
    pub fn open(&mut self, id: &str, limits: DataLimits) {
        let (schema, came_from) = (schema(1), source("a page"));
        let instead = None;
        let open = open::Command {
            schema,
            came_from,
            limits,
            instead,
        };
        self.by(id, open).unwrap();
    }

    pub fn set(
        &mut self,
        id: &str,
        form: Option<u32>,
        name: &str,
        value: DataValue,
    ) -> Result<(), String> {
        let (form, name) = (form.map(|local| self::id(0, local)), name.to_owned());
        self.by(id, set::Command { form, name, value })
    }

    /// What was said since this was last asked.
    pub fn said(&mut self) -> Vec<ModDataEvent> {
        let since = self.events.since(EventSeq(0)).unwrap();
        let said = since.map(|record| record.event.clone()).collect();
        self.events = EventLog::new(16, EventSeq(0));
        said
    }
}

/// A game in which this mod declared its data.
pub fn opened(id: &str) -> Play {
    let mut play = Play::new();
    play.open(id, DataLimits::DEFAULT);
    play.said();
    play
}

pub fn mod_id(id: &str) -> ModId {
    id.parse().unwrap()
}

pub fn field(name: &str, kind: Kind, each: Each) -> (String, Field) {
    (name.to_owned(), Field { kind, each })
}

/// `visits` and `words` of the game, and `mood` and `weight` of each form.
pub fn schema(version: u32) -> Schema {
    let fields = [
        field("visits", Kind::Int, Each::Game),
        field("words", Kind::Text, Each::Game),
        field("mood", Kind::Text, Each::Form),
        field("weight", Kind::Float, Each::Form),
    ];
    Schema::new(version, fields).unwrap()
}

pub fn source(source: &str) -> CameFrom {
    let (source, version) = (source.to_owned(), "1.0".to_owned());
    CameFrom { source, version }
}

pub fn limits(values: u32, bytes: u64) -> DataLimits {
    DataLimits { values, bytes }
}

/// These values of the game and of forms of the first plugin.
pub fn values(all: &[(Option<u32>, &str, DataValue)]) -> Values {
    let mut values = BTreeMap::new();
    for (form, name, value) in all {
        let place = form.map_or(Place::Game, |local| Place::Form(id(0, local)));
        let named: &mut BTreeMap<_, _> = values.entry(place).or_default();
        named.insert((*name).to_owned(), value.clone());
    }
    values
}

/// A form of a plugin that is not there.
pub fn gone(plugin: &str, local: u32) -> Place {
    let plugin = PluginKey::new(plugin).unwrap();
    let local = LocalId::new(local).unwrap();
    Place::Gone(FormKey { plugin, local })
}
