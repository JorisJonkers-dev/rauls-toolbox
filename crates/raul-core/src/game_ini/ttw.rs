// SPDX-License-Identifier: GPL-3.0-only

//! The game settings that Tale of Two Wastelands needs, set where the player has none of their own.
//!
//! The values are those of the step "Custom INI" of the Tale of Two Wastelands guide `[documented]`. With the game's
//! own values a new game starts in New Vegas and the choice of wasteland never appears.
//!
//! Only a value that is missing or still the game's own is set. What was set is written down in the Instance, so that a
//! value that the player changes afterwards is theirs from then on, also when they put the game's own back, and so that
//! nothing but what was set here goes back when the Profile loses Tale of Two Wastelands.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{get, set};
use crate::display::Refusal;
use crate::game_settings::{
    FileChange, LineChange, RunChange, bytes_of, read_bytes, stays_inside, text_of, value_words,
};

/// The master that makes a Profile a Tale of Two Wastelands Profile.
pub const MASTER: &str = "TaleOfTwoWastelands.esm";

/// The name of the file in a message.
const INI: &str = "Fallout.ini";

/// Where an Instance keeps what was set.
const RECORD: [&str; 2] = [".nvmod", "ttw-settings.json"];

/// One setting: where it is and the two values it takes.
struct Setting {
    section: &'static str,
    key: &'static str,
    /// With Tale of Two Wastelands.
    ttw: &'static str,
    /// The game's own value.
    default: &'static str,
}

impl Setting {
    /// Its name in the record.
    fn id(&self) -> String {
        format!("{}/{}", self.section, self.key)
    }
}

const SETTINGS: [Setting; 3] = [
    // Tale of Two Wastelands' start quest, which shows the choice of wasteland; the default starts New Vegas.
    Setting {
        section: "General",
        key: "SCharGenQuest",
        ttw: "001FFFF8",
        default: "00102037",
    },
    // The one value its scripts read; 0 gives the "Misconfigured INI settings" box.
    Setting {
        section: "BackgroundLoad",
        key: "bBackgroundLoadLipFiles",
        ttw: "1",
        default: "0",
    },
    // The guide switches the New Vegas intro film off; no script checks it.
    Setting {
        section: "General",
        key: "sIntroMovie",
        ttw: "",
        default: "Fallout INTRO Vsk.bik",
    },
];

/// What Raul set in one file: the setting, and the value that was there before.
type SetHere = BTreeMap<String, Option<String>>;

/// What Raul set in the files of an Instance, by the path of the file in it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    files: BTreeMap<String, SetHere>,
}

/// The `Fallout.ini` of a Profile.
#[derive(Debug, Clone, Copy)]
pub struct IniFile<'a> {
    /// The folder of the Instance. Nothing outside of it is written, also not through a link.
    pub instance: &'a Path,
    /// The file.
    pub file: &'a Path,
    /// The game's `Fallout_default.ini`, which a missing file starts from.
    pub defaults: Option<&'a Path>,
    /// The file that has the settings between two games, when that is another one: a Profile with INIs of its own gets
    /// them copied to where the game reads them.
    pub kept: Option<&'a Path>,
}

/// A setting with a value of the player's own, which stays.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Own {
    /// The section, without brackets.
    pub section: &'static str,
    /// The key.
    pub key: &'static str,
    /// The value. None when the player took the line out.
    pub value: Option<String>,
    /// What Tale of Two Wastelands needs.
    pub needs: &'static str,
}

impl std::fmt::Display for Own {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{INI} [{}] {} stays {}, which is your own value; Tale of Two Wastelands needs {}",
            self.section,
            self.key,
            value_words(self.value.as_deref()),
            value_words(Some(self.needs))
        )
    }
}

/// What the settings of a Profile need, worked out by [`plan`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TtwSettings {
    /// The change. It is empty when every value is right.
    pub change: RunChange,
    /// What differs and stays.
    pub own: Vec<Own>,
}

/// What happens to one setting.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// Nothing.
    Leave,
    /// It gets this value. `set_here` says whether it is one that has to go back later.
    Set { to: String, set_here: bool },
    /// The value is the player's own and differs.
    Own,
    /// The value is not the one that was set here any more, so it is the player's.
    Forget,
}

