// SPDX-License-Identifier: GPL-3.0-only
//! A change to the options that a person names, with a plan: which line of which file gets which value, and what it was.
//! Only those lines are written. Every other byte stays, and so do the files of a Profile that the change does not need.

use std::path::{Path, PathBuf};

use nvbase_files::{Atomic, OsFs};
use nvmod_api::run::{GameIni, game_ini};
use nvmod_instance::{Game, find_ci, values};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{File, Line, Look, RunFiles, Texts, Values, Window, options_of, read_of};
use crate::display::{DisplaySettings, Refusal};
use crate::game_ini::{get, set};

/// The options to change, by their id in [`options_of`] the game, and the values they get. An option that is not named is never
/// written, not even with the value it has.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Named {
    /// The ids.
    pub ids: Vec<&'static str>,
    /// The values. Only those of the named options count.
    pub values: Values,
}

impl Named {
    /// Whether every named option has a value in its range.
    ///
    /// # Errors
    /// The first value that is out of range, in words a person can read.
    pub fn check(&self) -> Result<(), String> {
        let v = &self.values;
        for id in &self.ids {
            let range = |what: &str, value: String, range: &str| {
                Err(format!("the {what} {value} is out of range ({range})"))
            };
            match *id {
                "res" => DisplaySettings {
                    width: Some(v.width),
                    height: Some(v.height),
                    ..DisplaySettings::default()
                }
                .check()?,
                "cap" => DisplaySettings {
                    frame_rate_cap: Some(v.frame_cap),
                    ..DisplaySettings::default()
                }
                .check()?,
                "win" if v.window == Window::Borderless => {
                    return Err("a borderless window cannot be set yet".to_owned());
                }
                "shadow" if !(1..=5).contains(&v.shadow) => {
                    return range(
                        "shadow distance",
                        v.shadow.to_string(),
                        "1, near, to 5, very far",
                    );
                }
                "aniso" if ![1, 4, 8, 16].contains(&v.anisotropy) => {
                    return range(
                        "anisotropy",
                        v.anisotropy.to_string(),
                        "1 for off, 4, 8 or 16",
                    );
                }
                "fov" if !(60..=110).contains(&v.fov) => {
                    return range("field of view", v.fov.to_string(), "60 to 110 degrees");
                }
                "vol" if v.volume > 100 => {
                    return range("volume", v.volume.to_string(), "0 to 100");
                }
                "sens" if !(1.0..=10.0).contains(&v.sensitivity) => {
                    return range("mouse sensitivity", v.sensitivity.to_string(), "1 to 10");
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The lines to write for `game`, each with its text.
    fn lines(&self, game: Game) -> impl Iterator<Item = (Line, String)> {
        options_of(game)
            .iter()
            .filter(|(id, _)| self.ids.contains(id))
            .flat_map(|(id, lines)| lines.iter().copied().zip(self.values.texts(id)))
            .filter(|(line, _)| line.written)
    }
}

/// One line of an INI file that a change writes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LineChange {
    /// The name of the file.
    pub file: String,
    /// The section, without brackets.
    pub section: String,
    /// The key.
    pub key: String,
    /// The text of the value before. None when the file had no such line.
    pub old: Option<String>,
    /// The text of the value after.
    pub new: String,
}

impl std::fmt::Display for LineChange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} [{}] {}: {} -> {}",
            self.file,
            self.section,
            self.key,
            value_words(self.old.as_deref()),
            value_words(Some(&self.new))
        )
    }
}

/// The text of a value for a person, who does not see an empty one.
#[must_use]
pub fn value_words(value: Option<&str>) -> &str {
    match value {
        None => "(not set)",
        Some("") => "(empty)",
        Some(value) => value,
    }
}

/// A file as it was read and as it will be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileChange {
    pub(crate) path: PathBuf,
    pub(crate) before: Option<Vec<u8>>,
    pub(crate) after: Vec<u8>,
}

