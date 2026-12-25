// SPDX-License-Identifier: GPL-3.0-only

//! Generated plugins, as a simulation gets them.
//!
//! Nothing here has a type of an `nvsim` crate, so the unit tests of those crates can use it too.

use std::io::{self, Cursor};
use std::sync::LazyLock;

use nvdata_records::table::{Limits, LoadedTable, TableLoader, scan_plugin};
use nvdata_records::{Game, Schema};
use nvdata_resolve::{FormId, LoadOrder, PluginKey};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};

/// A plugin: its name, its masters and its records.
pub type Plugin<'a> = (&'a str, &'a [&'a str], &'a [RecordSpec]);

/// The form with this local id of the plugin at this place.
///
/// # Panics
///
/// Panics when one of the numbers is too large for an id.
#[must_use]
pub fn id(slot: u32, local: u32) -> FormId {
    FormId::from_parts(slot, local).expect("a form id")
}

/// The record of an object that a reference can stand for.
#[must_use]
pub fn object(form_id: u32) -> RecordSpec {
    RecordSpec::new(b"STAT", form_id)
}

/// The record of a reference to `base` that stands at `xyz`. As in every plugin, the top byte of an id counts in the
/// masters of the file.
#[must_use]
pub fn placed(form_id: u32, base: u32, xyz: [f32; 3]) -> RecordSpec {
    let [x, y, z] = xyz;
    let data = [x, y, z, 0.5, 0.25, 0.125].map(f32::to_le_bytes);
    RecordSpec::new(b"REFR", form_id)
        .sub(b"NAME", &base.to_le_bytes())
        .sub(b"DATA", &data.concat())
}

/// The layouts of the records.
#[must_use]
pub fn schema() -> &'static Schema {
    static SCHEMA: LazyLock<Schema> =
        LazyLock::new(|| Schema::builtin(Game::FalloutNewVegas).expect("the layouts are valid"));
    &SCHEMA
}

/// Generated plugins in their load order, with their record table.
#[derive(Debug)]
pub struct Plugins {
    order: LoadOrder,
    records: LoadedTable,
    files: Vec<Vec<u8>>,
}

impl Plugins {
    /// These plugins, in this order.
    ///
    /// # Panics
    ///
    /// Panics when two plugins have one name, or a master is not there.
    #[must_use]
    pub fn new(plugins: &[Plugin<'_>]) -> Self {
        let files = plugins.iter().map(|plugin| (plugin.0, file(plugin)));
        Self::from_files(&files.collect::<Vec<_>>())
    }

    /// The plugins of these files, in this order, each with its name. That is for a plugin whose records lie in groups of
    /// their own, such as those that [`worldspace`](crate::worldspace) and [`inner_cells`](crate::inner_cells) make.
    ///
    /// # Panics
    ///
    /// Panics like [`Plugins::new`].
    #[must_use]
    pub fn from_files(files: &[(&str, PluginFile)]) -> Self {
        let names = files.iter().map(|(name, _)| name);
        let order = LoadOrder::from_names(names).expect("names of plugins");
        let files: Vec<Vec<u8>> = files.iter().map(|(_, file)| file.build()).collect();
        let limits = Limits::DEFAULT;
        let mut loader = TableLoader::new(&order, limits);
        for (key, bytes) in order.iter().zip(&files) {
            let scanned = scan_plugin(&order, key, Cursor::new(bytes), &limits);
            loader.add(scanned.expect("the masters come first"));
        }
        let records = loader.finish();
        Self {
            order,
            records,
            files,
        }
    }

    /// The load order.
    #[must_use]
    pub const fn order(&self) -> &LoadOrder {
        &self.order
    }

    /// Every version of every record.
    #[must_use]
    pub const fn records(&self) -> &LoadedTable {
        &self.records
    }

    /// The file of a plugin.
    ///
    /// # Errors
    ///
    /// Returns [`io::ErrorKind::NotFound`] for a plugin that is not one of these.
    pub fn open(&self, plugin: &PluginKey) -> io::Result<Cursor<&[u8]>> {
        let at = self.order.iter().position(|key| key == plugin);
        at.map(|at| Cursor::new(&*self.files[at]))
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

fn file((_, masters, records): &Plugin<'_>) -> PluginFile {
    let start = PluginFile::new();
    let file = masters.iter().fold(start, |file, name| file.master(name));
    let records = records.iter().cloned();
    file.group(records.fold(GroupSpec::top(b"CELL"), GroupSpec::record))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_records_of_the_plugins_are_in_the_table_and_their_files_open() {
        let plugins = Plugins::new(&[
            ("Base.esm", &[], &[placed(0x10, 7, [1.0; 3])]),
            (
                "Mod.esp",
                &["Base.esm"],
                &[placed(0x10, 7, [2.0; 3]), placed(0x0100_0011, 7, [3.0; 3])],
            ),
        ]);
        let last: Vec<_> = plugins
            .records()
            .table
            .winners()
            .map(|version| (version.id, version.plugin.get()))
            .collect();
        assert_eq!(last, [(id(0, 0x10), 1), (id(1, 0x11), 1)]);
        for key in plugins.order().iter() {
            let bytes = plugins.open(key).unwrap().into_inner();
            assert_eq!(&bytes[..4], b"TES4");
        }
        let other = PluginKey::new("Other.esp").unwrap();
        let missing = plugins.open(&other).unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    }
}