/// What happens to `setting` that is `now` in the file, with or without Tale of Two Wastelands (`ttw`). `before` is what
/// was there before Raul set it, when Raul did, and `game` the game's own value in its `Fallout_default.ini`.
fn step(
    setting: &Setting,
    now: Option<&str>,
    ttw: bool,
    before: Option<&Option<String>>,
    game: Option<&str>,
) -> Step {
    let is = |value: &str| now.is_some_and(|now| now.eq_ignore_ascii_case(value));
    match (ttw, before) {
        (true, _) if is(setting.ttw) => Step::Leave,
        (true, None) if now.is_none() || is(setting.default) || game.is_some_and(is) => Step::Set {
            to: setting.ttw.to_owned(),
            set_here: true,
        },
        // Raul set another value before, or never one: either way the player chose this one.
        (true, _) => Step::Own,
        (false, Some(before)) if is(setting.ttw) => Step::Set {
            to: before.clone().unwrap_or_else(|| setting.default.to_owned()),
            set_here: false,
        },
        (false, Some(_)) => Step::Forget,
        (false, None) => Step::Leave,
    }
}

/// The path of `file` in the Instance, with `/` between the folders on every system.
fn name_in(instance: &Path, file: &Path) -> String {
    let own = file.strip_prefix(instance).unwrap_or(file);
    let parts: Vec<_> = own.iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

fn record_file(instance: &Path) -> PathBuf {
    RECORD
        .iter()
        .fold(instance.to_owned(), |path, part| path.join(part))
}

/// Whether `plugins_txt` lists the Tale of Two Wastelands master, with or without the `*` of an enabled line. That a Mod
/// provides it has to be known as well: a Mod that is turned off leaves its master in the list.
#[must_use]
pub fn listed(plugins_txt: &str) -> bool {
    plugins_txt.lines().any(|line| {
        let name = line.trim().trim_start_matches('*').trim();
        name.eq_ignore_ascii_case(MASTER)
    })
}

/// Works out what the `Fallout.ini` of a Profile needs with Tale of Two Wastelands (`ttw`), or what goes back without
/// it. Writes nothing; [`RunChange::write`] does.
///
/// # Errors
/// The file is missing and nothing can start it, is no plain text, is reached through a link, or cannot be read, or the
/// record of what was set cannot be read. Without that nobody can say which values are the player's.
pub fn plan(ini: &IniFile, ttw: bool) -> Result<TtwSettings, Refusal> {
    let record_file = record_file(ini.instance);
    stays_inside(ini.instance, &record_file)?;
    let recorded = read_bytes(&record_file)?;
    let mut record: Record = match &recorded {
        Some(bytes) => serde_json::from_slice(bytes).map_err(|error| {
            Refusal::Invalid(format!(
                "{} cannot be read ({error}), so nobody can say which settings are your own; delete it when none is",
                record_file.display()
            ))
        })?,
        None => Record::default(),
    };
    let name = name_in(ini.instance, ini.kept.unwrap_or(ini.file));
    if !ttw && !record.files.contains_key(&name) {
        return Ok(TtwSettings::default());
    }
    stays_inside(ini.instance, ini.file)?;
    let before = read_bytes(ini.file)?;
    let game = match ini.defaults {
        Some(defaults) => read_bytes(defaults)?.map(|bytes| text_of(&bytes)),
        None => None,
    };
    let mut text = match (&before, &game) {
        (Some(bytes), _) => text_of(bytes),
        (None, _) if !ttw => return Ok(TtwSettings::default()),
        (None, Some(game)) => game.clone(),
        (None, None) => return Err(Refusal::NoFile(ini.file.to_owned())),
    };
    // A file that is gone, as with a prefix that was made again, took with it what was set in it. The new one starts from
    // the game's own values, and none of them is the player's.
    let mut set_here = record
        .files
        .remove(&name)
        .filter(|_| before.is_some())
        .unwrap_or_default();
    let mut settings = TtwSettings::default();
    for setting in &SETTINGS {
        let (id, now) = (setting.id(), get(&text, setting.section, setting.key));
        let own = game
            .as_ref()
            .and_then(|game| get(game, setting.section, setting.key));
        match step(
            setting,
            now.as_deref(),
            ttw,
            set_here.get(&id),
            own.as_deref(),
        ) {
            Step::Leave => {}
            Step::Forget => {
                set_here.remove(&id);
            }
            Step::Own => settings.own.push(Own {
                section: setting.section,
                key: setting.key,
                value: now,
                needs: setting.ttw,
            }),
            Step::Set { to, set_here: ours } => {
                text = set(&text, setting.section, setting.key, &to);
                if ours {
                    set_here.insert(id, now.clone());
                } else {
                    set_here.remove(&id);
                }
                settings.change.lines.push(LineChange {
                    file: INI.to_owned(),
                    section: setting.section.to_owned(),
                    key: setting.key.to_owned(),
                    old: now,
                    new: to,
                });
            }
        }
    }
    if !settings.change.lines.is_empty() {
        settings.change.files.push(FileChange {
            path: ini.file.to_owned(),
            before,
            after: bytes_of(&text),
        });
    }
    if !set_here.is_empty() {
        record.files.insert(name, set_here);
    }
    let text =
        serde_json::to_string_pretty(&record).map_err(|error| Refusal::Io(error.to_string()))?;
    let after = format!("{text}\n").into_bytes();
    // Without a record there is nothing to say yet.
    if recorded.as_ref() != Some(&after) && (recorded.is_some() || !record.files.is_empty()) {
        settings.change.files.push(FileChange {
            path: record_file,
            before: recorded,
            after,
        });
    }
    Ok(settings)
}

/// The lines that a Profile with Tale of Two Wastelands needs in a `Fallout.ini` that Raul does not write.
#[must_use]
pub fn by_hand() -> Vec<String> {
    let line = |setting: &Setting| {
        let value = value_words(Some(setting.ttw));
        format!("[{}] {} {value}", setting.section, setting.key)
    };
    SETTINGS.iter().map(line).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::TempDir;
    use raul_testkit::{covers, ids};

    const DEFAULTS: &str = "[General]\r\nsIntroMovie=Fallout INTRO Vsk.bik\r\nSCharGenQuest=00102037\r\n\
        uGridsToLoad=5\r\n\r\n[BackgroundLoad]\r\nbBackgroundLoadLipFiles=0\r\n\r\n[Display]\r\niSize W=1280\r\n";

    /// A made-up Instance with the `Fallout.ini` of one Profile.
    struct Made {
        dir: TempDir,
    }

    impl Made {
        fn new(name: &str) -> Self {
            Self {
                dir: TempDir::new(name),
            }
        }

        fn file(&self) -> PathBuf {
            self.dir
                .path()
                .join("profiles")
                .join("A")
                .join("fallout.ini")
        }

        fn defaults(&self) -> PathBuf {
            self.dir.path().join("Fallout_default.ini")
        }

        fn write(&self, bytes: &[u8]) {
            std::fs::create_dir_all(self.file().parent().unwrap()).unwrap();
            std::fs::write(self.file(), bytes).unwrap();
        }

        fn read(&self) -> Vec<u8> {
            std::fs::read(self.file()).unwrap()
        }

        fn value(&self, section: &str, key: &str) -> Option<String> {
            get(&text_of(&self.read()), section, key)
        }

        fn plan(&self, ttw: bool) -> Result<TtwSettings, Refusal> {
            let (file, defaults) = (self.file(), self.defaults());
            let ini = IniFile {
                instance: self.dir.path(),
                file: &file,
                defaults: Some(&defaults),
                kept: None,
            };
            plan(&ini, ttw)
        }

        /// Plans and writes, and gives how many lines changed and how many values are the player's.
        fn sync(&self, ttw: bool) -> (usize, usize) {
            let settings = self.plan(ttw).unwrap();
            settings.change.write().unwrap();
            (settings.change.lines().len(), settings.own.len())
        }
    }

    #[test]
    fn a_profile_with_ttw_gets_the_three_values_and_gives_them_back_byte_for_byte() {
        covers(&[
            ids::detect::config::TTW_GAME_SETTINGS,
            ids::play::launch::TTW_SETTINGS,
        ]);
        let made = Made::new("ttw-values");
        let bytes = [DEFAULTS.as_bytes(), b"; caf\xe9\r\n"].concat();
        made.write(&bytes);
        assert_eq!(made.sync(false), (0, 0), "a plain Profile is left alone");
        assert!(!made.dir.path().join(".nvmod").exists());

        let settings = made.plan(true).unwrap();
        let said: Vec<String> = settings
            .change
            .lines()
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            said,
            [
                "Fallout.ini [General] SCharGenQuest: 00102037 -> 001FFFF8",
                "Fallout.ini [BackgroundLoad] bBackgroundLoadLipFiles: 0 -> 1",
                "Fallout.ini [General] sIntroMovie: Fallout INTRO Vsk.bik -> (empty)"
            ]
        );
        assert_eq!(made.read(), bytes, "a plan writes nothing");
        assert_eq!(made.sync(true), (3, 0));
        assert_eq!(made.value("General", "SCharGenQuest").unwrap(), "001FFFF8");
        assert_eq!(made.value("Display", "iSize W").unwrap(), "1280");
        assert_eq!(made.sync(true), (0, 0), "again nothing changes");
        assert_eq!(made.sync(false), (3, 0));
        assert_eq!(made.read(), bytes);
        assert_eq!(made.sync(false), (0, 0));
    }

    #[test]
    fn a_value_of_the_player_stays_with_ttw_and_without_it() {
        covers(&[ids::detect::config::PERSON_SETTING_KEPT]);
        let made = Made::new("ttw-own");
        made.write(
            b"[General]\nSCharGenQuest=00AAAAAA\n[BackgroundLoad]\nbBackgroundLoadLipFiles=1\n",
        );
        let settings = made.plan(true).unwrap();
        assert_eq!(
            settings.change.lines().len(),
            1,
            "only the film had no value"
        );
        assert_eq!(
            settings.own[0].to_string(),
            "Fallout.ini [General] SCharGenQuest stays 00AAAAAA, which is your own value; Tale of Two Wastelands needs \
             001FFFF8"
        );
        settings.change.write().unwrap();
        assert_eq!(made.sync(false), (1, 0));
        // What had the right value before Raul came is the player's too.
        assert_eq!(
            made.value("BackgroundLoad", "bBackgroundLoadLipFiles")
                .unwrap(),
            "1"
        );
        assert_eq!(made.value("General", "SCharGenQuest").unwrap(), "00AAAAAA");
    }

    #[test]
    fn a_value_that_the_player_puts_back_after_raul_set_it_is_theirs_from_then_on() {
        let made = Made::new("ttw-back");
        made.write(DEFAULTS.as_bytes());
        assert_eq!(made.sync(true), (3, 0));
        let text = set(
            &text_of(&made.read()),
            "General",
            "sIntroMovie",
            "Fallout INTRO Vsk.bik",
        );
        made.write(text.as_bytes());
        assert_eq!(
            made.sync(true),
            (0, 1),
            "it is the game's own value, and chosen"
        );
        assert_eq!(made.sync(false), (2, 0));
        assert_eq!(made.read(), DEFAULTS.as_bytes());
    }

    #[test]
    fn a_missing_file_starts_from_the_defaults_of_the_game_or_says_that_there_is_none() {
        let made = Made::new("ttw-missing");
        let why = made.plan(true).unwrap_err();
        assert!(matches!(why, Refusal::NoFile(_)), "{why}");
        // Another language of the game has another film, and that is the game's own value too.
        let text = DEFAULTS.replace("Fallout INTRO Vsk.bik", "Other.bik");
        std::fs::write(made.defaults(), &text).unwrap();
        assert_eq!(made.sync(false), (0, 0));
        assert!(!made.file().exists());
        assert_eq!(made.sync(true), (3, 0));
        assert_eq!(made.value("General", "sIntroMovie").unwrap(), "");
        // The file goes with its folder, and what was set in it is not taken for a choice of the player.
        std::fs::remove_file(made.file()).unwrap();
        assert_eq!(made.sync(true), (3, 0));
        assert_eq!(made.sync(false), (3, 0));
        assert_eq!(made.read(), text.as_bytes());
    }

    #[test]
    fn a_record_that_cannot_be_read_stops_it_because_the_player_may_have_set_something() {
        let made = Made::new("ttw-record");
        made.write(DEFAULTS.as_bytes());
        std::fs::create_dir_all(made.dir.path().join(".nvmod")).unwrap();
        std::fs::write(record_file(made.dir.path()), "{").unwrap();
        let why = made.plan(true).unwrap_err().to_string();
        assert!(why.contains("which settings are your own"), "{why}");
        assert_eq!(made.read(), DEFAULTS.as_bytes());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_behind_a_link_is_not_written() {
        let made = Made::new("ttw-link");
        let elsewhere = made.dir.path().join("elsewhere.ini");
        std::fs::write(&elsewhere, DEFAULTS).unwrap();
        std::fs::create_dir_all(made.file().parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&elsewhere, made.file()).unwrap();
        assert!(
            made.plan(true)
                .unwrap_err()
                .to_string()
                .contains("is a link")
        );
    }

    #[test]
    fn the_master_is_found_with_or_without_a_star_in_any_case() {
        assert!(listed("FalloutNV.esm\n*taleoftwowastelands.ESM\n"));
        assert!(listed("TaleOfTwoWastelands.esm\n"));
        assert!(!listed("FalloutNV.esm\nTaleOfTwoWastelands.esp\n"));
    }

    #[test]
    fn what_to_set_by_hand_names_every_line() {
        assert_eq!(by_hand().len(), SETTINGS.len());
        assert_eq!(by_hand()[2], "[General] sIntroMovie (empty)");
    }
}