/// A change to the INI files of a Profile: worked out by [`plan_run`] or [`crate::game_ini::ttw::plan`], written by
/// [`RunChange::write`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunChange {
    pub(crate) lines: Vec<LineChange>,
    pub(crate) files: Vec<FileChange>,
}

/// Whether both texts say the same to a reader of numbers: `75.0000` is `75`.
fn same_value(one: &str, other: &str) -> bool {
    one == other
        || matches!((one.parse::<f64>(), other.parse::<f64>()), (Ok(a), Ok(b)) if a.total_cmp(&b).is_eq())
}

/// The bytes of a file as text in which every byte is one character, so that an edit gives every other byte back. The
/// game writes these files in the code page of the system, and a name of a graphics card or a folder may be in them.
pub(crate) fn text_of(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| char::from(*byte)).collect()
}

pub(crate) fn bytes_of(text: &str) -> Vec<u8> {
    text.chars()
        .map(|letter| u8::try_from(letter).unwrap_or(b'?'))
        .collect()
}

pub(crate) fn read_bytes(path: &Path) -> Result<Option<Vec<u8>>, Refusal> {
    match std::fs::read(path) {
        // A file with zero bytes is not one the lines can be found in, such as one in UTF-16.
        Ok(bytes) if bytes.contains(&0) => Err(Refusal::Invalid(format!(
            "{} is not a plain text file, so it was left as it is",
            path.display()
        ))),
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Refusal::Io(format!("{}: {e}", path.display()))),
    }
}

/// Refuses a path that leaves `run_dir` through a link: the file at its end is not the Profile's own, it may be the one
/// that the game or a mod manager outside of Raul uses.
pub(crate) fn stays_inside(run_dir: &Path, path: &Path) -> Result<(), Refusal> {
    let own = path.strip_prefix(run_dir).unwrap_or(path);
    let mut at = run_dir.to_owned();
    for part in own.components() {
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|found| found.is_symlink()) {
            return Err(Refusal::Invalid(format!(
                "{} is a link, so a change could reach the settings of another program; nothing was written",
                at.display()
            )));
        }
    }
    Ok(())
}

/// The INI files of a Profile, where the game of its Instance reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniFolder {
    /// The game.
    pub game: Game,
    /// The folder that no change leaves.
    root: PathBuf,
    /// The files.
    files: RunFiles,
}

impl IniFolder {
    /// The files of the run folder `run_dir`, which are those of nv-rs and so of New Vegas.
    fn of_run(run_dir: &Path) -> Self {
        Self {
            game: Game::NewVegas,
            root: run_dir.to_owned(),
            files: RunFiles::of_run(run_dir),
        }
    }

    /// The files of `game`, which its own engine reads: `ini` says where its first one is.
    fn of_engine(instance: &Path, game: Game, ini: GameIni) -> Result<Self, Refusal> {
        // Without a prefix the game runs on Windows, or it was not started yet.
        let folder = ini
            .kept
            .filter(|_| ini.placed.is_some() || !cfg!(windows))
            .and_then(|file| file.parent().map(Path::to_owned));
        let Some(folder) = folder else {
            return Err(if cfg!(windows) {
                Refusal::Invalid(format!(
                    "on Windows {} reads its settings in your own Documents, which Raul does not change; use the options \
                     of the game itself",
                    values(game).name
                ))
            } else {
                Refusal::NoFile(instance.join("compatdata"))
            });
        };
        let own =
            |file: File| find_ci(&folder, file.name()).unwrap_or_else(|| folder.join(file.name()));
        Ok(Self {
            game,
            root: instance.to_owned(),
            files: RunFiles {
                fallout: own(File::Fallout),
                prefs: own(File::Prefs),
                custom: own(File::Custom),
                default_ini: ini
                    .defaults
                    .unwrap_or_else(|| folder.join("Fallout_default.ini")),
            },
        })
    }
}

/// Works out the change of the options `named` in the files of `run_dir`, and writes nothing. See [`plan_in`].
///
/// # Errors
/// As [`plan_in`].
pub fn plan_run(run_dir: &Path, named: &Named) -> Result<RunChange, Refusal> {
    plan_in(&IniFolder::of_run(run_dir), named)
}

