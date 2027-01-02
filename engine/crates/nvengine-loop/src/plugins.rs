// SPDX-License-Identifier: GPL-3.0-only

//! From the plugins of a launch plan to a simulation.

use std::collections::HashMap;
use std::fmt;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

use nvdata_records::table::{
    Limits, LoadedTable, Problem, TableLoader, scan_plugin, unreadable_plugin,
};
use nvdata_records::{Game as Layouts, Schema};
use nvdata_resolve::{LoadOrder, PluginKey};
use nvdata_vfs::{ArchiveTier, Vfs, VfsBuilder};
use nvplay_contract::game::{Day, Game, Played};
use nvplay_contract::plan::{LaunchPlan, PlanProblem};
use nvsim_core::{FormProblem, Grants, ModId};
use nvsim_game::{FromPlugins, GameTable, NewGame, Setup, Simulation, StartError, ValueNames};
use nvsim_time::FirstDay;

use crate::models::{ModelFiles, Opened, read_places};
use crate::records::Records;

/// The plugins of a launch plan: their order, and the file of each.
///
/// It exists so that a check and a game read the plugins in the same way. It knows the models of the plan too, because
/// their shapes hold the bodies of the simulation.
#[derive(Debug, Clone)]
pub struct PluginFiles {
    pub(crate) order: LoadOrder,
    files: HashMap<PluginKey, PathBuf>,
    /// What holds a body is in the models.
    models: Arc<ModelFiles>,
    /// What the records say for the player. It is read with the first game that starts.
    said: Arc<OnceLock<Arc<Records>>>,
    played: &'static Played,
    /// The day on which the first game begins, when somebody gave one. Without it, the day of the game that is played.
    first_day: Option<FirstDay>,
    /// What the last game read, for the next one. Every copy of this shares it.
    kept: Arc<Mutex<Option<Kept>>>,
}

/// What a game read from the plugins, and how their files were then.
#[derive(Debug)]
struct Kept {
    files: Vec<Look>,
    plugins: FromPlugins,
    problems: Vec<PluginProblem>,
}

/// How a file looks from the outside: its length, and when somebody changed it for the last time.
type Look = (u64, SystemTime);

/// Why the plugins of a launch plan cannot be used. What is wrong inside one of them is a
/// [`PluginProblem`] and stops nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginFilesError {
    /// Nothing can be played with the games of the plan. [`LaunchPlan::problems`] tells it too.
    Games(Vec<Game>),
    /// The names in the plan are no load order.
    Order(nvdata_resolve::Error),
    /// No folder of the plan has these plugins.
    Missing(Vec<PluginKey>),
}

impl fmt::Display for PluginFilesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Games(games) => PlanProblem::Games(games.clone()).fmt(f),
            Self::Order(error) => error.fmt(f),
            Self::Missing(plugins) => {
                let names: Vec<_> = plugins.iter().map(PluginKey::as_str).collect();
                write!(f, "no folder of the plan has {}", names.join(", "))
            }
        }
    }
}

impl std::error::Error for PluginFilesError {}

/// Something that is wrong with a plugin. The game goes on without what it names. The text has the
/// name of the plugin and the id and the kind of the record, and nothing that a record says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginProblem {
    /// The records of the plugin cannot all be found.
    Records(Problem),
    /// A record gives no form.
    Form(FormProblem),
}

impl fmt::Display for PluginProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Records(problem) => problem.fmt(f),
            Self::Form(problem) => problem.fmt(f),
        }
    }
}

impl PluginFiles {
    /// Looks for the plugins of the plan. `nvdata-vfs` says which copy wins when more than one
    /// folder has a plugin. Only loose files count: no plugin is taken out of an archive.
    ///
    /// This walks every folder of the plan and reads the index of every archive, so it belongs in the
    /// start of the engine and not in a frame.
    ///
    /// # Errors
    ///
    /// Returns [`PluginFilesError`] when the plan is for no game that there is, the names are no load
    /// order or a plugin is not there.
    pub fn find(plan: &LaunchPlan) -> Result<Self, PluginFilesError> {
        let played = plan.played();
        let played = played.ok_or_else(|| PluginFilesError::Games(plan.games.clone()))?;
        let order = LoadOrder::from_names(&plan.plugins).map_err(PluginFilesError::Order)?;
        let archives = Opened::all(&plan.archives);
        let folders = files_of(plan, &archives);
        let mut files = HashMap::with_capacity(order.len());
        let mut missing = Vec::new();
        for plugin in order.iter() {
            let mut copies = folders.providers(plugin.as_str()).iter().rev();
            match copies.find_map(|copy| copy.disk_path.clone()) {
                Some(file) => {
                    files.insert(plugin.clone(), file);
                }
                None => missing.push(plugin.clone()),
            }
        }
        if !missing.is_empty() {
            return Err(PluginFilesError::Missing(missing));
        }
        Ok(Self {
            order,
            files,
            models: Arc::new(ModelFiles::of(folders, archives)),
            said: Arc::default(),
            played,
            first_day: None,
            kept: Arc::default(),
        })
    }

