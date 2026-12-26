// SPDX-License-Identifier: GPL-3.0-only

//! Plugin files in the order in which they load, read once: where every version of every record is.
//!
//! What a record is, which version wins and what an id means is decided in `nvdata-records` and `nvdata-resolve`, as for
//! the engine. Here are only the files.

use std::collections::HashSet;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};
use std::time::SystemTime;

use nvdata_esm::{Encoding, HeaderError, PluginHeader, Rules, read_header_from};
use nvdata_records::table::{
    BodyReader, Fault, Limits, LoadedTable, RecordPlace, TableLoader, scan_plugin,
};
use nvdata_records::{Game, Schema};
use nvdata_resolve::{
    Error, FormId, FormKey, LoadOrder, MAX_MASTERS, MasterMap, PluginKey, PluginSlot, RecordKind,
    RecordVersion,
};

use crate::failure::{Failure, guarded};
use crate::record::{Record, Walk};

/// The header is read as the table reads it: `HEDR` may be missing, a cut field is damage.
const HEADER_RULES: Rules = Rules {
    require_hedr: false,
    refuse_cut_field: true,
};

/// More problems of one plugin than anybody reads. A plugin that has more is refused, because damage could be among the
/// ones that are only counted.
const LIMITS: Limits = Limits {
    max_problems: 100_000,
    ..Limits::DEFAULT
};

/// An open plugin file and the reader of its records.
pub(crate) type Opened = (Arc<File>, BodyReader<Arc<File>>);

/// A version of a record and where it is in its file.
pub type Version = RecordVersion<RecordPlace>;

/// One plugin file.
#[derive(Debug)]
pub struct PluginFile {
    /// Where it is, as the caller wrote it.
    pub path: PathBuf,
    /// The file name.
    pub name: PluginKey,
    /// What its header says.
    pub header: PluginHeader,
    seen: Seen,
}

/// What shows that a file is still the one that was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Seen {
    length: u64,
    modified: Option<SystemTime>,
}

impl PluginFile {
    /// Reads the name and the header.
    ///
    /// # Errors
    /// [`Failure::Damaged`] for a file that is no plugin or has a cut header.
    pub fn open(path: &Path) -> Result<Self, Failure> {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let name = PluginKey::new(&name).map_err(|_| {
            Failure::Asked(format!("{:?} is no file name of a plugin", path.display()))
        })?;
        let (file, seen) = open(path)?;
        let header = read_header_from(file, seen.length, HEADER_RULES).map_err(|error| {
            let fault = error
                .get_ref()
                .and_then(|inner| inner.downcast_ref::<HeaderError>())
                .copied();
            match fault {
                Some(fault) => Failure::damaged(path, fault),
                None => Failure::system(path, error),
            }
        })?;
        let count = header.masters.len();
        if count > MAX_MASTERS {
            let reason = format!("the header names {count} masters and a plugin can have 255");
            return Err(Failure::damaged(path, reason));
        }
        Ok(Self {
            path: path.to_owned(),
            name,
            header,
            seen,
        })
    }

    /// The names of the masters.
    #[must_use]
    pub fn masters(&self) -> Vec<String> {
        self.header.master_names(Encoding::Windows1252)
    }

    /// The file again, when it is still the one that was read.
    fn again(&self) -> Result<File, Failure> {
        let (file, _) = open(&self.path)?;
        self.unchanged(&file)?;
        Ok(file)
    }

    /// Refuses an open file that is no longer what was read first. Asked after a read, it sees a change during it too.
    pub(crate) fn unchanged(&self, file: &File) -> Result<(), Failure> {
        let seen = Seen::of(file).map_err(|error| Failure::system(&self.path, error))?;
        if seen == self.seen {
            return Ok(());
        }
        Err(Failure::damaged(
            &self.path,
            "the file was changed after it was opened here; open it again",
        ))
    }
}

impl Seen {
    fn of(file: &File) -> io::Result<Self> {
        let about = file.metadata()?;
        Ok(Self {
            length: about.len(),
            modified: about.modified().ok(),
        })
    }
}

fn open(path: &Path) -> Result<(File, Seen), Failure> {
    let opened = File::open(path).and_then(|file| {
        let seen = Seen::of(&file)?;
        Ok((file, seen))
    });
    opened.map_err(|error| Failure::system(path, error))
}

