// SPDX-License-Identifier: GPL-3.0-only

//! The world itself: some places, as one plugin and one archive.

use std::collections::{BTreeMap, BTreeSet};
use std::io;

use nvdata_testkit::lod_bsa::BsaBuilder;
use nvdata_testkit::plugin_file::{Entry, GroupSpec, PluginFile, RecordSpec};
use nvsim_core::{CommandSource, Grants};
use nvsim_game::{Setup, Simulation};
use nvsim_testkit::{CellSpec, Plugins, inner_cells, schema, worldspace};

use crate::models::File;
use crate::places::{ALL, Place, Records, Size};
use crate::{hound, person, things};

/// A world with some places, which code makes: a plugin and an archive, and a game that starts from them.
pub struct MadeUpWorld {
    places: Vec<&'static dyn Place>,
    size: Size,
    after: Vec<(&'static str, PluginFile)>,
    more: Vec<File>,
}

impl MadeUpWorld {
    /// The name of its plugin, which is the first one.
    pub const PLUGIN: &'static str = "Made Up.esm";

    /// A small world with these places.
    #[must_use]
    pub fn of(places: &[&'static dyn Place]) -> Self {
        Self {
            places: places.to_vec(),
            size: Size {
                cells_around: 1,
                pixels: 64,
            },
            after: Vec::new(),
            more: Vec::new(),
        }
    }

    /// A small world with every place.
    #[must_use]
    pub fn with_all() -> Self {
        Self::of(ALL)
    }

    /// As large as this.
    #[must_use]
    pub fn size(self, size: Size) -> Self {
        Self { size, ..self }
    }

    /// With another plugin after those that are there. The first one that is added this way has its own forms in slot 1.
    #[must_use]
    pub fn and(mut self, name: &'static str, plugin: PluginFile) -> Self {
        self.after.push((name, plugin));
        self
    }

    /// With these files in its archive too, each with its path and its bytes, such as those of a
    /// [`person`](crate::person).
    #[must_use]
    pub fn with_files(mut self, files: impl IntoIterator<Item = File>) -> Self {
        self.more.extend(files);
        self
    }

    /// Its plugins, in their order.
    ///
    /// # Panics
    ///
    /// Panics when two records have one id, and when something stands in a worldspace that no place has.
    #[must_use]
    pub fn plugins(&self) -> Plugins {
        let mut files = vec![(Self::PLUGIN, self.plugin())];
        files.extend(self.after.iter().cloned());
        Plugins::from_files(&files)
    }

    /// The bytes of its archive, with the models and the textures of its places.
    #[must_use]
    pub fn archive(&self) -> Vec<u8> {
        let archive = self
            .files()
            .fold(BsaBuilder::new().compressed(), |archive, (path, bytes)| {
                archive.file(&path, &bytes)
            });
        archive.build()
    }

    /// A game in it before its first tick, in which the tools may do everything.
    ///
    /// # Panics
    ///
    /// Panics like [`MadeUpWorld::plugins`], and when a record gives no form.
    #[must_use]
    pub fn start(&self) -> Simulation {
        let grants = Grants::new().with_everything(CommandSource::Lab);
        let plugins = self.plugins();
        let started = Simulation::start(setup(&plugins, grants), |plugin| plugins.open(plugin));
        let (simulation, problems) = started.expect("the plugins are sound");
        assert_eq!(problems, []);
        simulation
    }

    /// A game in it before its first tick, with these permissions. Its scripts can call the functions of
    /// [`nvsim_testkit::village`], as those of the [`Village`](crate::places::Village) do. It gets the files of the bones, so
    /// that everybody in it can fall down, and no other model: nothing but the ground is solid in it.
    ///
    /// # Errors
    ///
    /// Fails when the plugins give no game, or one with a record that is wrong.
    ///
    /// # Panics
    ///
    /// Panics like [`MadeUpWorld::plugins`].
    pub fn begin(&self, grants: Grants) -> Result<Simulation, String> {
        let bones = [person::skeleton()].into_iter().chain(hound::files());
        let bones: BTreeMap<_, _> = bones.collect();
        self.begin_with(grants, move |path| {
            let bytes = bones.get(&path.replace('\\', "/")).cloned();
            bytes.ok_or_else(|| io::ErrorKind::NotFound.into())
        })
    }

    /// The same game with models that come from `read`. A game keeps the first reader that it gets, so nobody can give it another
    /// one later.
    ///
    /// # Errors
    ///
    /// Fails like [`MadeUpWorld::begin`].
    ///
    /// # Panics
    ///
    /// Panics like [`MadeUpWorld::plugins`].
    pub fn begin_with(
        &self,
        grants: Grants,
        read: impl Fn(&str) -> io::Result<Vec<u8>> + Send + Sync + 'static,
    ) -> Result<Simulation, String> {
        let plugins = self.plugins();
        let setup = setup(&plugins, grants);
        let functions = nvsim_testkit::village::functions();
        let started = Simulation::start_with(functions, setup, |plugin| plugins.open(plugin));
        let (simulation, problems) = started.map_err(|why| why.to_string())?;
        match problems.first() {
            None => Ok(simulation.with_models(read)),
            Some(problem) => Err(format!("a record is wrong: {problem:?}")),
        }
    }

    fn files(&self) -> impl Iterator<Item = File> {
        let files = self.places.iter().flat_map(|place| place.files(self.size));
        let more = self.more.iter().cloned();
        things::files().into_iter().chain(files).chain(more)
    }

    fn plugin(&self) -> PluginFile {
        let mut all = Records {
            top: things::objects(),
            ..Records::default()
        };
        for place in &self.places {
            let records = place.records(self.size);
            all.top.extend(records.top);
            all.worldspaces.extend(records.worldspaces);
            all.outside.extend(records.outside);
            all.rooms.extend(records.rooms);
            all.groups.extend(records.groups);
        }
        let mut ids = Ids::default();
        ids.take(&all.top);
        ids.take_cells(&all.rooms);
        for group in &all.groups {
            ids.take_group(group);
        }

        let mut kinds: Vec<GroupSpec> = Vec::new();
        for record in all.top {
            let kind = kinds.iter().position(|kind| kind.label == record.sig);
            let kind = kind.unwrap_or_else(|| {
                kinds.push(GroupSpec::top(&record.sig));
                kinds.len() - 1
            });
            kinds[kind].entries.push(Entry::Record(record));
        }
        let mut groups = kinds;
        groups.append(&mut all.groups);
        groups.push(inner_cells(all.rooms));
        for (number, cells) in all.worldspaces {
            // The cell that stands for all of it holds what is persistent.
            let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", number + 1), Vec::new());
            let here = all.outside.extract_if(.., |(world, _)| *world == number);
            stand_in.persistent = here.flat_map(|(_, held)| held).collect();
            let world = RecordSpec::new(b"WRLD", number);
            ids.take(std::slice::from_ref(&world));
            ids.take_cells(&cells);
            ids.take_cells(std::slice::from_ref(&stand_in));
            groups.push(worldspace(world, stand_in, cells));
        }
        if let Some((world, _)) = all.outside.first() {
            panic!("something stands in the worldspace {world:#x}, which no place has");
        }
        groups
            .into_iter()
            .fold(PluginFile::new(), PluginFile::group)
    }
}

/// What a game of these plugins starts with.
fn setup(plugins: &Plugins, grants: Grants) -> Setup<'_> {
    Setup {
        order: plugins.order().clone(),
        records: plugins.records(),
        schema: schema(),
        mods: Vec::new(),
        grants,
        systems: Vec::new(),
    }
}

/// The ids that are taken.
#[derive(Default)]
struct Ids(BTreeSet<u32>);

impl Ids {
    fn take(&mut self, records: &[RecordSpec]) {
        for record in records {
            let id = record.form_id;
            assert!(self.0.insert(id), "two records have the id {id:#x}");
        }
    }

