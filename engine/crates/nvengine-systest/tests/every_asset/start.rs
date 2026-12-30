// SPDX-License-Identifier: GPL-3.0-only

//! The start of a game from its own plugins, as `nvengine check` does it: which records become something, which do not and
//! why, what stands in the world, and what it takes.

use std::fs::File;
use std::time::Instant;

use nvdata_records::table::{Fault, Limits, LoadedTable, TableLoader, scan_plugin};
use nvdata_resolve::{FormId, LoadOrder, RecordKind};
use nvdata_testkit::TempDir;
use nvdata_testkit::game_data::{RootKind, Table, par_map, peak_resident_kib};
use nvdata_vfs::VPath;
use nvengine_loop::{PluginFiles, PluginProblem};
use nvengine_render::{DefaultGround, GroundState};
use nvplay_contract::plan::LaunchPlan;
use nvsim_core::{FormError, FormFault, Forms, Grants};
use nvsim_world::rows::cell::{CellRow, LandRow, cells};
use nvsim_world::rows::reference::{ReferenceRow, Unseen};

use super::convert::{Contexts, is_model};
use super::{
    PROBLEM_ROWS, Part, Placed, RECORD_ROWS, START_ROWS, UNUSED_ROWS, creatures, far_land, people,
    water,
};

/// The types of records with a layout in `nvdata-records`.
const RECORDS: &[&str] = &[
    "ACHR", "ACRE", "ACTI", "ADDN", "ALCH", "ALOC", "AMEF", "AMMO", "ANIO", "ARMA", "ARMO", "ASPC",
    "AVIF", "BOOK", "BPTD", "CAMS", "CCRD", "CDCK", "CELL", "CHAL", "CHIP", "CLAS", "CLMT", "CMNY",
    "COBJ", "CONT", "CPTH", "CREA", "CSNO", "CSTY", "DEBR", "DEHY", "DIAL", "DOBJ", "DOOR", "ECZN",
    "EFSH", "ENCH", "EXPL", "EYES", "FACT", "FLST", "FURN", "GLOB", "GMST", "GRAS", "HAIR", "HDPT",
    "HUNG", "IDLE", "IDLM", "IMAD", "IMGS", "IMOD", "INFO", "INGR", "IPCT", "IPDS", "KEYM", "LAND",
    "LGTM", "LIGH", "LSCR", "LSCT", "LTEX", "LVLC", "LVLI", "LVLN", "MESG", "MGEF", "MICN", "MISC",
    "MSET", "MSTT", "MUSC", "NAVI", "NAVM", "NOTE", "NPC_", "PACK", "PERK", "PGRE", "PROJ", "PWAT",
    "QUST", "RACE", "RADS", "RCCT", "RCPE", "REFR", "REGN", "REPU", "RGDL", "SCOL", "SCPT", "SLPD",
    "SOUN", "SPEL", "STAT", "TACT", "TERM", "TREE", "TXST", "VTYP", "WATR", "WEAP", "WRLD", "WTHR",
];

fn name_of(kind: [u8; 4]) -> &'static str {
    let mut all = RECORDS.iter();
    let known = all.find(|name| name.as_bytes() == kind);
    known.copied().unwrap_or("another type")
}

/// The row for all of them, and with a reason and a type for those of each kind.
const WITHOUT_MODEL: &str = "things placed that have no model";

/// The numbers of one game.
pub struct Numbers<'a> {
    root: RootKind,
    table: &'a mut Table,
}

impl Numbers<'_> {
    pub fn is(&mut self, what: &'static str, number: usize) {
        let row = [START_ROWS, what, "", ""];
        self.table.add(self.root, row, "number", number as u64);
    }

    fn wrong(&mut self, what: &'static str, why: &'static str, number: usize) {
        let row = [PROBLEM_ROWS, what, why, ""];
        self.table.add(self.root, row, "number", number as u64);
    }
}