/// The layouts of the records of a game, read once.
fn layouts(game: Game) -> &'static Schema {
    static NEW_VEGAS: LazyLock<Schema> = LazyLock::new(|| read_layouts(Game::FalloutNewVegas));
    static FALLOUT_3: LazyLock<Schema> = LazyLock::new(|| read_layouts(Game::Fallout3));
    match game {
        Game::FalloutNewVegas => &NEW_VEGAS,
        Game::Fallout3 => &FALLOUT_3,
    }
}

fn read_layouts(game: Game) -> Schema {
    Schema::builtin(game).expect("the tests of nvdata-records read every layout that ships")
}

/// Plugins in load order with all their records.
#[derive(Debug)]
pub struct Loaded {
    /// First the masters that are missing, then the plugins of `files`. So an id that counts to a missing master has a
    /// name, and two plugins that change the same record of it are still seen as such.
    order: LoadOrder,
    /// How many masters are missing.
    missing: usize,
    files: Vec<PluginFile>,
    table: LoadedTable,
    /// The layouts of the game's records.
    pub(crate) layouts: &'static Schema,
}

impl Loaded {
    /// Reads these plugins, the first to load first.
    ///
    /// # Errors
    /// A [`Failure`] with the first file that cannot be read or is damaged; [`Failure::Asked`] for a plugin that is
    /// named twice.
    pub fn read(paths: &[PathBuf], game: Game) -> Result<Self, Failure> {
        let files = paths
            .iter()
            .map(|path| guarded(Some(path), || PluginFile::open(path)))
            .collect::<Result<Vec<_>, _>>()?;
        let mut known: HashSet<PluginKey> = files.iter().map(|file| file.name.clone()).collect();
        let mut names: Vec<PluginKey> = Vec::new();
        for master in files.iter().flat_map(PluginFile::masters) {
            // A name that is none stays unresolved, and the problems say so.
            if let Ok(master) = PluginKey::new(&master)
                && known.insert(master.clone())
            {
                names.push(master);
            }
        }
        let missing = names.len();
        names.extend(files.iter().map(|file| file.name.clone()));
        let order =
            LoadOrder::from_names(names.iter().map(PluginKey::as_str)).map_err(|error| {
                Failure::Asked(match error {
                    Error::DuplicatePlugin { first, .. } => {
                        format!("{first} is in the load order twice")
                    }
                    other => other.to_string(),
                })
            })?;
        let mut loader = TableLoader::new(&order, LIMITS);
        for file in &files {
            loader.add(guarded(Some(&file.path), || {
                let source = file.again()?;
                let scanned = scan_plugin(&order, &file.name, &source, &LIMITS)
                    .map_err(|error| Failure::Asked(error.to_string()))?;
                file.unchanged(&source)?;
                Ok(scanned)
            })?);
        }
        let table = loader.finish();
        for problem in &table.problems {
            if let Some(file) = files.iter().find(|file| file.name == problem.plugin)
                && let Some(reason) = damage(&problem.fault)
            {
                return Err(Failure::damaged(&file.path, reason));
            }
        }
        Ok(Self {
            order,
            missing,
            files,
            table,
            layouts: layouts(game),
        })
    }

    /// The plugins in load order.
    #[must_use]
    pub fn files(&self) -> &[PluginFile] {
        &self.files
    }

    /// The masters that a plugin names and that are not among the plugins.
    pub fn missing_masters(&self) -> impl Iterator<Item = &str> {
        self.order.iter().take(self.missing).map(PluginKey::as_str)
    }

    /// What is odd about the plugins without being damage, one sentence each, in load order. A master that is not among
    /// them is told in [`Loaded::missing_masters`].
    #[must_use]
    pub fn problems(&self) -> Vec<String> {
        let told = self.table.problems.iter().filter(|problem| {
            let plugin = self.files.iter().find(|file| file.name == problem.plugin);
            plugin.is_some_and(|plugin| {
                // The cell that a group is lost without can be in a master that is away.
                !matches!(problem.fault, Fault::LostGroups { .. })
                    || plugin.masters().iter().all(|name| self.slot(name).is_ok())
            })
        });
        told.map(ToString::to_string).collect()
    }

