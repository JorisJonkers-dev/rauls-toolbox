// SPDX-License-Identifier: GPL-3.0-only

//! The file with what the player chose.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use bevy::ecs::resource::Resource;
use nvbase_files::{Atomic, FileSystem, OsFs};
use nvbase_schema::{Contract, ReadPolicy, Refused};
use toml::{Table, Value};

use crate::Settings;

/// The name of the version in the file. No setting can have it, because it has no dot.
const VERSION: &str = "schema_version";

/// The first lines of the file, for a player who opens it.
const HEAD: &str =
    "# What you changed in the settings of the engine. What is not here has its default.
# The engine writes this file again after a change. It keeps every name and value, and no comment.
";

/// The file with the settings of the player: what the player chose, and nothing else.
///
/// It is one for all games on this machine, so it is never in the folder of an Instance or of the
/// saves. Whoever starts the engine says in which folder it is.
///
/// The file is written whole. A file that is no settings file any more is kept under another name
/// when a new one is written, and one of a newer engine is never replaced.
#[derive(Resource, Debug, Clone)]
// state: presentation
pub struct SettingsFile<F = OsFs> {
    path: PathBuf,
    files: F,
}

impl Contract for SettingsFile {
    const NAME: &'static str = "engine-settings.toml";
    const CURRENT: u32 = 1;
    const POLICY: ReadPolicy = ReadPolicy::AllSince(1);
}

/// What is added to the name of a file that could not be read, when a new one takes its place.
pub const DAMAGED: &str = ".damaged";

/// Why the settings of the player were not read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsFileError {
    /// The system says no.
    Io(io::ErrorKind, String),
    /// The file holds something else than settings, as the text says.
    Damaged(String),
    /// Another engine wrote it.
    Version(Refused),
}

impl fmt::Display for SettingsFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(_, said) => f.write_str(said),
            Self::Damaged(said) => write!(f, "it cannot be read: {said}"),
            Self::Version(refused) => refused.fmt(f),
        }
    }
}

impl std::error::Error for SettingsFileError {}

impl From<io::Error> for SettingsFileError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind(), error.to_string())
    }
}

impl SettingsFile {
    /// The file in this folder of the disk. The folder is made with the first write.
    #[must_use]
    pub fn new(folder: impl AsRef<Path>) -> Self {
        Self::on(OsFs, folder)
    }
}

impl<F: FileSystem> SettingsFile<F> {
    /// The file in a folder of this file system.
    #[must_use]
    pub fn on(files: F, folder: impl AsRef<Path>) -> Self {
        let path = folder.as_ref().join(SettingsFile::NAME);
        Self { path, files }
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Reads what the player chose. Do it when the engine starts, because every value counts then.
    /// [`Settings::left_aside`] says afterwards what in the file does not count.
    ///
    /// # Errors
    ///
    /// Returns [`SettingsFileError`] when there is a file and it cannot be read. The settings are as
    /// they were then. No file at all is no error: the player changed nothing yet.
    pub fn read(&self, settings: &mut Settings) -> Result<(), SettingsFileError> {
        settings.take_in(self.content()?.unwrap_or_default());
        Ok(())
    }

    /// Writes what the player chose. It returns whether it wrote: not when the file holds that
    /// already, and not when there is no file and nothing to put into it.
    ///
    /// # Errors
    ///
    /// Returns [`SettingsFileError`] when the file cannot be written, or when it is one of a newer
    /// engine. Then the file is as it was.
    pub fn write(&self, settings: &Settings) -> Result<bool, SettingsFileError> {
        self.put(&settings.for_the_file())
    }

    /// Writes this into the file, as [`write`](Self::write) does.
    pub(crate) fn put(&self, table: &Table) -> Result<bool, SettingsFileError> {
        let mut way = Atomic::new().sync_dir().skip_unchanged();
        match self.content() {
            Ok(None) if table.is_empty() => return Ok(false),
            Ok(_) => {}
            Err(SettingsFileError::Damaged(_)) => way = way.backup(DAMAGED),
            Err(error) => return Err(error),
        }
        let table = toml::to_string(table).map_err(io::Error::other)?;
        let text = format!("{HEAD}{VERSION} = {}\n\n{table}", SettingsFile::CURRENT);
        let written = way.write(&self.files, &self.path, text.as_bytes());
        written.map_err(|error| SettingsFileError::Io(error.io().kind(), error.to_string()))
    }

    /// What the file has besides its version, or `None` when there is no file.
    fn content(&self) -> Result<Option<Table>, SettingsFileError> {
        let bytes = match self.files.read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let damaged = |said: &str| SettingsFileError::Damaged(said.to_owned());
        let text = String::from_utf8(bytes).map_err(|_| damaged("it is no text"))?;
        let table = text.parse::<Table>();
        let mut table = table.map_err(|error| {
            let before = error.span().and_then(|span| text.get(..span.start));
            let line = before.map_or(0, |before| before.matches('\n').count()) + 1;
            damaged(&format!("line {line}: {}", error.message()))
        })?;
        let version = table.remove(VERSION);
        let version = version.as_ref().and_then(Value::as_integer);
        let version = version.and_then(|version| u32::try_from(version).ok());
        let version = version.ok_or_else(|| damaged("it does not say its version"))?;
        SettingsFile::accept(version).map_err(SettingsFileError::Version)?;
        Ok(Some(table))
    }
}

#[cfg(test)]
mod tests {
    use nvbase_files::{MemFs, Op};