/// Starts the game, and gives the models of what stands in it.
pub fn start(part: &Part, table: &mut Table, contexts: Contexts) -> Placed {
    let mut numbers = Numbers {
        root: part.root,
        table,
    };
    numbers.is("plugins", part.plugins.len());
    let written = TempDir::new("every-asset-start");
    let folder = |path: &std::path::Path| path.to_string_lossy().into_owned();
    let plan = LaunchPlan {
        data_folders: vec![folder(&part.folder)],
        overwrite_folder: folder(written.path()),
        plugins: part.plugins.clone(),
        ..LaunchPlan::default()
    };
    let begun = Instant::now();
    let Ok(files) = PluginFiles::find(&plan.sealed()) else {
        numbers.wrong("every plugin", "they are no load order", part.plugins.len());
        return Placed::new();
    };
    let started = files.start(Vec::new(), Grants::new());
    let took = begun.elapsed().as_millis();
    let (simulation, problems) = started.expect("the parts of the simulation fit together");
    numbers.is(
        "milliseconds until the game stands ready",
        usize::try_from(took).unwrap_or(usize::MAX),
    );
    if let Some(peak) = peak_resident_kib() {
        let megabytes = usize::try_from(peak / 1024).unwrap_or(usize::MAX);
        numbers.is("megabytes of memory at most until then", megabytes);
    }
    for problem in &problems {
        wrong(&mut numbers, problem);
    }

    let world = simulation.sim().world();
    let forms = world.stores().forms();
    let worldspaces = records(&mut numbers, part, forms);
    far_land::worldspaces(part, worldspaces.into_iter(), forms, numbers.table);
    ground(&mut numbers, part, cells(forms));
    let mut files = people::Files::new(part, contexts);
    people::people(part, forms, &mut files, numbers.table);
    creatures::creatures(part, forms, &mut files, numbers.table);
    water::water(&mut numbers, &part.source, forms);
    let (_, things) = world.subscribe::<ReferenceRow>();
    unseen(&mut numbers, &things.added, forms);
    placed(&mut numbers, part, &things.added)
}

/// Why the things without a model have none, by the type of their object.
fn unseen(numbers: &mut Numbers<'_>, things: &[(impl Sized, ReferenceRow)], forms: Forms<'_>) {
    let name = |kind: RecordKind| name_of(kind.signature());
    for (_, row) in things {
        let (why, kind) = match row.unseen(forms) {
            None if row.is_disabled => ("they are switched off", ""),
            None => continue,
            Some(Unseen::NoObject) => ("no plugin has their object", ""),
            Some(Unseen::NotRead(kind)) => {
                ("nobody reads what such a thing looks like", name(kind))
            }
            Some(Unseen::NoModel(kind)) => ("their object names no model", name(kind)),
            Some(Unseen::Somebody) => ("they are people and creatures", ""),
            Some(Unseen::Tree) => ("they are trees", ""),
        };
        let row = [START_ROWS, WITHOUT_MODEL, why, kind];
        numbers.table.add(numbers.root, row, "number", 1);
    }
}

fn placed(numbers: &mut Numbers<'_>, part: &Part, things: &[(impl Sized, ReferenceRow)]) -> Placed {
    let mut models = Placed::new();
    numbers.is("things placed in the world", things.len());
    for (_, row) in things {
        let model = row.model.as_deref();
        // A path that is none of the game counts as a file that is not there.
        let file = model.map(|path| {
            let there = part.source.provider(path).is_some();
            VPath::new(path).ok().filter(|_| there)
        });
        match file {
            None => numbers.is(WITHOUT_MODEL, 1),
            Some(None) => numbers.is("things placed whose model no file has", 1),
            Some(Some(path)) if is_model(&path) => *models.entry(path).or_insert(0) += 1,
            Some(Some(_)) => numbers.is("things placed whose model is of another kind", 1),
        }
    }
    models
}

/// Which records of the plugins became a form, by their type. A type without one is not in the simulation yet. Gives the
/// worldspaces among them.
fn records(numbers: &mut Numbers<'_>, part: &Part, forms: Forms<'_>) -> Vec<FormId> {
    let mut worldspaces = Vec::new();
    let Ok(order) = LoadOrder::from_names(&part.plugins) else {
        return worldspaces;
    };
    let all = every_record(part, &order);
    water::unused(numbers, part, &order, &all);
    for record in all.table.winners() {
        let row = [
            RECORD_ROWS,
            name_of(RecordKind::signature(record.kind)),
            "",
            "",
        ];
        numbers.table.add(numbers.root, row, "records", 1);
        let used = u64::from(forms.kind(record.id).is_some());
        numbers.table.add(numbers.root, row, "used", used);
        let left = 1 - used;
        numbers.table.add(numbers.root, row, "unused", left);
        if RecordKind::signature(record.kind) == *b"WRLD" {
            worldspaces.push(record.id);
        }
    }
    worldspaces
}

/// The same table that the start made and does not give out.
fn every_record(part: &Part, order: &LoadOrder) -> LoadedTable {
    let limits = Limits::DEFAULT;
    let mut loader = TableLoader::new(order, limits);
    for plugin in order.iter() {
        // A plugin that cannot be read is among the problems of the start already.
        if let Ok(file) = File::open(part.folder.join(plugin.as_str()))
            && let Ok(scanned) = scan_plugin(order, plugin, file, &limits)
        {
            loader.add(scanned);
        }
    }
    loader.finish()
}

