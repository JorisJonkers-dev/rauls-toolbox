// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! A Profile's game display settings: the window size, the window mode, V-sync and the frame rate cap, as the game
//! reads them from its two settings files.
//!
//! The model is pure: [`DisplaySettings::read`] takes the text of `Fallout.ini` and `FalloutPrefs.ini`, and
//! [`DisplaySettings::apply`] returns both texts with the set fields written. Every other line, comment, blank line
//! and line ending stays as it was (the text edits are [`crate::game_ini::set`]). The file helpers at the end read
//! and write the two files of a Profile's run folder (`<instance>/run/<profile>/userdata/.../My Games/FalloutNV`).
//!
//! Where each setting lives:
//! - `FalloutPrefs.ini`, `[Display]`: `iSize W` and `iSize H` (the size), `bFull Screen` (the window mode).
//! - `Fallout.ini`, `[Display]`: `iPresentInterval` (1 waits for the display's refresh, V-sync on; 0 is off).
//! - `Fallout.ini`, `[Display]`: `iFrameLimit`, the frames a second at most, 0 for no limit.

use std::path::{Path, PathBuf};

use crate::game_ini::{get, set};

/// The section of the size and the window mode, in `FalloutPrefs.ini`, and of V-sync, in `Fallout.ini`.
const DISPLAY: &str = "Display";

/// The smallest and the largest window side the model accepts, in pixels.
pub const SIDE_RANGE: std::ops::RangeInclusive<u32> = 320..=16_384;
/// The largest frame rate cap the model accepts.
pub const MAX_FRAME_RATE: u32 = 1_000;

/// The display settings a file has, or a change to make. `None` is a setting the file does not have (when read) or
/// one to leave alone (when applied).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisplaySettings {
    /// `iSize W`: the width in pixels.
    pub width: Option<u32>,
    /// `iSize H`: the height in pixels.
    pub height: Option<u32>,
    /// `bFull Screen`: `true` is full screen, `false` a window.
    pub fullscreen: Option<bool>,
    /// `iPresentInterval`: whether the picture waits for the display's refresh.
    pub vsync: Option<bool>,
    /// `iFrameLimit`: frames a second at most, 0 for no limit.
    pub frame_rate_cap: Option<u32>,
}

/// A value of a settings file that is not a whole number or a switch the game reads.
fn number(text: &str, key: &str, section: &str) -> Option<u32> {
    get(text, section, key)?.parse().ok()
}

