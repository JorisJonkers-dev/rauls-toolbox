// SPDX-License-Identifier: GPL-3.0-only

//! From the plugins of a launch plan to a simulation.

use std::collections::HashMap;
use std::fmt;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_records::table::{
    Limits, LoadedTable, Problem, TableLoader, scan_plugin, unreadable_plugin,
};
use nvdata_records::{Game as Layouts, Schema};
use nvdata_resolve::{LoadOrder, PluginKey};
use nvdata_vfs::{ArchiveTier, Vfs, VfsBuilder};
use nvplay_contract::digest::ALGORITHM;
use nvplay_contract::game::{Day, Game, Played};
use nvplay_contract::plan::{LaunchPlan, PlanProblem};
use nvsim_core::{FormProblem, Grants, ModId};
use nvsim_game::{Setup, Simulation, StartError};
use nvsim_time::FirstDay;

use crate::models::{ModelFiles, Opened};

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
    played: &'static Played,
    plan_digest: Sha256,
}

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
    ///
    /// # Panics
    ///
    /// Never: a plan always writes a digest that can be read.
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
        let digest = plan.compute_digest();
        let digest = digest.trim_start_matches(ALGORITHM).trim_start_matches(':');
        let plan_digest = digest.parse().expect("the digest was just written");
        Ok(Self {
            order,
            files,
            models: Arc::new(ModelFiles::of(folders, archives)),
            played,
            plan_digest,
        })
    }

    /// What is played, with everything that depends on it.
    #[must_use]
    pub const fn played(&self) -> &'static Played {
        self.played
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

    /// The day on which a new game begins.
    fn first_day(&self) -> FirstDay {
        let Day { year, month, day } = self.played.first_day;
        FirstDay::new(year, month, day).expect("a test has started every game of the table")
    }

    /// Reads the plugins and starts the simulation of their game on its first day, before its first
    /// tick. It comes with everything that is wrong with the plugins: first what is wrong with their records, then
    /// the records that give no form, both in load order.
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
            plan_digest: self.plan_digest,
            mods,
            grants,
            systems: Vec::new(),
        };
        let open = |plugin: &_| self.open(plugin);
        let (simulation, forms) = Simulation::start_on(self.first_day(), setup, open)?;
        let models = Arc::clone(&self.models);
        let simulation = simulation.with_models(move |path| models.read(path));
        let records = records.problems.into_iter().map(PluginProblem::Records);
        let forms = forms.into_iter().map(PluginProblem::Form);
        Ok((simulation, records.chain(forms).collect()))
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
    use nvdata_records::decode::decode_type;
    use nvdata_testkit::lod_bsa::BsaBuilder;
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvdata_testkit::{TempDir, write_file};
    use nvplay_contract::game::PLAYED;
    use nvsim_core::{CommandSource, Tick};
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

        // What was written while the game ran wins over every mod.
        write_file(root.path(), "overwrite/DOORS.esp", &at(5.0));
        assert_eq!(started(&plan(&root, &names)).0[2], place(2, 5.0));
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
    fn a_plan_for_no_game_that_there_is_is_refused() {
        let root = TempDir::new("engine-plugins-no-game");
        let games = [Game::Fallout3, Game::NewVegas];
        let error = PluginFiles::find(&plan_for(&root, &[], &games)).unwrap_err();
        assert_eq!(error, PluginFilesError::Games(games.to_vec()));
        assert!(error.to_string().contains("[fallout3, new-vegas]"));
    }

    #[test]
    fn a_save_names_the_plan() {
        let root = TempDir::new("engine-plugins-plan");
        write_file(root.path(), "game/Base.esm", &plugin(&[], &[]));
        let plan = plan(&root, &["Base.esm"]);
        let plugins = PluginFiles::find(&plan).unwrap();
        let grants = Grants::new().with_everything(CommandSource::Lab);
        let (simulation, _) = plugins.start(Vec::new(), grants).unwrap();
        assert_eq!(simulation.sim().world().tick(), Tick(0));
        let header = simulation.save().unwrap().header;
        assert_eq!(format!("sha256:{}", header.plan_digest), plan.digest);
    }
}