    use super::*;
    use crate::testing::{LAMPS, MIST, PACE, RATE, settings};
    use crate::{LeftAside, SettingValue, WhyAside};

    const FOLDER: &str = "/player";

    fn path() -> PathBuf {
        Path::new(FOLDER).join("engine-settings.toml")
    }

    fn aside() -> PathBuf {
        Path::new(FOLDER).join("engine-settings.toml.damaged")
    }

    fn with(text: &str) -> MemFs {
        MemFs::new().file_bytes(path(), text)
    }

    fn text(files: &MemFs) -> String {
        String::from_utf8(files.content(path()).unwrap()).unwrap()
    }

    #[test]
    fn only_what_the_player_chose_is_in_the_file_and_it_is_back_at_the_next_start() {
        let files = MemFs::new();
        let file = SettingsFile::on(&files, FOLDER);
        let mut playing = settings();
        assert_eq!(file.read(&mut playing), Ok(()));
        // Nothing was chosen, so there is no file.
        assert_eq!(
            (file.write(&playing), files.content(path())),
            (Ok(false), None)
        );

        for (name, value) in [
            ("test.lamps", SettingValue::Bool(true)),
            ("test.pace", SettingValue::Integer(7)),
            ("test.mist", SettingValue::Text("thin".to_owned())),
            // Of the game, so a save has it and not this file.
            ("test.rate", SettingValue::Integer(30)),
        ] {
            playing.set(name, value).unwrap();
        }
        assert_eq!(file.write(&playing), Ok(true));
        assert_eq!(file.write(&playing), Ok(false));
        assert_eq!(
            text(&files),
            "# What you changed in the settings of the engine. What is not here has its default.\n\
             # The engine writes this file again after a change. It keeps every name and value, and \
             no comment.\n\
             schema_version = 1\n\n\
             \"test.lamps\" = true\n\"test.mist\" = \"thin\"\n\"test.pace\" = 7\n"
        );

        // What waited for a load or a start counts now.
        let mut next = settings();
        file.read(&mut next).unwrap();
        assert_eq!(
            (next.get(LAMPS), next.get(PACE), next.get(RATE)),
            (true, 7, 60)
        );
        assert_eq!(next.get(MIST), "thin");
        assert_eq!(next.left_aside(), []);

        // What goes back to its default leaves the file.
        for name in ["test.lamps", "test.mist", "test.pace"] {
            next.reset(name).unwrap();
        }
        assert_eq!(file.write(&next), Ok(true));
        assert!(text(&files).ends_with("schema_version = 1\n\n"));
    }