fn flag(text: &str, key: &str, section: &str) -> Option<bool> {
    match get(text, section, key)?.as_str() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

impl DisplaySettings {
    /// The settings in `ini` (`Fallout.ini`) and `prefs` (`FalloutPrefs.ini`); a missing or unreadable line is `None`.
    #[must_use]
    pub fn read(ini: &str, prefs: &str) -> Self {
        Self {
            width: number(prefs, "iSize W", DISPLAY),
            height: number(prefs, "iSize H", DISPLAY),
            fullscreen: flag(prefs, "bFull Screen", DISPLAY),
            vsync: number(ini, "iPresentInterval", DISPLAY).map(|n| n != 0),
            frame_rate_cap: number(ini, "iFrameLimit", DISPLAY),
        }
    }

    /// Whether the change touches `FalloutPrefs.ini`.
    #[must_use]
    pub fn needs_prefs(&self) -> bool {
        self.width.is_some() || self.height.is_some() || self.fullscreen.is_some()
    }

    /// Whether the change touches `Fallout.ini`.
    #[must_use]
    pub fn needs_ini(&self) -> bool {
        self.vsync.is_some() || self.frame_rate_cap.is_some()
    }

    /// Whether every set field is one the game takes.
    ///
    /// # Errors
    /// The first field that is out of range, in words a person can read.
    pub fn check(&self) -> Result<(), String> {
        for (name, side) in [("width", self.width), ("height", self.height)] {
            if let Some(v) = side
                && !SIDE_RANGE.contains(&v)
            {
                return Err(format!(
                    "the {name} {v} is out of range ({} to {} pixels)",
                    SIDE_RANGE.start(),
                    SIDE_RANGE.end()
                ));
            }
        }
        if let Some(v) = self.frame_rate_cap
            && v > MAX_FRAME_RATE
        {
            return Err(format!(
                "the frame rate cap {v} is out of range (0 for no limit, or up to {MAX_FRAME_RATE})"
            ));
        }
        Ok(())
    }

    /// `ini` and `prefs` with the set fields written, in that order. Nothing else changes in either text.
    #[must_use]
    pub fn apply(&self, ini: &str, prefs: &str) -> (String, String) {
        let (mut ini, mut prefs) = (ini.to_owned(), prefs.to_owned());
        let on = |b: bool| if b { "1" } else { "0" };
        if let Some(w) = self.width {
            prefs = set(&prefs, DISPLAY, "iSize W", &w.to_string());
        }
        if let Some(h) = self.height {
            prefs = set(&prefs, DISPLAY, "iSize H", &h.to_string());
        }
        if let Some(f) = self.fullscreen {
            prefs = set(&prefs, DISPLAY, "bFull Screen", on(f));
        }
        if let Some(v) = self.vsync {
            ini = set(&ini, DISPLAY, "iPresentInterval", on(v));
        }
        if let Some(c) = self.frame_rate_cap {
            ini = set(&ini, DISPLAY, "iFrameLimit", &c.to_string());
        }
        (ini, prefs)
    }
}

/// The width and the height in `text`, such as `1920x1080`. The range is not looked at ([`DisplaySettings::check`]).
///
/// # Errors
/// The text is not two whole numbers with an `x` between them.
pub fn parse_resolution(text: &str) -> Result<(u32, u32), String> {
    let side = |side: &str| side.trim().parse().ok();
    text.split_once(['x', 'X'])
        .and_then(|(width, height)| Some((side(width)?, side(height)?)))
        .ok_or_else(|| format!("`{text}` is not a size like 1920x1080"))
}

/// Why the display settings were not read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// A value is out of range, or a file is one that must be left alone.
    Invalid(String),
    /// A file the change needs is not there yet: the game makes it at its first start.
    NoFile(PathBuf),
    /// A file could not be read or written.
    Io(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid(why) | Self::Io(why) => f.write_str(why),
            Self::NoFile(p) => write!(
                f,
                "{} does not exist yet; start the game once from this profile so it makes it",
                p.display()
            ),
        }
    }
}

/// The two files of one run folder: `Fallout.ini` and `FalloutPrefs.ini` in its `My Games` folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Files {
    /// `Fallout.ini`.
    pub ini: PathBuf,
    /// `FalloutPrefs.ini`.
    pub prefs: PathBuf,
    /// `Fallout_default.ini` in the run folder, which a first `Fallout.ini` is made from.
    pub default_ini: PathBuf,
}

impl Files {
    /// The files of the run folder `run_dir` (`<instance>/run/<profile>`).
    #[must_use]
    pub fn of_run(run_dir: &Path) -> Self {
        let dir = nvmod_plan::my_games(&run_dir.join("userdata"));
        Self {
            ini: dir.join("Fallout.ini"),
            prefs: dir.join("FalloutPrefs.ini"),
            default_ini: run_dir.join("Fallout_default.ini"),
        }
    }
}

fn read_text(path: &Path) -> Result<Option<String>, Refusal> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(Refusal::Io(format!("{}: {e}", path.display()))),
    }
}

/// The settings the files of `run_dir` have; a missing file has none.
///
/// # Errors
/// A file exists and could not be read as text.
pub fn read_run(run_dir: &Path) -> Result<DisplaySettings, Refusal> {
    let files = Files::of_run(run_dir);
    let ini = read_text(&files.ini)?.unwrap_or_default();
    let prefs = read_text(&files.prefs)?.unwrap_or_default();
    Ok(DisplaySettings::read(&ini, &prefs))
}