/// Works out the change of the options `named` in the files of `folder`, and writes nothing. A missing `Fallout.ini` is
/// made from the game's `Fallout_default.ini` and a missing `FalloutCustom.ini` from nothing; a missing
/// `FalloutPrefs.ini` is not made, because the game makes it at its first start.
///
/// # Errors
/// A value is out of range, a file that the change needs is missing, is no plain text, is reached through a link, or
/// cannot be read.
pub fn plan_in(folder: &IniFolder, named: &Named) -> Result<RunChange, Refusal> {
    named.check().map_err(Refusal::Invalid)?;
    let IniFolder { game, root, files } = folder;
    let mut change = RunChange {
        lines: Vec::new(),
        files: Vec::new(),
    };
    for file in File::ALL {
        let mut wanted = named
            .lines(*game)
            .filter(|(line, _)| line.file == file)
            .peekable();
        if wanted.peek().is_none() {
            continue;
        }
        let path = files.path(file);
        stays_inside(root, path)?;
        let before = read_bytes(path)?;
        let start = match (&before, file) {
            (Some(bytes), _) => bytes.clone(),
            (None, File::Custom) => Vec::new(),
            (None, File::Fallout) => {
                read_bytes(&files.default_ini)?.ok_or_else(|| Refusal::NoFile(path.to_owned()))?
            }
            (None, File::Prefs) => return Err(Refusal::NoFile(path.to_owned())),
        };
        let mut text = text_of(&start);
        let already = change.lines.len();
        for (line, new) in wanted {
            let old = get(&text, line.section, line.key);
            if old.as_deref().is_some_and(|old| same_value(old, &new)) {
                continue;
            }
            text = set(&text, line.section, line.key, &new);
            change.lines.push(LineChange {
                file: file.name().to_owned(),
                section: line.section.to_owned(),
                key: line.key.to_owned(),
                old,
                new,
            });
        }
        if change.lines.len() > already {
            change.files.push(FileChange {
                path: path.to_owned(),
                before,
                after: bytes_of(&text),
            });
        }
    }
    Ok(change)
}

impl RunChange {
    /// The lines that change, file by file. None when every named option has its value already.
    #[must_use]
    pub fn lines(&self) -> &[LineChange] {
        &self.lines
    }

    /// Writes the files, each in one step. When one cannot be written, those before it are put back.
    ///
    /// # Errors
    /// A file changed since the plan, or cannot be written. The text says when a file could not be put back.
    pub fn write(&self) -> Result<(), Refusal> {
        for file in &self.files {
            if read_bytes(&file.path)? != file.before {
                return Err(Refusal::Invalid(format!(
                    "{} was changed in the meantime, so nothing was written",
                    file.path.display()
                )));
            }
        }
        for (at, file) in self.files.iter().enumerate() {
            // A file that is new may be the first one in its folder.
            let folder = file.path.parent().filter(|_| file.before.is_none());
            let made = folder.map_or(Ok(()), std::fs::create_dir_all);
            let written = made.map_err(|error| error.to_string()).and_then(|()| {
                let written = Atomic::new().write(&OsFs, &file.path, &file.after);
                written.map(|_| ()).map_err(|error| error.to_string())
            });
            let Err(error) = written else {
                continue;
            };
            let mut why = format!("{error}. Nothing was changed");
            for done in &self.files[..at] {
                let back = match &done.before {
                    Some(bytes) => Atomic::new()
                        .write(&OsFs, &done.path, bytes)
                        .map(|_| ())
                        .map_err(|error| error.to_string()),
                    None => std::fs::remove_file(&done.path).map_err(|error| error.to_string()),
                };
                if let Err(error) = back {
                    why = format!(
                        "{why}, except that {} has its new lines already and could not be put back: {error}",
                        done.path.display()
                    );
                }
            }
            return Err(Refusal::Io(why));
        }
        Ok(())
    }
}

