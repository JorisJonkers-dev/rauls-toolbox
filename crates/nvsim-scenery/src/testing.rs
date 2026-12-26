// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share: the forms of made-up records.

use std::sync::Arc;

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{FormKinds, FormProblem, FormTable, Start, Stores};
use nvsim_testkit::{Plugins, schema};

/// The forms of a made-up plugin.
pub struct Game {
    pub table: Arc<FormTable>,
    pub problems: Vec<FormProblem>,
}

impl Game {
    pub fn new(records: &[RecordSpec]) -> Self {
        let plugins = Plugins::new(&[("Base.esm", &[], records)]);
        let mut kinds = FormKinds::new();
        crate::register(&mut kinds);
        let open = |plugin: &_| plugins.open(plugin);
        let (table, problems) =
            FormTable::build(&kinds, plugins.order(), plugins.records(), schema(), open).unwrap();
        Self {
            table: Arc::new(table),
            problems,
        }
    }

    /// The stores of this game when it starts. There is none but the forms.
    pub fn stores(&self) -> Stores {
        Start::new(&self.table).finish().unwrap()
    }
}