    #[test]
    fn what_does_not_count_is_named_and_stays_in_the_file() {
        let old = "schema_version = 1\n\"test.pace\" = 70\n\"test.rate\" = 30\n\
                   \"test.lamps\" = [1, 2]\n\"mod.gone.open\" = \"key:KeyO\"\n";
        let files = with(old);
        let file = SettingsFile::on(&files, FOLDER);
        let mut settings = settings();
        file.read(&mut settings).unwrap();
        assert_eq!((settings.get(PACE), settings.get(RATE)), (4, 60));
        let because = |reason: &str| WhyAside::DoesNotFit(reason.to_owned());
        let named = settings.left_aside();
        let want = [
            ("mod.gone.open", WhyAside::Unknown),
            (
                "test.lamps",
                because("a setting has no value of the type array"),
            ),
            ("test.pace", because("it is a whole number from 1 to 9")),
            ("test.rate", WhyAside::OfTheGame),
        ];
        let want = want.map(|(name, why)| LeftAside {
            name: name.to_owned(),
            why,
        });
        assert_eq!(named, want);
        let told: Vec<_> = named.iter().map(ToString::to_string).collect();
        assert_eq!(
            told,
            [
                "there is no setting `mod.gone.open`; it is kept",
                "the setting `test.lamps` has its default, because a setting has no value of the type array",
                "the setting `test.pace` has its default, because it is a whole number from 1 to 9",
                "the setting `test.rate` belongs to a game that is saved, so it does not count here",
            ]
        );

        // The player changes one of them and another setting.
        settings.set("test.pace", SettingValue::Integer(9)).unwrap();
        let thin = SettingValue::Text("thin".to_owned());
        settings.set("test.mist", thin).unwrap();
        assert_eq!(file.write(&settings), Ok(true));
        let now = text(&files).parse::<Table>().unwrap();
        let mut want = old.parse::<Table>().unwrap();
        want.insert("test.pace".to_owned(), Value::Integer(9));
        want.insert("test.mist".to_owned(), Value::String("thin".to_owned()));
        assert_eq!(now, want);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_put_aside_when_a_new_one_is_written() {
        for (old, told) in [
            ("schema_version = 1\na b\n", "it cannot be read: line 2: "),
            (
                "\"test.pace\" = 7\n",
                "it cannot be read: it does not say its version",
            ),
            ("schema_version = \"1\"\n", "it does not say its version"),
        ] {
            let files = with(old);
            let file = SettingsFile::on(&files, FOLDER);
            let mut settings = settings();
            let error = file.read(&mut settings).unwrap_err().to_string();
            assert!(error.contains(told), "{error}");
            assert_eq!(settings.get(PACE), 4);
            assert_eq!(files.content(aside()), None);

            settings.set("test.pace", SettingValue::Integer(5)).unwrap();
            assert_eq!(file.write(&settings), Ok(true));
            assert_eq!(files.content(aside()).unwrap(), old.as_bytes());
            assert!(text(&files).contains("\"test.pace\" = 5"));
        }
        let files = MemFs::new().file_bytes(path(), [0xFF, 0xFE]);
        let error = SettingsFile::on(&files, FOLDER).read(&mut settings());
        assert_eq!(
            error,
            Err(SettingsFileError::Damaged("it is no text".to_owned()))
        );
    }

    #[test]
    fn a_file_of_a_newer_engine_is_never_replaced() {
        let new = "schema_version = 2\n\"test.pace\" = 7\n";
        let files = with(new);
        let file = SettingsFile::on(&files, FOLDER);
        let mut settings = settings();
        let error = file.read(&mut settings).unwrap_err();
        assert_eq!(
            error.to_string(),
            "version 2 is not supported; this program reads version 1 only, so it has to be updated"
        );
        settings.set("test.pace", SettingValue::Integer(5)).unwrap();
        assert_eq!(file.write(&settings), Err(error));
        assert_eq!(text(&files), new);
    }

    #[test]
    fn a_write_that_fails_leaves_the_file_as_it_was() {
        let old = "schema_version = 1\n\"test.pace\" = 7\n";
        let mut settings = settings();
        settings.set("test.pace", SettingValue::Integer(5)).unwrap();
        let size = u64::try_from(old.len()).unwrap();
        for files in [
            with(old).fail(Op::Rename, path()),
            with(old).sized(size),
            with(old).fail(Op::Read, path()),
        ] {
            let error = SettingsFile::on(&files, FOLDER).write(&settings);
            assert!(matches!(error, Err(SettingsFileError::Io(..))), "{error:?}");
            assert_eq!(files.paths().last(), Some(&path()));
            assert_eq!(files.content(path()).unwrap(), old.as_bytes());
        }
        let files = with(old).fail(Op::Read, path());
        let error = SettingsFile::on(&files, FOLDER).read(&mut settings);
        assert!(matches!(error, Err(SettingsFileError::Io(..))), "{error:?}");
        assert_eq!(settings.get_chosen(PACE), 5);
    }
}