    /// The name of the plugin at a slot.
    #[must_use]
    pub fn plugin(&self, slot: PluginSlot) -> &str {
        self.order.key_of(slot).map_or("", PluginKey::as_str)
    }

    /// The slot of a plugin.
    ///
    /// # Errors
    /// [`Failure::Asked`] when it is not one of the plugins.
    pub fn slot(&self, name: &str) -> Result<PluginSlot, Failure> {
        PluginKey::new(name)
            .ok()
            .and_then(|key| self.order.slot_of(&key))
            .filter(|slot| self.file(*slot).is_ok())
            .ok_or_else(|| Failure::Asked(format!("{name} is not in the load order")))
    }

    /// An id as text: the plugin that the record comes from and the number in it.
    #[must_use]
    pub fn text_of(&self, id: FormId) -> String {
        self.order
            .to_key(id)
            .map_or_else(|_| id.to_string(), |key| key.to_string())
    }

    /// The master list of a plugin, for the ids in its records.
    pub(crate) fn masters_of(&self, slot: PluginSlot) -> Option<&MasterMap> {
        self.table.masters(slot)
    }

    /// Every version of every record.
    pub(crate) fn versions_by_record(&self) -> impl Iterator<Item = &[Version]> {
        self.table.table.records()
    }

    /// The version of a record that wins.
    pub(crate) fn winning(&self, id: FormId) -> Option<&Version> {
        self.table.table.winner(id)
    }

    /// The number of records of all plugins together.
    #[must_use]
    pub fn count(&self) -> usize {
        self.table.table.version_count() + self.table.nameless.len()
    }

    /// Every record of every plugin, or those of one type, in the order of the files.
    ///
    /// # Errors
    /// [`Failure::Asked`] for a type that is none.
    pub fn all(self: &Arc<Self>, kind: Option<&str>) -> Result<Walk, Failure> {
        let versions = self.versions_by_record().flatten();
        self.walk(versions.chain(&self.table.nameless), kind)
    }

    /// The version that wins of every record, or of those of one type: plugin by plugin, each in the order of its file.
    ///
    /// # Errors
    /// [`Failure::Asked`] for a type that is none.
    pub fn winners(self: &Arc<Self>, kind: Option<&str>) -> Result<Walk, Failure> {
        self.walk(self.table.table.winners(), kind)
    }

    fn walk<'v>(
        self: &Arc<Self>,
        versions: impl Iterator<Item = &'v Version>,
        kind: Option<&str>,
    ) -> Result<Walk, Failure> {
        let kind = kind.map(kind_of).transpose()?;
        let mut wanted: Vec<Version> = versions
            .filter(|version| kind.is_none_or(|kind| version.kind == kind))
            .copied()
            .collect();
        wanted.sort_by_key(|version| (version.plugin, version.handle.offset));
        Ok(Walk::new(Arc::clone(self), wanted))
    }

    /// Every version of a record in load order; the last one wins. None for an id that no plugin has.
    ///
    /// # Errors
    /// [`Failure::Asked`] for a text that is no id.
    pub fn versions(self: &Arc<Self>, id: &str) -> Result<Walk, Failure> {
        let found = self.id_of(id)?;
        let versions = found.map_or(&[][..], |id| self.table.table.versions(id));
        Ok(Walk::new(Arc::clone(self), versions.to_vec()))
    }

    /// The version of a record that wins, which can be marked deleted.
    ///
    /// # Errors
    /// [`Failure::Asked`] for a text that is no id, and what reading the record gives.
    pub fn winner(self: &Arc<Self>, id: &str) -> Result<Option<Record>, Failure> {
        let winner = self.id_of(id)?.and_then(|id| self.winning(id));
        let mut walk = Walk::new(Arc::clone(self), winner.copied().into_iter().collect());
        walk.next().transpose()
    }

    /// The id that a text names, if its plugin is known here.
    fn id_of(&self, text: &str) -> Result<Option<FormId>, Failure> {
        let key: FormKey = text.parse().map_err(|_| {
            Failure::Asked(format!(
                "{text:?} is no form ID: write the plugin, a colon and up to six hexadecimal digits, \
                 such as \"MyMod.esp:000801\""
            ))
        })?;
        Ok(self.order.from_key(&key).ok())
    }

    /// The file of one plugin and a reader of its records.
    pub(crate) fn reader(&self, slot: PluginSlot) -> Result<Opened, Failure> {
        let file = Arc::new(self.file(slot)?.again()?);
        Ok((Arc::clone(&file), BodyReader::new(file)))
    }

    /// The file of the plugin at a slot.
    pub(crate) fn file(&self, slot: PluginSlot) -> Result<&PluginFile, Failure> {
        slot.position()
            .and_then(|at| self.files.get(at.checked_sub(self.missing)?))
            .ok_or_else(|| Failure::Asked(format!("no plugin was read for place {slot}")))
    }
}