/// An option as the files of a run folder hold it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// Its id in [`options_of`] the game.
    pub id: &'static str,
    /// Its value in the words that a change takes, or None when a line of it is missing or says something else.
    pub value: Option<String>,
    /// The lines that Raul writes for it, each with its text in the file.
    pub lines: Vec<(Line, Option<String>)>,
}

/// Every option that can be changed, as the files of `folder` hold it. A file that is not there has no lines.
///
/// # Errors
/// A file is there and cannot be read, or is no plain text.
pub fn held_in(folder: &IniFolder) -> Result<Vec<Held>, Refusal> {
    let IniFolder { game, files, .. } = folder;
    let mut texts = Texts::default();
    for file in File::ALL {
        *texts.file_mut(file) = text_of(&read_bytes(files.path(file))?.unwrap_or_default());
    }
    let values = read_of(*game, &texts);
    let held = options_of(*game).iter().map(|(id, lines)| {
        let lines: Vec<_> = lines
            .iter()
            .filter(|line| line.written)
            .map(|line| (*line, get(texts.file(line.file), line.section, line.key)))
            .collect();
        let known = lines
            .iter()
            .all(|(_, text)| text.as_deref().is_some_and(|text| understood(id, text)));
        Held {
            id,
            value: known.then(|| values.word(id)),
            lines,
        }
    });
    Ok(held.filter(|held| !held.lines.is_empty()).collect())
}

/// Whether [`Values::read`] takes `text` for the option `id`, and does not put the default in its place.
fn understood(id: &str, text: &str) -> bool {
    match id {
        "look" => matches!(text, "Original" | "Modern"),
        "win" | "up" | "subs" | "music" | "accel" | "vsame" | "invy" => matches!(text, "0" | "1"),
        "shadow" | "fov" | "vol" | "sens" => text.parse::<f64>().is_ok_and(f64::is_finite),
        _ => text.parse::<u32>().is_ok(),
    }
}

impl Values {
    /// The value of the option `id` in the words that a person gives it in.
    fn word(&self, id: &str) -> String {
        let switch = |on: bool| if on { "on" } else { "off" }.to_owned();
        match id {
            "res" => format!("{}x{}", self.width, self.height),
            "win" => if self.window == Window::Windowed {
                "windowed"
            } else {
                "fullscreen"
            }
            .to_owned(),
            "vsync" => switch(self.vsync),
            "up" => switch(self.upscaling),
            "look" => match self.look {
                Look::Original => "original",
                Look::Modern => "modern",
            }
            .to_owned(),
            "shadow" => self.shadow.to_string(),
            "subs" => switch(self.subtitles),
            "vol" => self.volume.to_string(),
            "music" => switch(self.music),
            "sens" => self.sensitivity.to_string(),
            "accel" => switch(self.accel),
            "vsame" => switch(self.vertical_match),
            "invy" => switch(self.invert_y),
            // What is left has the same words in the file: the frame rate, the anisotropy and the field of view.
            _ => self.texts(id).join(" "),
        }
    }
}

/// Where the INI files of a Profile are, or why its settings cannot be looked at.
type Found = Result<IniFolder, Refusal>;