/// Writes the set fields of `change` into the files of `run_dir`, and says whether any file changed. A missing
/// `Fallout.ini` is made from the run folder's `Fallout_default.ini`; a missing `FalloutPrefs.ini` is not made (the
/// game makes it at its first start, with the card and the desktop's size), so a change that needs it is refused.
///
/// # Errors
/// A value is out of range, a file the change needs is missing, or a file could not be read or written. Nothing is
/// written then.
pub fn write_run(run_dir: &Path, change: &DisplaySettings) -> Result<bool, Refusal> {
    change.check().map_err(Refusal::Invalid)?;
    let files = Files::of_run(run_dir);
    let ini = if change.needs_ini() {
        Some(match read_text(&files.ini)? {
            Some(t) => t,
            None => read_text(&files.default_ini)?.ok_or(Refusal::NoFile(files.ini.clone()))?,
        })
    } else {
        None
    };
    let prefs = if change.needs_prefs() {
        Some(read_text(&files.prefs)?.ok_or(Refusal::NoFile(files.prefs.clone()))?)
    } else {
        None
    };
    let mut changed = false;
    for (path, before) in [(&files.ini, ini), (&files.prefs, prefs)] {
        let Some(before) = before else { continue };
        let after = if *path == files.ini {
            change.apply(&before, "").0
        } else {
            change.apply("", &before).1
        };
        if after != before || !path.is_file() {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| Refusal::Io(format!("{}: {e}", parent.display())))?;
            }
            std::fs::write(path, after)
                .map_err(|e| Refusal::Io(format!("{}: {e}", path.display())))?;
            changed = true;
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const INI: &str = "; the game's settings\r\n[General]\r\nsLanguage=ENGLISH\r\n\r\n[Display]\r\n\
        fGamma=1.0000 ; kept\r\niPresentInterval=1\r\nbShadows=1\r\n\r\n[nv-rs Display]\r\nbBorderless=1\r\n";
    const PREFS: &str = "[Display]\r\niSize H=1080\r\niSize W=1920\r\nbFull Screen=1\r\nsD3DDevice=\"A Card\"\r\n\
        [Audio]\r\nfVolume=0.5\r\n";

    #[test]
    fn reads_every_setting_the_files_have() {
        let s = DisplaySettings::read(INI, PREFS);
        assert_eq!(s.width, Some(1920));
        assert_eq!(s.height, Some(1080));
        assert_eq!(s.fullscreen, Some(true));
        assert_eq!(s.vsync, Some(true));
        assert_eq!(s.frame_rate_cap, None);
    }

    #[test]
    fn a_size_is_two_whole_numbers() {
        assert_eq!(parse_resolution("1920x1080"), Ok((1920, 1080)));
        assert_eq!(parse_resolution(" 800 X 600 "), Ok((800, 600)));
        for wrong in [
            "",
            "1920",
            "1920x",
            "x",
            "wide x high",
            "1920x1080x2",
            "-1x5",
        ] {
            assert!(parse_resolution(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn empty_text_has_no_settings() {
        assert_eq!(DisplaySettings::read("", ""), DisplaySettings::default());
        assert_eq!(
            DisplaySettings::read(
                "[Display]\niPresentInterval=x\n",
                "[Display]\niSize W=wide\nbFull Screen=2\n"
            ),
            DisplaySettings::default()
        );
    }

    #[test]
    fn an_empty_change_leaves_both_texts_byte_for_byte() {
        assert_eq!(
            DisplaySettings::default().apply(INI, PREFS),
            (INI.to_owned(), PREFS.to_owned())
        );
    }

    #[test]
    fn a_change_edits_its_lines_and_keeps_everything_else() {
        let change = DisplaySettings {
            width: Some(2560),
            height: Some(1440),
            fullscreen: Some(false),
            vsync: Some(false),
            frame_rate_cap: Some(60),
        };
        let (ini, prefs) = change.apply(INI, PREFS);
        assert_eq!(
            ini,
            "; the game's settings\r\n[General]\r\nsLanguage=ENGLISH\r\n\r\n[Display]\r\n\
             fGamma=1.0000 ; kept\r\niPresentInterval=0\r\nbShadows=1\r\niFrameLimit=60\r\n\r\n[nv-rs Display]\r\nbBorderless=1\r\n"
        );
        assert_eq!(
            prefs,
            "[Display]\r\niSize H=1440\r\niSize W=2560\r\nbFull Screen=0\r\nsD3DDevice=\"A Card\"\r\n\
             [Audio]\r\nfVolume=0.5\r\n"
        );
        assert_eq!(DisplaySettings::read(&ini, &prefs), change);
    }

    #[test]
    fn a_missing_section_is_added_at_the_end() {
        let change = DisplaySettings {
            frame_rate_cap: Some(0),
            vsync: Some(true),
            ..DisplaySettings::default()
        };
        let (ini, _) = change.apply("[General]\nsLanguage=ENGLISH\n", "");
        assert_eq!(
            ini,
            "[General]\nsLanguage=ENGLISH\n[Display]\niPresentInterval=1\niFrameLimit=0\n"
        );
    }

    #[test]
    fn applying_twice_is_the_same_as_once() {
        let change = DisplaySettings {
            width: Some(1280),
            vsync: Some(false),
            frame_rate_cap: Some(30),
            ..DisplaySettings::default()
        };
        let once = change.apply(INI, PREFS);
        assert_eq!(change.apply(&once.0, &once.1), once);
    }

    #[test]
    fn out_of_range_values_are_refused() {
        let bad = |c: DisplaySettings| c.check().unwrap_err();
        assert!(
            bad(DisplaySettings {
                width: Some(10),
                ..DisplaySettings::default()
            })
            .contains("width")
        );
        assert!(
            bad(DisplaySettings {
                height: Some(99_999),
                ..DisplaySettings::default()
            })
            .contains("height")
        );
        assert!(
            bad(DisplaySettings {
                frame_rate_cap: Some(5_000),
                ..DisplaySettings::default()
            })
            .contains("frame rate")
        );
        assert!(
            DisplaySettings {
                frame_rate_cap: Some(0),
                ..DisplaySettings::default()
            }
            .check()
            .is_ok()
        );
    }

    struct Dir(PathBuf);
    impl Dir {
        fn new(name: &str) -> Self {
            let p =
                std::env::temp_dir().join(format!("raul-display-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Dir(p)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn run_folder(dir: &Path, ini: Option<&str>, prefs: Option<&str>, default: Option<&str>) {
        let files = Files::of_run(dir);
        std::fs::create_dir_all(files.ini.parent().unwrap()).unwrap();
        for (p, t) in [
            (&files.ini, ini),
            (&files.prefs, prefs),
            (&files.default_ini, default),
        ] {
            if let Some(t) = t {
                std::fs::write(p, t).unwrap();
            }
        }
    }

    #[test]
    fn the_run_folder_files_are_read_and_written() {
        let dir = Dir::new("t1");
        run_folder(dir.path(), Some(INI), Some(PREFS), None);
        let change = DisplaySettings {
            width: Some(1600),
            height: Some(900),
            vsync: Some(false),
            ..DisplaySettings::default()
        };
        assert_eq!(write_run(dir.path(), &change), Ok(true));
        let now = read_run(dir.path()).unwrap();
        assert_eq!(
            (now.width, now.height, now.vsync, now.fullscreen),
            (Some(1600), Some(900), Some(false), Some(true))
        );
        assert_eq!(write_run(dir.path(), &change), Ok(false));
        let files = Files::of_run(dir.path());
        assert!(
            std::fs::read_to_string(files.ini)
                .unwrap()
                .contains("fGamma=1.0000 ; kept\r\n")
        );
    }

    #[test]
    fn a_first_fallout_ini_is_made_from_the_default_and_a_missing_prefs_file_refuses() {
        let dir = Dir::new("t2");
        run_folder(
            dir.path(),
            None,
            None,
            Some("[Display]\niPresentInterval=1\n"),
        );
        let files = Files::of_run(dir.path());
        let vsync = DisplaySettings {
            vsync: Some(false),
            ..DisplaySettings::default()
        };
        assert_eq!(write_run(dir.path(), &vsync), Ok(true));
        assert_eq!(
            std::fs::read_to_string(&files.ini).unwrap(),
            "[Display]\niPresentInterval=0\n"
        );
        let size = DisplaySettings {
            width: Some(1280),
            ..DisplaySettings::default()
        };
        assert_eq!(
            write_run(dir.path(), &size),
            Err(Refusal::NoFile(files.prefs.clone()))
        );
        assert!(!files.prefs.exists());
        let nothing = Dir::new("t3");
        assert!(matches!(
            write_run(nothing.path(), &vsync),
            Err(Refusal::NoFile(_))
        ));
        assert_eq!(read_run(nothing.path()), Ok(DisplaySettings::default()));
    }

    #[test]
    fn a_refused_change_writes_nothing() {
        let dir = Dir::new("t4");
        run_folder(dir.path(), Some(INI), None, None);
        let files = Files::of_run(dir.path());
        let both = DisplaySettings {
            width: Some(1280),
            vsync: Some(false),
            ..DisplaySettings::default()
        };
        assert!(write_run(dir.path(), &both).is_err());
        assert_eq!(std::fs::read_to_string(files.ini).unwrap(), INI);
    }
}