/// Makes the ground of every cell, as the engine does when somebody comes near.
fn ground(numbers: &mut Numbers<'_>, part: &Part, rows: Vec<(impl Sized, CellRow)>) {
    numbers.is("cells", rows.len());
    let lands: Vec<([i32; 2], LandRow)> = rows
        .into_iter()
        .filter_map(|(_, row)| Some((row.grid?, row.land?)))
        .collect();
    let found = par_map(&lands, |(grid, land)| {
        // Which texture the settings file of the game names is not looked at, so it can be counted what needs it.
        let state = GroundState::new(*grid, land, &DefaultGround::default());
        let plain = state.quarters.iter().filter(|one| one.base.is_none());
        let plain = plain.count();
        let quarters = state.quarters.iter();
        let textures = quarters.flat_map(|quarter| {
            let layers = quarter.layers.iter().map(|layer| &layer.texture);
            std::iter::once(&quarter.base).chain(layers)
        });
        let files = textures.flatten().flat_map(|texture| {
            let directions = texture.directions.as_ref();
            std::iter::once(&texture.colours).chain(directions.map(|directions| &directions.file))
        });
        let missing = files.filter(|path| part.source.provider(path).is_none());
        (plain, missing.count() as u64)
    });
    numbers.is("cells whose ground the engine makes", lands.len());
    let plain = found.iter().map(|(plain, _)| plain).sum();
    numbers.is(
        "quarters of the ground without a texture of their own",
        plain,
    );
    let row = [
        UNUSED_ROWS,
        "a texture of the ground",
        "no file of the game has it",
        "the ground of a cell",
    ];
    for (_, times) in found.into_iter().filter(|(_, times)| *times > 0) {
        numbers.table.add(numbers.root, row, "files", 1);
        numbers.table.add(numbers.root, row, "times", times);
    }
}

fn wrong(numbers: &mut Numbers<'_>, problem: &PluginProblem) {
    match problem {
        PluginProblem::Records(problem) => {
            let (what, why, number) = fault(&problem.fault);
            numbers.wrong(what, why, number);
        }
        PluginProblem::Form(problem) => match &problem.fault {
            FormFault::NotOpened { records, .. } => {
                numbers.wrong("a record", "its plugin does not open", *records);
            }
            FormFault::Record { kind, error, .. } => {
                numbers.wrong(name_of(kind.signature()), form_class(error), 1);
            }
            FormFault::More { records } => {
                numbers.wrong(
                    "a record",
                    "it is one of many like those that are told",
                    *records,
                );
            }
            _ => numbers.wrong("a record", "another reason", 1),
        },
    }
}

/// What a fault of a plugin leaves out, why, and how many.
const fn fault(fault: &Fault) -> (&'static str, &'static str, usize) {
    const PLUGIN: &str = "a plugin";
    const RECORD: &str = "a record";
    const PIECE: &str = "a piece of a plugin";
    match fault {
        Fault::NotRead => (PLUGIN, "nobody read it", 1),
        Fault::Header(_) => (PLUGIN, "its header does not read", 1),
        Fault::TooManyMasters { .. } => (PLUGIN, "it names too many masters", 1),
        Fault::TooManyVersions { .. } => (PLUGIN, "there are too many records", 1),
        Fault::Read { .. } => (PIECE, "it cannot be read from the disk", 1),
        Fault::Structure { .. } => (PIECE, "its records and groups do not fit", 1),
        Fault::NotARecord { .. } => (PIECE, "no record starts where one should", 1),
        Fault::MissingMaster { records, .. } => {
            (RECORD, "its master is not in the load order", *records)
        }
        Fault::LateMaster { .. } => (PLUGIN, "a master comes after it; nothing is left out", 1),
        Fault::AboveMasters { .. } => (RECORD, "its id names a master that is not there", 1),
        Fault::Twice { .. } => (RECORD, "it is there twice; the later one counts", 1),
        Fault::KindChanged { .. } => (RECORD, "a plugin gives it another type; it is there", 1),
        Fault::NotInMaster { records, .. } => {
            (RECORD, "its master does not have it; it is there", *records)
        }
        Fault::LostGroups { groups, .. } => (
            "a group of records",
            "what it belongs to is not there; its records are",
            *groups,
        ),
        Fault::More { count } => (PLUGIN, "more problems that are not told", *count),
        _ => (PLUGIN, "another reason", 1),
    }
}

const fn form_class(error: &FormError) -> &'static str {
    match error {
        FormError::Body(_) => "its bytes cannot be read",
        FormError::Container(_) => "it does not unpack, or its parts do not fit",
        FormError::Missing { .. } => "a part that it needs is not there",
        FormError::NoLayout { .. } => "a part of it has no layout",
        FormError::Decode { .. } => "a part of it does not fit its layout",
        FormError::Reference { .. } => "it names a form of a plugin that is not there",
        FormError::Value { .. } => "a part of it says something that cannot be",
        _ => "another reason",
    }
}