/// Where the INI files of a Profile of the Instance in `instance` are, with the name of the Profile: of `profile`, else of
/// the active one or the only one. With `all` they are those of every Profile. For New Vegas they are in the run folder of
/// nv-rs. Fallout 3 has only its own engine, so they are where that one reads them: in the Profile when it keeps its own,
/// else in the Wine prefix.
///
/// # Errors
/// Why the Instance cannot be read, or which Profile it does not have.
pub fn ini_folders(
    instance: &Path,
    profile: Option<&str>,
    all: bool,
) -> Result<Vec<(String, Found)>, String> {
    let instance = nvmod_instance::NvmodInstance::open_read_only(instance)
        .map_err(|error| error.to_string())?;
    let profiles = if all {
        instance
            .profile_names()
            .map_err(|error| error.to_string())?
    } else {
        vec![
            instance
                .resolve_profile(profile)
                .map_err(|error| error.to_string())?,
        ]
    };
    Ok(profiles
        .into_iter()
        .map(|name| {
            let game = instance.game().game;
            let found = if game == Game::NewVegas {
                Ok(IniFolder::of_run(&nvmod_plan::run_dir(&instance, &name)))
            } else {
                game_ini(&instance.root, &name)
                    .map_err(|error| Refusal::Invalid(error.summary))
                    .and_then(|ini| IniFolder::of_engine(&instance.root, game, ini))
            };
            (name, found)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FALLOUT: &str = "; the game's settings\r\n[General]\r\nsLanguage=ENGLISH\r\n\r\n[Display]\r\n\
        fGamma=1.0000 ; kept\r\niPresentInterval=1\r\niMaxAnisotropy=8\r\nfShadowDistance=4500\r\n\
        iFrameLimit=60\r\n\r\n[nv-rs Display]\r\nbBorderless=1\r\n";
    const PREFS: &str = "[Display]\r\niSize H=1080\r\niSize W=1920\r\nbFull Screen=1\r\nfDefaultFOV=75.0000\r\n\
        sD3DDevice=\"A Card\"\r\n[Controls]\r\nfMouseHeadingSensitivity=0.0035\r\nbInvertYValues=0\r\n\
        [Audio]\r\nfAudioMasterVolume=0.80\r\n";

    fn held_in_run(run_dir: &Path) -> Result<Vec<Held>, Refusal> {
        held_in(&IniFolder::of_run(run_dir))
    }

    /// A made-up run folder with the first two files, and a letter that is no UTF-8.
    fn run_folder(name: &str) -> (nvdata_testkit::TempDir, RunFiles) {
        let run = nvdata_testkit::TempDir::new(name);
        let files = RunFiles::of_run(run.path());
        std::fs::create_dir_all(files.fallout.parent().unwrap()).unwrap();
        std::fs::write(&files.fallout, FALLOUT).unwrap();
        std::fs::write(&files.prefs, [PREFS.as_bytes(), b"; caf\xe9\r\n"].concat()).unwrap();
        (run, files)
    }

    fn named(ids: &[&'static str], values: Values) -> Named {
        Named {
            ids: ids.to_vec(),
            values,
        }
    }

    #[test]
    fn a_change_writes_the_lines_of_the_named_options_and_no_other_byte() {
        let (run, files) = run_folder("game-plan");
        let values = Values {
            width: 1280,
            height: 1080,
            fov: 75,
            upscaling: true,
            ..Values::default()
        };
        let change = plan_run(run.path(), &named(&["res", "fov", "up"], values)).unwrap();
        let lines: Vec<String> = change.lines().iter().map(ToString::to_string).collect();
        assert_eq!(
            lines,
            [
                "FalloutPrefs.ini [Display] iSize W: 1920 -> 1280",
                "FalloutCustom.ini [Display] bEnableUpscaler: (not set) -> 1",
            ],
            "the height and the field of view are what was asked already"
        );
        assert!(!files.custom.exists(), "a plan writes nothing");
        change.write().unwrap();
        let want = [
            PREFS.replace("iSize W=1920", "iSize W=1280").as_bytes(),
            b"; caf\xe9\r\n",
        ]
        .concat();
        assert_eq!(std::fs::read(&files.prefs).unwrap(), want);
        assert_eq!(std::fs::read(&files.fallout).unwrap(), FALLOUT.as_bytes());
        assert!(
            change.write().is_err(),
            "the files are not what the plan read"
        );
    }

    #[test]
    fn a_shadow_distance_is_from_1_to_5() {
        for (shadow, fits) in [(0, false), (1, true), (5, true), (6, false)] {
            let named = named(
                &["shadow"],
                Values {
                    shadow,
                    ..Values::default()
                },
            );
            assert_eq!(named.check().is_ok(), fits, "{shadow}");
        }
    }

    #[test]
    fn a_change_that_must_not_be_made_is_refused_and_writes_nothing() {
        let (run, files) = run_folder("game-refused");
        let out = |id, values| plan_run(run.path(), &named(&[id], values)).unwrap_err();
        let d = Values::default;
        for (id, values) in [
            ("res", Values { width: 1, ..d() }),
            (
                "cap",
                Values {
                    frame_cap: 9999,
                    ..d()
                },
            ),
            (
                "win",
                Values {
                    window: Window::Borderless,
                    ..d()
                },
            ),
            ("shadow", Values { shadow: 6, ..d() }),
            (
                "aniso",
                Values {
                    anisotropy: 3,
                    ..d()
                },
            ),
            ("fov", Values { fov: 200, ..d() }),
            ("vol", Values { volume: 101, ..d() }),
            (
                "sens",
                Values {
                    sensitivity: f64::NAN,
                    ..d()
                },
            ),
        ] {
            assert!(matches!(out(id, values), Refusal::Invalid(_)), "{id}");
        }
        std::fs::write(&files.prefs, b"[\0D\0").unwrap();
        assert!(matches!(out("fov", d()), Refusal::Invalid(_)));
        std::fs::remove_file(&files.prefs).unwrap();
        assert!(matches!(out("fov", d()), Refusal::NoFile(_)));
        std::fs::remove_file(&files.fallout).unwrap();
        assert!(matches!(out("cap", d()), Refusal::NoFile(_)));
        std::fs::write(&files.default_ini, "[Display]\niFrameLimit=1\n").unwrap();
        let first = plan_run(run.path(), &named(&["cap"], d())).unwrap();
        first.write().unwrap();
        let made = std::fs::read_to_string(&files.fallout).unwrap();
        assert_eq!(made, "[Display]\niFrameLimit=60\n");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_run_folder_is_never_written_through() {
        let (run, files) = run_folder("game-link");
        let theirs = nvdata_testkit::TempDir::new("game-theirs");
        let folder = files.prefs.parent().unwrap();
        let other = theirs.path().join("FalloutNV");
        std::fs::rename(folder, &other).unwrap();
        std::os::unix::fs::symlink(&other, folder).unwrap();
        let values = Values {
            fov: 90,
            ..Values::default()
        };
        let why = plan_run(run.path(), &named(&["fov"], values)).unwrap_err();
        assert!(why.to_string().contains("is a link"), "{why}");
    }

    #[cfg(unix)]
    #[test]
    fn the_files_before_one_that_cannot_be_written_are_put_back() {
        let (run, files) = run_folder("game-back");
        std::fs::write(&files.custom, "[Display]\n").unwrap();
        let values = Values {
            vsync: false,
            upscaling: true,
            ..Values::default()
        };
        let change = plan_run(run.path(), &named(&["vsync", "up"], values)).unwrap();
        let mut read_only = std::fs::metadata(&files.custom).unwrap().permissions();
        read_only.set_readonly(true);
        std::fs::set_permissions(&files.custom, read_only).unwrap();
        let why = change.write().unwrap_err().to_string();
        assert!(why.ends_with("Nothing was changed"), "{why}");
        assert_eq!(std::fs::read(&files.fallout).unwrap(), FALLOUT.as_bytes());
    }

    #[test]
    fn the_options_are_shown_in_the_words_that_set_them() {
        let (run, _) = run_folder("game-held");
        let held = held_in_run(run.path()).unwrap();
        let value = |id: &str| {
            held.iter()
                .find(|held| held.id == id)
                .unwrap()
                .value
                .clone()
        };
        let is = |id: &str, word: &str| assert_eq!(value(id).as_deref(), Some(word), "{id}");
        is("res", "1920x1080");
        is("win", "fullscreen");
        is("cap", "60");
        is("vsync", "on");
        is("shadow", "3");
        is("fov", "75");
        is("vol", "80");
        is("sens", "5");
        is("invy", "off");
        assert_eq!(value("look"), None);
        assert!(!held.iter().any(|held| held.id == "display"));
    }
}
