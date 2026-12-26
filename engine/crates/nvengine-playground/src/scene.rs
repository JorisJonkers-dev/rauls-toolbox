// SPDX-License-Identifier: GPL-3.0-only

//! What is there before the first tick: the made-up plugin, and those that a test adds.

use nvdata_resolve::FormId;
use nvdata_script::Catalogue;
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvengine_codemod::Limits;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::{FunctionTable, built_in};
use nvsim_testkit::{CellSpec, Plugins, cell, id, inner_cells, placed};

/// The plugin with the room and with one object of every kind. It is the first in the load order.
pub const PLUGIN: &str = "Playground.esm";

const ROOM: u32 = 0x10;
/// Every script means the player by this number: `nvsim_script::is_the_player`.
const PLAYER: u32 = 0x14;
const SOMEBODY: u32 = 0x23;

/// The objects of the plugin: the word that a test has for each, the type of its record, and its number.
const OBJECTS: [(&str, &[u8; 4], u32); 7] = [
    ("lamp", b"LIGH", 0x20),
    ("switch", b"ACTI", 0x21),
    ("chest", b"CONT", 0x22),
    ("person", b"NPC_", SOMEBODY),
    ("stone", b"STAT", 0x24),
    ("coin", b"MISC", 0x25),
    ("message", b"MESG", 0x26),
];

/// How far the lamp of the plugin shines, for one that is placed without a radius.
const RADIUS: u32 = 256;

/// The words for the objects that stand in the plugin.
pub fn words() -> impl Iterator<Item = &'static str> {
    OBJECTS.iter().map(|(word, ..)| *word)
}

/// The object with this word, for a test and for a function that takes one.
pub fn object(word: &str) -> Option<FormId> {
    let found = OBJECTS.iter().find(|(known, ..)| *known == word);
    found.map(|(.., local)| id(0, *local))
}

/// The room in which everything stands that a test places.
pub fn room() -> FormId {
    id(0, ROOM)
}

/// Who plays.
pub fn player() -> FormId {
    id(0, PLAYER)
}

fn plugin() -> PluginFile {
    let objects = OBJECTS.iter().map(|(word, kind, local)| {
        let record = RecordSpec::new(kind, *local);
        if *word != "lamp" {
            return record;
        }
        // The time that it burns, the radius, and six numbers that no test asks for.
        let mut data = [0; 32];
        data[4..8].copy_from_slice(&RADIUS.to_le_bytes());
        record.sub(b"DATA", &data)
    });
    let stands = vec![placed(PLAYER, SOMEBODY, [0.0; 3])];
    let room = CellSpec::new(cell(ROOM, None), stands);
    let file = PluginFile::new().master_flag(true);
    let file = objects.fold(file, |file, record| {
        file.group(GroupSpec::top(&record.sig).record(record))
    });
    file.group(inner_cells(vec![room]))
}

/// What a playground starts with.
///
/// Every one has the plugin `Playground.esm`: an empty room with somebody who plays, and one object each for the words
/// of [`Playground::place`](crate::Playground::place). It is made by a generator and holds nothing of a game.
#[derive(Debug, Clone)]
pub struct Scene {
    files: Vec<(String, PluginFile)>,
    functions: FunctionTable,
    runs_scripts: bool,
    limits: Limits,
}

impl Default for Scene {
    fn default() -> Self {
        Self::new()
    }
}

impl Scene {
    /// The room, every function that this world has, and the limits that a player has.
    #[must_use]
    pub fn new() -> Self {
        Self {
            files: vec![(PLUGIN.to_owned(), plugin())],
            functions: with_bodies(built_in()),
            runs_scripts: true,
            limits: Limits::DEFAULT,
        }
    }

    /// The same with this plugin after those that are there. The readers of the game read it.
    #[must_use]
    pub fn with_plugin(mut self, name: &str, file: PluginFile) -> Self {
        self.files.push((name.to_owned(), file));
        self
    }

    /// The same for scripts that call functions by numbers of their own. Without it a script reaches those functions
    /// whose number a public page gives, which are few.
    #[must_use]
    pub fn with_numbers(mut self, numbers: &[(&str, u32)]) -> Self {
        let mut groups = self.functions.catalogue().groups().to_vec();
        for row in groups.iter_mut().flat_map(|group| &mut group.functions) {
            let given = numbers.iter().find(|(name, _)| *name == row.name);
            row.opcode = given.map(|(_, number)| *number).or(row.opcode);
        }
        let mut table = FunctionTable::new(Catalogue::from_groups(groups), &WITH_A_TRAIT);
        nvsim_script::functions::register(&mut table);
        self.functions = with_bodies(table);
        self
    }

    /// The same without the scripts of the plugins. That is the world for a mod that does their work.
    #[must_use]
    pub const fn without_scripts(mut self) -> Self {
        self.runs_scripts = false;
        self
    }

    /// The same with these limits for a mod.
    #[must_use]
    pub const fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// The files, read as the game reads them.
    pub(crate) fn plugins(&self) -> Plugins {
        let files = self.files.iter();
        let files = files.map(|(name, file)| (name.as_str(), file.clone()));
        Plugins::from_files(&files.collect::<Vec<_>>())
    }

    pub(crate) const fn functions(&self) -> &FunctionTable {
        &self.functions
    }

    pub(crate) const fn runs_scripts(&self) -> bool {
        self.runs_scripts
    }

    pub(crate) const fn limits(&self) -> Limits {
        self.limits
    }
}

/// The table with the functions of the domains that this world has.
fn with_bodies(mut table: FunctionTable) -> FunctionTable {
    nvsim_light::functions::register(&mut table);
    nvsim_items::functions::register(&mut table);
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    #[test]
    fn the_game_reads_the_whole_room_and_has_an_object_for_every_word() {
        let scene = Scene::new();
        let plugins = scene.plugins();
        let world = World::new(&scene, &plugins);
        assert_eq!(world.left_out(), [""; 0]);
        let forms = world.stores().forms();
        assert!(words().all(|word| forms.record_kind(object(word).unwrap()).is_some()));
        assert!(world.is_placed(player()) && object("lantern").is_none());
    }
}