/// Reads a record type.
fn kind_of(text: &str) -> Result<RecordKind, Failure> {
    <[u8; 4]>::try_from(text.to_ascii_uppercase().as_bytes())
        .map(RecordKind::new)
        .map_err(|_| {
            Failure::Asked(format!(
                "{text:?} is no record type: it has four letters, such as \"WEAP\""
            ))
        })
}

/// What a fault says when it means that the file is damaged. The others leave the records as they are.
fn damage(fault: &Fault) -> Option<String> {
    match fault {
        Fault::NotRead => Some("the plugin was not read".to_owned()),
        Fault::Header(error) => Some(error.to_string()),
        Fault::TooManyMasters { count } => Some(format!("the header names {count} masters")),
        Fault::TooManyVersions { limit, .. } => Some(format!(
            "with this plugin the load order has more than {limit} records, the most that is read"
        )),
        Fault::Read { offset, error } => {
            Some(format!("the file cannot be read at 0x{offset:x} ({error})"))
        }
        Fault::Structure { error, .. } => Some(error.to_string()),
        Fault::NotARecord { offset, found, .. } => Some(format!(
            "no record starts at 0x{offset:x}, the bytes are {found}"
        )),
        Fault::More { count } => Some(format!("it has {count} problems more than are told")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile as Made, RecordSpec};
    use nvdata_testkit::{TempDir, write_file};

    use super::*;

    #[test]
    fn damage_names_the_plugin_that_has_it_and_a_changed_file_is_not_read_on() {
        let place = TempDir::new("python-loaded");
        let record = RecordSpec::new(b"MISC", 0x801).sub(b"EDID", b"MadeUp\0");
        let whole = Made::new()
            .group(GroupSpec::top(b"MISC").record(record))
            .build();
        write_file(place.path(), "whole.esp", &whole);
        write_file(place.path(), "cut.esp", &whole[..whole.len() - 1]);
        let paths = ["whole.esp", "cut.esp"].map(|name| place.path().join(name));
        let game = Game::FalloutNewVegas;
        let failed = Loaded::read(&paths, game).unwrap_err();
        assert!(matches!(failed, Failure::Damaged { path, .. } if path == paths[1]));

        let loaded = Arc::new(Loaded::read(&paths[..1], game).unwrap());
        let found = loaded.winner("Whole.esp:801").unwrap().unwrap();
        assert_eq!(found.text("EDID").unwrap(), Some("MadeUp"));
        write_file(place.path(), "whole.esp", &whole[..whole.len() - 1]);
        let failed = loaded.winner("whole.esp:000801").unwrap_err();
        assert!(matches!(failed, Failure::Damaged { reason, .. } if reason.contains("changed")));
        // What was read before stays.
        assert_eq!(found.form_id(), "whole.esp:000801");
    }

    #[test]
    fn a_lost_group_is_told_unless_a_master_of_its_own_plugin_is_away() {
        let place = TempDir::new("python-lost");
        // The children of a cell that is nowhere.
        let held = RecordSpec::new(b"REFR", 0x802);
        let children = GroupSpec::new(6, 0x801_u32.to_le_bytes()).record(held);
        let cells = GroupSpec::top(b"CELL").group(children);
        let whole = Made::new().group(cells);
        write_file(place.path(), "whole.esp", &whole.build());
        write_file(place.path(), "alone.esp", &whole.master("Away.esm").build());
        let paths = ["whole.esp", "alone.esp"].map(|name| place.path().join(name));
        let loaded = Loaded::read(&paths, Game::FalloutNewVegas).unwrap();
        let problems = loaded.problems();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("whole.esp"), "{problems:?}");
    }
}