    /// The names of the plugins, in the order in which they are loaded.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.order.iter().map(PluginKey::as_str)
    }

    /// What is played, with everything that depends on it.
    #[must_use]
    pub const fn played(&self) -> &'static Played {
        self.played
    }

    /// The day on which the first game begins, instead of the day of the game that is played. For a world of its own,
    /// whose day no table says: whoever starts it hands the day over here, where the program starts it.
    ///
    /// It belongs before the first [`start`](Self::start), because what a game read stays in memory for the next one,
    /// day included. A real game keeps the day of its table.
    #[must_use]
    pub fn begins_on(mut self, first_day: FirstDay) -> Self {
        self.first_day = Some(first_day);
        // What a last game read holds the day on which it began, so none of it is taken again.
        self.kept = Arc::default();
        self
    }

    /// The layouts by which the records are read: those of the game that runs, for every plugin.
    ///
    /// With Tale of Two Wastelands that is New Vegas for the plugins of Fallout 3 too, because they were
    /// converted: it is a total conversion for New Vegas
    /// (<https://thebestoftimes.moddinglinked.com/faq.html>), and a plugin of Fallout 3 is opened and saved
    /// with the editor of New Vegas, which writes the fields that this game has more
    /// (<https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484>)
    /// `[documented]`. That no record keeps a layout of Fallout 3 is a `[hypothesis]`, which the observation
    /// request `ttw-converted-records` measures.
    fn layouts(&self) -> Schema {
        // The one place that says which layouts belong to which game: `nvdata-records` is below the crate
        // with the table of the games, and neither knows the other.
        let layouts = match self.played.runs() {
            Game::NewVegas => Layouts::FalloutNewVegas,
            Game::Fallout3 => Layouts::Fallout3,
        };
        Schema::builtin(layouts).expect("the layouts are valid")
    }

    /// What the simulation has to know of this game beside its plugins. With both games in one that is what
    /// the one that runs has.
    fn table(&self) -> GameTable {
        let Day { year, month, day } = self.played.first_day;
        let first_day = self.first_day.unwrap_or_else(|| {
            FirstDay::new(year, month, day).expect("a test has started every game of the table")
        });
        let own = self.played.runs().own();
        let settings = own.settings.iter();
        GameTable {
            first_day,
            value_names: ValueNames::new(own.values.count, own.values.own),
            settings: settings
                .filter_map(|setting| Some((setting.name, setting.number?)))
                .collect(),
        }
    }

    /// Reads the plugins and starts the simulation of their game on its first day, before its first
    /// tick. The next game takes what this one read, as long as every file has the length and the time of its last change that
    /// it had then. So only the first game of a program reads them, unless somebody changes a plugin. What was read stays in
    /// memory for that as long as the `PluginFiles` do. Those of another plan, also with the same plugins in another order,
    /// know nothing of it.
    ///
    /// The files are looked at only here. A game that runs goes on with what it read, also after a load, when somebody replaces
    /// one of them.
    ///
    /// The simulation comes with everything that is wrong with the plugins: first what is wrong with their records, then
    /// the records that give no form and the settings with a value that no rule can use, both in load order.
    ///
    /// What is in the world holds a body as its model says. Each model is read when the first thing with it
    /// is near a player, and [`Simulation::models`] tells what was left out.
    ///
    /// `mods` are the code mods in their order, and `grants` says what each source of commands may
    /// do.
    ///
    /// # Errors
    ///
    /// Returns [`StartError`] when the parts of the simulation do not fit together. That is a fault
    /// in the code and no plugin can cause it.
    ///
    /// # Panics
    ///
    /// Panics when the layouts of the records that come with the program are damaged, which is a
    /// fault in the code too.
    pub fn start(
        &self,
        mods: Vec<ModId>,
        grants: Grants,
    ) -> Result<(Simulation, Vec<PluginProblem>), StartError> {
        // Whoever starts a second game meanwhile waits, and takes what the first one read.
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        // Before they are read: when somebody changes one meanwhile, the next game reads them all again.
        let files = self.looks();
        let same = kept
            .as_ref()
            .filter(|kept| files.as_ref() == Some(&kept.files));
        if let Some(Kept {
            plugins, problems, ..
        }) = same
        {
            tracing::info!("the plugins are the same as in the last game, so none is read");
            let new = NewGame {
                mods,
                grants,
                systems: Vec::new(),
            };
            let simulation = Simulation::start_again(plugins, new)?;
            let simulation = self.with_models(simulation);
            read_places(&simulation);
            return Ok((simulation, problems.clone()));
        }
        // Two of them would not be in the memory at once.
        *kept = None;
        tracing::info!(
            game = self.played.name,
            plugins = self.order.len(),
            "the plugins of the game are read"
        );
        let schema = self.layouts();
        let records = self.records();
        let setup = Setup {
            order: self.order.clone(),
            records: &records,
            schema: &schema,
            mods,
            grants,
            systems: Vec::new(),
        };
        let open = |plugin: &_| self.open(plugin);
        let (simulation, forms) = Simulation::start_as(&self.table(), setup, open)?;
        let describe = || Arc::new(self.describe(&records, &schema));
        self.said.get_or_init(describe);
        let simulation = self.with_models(simulation);
        read_places(&simulation);
        let records = records.problems.into_iter().map(PluginProblem::Records);
        let forms = forms.into_iter().map(PluginProblem::Form);
        let problems: Vec<_> = records.chain(forms).collect();
        *kept = files.map(|files| Kept {
            files,
            plugins: simulation.plugins().clone(),
            problems: problems.clone(),
        });
        Ok((simulation, problems))
    }

    /// The simulation, with the models of the plan for what holds a body.
    fn with_models(&self, simulation: Simulation) -> Simulation {
        let models = Arc::clone(&self.models);
        simulation.with_models(move |path| models.read(path))
    }

    /// How each plugin looks now, in their order. Nothing when that cannot be said of one of them.
    fn looks(&self) -> Option<Vec<Look>> {
        let looks = self.order.iter().map(|plugin| {
            let file = fs::metadata(self.files.get(plugin)?).ok()?;
            Some((file.len(), file.modified().ok()?))
        });
        looks.collect()
    }

    /// What the plugins say about things, people and places for the player: their names, what they are worth and what they look
    /// like in a menu. It is read when a game [starts](Self::start), and before the first one there is nothing.
    #[must_use]
    pub fn said(&self) -> Option<Arc<Records>> {
        self.said.get().cloned()
    }

    /// Every version of every record. One file is open at a time.
    fn records(&self) -> LoadedTable {
        let limits = Limits::DEFAULT;
        let mut loader = TableLoader::new(&self.order, limits);
        for plugin in self.order.iter() {
            let scanned = match self.open(plugin) {
                Ok(file) => scan_plugin(&self.order, plugin, file, &limits),
                Err(error) => unreadable_plugin(&self.order, plugin, error.kind(), &limits),
            };
            loader.add(scanned.expect("the plugin is in its load order"));
        }
        loader.finish()
    }

    pub(crate) fn open(&self, plugin: &PluginKey) -> io::Result<File> {
        let file = self.files.get(plugin).ok_or(io::ErrorKind::NotFound)?;
        File::open(file)
    }
}