    fn take_group(&mut self, group: &GroupSpec) {
        for entry in &group.entries {
            match entry {
                Entry::Record(record) => self.take(std::slice::from_ref(record)),
                Entry::Group(group) => self.take_group(group),
            }
        }
    }

    fn take_cells(&mut self, cells: &[CellSpec]) {
        for cell in cells {
            self.take(std::slice::from_ref(&cell.record));
            self.take(&cell.persistent);
            self.take(&cell.temporary);
        }
    }
}

#[cfg(test)]
mod tests {
    use nvbase_digest::Sha256;

    use super::*;
    use crate::places::{Street, Yard};

    #[test]
    #[should_panic(expected = "two records have the id 0x10")]
    fn one_id_for_two_records_is_found() {
        let _ = MadeUpWorld::of(&[&Yard, &Yard]).plugins();
    }

    #[test]
    #[should_panic(expected = "the worldspace 0x100, which no place has")]
    fn a_street_without_the_hills_on_which_it_stands_is_found() {
        let _ = MadeUpWorld::of(&[&Street]).plugins();
    }

    /// The machines of a session compare what they made of the same plugins, and so does a test that runs on three systems.
    /// When a place changes, so do these numbers: look at the change, and then write the new ones down.
    #[test]
    fn code_makes_the_same_world_on_every_system() {
        let world = MadeUpWorld::with_all();
        let plugin = Sha256::of(&world.plugin().build());
        let files = world.files().flat_map(|(path, bytes)| {
            let sum = Sha256::of(&bytes).to_hex();
            format!("{path} {sum}\n").into_bytes()
        });
        let files = Sha256::of(&files.collect::<Vec<_>>());
        assert_eq!(
            [plugin, files].map(|sum| sum.to_hex()),
            [
                "2f546d3cdefbe60ac87b82802712b556eca92c19a2f86dd3cbafebe4badcb3d3",
                "11fecd81e5b7bceece12da661bcfdfee9a263cba76a88cbd2e9c9bcd9647821c",
            ]
        );
    }
}