/// The files of the plan: those in its folders and those in these archives, which are in the order of the plan, the weakest
/// first.
fn files_of(plan: &LaunchPlan, archives: &[Opened]) -> Vfs {
    // The archive that is loaded first wins, so the plan has the order of loading from its end. One tier for all is enough,
    // because that order has the tiers in it.
    let loaded = archives.iter().rev();
    let packed = loaded.fold(VfsBuilder::new(), |files, archive| {
        files.archive(ArchiveTier::Plugin, archive)
    });
    let folders = plan.data_folders.iter();
    let folders = folders.fold(packed, |files, folder| {
        files.loose_folder(folder, Path::new(folder))
    });
    folders
        .overwrite_folder(Path::new(&plan.overwrite_folder))
        .build()
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use nvdata_records::decode::decode_type;
    use nvdata_testkit::lod_bsa::BsaBuilder;
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvdata_testkit::{TempDir, write_file};
    use nvplay_contract::game::PLAYED;
    use nvsim_game::{ValueRules, used_settings};
    use nvsim_testkit::{id, placed};
    use nvsim_time::stores::clock::clock_in;
    use nvsim_world::rows::reference::ReferenceRow;

    use super::*;

    /// A plugin with these masters and records.
    fn plugin(masters: &[&str], records: &[RecordSpec]) -> Vec<u8> {
        let file = masters.iter().fold(PluginFile::new(), |f, m| f.master(m));
        let group = GroupSpec::top(b"CELL");
        file.group(records.iter().cloned().fold(group, GroupSpec::record))
            .build()
    }

    /// A plan with the folders `game`, `mod` and `overwrite` of `root`.
    fn plan(root: &TempDir, plugins: &[&str]) -> LaunchPlan {
        let path = |name: &str| root.path().join(name).to_str().unwrap().to_owned();
        LaunchPlan {
            data_folders: vec![path("game"), path("mod")],
            overwrite_folder: path("overwrite"),
            plugins: plugins.iter().map(|&name| name.to_owned()).collect(),
            ..LaunchPlan::default()
        }
        .sealed()
    }

    /// Starts a game in which nobody may do anything. It gives where the references stand and what
    /// is wrong.
    fn started(plan: &LaunchPlan) -> (Vec<(String, f32)>, Vec<String>) {
        let plugins = PluginFiles::find(plan).unwrap();
        let (simulation, problems) = plugins.start(Vec::new(), Grants::new()).unwrap();
        let (_, first) = simulation.sim().world().subscribe::<ReferenceRow>();
        let rows = first.added.iter();
        let rows = rows.map(|(id, row)| (id.to_string(), row.position.xyz()[0]));
        let problems = problems.iter().map(ToString::to_string);
        (rows.collect(), problems.collect())
    }

    #[test]
    fn the_copy_that_wins_is_read_in_any_spelling_of_its_name() {
        let root = TempDir::new("engine-plugins");
        let at = |x: f32| plugin(&[], &[placed(0x10, 7, [x, 0.0, 0.0])]);
        write_file(root.path(), "game/Base.esm", &at(1.0));
        write_file(root.path(), "game/Lamps.esp", &at(2.0));
        write_file(root.path(), "mod/lamps.ESP", &at(3.0));
        write_file(root.path(), "mod/Doors.esp", &at(4.0));
        let names = ["Base.esm", "Lamps.esp", "Doors.esp"];
        let place = |local: usize, x: f32| (id(u32::try_from(local).unwrap(), 0x10).to_string(), x);
        let (rows, problems) = started(&plan(&root, &names));
        assert_eq!(rows, [place(0, 1.0), place(1, 3.0), place(2, 4.0)]);
        assert_eq!(problems, [] as [String; 0]);
        let files = PluginFiles::find(&plan(&root, &names)).unwrap();
        let mut loaded = files.names().zip(names);
        assert!(loaded.all(|(one, other)| one.eq_ignore_ascii_case(other)));

        // What was written while the game ran wins over every mod.
        write_file(root.path(), "overwrite/DOORS.esp", &at(5.0));
        assert_eq!(started(&plan(&root, &names)).0[2], place(2, 5.0));
    }

    #[test]
    fn the_records_say_what_a_player_reads_of_things_and_the_last_plugin_counts() {
        let root = TempDir::new("engine-plugins-said");
        let named = |kind, local, name: &[u8]| RecordSpec::new(kind, local).sub(b"FULL", name);
        // A thing is worth 7 and weighs 1.5, and the other kinds have the two numbers elsewhere.
        let both = [7_i32.to_le_bytes(), 1.5_f32.to_le_bytes()].concat();
        let whole = |number: u32| number.to_le_bytes();
        let half = 0.5_f32.to_le_bytes();
        let kinds = GroupSpec::top(b"MISC");
        let cup = named(b"MISC", 0x20, b" A cup \0").sub(b"DATA", &both);
        let cup = cup.sub(b"ICON", b"made up\\cup.dds\0");
        let drink = named(b"ALCH", 0x21, b"A drink\0").sub(b"DATA", &half);
        let drink = drink.sub(b"ENIT", &[whole(12).to_vec(), vec![0; 16]].concat());
        let value = named(b"AVIF", 0x22, b"Walking\0").sub(b"EDID", b"AVWalking\0");
        let value = value.sub(b"DESC", b"How well somebody walks.\0");
        let nobody = RecordSpec::new(b"DOOR", 0x23);
        let records = [cup, drink, value, nobody];
        let first = records.into_iter().fold(kinds, GroupSpec::record);
        write_file(
            root.path(),
            "game/Base.esm",
            &PluginFile::new().group(first).build(),
        );
        let other = GroupSpec::top(b"MISC").record(named(b"MISC", 0x20, b"A mug\0"));
        let other = PluginFile::new().master("Base.esm").group(other);
        write_file(root.path(), "mod/Mug.esp", &other.build());

        let said = |names: &[&str]| {
            let plugins = PluginFiles::find(&plan(&root, names)).unwrap();
            assert!(plugins.said().is_none());
            let copy = plugins.clone();
            plugins.start(Vec::new(), Grants::new()).unwrap();
            copy.said().unwrap()
        };
        let all = said(&["Base.esm"]);
        let numbers = |local| {
            let one = &all[&id(0, local)];
            (&*one.name, one.value, one.weight)
        };
        assert_eq!(numbers(0x20), ("A cup", Some(7), Some(1.5)));
        assert_eq!(numbers(0x21), ("A drink", Some(12), Some(0.5)));
        assert_eq!(numbers(0x22), ("Walking", None, None));
        assert_eq!(
            all[&id(0, 0x20)].picture.as_deref(),
            Some("made up\\cup.dds")
        );
        let walking = &all[&id(0, 0x22)];
        assert_eq!(walking.id.as_deref(), Some("AVWalking"));
        assert_eq!(walking.about.as_deref(), Some("How well somebody walks."));
        assert_eq!(all.len(), 3);

        let all = said(&["Base.esm", "Mug.esp"]);
        assert_eq!(&*all[&id(0, 0x20)].name, "A mug");
    }

    #[test]
    fn the_records_say_what_nobody_has_in_a_list_and_what_a_map_shows() {
        let root = TempDir::new("engine-plugins-maps");
        // The marks are the second number of what a thing to wear has for its place on the body.
        let worn = |local, marks: u8| {
            let body = [vec![0; 4], vec![marks, 0, 0, 0]].concat();
            RecordSpec::new(b"ARMO", local)
                .sub(b"FULL", b"A hat\0")
                .sub(b"BMDT", &body)
        };
        let things = [worn(0x20, 0), worn(0x21, 0x40)];
        let things = things
            .into_iter()
            .fold(GroupSpec::top(b"ARMO"), GroupSpec::record);
        // From the cell 2 to the west and 1 to the north, to the one 2 to the east and 3 to the south.
        let corners = [-2_i16, 1, 2, -3].map(i16::to_le_bytes).concat();
        let corners = [vec![0; 8], corners].concat();
        let twice = [2.0_f32, 4096.0, 0.0].map(f32::to_le_bytes).concat();
        let land = |local| RecordSpec::new(b"WRLD", local).sub(b"FULL", b"A land\0");
        let own = land(0x30).sub(b"MNAM", &corners).sub(b"ONAM", &twice);
        let of_another = land(0x31)
            .sub(b"WNAM", &0x30_u32.to_le_bytes())
            .sub(b"PNAM", &0x04_u16.to_le_bytes());
        let none = land(0x32).sub(b"WNAM", &0x30_u32.to_le_bytes());
        let flat = land(0x33).sub(b"MNAM", &[0; 16]);
        let lands = [own, of_another, none, flat];
        let lands = lands
            .into_iter()
            .fold(GroupSpec::top(b"WRLD"), GroupSpec::record);
        let file = PluginFile::new().group(things).group(lands);
        write_file(root.path(), "game/Base.esm", &file.build());

        let plugins = PluginFiles::find(&plan(&root, &["Base.esm"])).unwrap();
        let copy = plugins.clone();
        plugins.start(Vec::new(), Grants::new()).unwrap();
        let all = copy.said().unwrap();
        assert_eq!(
            [0x20, 0x21].map(|at| all[&id(0, at)].is_hidden),
            [false, true]
        );
        let map = all[&id(0, 0x30)].map.expect("it has a map");
        assert_eq!(map.sides, [-8192.0, 4096.0, 8192.0, -12288.0]);
        // The middle of the picture, and a place that is moved by a cell after it is made twice as far.
        assert_eq!(map.share([-2048.0, -2048.0]), [0.5, 0.5]);
        assert_eq!(map.share([-6144.0, 2048.0]), [0.0, 0.0]);
        let of = |local| (all[&id(0, local)].map.is_some(), all[&id(0, local)].map_of);
        assert_eq!(of(0x31), (false, Some(id(0, 0x30))));
        assert_eq!(of(0x32), (false, None));
        assert_eq!(of(0x33), (false, None));
    }

    #[test]
    fn what_is_wrong_with_records_comes_before_what_gives_no_form() {
        let root = TempDir::new("engine-plugins-damaged");
        let damaged = plugin(&[], &[RecordSpec::new(b"REFR", 0x10)]);
        write_file(root.path(), "game/Base.esm", &damaged);
        let cut = plugin(&["Gone.esm"], &[placed(0x0100_0011, 7, [1.0; 3])]);
        write_file(root.path(), "mod/Mod.esp", &cut);
        let (rows, problems) = started(&plan(&root, &["Base.esm", "Mod.esp"]));
        let [records, first, second] = &problems[..] else {
            panic!("{problems:?}")
        };
        assert!(records.starts_with("Mod.esp: the master \"Gone.esm\" is not in"));
        assert_eq!(
            first,
            "Base.esm: REFR Base.esm:000010 is left out: it has no NAME"
        );
        assert!(second.starts_with("Mod.esp: REFR Mod.esp:000011 is left out: NAME"));
        assert_eq!(rows, []);
    }

    /// The time at which a file was changed for the last time.
    fn changed(root: &TempDir, file: &str, at: SystemTime) {
        let file = File::options().write(true).open(root.path().join(file));
        file.unwrap().set_modified(at).unwrap();
    }

    /// Where the only thing stands. Nowhere when nothing is there.
    fn stands(simulation: &Simulation) -> Option<f32> {
        let (_, first) = simulation.sim().world().subscribe::<ReferenceRow>();
        assert!(first.added.len() < 2);
        let mut rows = first.added.iter().map(|(_, row)| row);
        Some(rows.next()?.position.xyz()[0])
    }

    /// A plugin with one thing at this place, and a record that gives no form.
    fn at(x: f32) -> Vec<u8> {
        let damaged = RecordSpec::new(b"REFR", 0x11);
        plugin(&[], &[placed(0x10, 7, [x, 0.0, 0.0]), damaged])
    }

    #[test]
    fn the_next_game_reads_the_plugins_only_when_one_of_them_is_another_one() {
        let root = TempDir::new("engine-plugins-again");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        write_file(root.path(), "mod/Mod.esp", &at(1.0));
        let now = SystemTime::now();
        changed(&root, "mod/Mod.esp", now);
        let plugins = PluginFiles::find(&plan(&root, &["Base.esm", "Mod.esp"])).unwrap();
        // Where the thing stands, and how many problems there are.
        let start = |plugins: &PluginFiles| {
            let (simulation, problems) = plugins.start(Vec::new(), Grants::new()).unwrap();
            (stands(&simulation), problems.len())
        };
        assert_eq!(start(&plugins), (Some(1.0), 1));

        // Nobody can see from the outside that this is another file, so what it says shows whether it was read.
        write_file(root.path(), "mod/Mod.esp", &at(2.0));
        changed(&root, "mod/Mod.esp", now);
        assert_eq!(start(&plugins), (Some(1.0), 1));
        assert_eq!(start(&plugins.clone()), (Some(1.0), 1));

        // Now somebody changed it later, and then to another length at the same time.
        changed(&root, "mod/Mod.esp", now + Duration::from_secs(1));
        assert_eq!(start(&plugins), (Some(2.0), 1));
        let more = plugin(&[], &[placed(0x10, 7, [3.0; 3])]);
        assert_ne!(more.len(), at(3.0).len());
        write_file(root.path(), "mod/Mod.esp", &more);
        changed(&root, "mod/Mod.esp", now + Duration::from_secs(1));
        assert_eq!(start(&plugins), (Some(3.0), 0));

        // It is gone. The game goes on without it, as at a first start, and says so.
        fs::remove_file(root.path().join("mod/Mod.esp")).unwrap();
        assert_eq!(start(&plugins), (None, 1));
    }

    #[test]
    fn a_plugin_that_is_replaced_while_a_game_runs_is_for_the_next_game_and_not_for_this_one() {
        let root = TempDir::new("engine-plugins-replaced");
        write_file(root.path(), "game/Base.esm", &at(1.0));
        let now = SystemTime::now();
        changed(&root, "game/Base.esm", now);
        let plugins = PluginFiles::find(&plan(&root, &["Base.esm"])).unwrap();
        let start = || plugins.start(Vec::new(), Grants::new()).unwrap().0;
        let mut runs = start();
        write_file(root.path(), "game/Base.esm", &at(2.0));
        changed(&root, "game/Base.esm", now + Duration::from_secs(1));
        // A load makes the state again from what the plugins said when this game began.
        runs.load(runs.save().unwrap()).unwrap();
        assert_eq!(stands(&runs), Some(1.0));
        assert_eq!(stands(&start()), Some(2.0));
        assert_eq!(stands(&runs), Some(1.0));
    }

    #[test]
    fn a_plan_with_the_same_files_in_another_order_reads_them_all() {
        let root = TempDir::new("engine-plugins-order");
        write_file(root.path(), "game/Base.esm", &at(1.0));
        let moves = |x: f32| plugin(&["Base.esm"], &[placed(0x10, 7, [x, 0.0, 0.0])]);
        write_file(root.path(), "mod/Left.esp", &moves(-5.0));
        write_file(root.path(), "mod/Right.esp", &moves(5.0));
        for (names, x) in [
            (&["Base.esm", "Left.esp", "Right.esp"][..], 5.0),
            (&["Base.esm", "Right.esp", "Left.esp"], -5.0),
            (&["Base.esm"], 1.0),
        ] {
            let plugins = PluginFiles::find(&plan(&root, names)).unwrap();
            for _ in 0..2 {
                let (simulation, _) = plugins.start(Vec::new(), Grants::new()).unwrap();
                assert_eq!(stands(&simulation), Some(x), "{names:?}");
            }
        }
    }

    #[test]
    fn a_plugin_that_no_folder_has_is_named() {
        let root = TempDir::new("engine-plugins-gone");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        // A plugin in a folder below is not one of the game.
        write_file(root.path(), "mod/optional/Lamps.esp", &plugin(&[], &[]));
        let names = ["Base.esm", "Lamps.esp", "Doors.esp"];
        let error = PluginFiles::find(&plan(&root, &names)).unwrap_err();
        let told = "no folder of the plan has Lamps.esp, Doors.esp";
        assert_eq!(error.to_string(), told);
    }

    #[test]
    fn names_that_are_no_load_order_are_refused() {
        let root = TempDir::new("engine-plugins-names");
        let error = PluginFiles::find(&plan(&root, &["Base.esm", "mods/"])).unwrap_err();
        assert!(matches!(error, PluginFilesError::Order(_)), "{error}");
    }

    /// A plan like [`plan`] for these games.
    fn plan_for(root: &TempDir, plugins: &[&str], games: &[Game]) -> LaunchPlan {
        LaunchPlan {
            games: games.to_vec(),
            ..plan(root, plugins)
        }
        .sealed()
    }

    #[test]
    fn a_record_is_read_with_the_layouts_of_the_game_that_runs() {
        use Game::{Fallout3, NewVegas};
        /// The bytes of the table of the default objects (`DOBJ`): 21 form ids in Fallout 3 and 34 in
        /// New Vegas, by the layouts `dobj` of `nvdata-records`.
        const OF_FALLOUT3: usize = 21 * 4;
        const OF_NEW_VEGAS: usize = 34 * 4;
        let root = TempDir::new("engine-plugins-games");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        // Whether so many bytes are a whole table when these games are played.
        let whole = |games: &[Game], bytes: usize| {
            let plan = plan_for(&root, &["Base.esm"], games);
            let plugins = PluginFiles::find(&plan).unwrap();
            assert_eq!(plugins.played().games, games);
            let layouts = plugins.layouts();
            let table = layouts.lookup(*b"DOBJ", *b"DATA").unwrap();
            let read = decode_type(&layouts, &table.ty, &vec![0; bytes], None);
            read.is_ok_and(|(_, read)| read == bytes)
        };
        for (games, fits, does_not) in [
            (&[NewVegas][..], OF_NEW_VEGAS, OF_FALLOUT3),
            (&[Fallout3], OF_FALLOUT3, OF_NEW_VEGAS),
            // The plugins of Fallout 3 were converted, so one that still has its own table shows.
            (&[NewVegas, Fallout3], OF_NEW_VEGAS, OF_FALLOUT3),
        ] {
            assert!(whole(games, fits), "{games:?}");
            assert!(!whole(games, does_not), "{games:?}");
        }
    }

    #[test]
    fn the_models_come_from_the_folders_and_the_archives_of_the_plan() {
        let root = TempDir::new("engine-plugins-models");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        // None of these is a whole model, and what is said of each tells which copy was read.
        let begins = b"Gamebryo File Format, Version 20.2.0.7\n";
        let pack = BsaBuilder::new()
            .file("meshes\\made\\up.nif", b"no model")
            .file("meshes\\made\\both.nif", b"no model")
            .build();
        write_file(root.path(), "game/Base.bsa", &pack);
        let weaker = BsaBuilder::new()
            .file("meshes\\made\\up.nif", begins)
            .build();
        write_file(root.path(), "game/Weaker.bsa", &weaker);
        write_file(root.path(), "game/Broken.bsa", b"no archive");
        write_file(root.path(), "mod/Meshes/Made/BOTH.nif", begins);
        let archive = |name: &str| root.path().join("game").join(name);
        let archives = ["Broken.bsa", "Weaker.bsa", "Base.bsa"].map(archive);
        let plan = LaunchPlan {
            archives: archives
                .map(|path| path.to_str().unwrap().to_owned())
                .to_vec(),
            ..plan(&root, &["Base.esm"])
        }
        .sealed();
        let plugins = PluginFiles::find(&plan).unwrap();
        let (simulation, _) = plugins.start(Vec::new(), Grants::new()).unwrap();
        let [up, both, gone] = ["up", "both", "gone"].map(|name| {
            let path = format!("meshes\\made\\{name}.nif");
            simulation.models().warm(&path);
            let left_out = simulation.models().left_out();
            let mut left_out = left_out.into_iter();
            left_out.find(|it| it.path == path).unwrap().what
        });
        assert!(up.contains("the first line"), "{up}");
        assert!(
            both.contains("nothing of it is solid") && both != up,
            "{both}"
        );
        assert!(gone.contains("not found"), "{gone}");
    }

    #[test]
    fn every_game_of_the_table_begins_on_its_own_day() {
        let root = TempDir::new("engine-plugins-days");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        for played in &PLAYED {
            let plan = plan_for(&root, &["Base.esm"], played.games);
            let plugins = PluginFiles::find(&plan).unwrap();
            let (simulation, _) = plugins.start(Vec::new(), Grants::new()).unwrap();
            let date = clock_in(simulation.sim().world().stores()).date();
            // The game counts its months from 0, and the table from 1.
            let Day { year, month, day } = played.first_day;
            assert_eq!(
                (date.year, date.month + 1, date.day),
                (year.into(), month, day)
            );
        }
        let days = PLAYED.each_ref().map(|played| played.first_day.year);
        assert_eq!(days, [2281, 2277, 2277]);
    }

    #[test]
    fn a_world_that_is_handed_a_day_begins_on_it_and_keeps_it() {
        let root = TempDir::new("engine-plugins-handed-day");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        let plan = plan_for(&root, &["Base.esm"], &[Game::NewVegas]);
        // Without a handed day the game begins on the day of its table.
        let plugins = PluginFiles::find(&plan).unwrap();
        let (simulation, _) = plugins.start(Vec::new(), Grants::new()).unwrap();
        let date = clock_in(simulation.sim().world().stores()).date();
        assert_eq!((date.year, date.month + 1, date.day), (2281, 10, 13));
        // Handed a day, the same plugins begin on it, and a second game keeps what the first read.
        let handed = FirstDay::new(2281, 5, 4).unwrap();
        let plugins = PluginFiles::find(&plan).unwrap().begins_on(handed);
        let (simulation, _) = plugins.start(Vec::new(), Grants::new()).unwrap();
        let date = clock_in(simulation.sim().world().stores()).date();
        assert_eq!((date.year, date.month + 1, date.day), (2281, 5, 4));
        let (again, _) = plugins.start(Vec::new(), Grants::new()).unwrap();
        let date = clock_in(again.sim().world().stores()).date();
        assert_eq!((date.year, date.month + 1, date.day), (2281, 5, 4));
    }

    #[test]
    fn every_game_of_the_table_has_its_own_rules_as_long_as_no_plugin_has_others() {
        let root = TempDir::new("engine-plugins-rules");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        // The setting is a whole number, and the other one an infinite one, which no rule can use.
        let setting = |local, name: &[u8], value: [u8; 4]| {
            let record = RecordSpec::new(b"GMST", local).sub(b"EDID", name);
            record.sub(b"DATA", &value)
        };
        let settings = [
            setting(0x10, b"iHoursToRespawnCell\0", 9_i32.to_le_bytes()),
            setting(0x11, b"fAVDCritLuckMult\0", f32::INFINITY.to_le_bytes()),
        ];
        write_file(root.path(), "mod/Fast.esp", &plugin(&[], &settings));
        let used: Vec<_> = used_settings().collect();
        for played in &PLAYED {
            let own = played.runs().own();
            let number = |name: &str| {
                let mut settings = own.settings.iter();
                settings.find(|setting| setting.name == name)?.number
            };
            // The table and the simulation know of the same settings.
            assert_eq!(own.settings.len(), used.len());
            for setting in own.settings {
                assert!(used.contains(&setting.name), "{}", setting.name);
            }
            let start = |plugins: &[&str]| {
                let plan = plan_for(&root, plugins, played.games);
                let plugins = PluginFiles::find(&plan).unwrap();
                plugins.start(Vec::new(), Grants::new()).unwrap()
            };
            let names = ValueNames::new(own.values.count, own.values.own);
            let values = ValueRules::new(names, number);
            let (simulation, problems) = start(&["Base.esm"]);
            assert!(problems.is_empty(), "{problems:?}");
            assert_eq!(simulation.rules().values, values);
            let hours = simulation.rules().time.hours_to_respawn;
            assert_eq!(hours, Some(72), "{}", played.name);

            let (simulation, problems) = start(&["Base.esm", "Fast.esp"]);
            assert_eq!(simulation.rules().values, values);
            assert_eq!(simulation.rules().time.hours_to_respawn, Some(9));
            let [problem] = &problems[..] else {
                panic!("{problems:?}")
            };
            let problem = problem.to_string();
            assert!(problem.starts_with("Fast.esp: "), "{problem}");
            assert!(problem.contains("fAVDCritLuckMult"), "{problem}");
        }
        // What a point of Agility gives, and what one of the skills is called.
        let differs = |played: &Played| {
            let own = played.runs().own();
            (own.settings[2].number, own.values.own[0].1)
        };
        let differ = PLAYED.each_ref().map(differs);
        let new_vegas = (Some(3.0), "Guns");
        assert_eq!(differ, [new_vegas, (Some(2.0), "Small Guns"), new_vegas]);
    }

    #[test]
    fn a_plan_for_no_game_that_there_is_is_refused() {
        let root = TempDir::new("engine-plugins-no-game");
        let games = [Game::Fallout3, Game::NewVegas];
        let error = PluginFiles::find(&plan_for(&root, &[], &games)).unwrap_err();
        assert_eq!(error, PluginFilesError::Games(games.to_vec()));
        assert!(error.to_string().contains("[fallout3, new-vegas]"));
    }
}
