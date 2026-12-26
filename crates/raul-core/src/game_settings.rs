// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-core
//! The Game settings page's options, as the game's INI files hold them (ADR 0029).
//!
//! One set serves every Profile: [`Values`] is the set, and [`Values::read`] and [`Values::apply`] map it to and from
//! the three files of a run folder ([`Texts`]). Every line that is not mapped stays as it was, byte for byte, and a
//! missing line reads as the default.
//!
//! Where each option lives (the demo's Game settings page):
//! - `Fallout.ini`, `[Display]`: `iFrameLimit` (the frame rate cap, 0 for no limit), `iPresentInterval` (V-sync),
//!   `fShadowDistance`, `iMaxAnisotropy`.
//! - `FalloutPrefs.ini`: `[Display]` `iSize W`, `iSize H`, `bFull Screen` and `fDefaultFOV`, `[Interface]`
//!   `bGeneralSubtitles`, `[Audio]` `fAudioMasterVolume` and `bMusicEnabled`, `[Controls]`
//!   `fMouseHeadingSensitivity`, `bMouseAcceleration`, `bMouseVerticalMatch` and `bInvertYValues`.
//! - `FalloutCustom.ini`, `[Display]`: `bEnableUpscaler` and `sLookPreset`.
//!
//! [`OPTIONS`] maps each option to its lines. The keys ADR 0029 does not yet confirm for New Vegas (`iAdapter`,
//! `bBorderless`) are listed with `written: false`: they are shown, never written, and their controls stay disabled.
//!
//! All of this is New Vegas, whose settings are those of nv-rs in its run folder. [`options_of`] has the lines of each game,
//! and [`ini_folders`] the folder where the game of an Instance reads them.

mod change;

use crate::display::Refusal;
use crate::game_ini::{get, set};
use nvmod_instance::Game;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

pub(crate) use change::{FileChange, bytes_of, read_bytes, stays_inside, text_of};
pub use change::{
    Held, IniFolder, LineChange, Named, RunChange, held_in, ini_folders, plan_in, plan_run,
    value_words,
};

/// The display an option of the Display card names when the page has no other.
pub const PRIMARY_DISPLAY: &str = "Primary display";

const DISPLAY: &str = "Display";

/// The window mode, as the Window mode control shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Window {
    /// Full screen.
    #[default]
    Fullscreen,
    /// Borderless. Its INI key is unverified, so the page does not offer it yet.
    Borderless,
    /// In a window.
    Windowed,
}

/// The look preset of the game (`sLookPreset`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Look {
    /// The game's own light.
    #[default]
    Original,
    /// The modern preset.
    Modern,
}

/// The game's INI files of a run folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum File {
    /// `Fallout.ini`.
    Fallout,
    /// `FalloutPrefs.ini`.
    Prefs,
    /// `FalloutCustom.ini`.
    Custom,
}

impl File {
    /// The three files, in the order the INI files view lists them.
    pub const ALL: [File; 3] = [File::Fallout, File::Prefs, File::Custom];

    /// The file's name as the game and the page show it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            File::Fallout => "Fallout.ini",
            File::Prefs => "FalloutPrefs.ini",
            File::Custom => "FalloutCustom.ini",
        }
    }
}

/// One INI line an option sets: its file, section and key. `written` is false for a key ADR 0029 does not verify:
/// it is shown, read only, and never written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    /// The file the line is in.
    pub file: File,
    /// The section, without brackets.
    pub section: &'static str,
    /// The key.
    pub key: &'static str,
    /// Whether Raul writes the line.
    pub written: bool,
}

/// The options of the page, in its order, each with the INI lines it sets. The ids are the page's: a hand edit is kept
/// under the id ([`Values::hand`]).
pub const OPTIONS: [(&str, &[Line]); 17] = [
    (
        "display",
        &[Line {
            file: File::Fallout,
            section: DISPLAY,
            key: "iAdapter",
            written: false,
        }],
    ),
    (
        "res",
        &[
            Line {
                file: File::Prefs,
                section: DISPLAY,
                key: "iSize W",
                written: true,
            },
            Line {
                file: File::Prefs,
                section: DISPLAY,
                key: "iSize H",
                written: true,
            },
        ],
    ),
    (
        "win",
        &[
            Line {
                file: File::Prefs,
                section: DISPLAY,
                key: "bFull Screen",
                written: true,
            },
            Line {
                file: File::Prefs,
                section: DISPLAY,
                key: "bBorderless",
                written: false,
            },
        ],
    ),
    (
        "cap",
        &[Line {
            file: File::Fallout,
            section: DISPLAY,
            key: "iFrameLimit",
            written: true,
        }],
    ),
    (
        "vsync",
        &[Line {
            file: File::Fallout,
            section: DISPLAY,
            key: "iPresentInterval",
            written: true,
        }],
    ),
    (
        "up",
        &[Line {
            file: File::Custom,
            section: DISPLAY,
            key: "bEnableUpscaler",
            written: true,
        }],
    ),
    (
        "look",
        &[Line {
            file: File::Custom,
            section: DISPLAY,
            key: "sLookPreset",
            written: true,
        }],
    ),
    (
        "shadow",
        &[Line {
            file: File::Fallout,
            section: DISPLAY,
            key: "fShadowDistance",
            written: true,
        }],
    ),
    (
        "aniso",
        &[Line {
            file: File::Fallout,
            section: DISPLAY,
            key: "iMaxAnisotropy",
            written: true,
        }],
    ),
    (
        "fov",
        &[Line {
            file: File::Prefs,
            section: DISPLAY,
            key: "fDefaultFOV",
            written: true,
        }],
    ),
    (
        "subs",
        &[Line {
            file: File::Prefs,
            section: "Interface",
            key: "bGeneralSubtitles",
            written: true,
        }],
    ),
    (
        "vol",
        &[Line {
            file: File::Prefs,
            section: "Audio",
            key: "fAudioMasterVolume",
            written: true,
        }],
    ),
    (
        "music",
        &[Line {
            file: File::Prefs,
            section: "Audio",
            key: "bMusicEnabled",
            written: true,
        }],
    ),
    (
        "sens",
        &[Line {
            file: File::Prefs,
            section: "Controls",
            key: "fMouseHeadingSensitivity",
            written: true,
        }],
    ),
    (
        "accel",
        &[Line {
            file: File::Prefs,
            section: "Controls",
            key: "bMouseAcceleration",
            written: true,
        }],
    ),
    (
        "vsame",
        &[Line {
            file: File::Prefs,
            section: "Controls",
            key: "bMouseVerticalMatch",
            written: true,
        }],
    ),
    (
        "invy",
        &[Line {
            file: File::Prefs,
            section: "Controls",
            key: "bInvertYValues",
            written: true,
        }],
    ),
];

/// A line of an option that Raul writes.
const fn line(file: File, section: &'static str, key: &'static str) -> Line {
    Line {
        file,
        section,
        key,
        written: true,
    }
}

/// The same for Fallout 3, which has fewer options in its INIs and some of them in another file or section. The keys and
/// their places are `[documented]`: <https://stepmodifications.org/forum/topic/8957-fallout-3-default-values-for-all-valid-ini-settings/>
/// lists every line that the game reads, and those of New Vegas that are left out here are not in it.
const FALLOUT3_OPTIONS: [(&str, &[Line]); 8] = [
    (
        "res",
        &[
            line(File::Prefs, DISPLAY, "iSize W"),
            line(File::Prefs, DISPLAY, "iSize H"),
        ],
    ),
    ("win", &[line(File::Prefs, DISPLAY, "bFull Screen")]),
    ("vsync", &[line(File::Fallout, DISPLAY, "iPresentInterval")]),
    ("aniso", &[line(File::Prefs, DISPLAY, "iMaxAnisotropy")]),
    ("fov", &[line(File::Fallout, DISPLAY, "fDefaultFOV")]),
    (
        "subs",
        &[line(File::Prefs, "GamePlay", "bGeneralSubtitles")],
    ),
    (
        "sens",
        &[line(File::Prefs, "Controls", "fMouseSensitivity")],
    ),
    ("invy", &[line(File::Prefs, "Controls", "bInvertYValues")]),
];

/// The options that `game` has in its INIs, each with its lines. An option means the same in both games.
#[must_use]
pub const fn options_of(game: Game) -> &'static [(&'static str, &'static [Line])] {
    match game {
        Game::NewVegas => &OPTIONS,
        Game::Fallout3 => &FALLOUT3_OPTIONS,
    }
}

/// The values in the files of `game`.
fn read_of(game: Game, texts: &Texts) -> Values {
    if game == Game::NewVegas {
        return Values::read(texts);
    }
    // The same values, where New Vegas has them.
    let mut moved = Texts::default();
    for (id, own) in options_of(game) {
        let Some((_, there)) = OPTIONS.iter().find(|(other, _)| other == id) else {
            continue;
        };
        for (from, to) in own.iter().zip(*there) {
            if let Some(text) = get(texts.file(from.file), from.section, from.key) {
                let file = moved.file_mut(to.file);
                *file = set(file, to.section, to.key, &text);
            }
        }
    }
    Values::read(&moved)
}

/// Lines with no option: the INI files view shows them and edits them by hand, and Raul never writes them unless the
/// hand value is set. Each is `(file, section, key, the value a new install has)`.
pub const OTHER_LINES: [(File, &str, &str, &str); 6] = [
    (File::Fallout, "General", "uGridsToLoad", "5"),
    (File::Fallout, "General", "bPreemptivelyUnloadCells", "0"),
    (File::Fallout, "Archive", "bInvalidateOlderFiles", "1"),
    (File::Prefs, "General", "bShowQuestMarkers", "1"),
    (File::Prefs, "General", "iDifficulty", "2"),
    (File::Custom, "General", "bUseMyGamesDirectory", "1"),
];

/// The key of an option line in [`Values::other`]: `file|section|key`.
#[must_use]
pub fn other_id(file: File, section: &str, key: &str) -> String {
    format!("{}|{section}|{key}", file.name())
}

/// A value the page's ranges have already made a whole number in range: its `u32`.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole(v: f64) -> u32 {
    v as u32
}

/// The options of the page: the values the Options tab shows and the INI files hold (ADR 0029). Each switch is one
/// option of the page, so the struct holds more than three flags.
#[allow(clippy::struct_excessive_bools)]
///
/// `hand` and `other` are the parts of the set a person edits in the INI files: an option in `hand` is controlled by the
/// INI text of its lines, not by its control; `other` holds the text of the lines with no option. Both stay empty until a
/// hand edit is made.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Values {
    /// Which display the game opens on: [`PRIMARY_DISPLAY`] or a display's name (`iAdapter`, unverified).
    pub display: String,
    /// The window width (`iSize W`).
    pub width: u32,
    /// The window height (`iSize H`).
    pub height: u32,
    /// The window mode (`bFull Screen`).
    pub window: Window,
    /// Frames a second at most (`iFrameLimit`); 0 is no limit.
    pub frame_cap: u32,
    /// Whether the picture waits for the display's refresh (`iPresentInterval`).
    pub vsync: bool,
    /// Whether the upscaler is on (`bEnableUpscaler`).
    pub upscaling: bool,
    /// The look preset (`sLookPreset`).
    pub look: Look,
    /// The shadow distance, 1 (near) to 5 (very far); `fShadowDistance` is 1500 times this.
    pub shadow: u8,
    /// The texture filtering: 1 is off, otherwise 4, 8 or 16 (`iMaxAnisotropy`).
    pub anisotropy: u32,
    /// The field of view in degrees (`fDefaultFOV`).
    pub fov: u32,
    /// Whether subtitles show (`bGeneralSubtitles`).
    pub subtitles: bool,
    /// The master volume, 0 to 100 (`fAudioMasterVolume`, a fraction).
    pub volume: u32,
    /// Whether the music plays (`bMusicEnabled`).
    pub music: bool,
    /// The mouse sensitivity, 1.0 to 10.0 in steps of 0.1 (`fMouseHeadingSensitivity` is 0.0007 times this).
    pub sensitivity: f64,
    /// Whether the mouse accelerates (`bMouseAcceleration`).
    pub accel: bool,
    /// Whether the vertical mouse speed matches the horizontal one (`bMouseVerticalMatch`).
    pub vertical_match: bool,
    /// Whether the mouse Y axis is inverted (`bInvertYValues`).
    pub invert_y: bool,
    /// The options a hand edit controls: option id to the INI text of each of its lines, in [`OPTIONS`] order.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hand: BTreeMap<String, Vec<String>>,
    /// The text of the lines with no option, by [`other_id`]. A missing one reads as its default.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub other: BTreeMap<String, String>,
}

impl Default for Values {
    /// The values a new install starts with: the demo's defaults.
    fn default() -> Self {
        Self {
            display: PRIMARY_DISPLAY.to_owned(),
            width: 1920,
            height: 1080,
            window: Window::Fullscreen,
            frame_cap: 60,
            vsync: true,
            upscaling: false,
            look: Look::Original,
            shadow: 3,
            anisotropy: 8,
            fov: 75,
            subtitles: true,
            volume: 80,
            music: true,
            sensitivity: 5.0,
            accel: false,
            vertical_match: false,
            invert_y: false,
            hand: BTreeMap::new(),
            other: BTreeMap::new(),
        }
    }
}

/// The text of the three INI files a run folder keeps the options in.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Texts {
    /// `Fallout.ini`.
    pub fallout: String,
    /// `FalloutPrefs.ini`.
    pub prefs: String,
    /// `FalloutCustom.ini`.
    pub custom: String,
}

impl Texts {
    /// The text of one file.
    #[must_use]
    pub fn file(&self, file: File) -> &str {
        match file {
            File::Fallout => &self.fallout,
            File::Prefs => &self.prefs,
            File::Custom => &self.custom,
        }
    }

    fn file_mut(&mut self, file: File) -> &mut String {
        match file {
            File::Fallout => &mut self.fallout,
            File::Prefs => &mut self.prefs,
            File::Custom => &mut self.custom,
        }
    }
}

fn number<T: FromStr>(text: &str, section: &str, key: &str) -> Option<T> {
    get(text, section, key)?.parse().ok()
}

fn flag(text: &str, section: &str, key: &str) -> Option<bool> {
    match get(text, section, key)?.as_str() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

fn on(b: bool) -> &'static str {
    if b { "1" } else { "0" }
}

/// `sensitivity` as the INI holds it: `fMouseHeadingSensitivity` is this times 0.0007.
const SENSITIVITY_STEP: f64 = 0.0007;
/// `fShadowDistance` of the shadow step 1.
const SHADOW_STEP: f64 = 1500.0;

impl Values {
    /// The options of the files: a missing or unreadable line gives the default for that option.
    #[must_use]
    pub fn read(t: &Texts) -> Self {
        let d = Self::default();
        let mut other = BTreeMap::new();
        for (file, section, key, _) in OTHER_LINES {
            if let Some(v) = get(t.file(file), section, key) {
                other.insert(other_id(file, section, key), v);
            }
        }
        Self {
            display: d.display,
            width: number(&t.prefs, DISPLAY, "iSize W").unwrap_or(d.width),
            height: number(&t.prefs, DISPLAY, "iSize H").unwrap_or(d.height),
            window: match flag(&t.prefs, DISPLAY, "bFull Screen") {
                Some(false) => Window::Windowed,
                Some(true) | None => Window::Fullscreen,
            },
            frame_cap: number(&t.fallout, DISPLAY, "iFrameLimit").unwrap_or(d.frame_cap),
            vsync: number::<u32>(&t.fallout, DISPLAY, "iPresentInterval")
                .map_or(d.vsync, |n| n != 0),
            upscaling: flag(&t.custom, DISPLAY, "bEnableUpscaler").unwrap_or(d.upscaling),
            look: match get(&t.custom, DISPLAY, "sLookPreset").as_deref() {
                Some("Modern") => Look::Modern,
                _ => Look::Original,
            },
            shadow: number::<f64>(&t.fallout, DISPLAY, "fShadowDistance").map_or(d.shadow, |v| {
                u8::try_from(whole((v / SHADOW_STEP).round().clamp(1.0, 5.0))).unwrap_or(d.shadow)
            }),
            anisotropy: number(&t.fallout, DISPLAY, "iMaxAnisotropy").unwrap_or(d.anisotropy),
            fov: number::<f64>(&t.prefs, DISPLAY, "fDefaultFOV")
                .map_or(d.fov, |v| whole(v.round().clamp(1.0, 1000.0))),
            subtitles: flag(&t.prefs, "Interface", "bGeneralSubtitles").unwrap_or(d.subtitles),
            volume: number::<f64>(&t.prefs, "Audio", "fAudioMasterVolume")
                .map_or(d.volume, |v| whole((v * 100.0).round().clamp(0.0, 100.0))),
            music: flag(&t.prefs, "Audio", "bMusicEnabled").unwrap_or(d.music),
            sensitivity: number::<f64>(&t.prefs, "Controls", "fMouseHeadingSensitivity")
                .map_or(d.sensitivity, |v| {
                    ((v / SENSITIVITY_STEP) * 10.0).round().clamp(10.0, 100.0) / 10.0
                }),
            accel: flag(&t.prefs, "Controls", "bMouseAcceleration").unwrap_or(d.accel),
            vertical_match: flag(&t.prefs, "Controls", "bMouseVerticalMatch")
                .unwrap_or(d.vertical_match),
            invert_y: flag(&t.prefs, "Controls", "bInvertYValues").unwrap_or(d.invert_y),
            hand: BTreeMap::new(),
            other,
        }
    }

    /// The INI text each line of option `id` takes from the page's value, in [`OPTIONS`] order.
    #[must_use]
    pub fn texts(&self, id: &str) -> Vec<String> {
        let f = |x: f64| format!("{x}");
        match id {
            "display" => vec!["0".to_owned()],
            "res" => vec![self.width.to_string(), self.height.to_string()],
            "win" => vec![
                on(self.window == Window::Fullscreen).to_owned(),
                on(self.window == Window::Borderless).to_owned(),
            ],
            "cap" => vec![self.frame_cap.to_string()],
            "vsync" => vec![on(self.vsync).to_owned()],
            "up" => vec![on(self.upscaling).to_owned()],
            "look" => vec![
                match self.look {
                    Look::Original => "Original",
                    Look::Modern => "Modern",
                }
                .to_owned(),
            ],
            "shadow" => vec![f(f64::from(self.shadow) * SHADOW_STEP)],
            "aniso" => vec![self.anisotropy.to_string()],
            "fov" => vec![self.fov.to_string()],
            "subs" => vec![on(self.subtitles).to_owned()],
            "vol" => vec![format!("{:.2}", f64::from(self.volume) / 100.0)],
            "music" => vec![on(self.music).to_owned()],
            "sens" => vec![f((self.sensitivity * SENSITIVITY_STEP * 1e6).round() / 1e6)],
            "accel" => vec![on(self.accel).to_owned()],
            "vsame" => vec![on(self.vertical_match).to_owned()],
            "invy" => vec![on(self.invert_y).to_owned()],
            _ => Vec::new(),
        }
    }

    /// `t` with every option written. An option under a hand edit writes its hand text; the others write the value of
    /// the page. Only the lines of the options change; a file that has none of them comes back as it was. Lines ADR
    /// 0029 does not verify are never written, and a line with no option is written only when it has a hand text.
    #[must_use]
    pub fn apply(&self, t: &Texts) -> Texts {
        let mut out = t.clone();
        for (id, lines) in OPTIONS {
            let values = self.hand.get(id).cloned().unwrap_or_else(|| self.texts(id));
            for (line, text) in lines.iter().zip(values) {
                if !line.written {
                    continue;
                }
                let target = out.file_mut(line.file);
                *target = set(target, line.section, line.key, &text);
            }
        }
        for (file, section, key, _) in OTHER_LINES {
            if let Some(text) = self.other.get(&other_id(file, section, key)) {
                let target = out.file_mut(file);
                *target = set(target, section, key, text);
            }
        }
        out
    }
}

/// The paths of the three files of one run folder, and the default `Fallout.ini` a first one is made from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFiles {
    /// `Fallout.ini`.
    pub fallout: PathBuf,
    /// `FalloutPrefs.ini`.
    pub prefs: PathBuf,
    /// `FalloutCustom.ini`.
    pub custom: PathBuf,
    /// `Fallout_default.ini` in the run folder.
    pub default_ini: PathBuf,
}

impl RunFiles {
    /// The files of the run folder `run_dir` (`<instance>/run/<profile>`).
    #[must_use]
    pub fn of_run(run_dir: &Path) -> Self {
        let dir = nvmod_plan::my_games(&run_dir.join("userdata"));
        Self {
            fallout: dir.join("Fallout.ini"),
            prefs: dir.join("FalloutPrefs.ini"),
            custom: dir.join("FalloutCustom.ini"),
            default_ini: run_dir.join("Fallout_default.ini"),
        }
    }

    fn path(&self, file: File) -> &Path {
        match file {
            File::Fallout => &self.fallout,
            File::Prefs => &self.prefs,
            File::Custom => &self.custom,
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

/// The options the files of `run_dir` have, with the default for each line they lack.
///
/// # Errors
/// A file exists and could not be read as text.
pub fn read_run(run_dir: &Path) -> Result<Values, Refusal> {
    Ok(Values::read(&read_run_texts(run_dir)?))
}

/// The text of the three INI files of `run_dir`; a file that is not there is empty.
///
/// # Errors
/// A file exists and could not be read as text.
pub fn read_run_texts(run_dir: &Path) -> Result<Texts, Refusal> {
    let files = RunFiles::of_run(run_dir);
    Ok(Texts {
        fallout: read_text(&files.fallout)?.unwrap_or_default(),
        prefs: read_text(&files.prefs)?.unwrap_or_default(),
        custom: read_text(&files.custom)?.unwrap_or_default(),
    })
}

/// The INI files of a benchmark's own copy of the game configuration. `seed` is the `Fallout.ini` the copy starts from
/// (the archive list the Profile needs); `player` is the text of the person's own files, which are only read. The copy
/// takes the options of `custom` when the benchmark has settings of its own, else the options the person's files hold
/// ("Same as the game settings"), so the person's files never change.
#[must_use]
pub fn bench_texts(seed: &str, player: &Texts, custom: Option<&Values>) -> Texts {
    let values = custom.cloned().unwrap_or_else(|| Values::read(player));
    values.apply(&Texts {
        fallout: seed.to_owned(),
        prefs: player.prefs.clone(),
        custom: player.custom.clone(),
    })
}

/// Writes `values` into the files of `run_dir` and says whether any file changed. A missing `Fallout.ini` is made from
/// the run folder's `Fallout_default.ini`; a missing `FalloutPrefs.ini` is not made (the game makes it at its first
/// start), so the write is refused then. A missing `FalloutCustom.ini` is made.
///
/// # Errors
/// A file the write needs is missing, or a file could not be read or written. Nothing is written then.
pub fn write_run(run_dir: &Path, values: &Values) -> Result<bool, Refusal> {
    let files = RunFiles::of_run(run_dir);
    let fallout = match read_text(&files.fallout)? {
        Some(t) => t,
        None => {
            read_text(&files.default_ini)?.ok_or_else(|| Refusal::NoFile(files.fallout.clone()))?
        }
    };
    let prefs = read_text(&files.prefs)?.ok_or_else(|| Refusal::NoFile(files.prefs.clone()))?;
    let before = Texts {
        fallout: fallout.clone(),
        prefs: prefs.clone(),
        custom: read_text(&files.custom)?.unwrap_or_default(),
    };
    let after = values.apply(&before);
    let mut changed = false;
    for (path, old, new) in [
        (&files.fallout, &fallout, &after.fallout),
        (&files.prefs, &prefs, &after.prefs),
        (&files.custom, &before.custom, &after.custom),
    ] {
        if new == old && path.is_file() {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Refusal::Io(format!("{}: {e}", parent.display())))?;
        }
        std::fs::write(path, new).map_err(|e| Refusal::Io(format!("{}: {e}", path.display())))?;
        changed = true;
    }
    Ok(changed)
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

    fn texts() -> Texts {
        Texts {
            fallout: FALLOUT.to_owned(),
            prefs: PREFS.to_owned(),
            custom: String::new(),
        }
    }

    #[test]
    fn the_defaults_are_the_demos() {
        let d = Values::default();
        assert_eq!((d.width, d.height), (1920, 1080));
        assert_eq!((d.frame_cap, d.shadow, d.anisotropy), (60, 3, 8));
        assert_eq!((d.fov, d.volume), (75, 80));
        assert!((d.sensitivity - 5.0).abs() < f64::EPSILON);
        assert!(d.vsync && d.subtitles && d.music);
        assert!(!d.upscaling && !d.vertical_match && !d.invert_y && !d.accel);
    }

    #[test]
    fn an_option_of_fallout_3_is_one_of_new_vegas_and_is_read_from_its_own_line() {
        for (id, lines) in options_of(Game::Fallout3) {
            let (_, there) = OPTIONS.iter().find(|(other, _)| other == id).unwrap();
            // New Vegas has more lines for some of them; the first ones mean the same.
            assert!(lines.len() <= there.len(), "{id}");
        }
        let texts = Texts {
            fallout: "[Display]\r\nfDefaultFOV=90\r\niPresentInterval=0\r\nfShadowDistance=1\r\n".into(),
            prefs: "[Display]\r\niMaxAnisotropy=4\r\nfDefaultFOV=70\r\n[GamePlay]\r\nbGeneralSubtitles=0\r\n\
                    [Controls]\r\nbInvertYValues=1\r\n"
                .into(),
            custom: String::new(),
        };
        let values = read_of(Game::Fallout3, &texts);
        assert_eq!((values.fov, values.anisotropy), (90, 4));
        assert!(!values.vsync && !values.subtitles && values.invert_y);
        // A line that only New Vegas has says nothing here.
        assert_eq!(values.shadow, Values::default().shadow);
        assert_eq!(read_of(Game::NewVegas, &texts), Values::read(&texts));
    }

    #[test]
    fn what_is_written_to_the_lines_of_a_game_is_read_from_them_again() {
        let wanted = Values {
            width: 1280,
            height: 720,
            window: Window::Windowed,
            vsync: false,
            anisotropy: 4,
            fov: 90,
            subtitles: false,
            sensitivity: 2.5,
            invert_y: true,
            ..Values::default()
        };
        for game in Game::ALL {
            let mut texts = Texts::default();
            for (id, lines) in options_of(game) {
                for (line, text) in lines.iter().zip(wanted.texts(id)) {
                    let file = texts.file_mut(line.file);
                    *file = set(file, line.section, line.key, &text);
                }
            }
            assert_eq!(read_of(game, &texts), wanted, "{game:?}");
        }
    }

    #[test]
    fn an_empty_set_of_files_reads_as_the_defaults() {
        assert_eq!(Values::read(&Texts::default()), Values::default());
    }

    #[test]
    fn reads_each_option_from_its_line() {
        let v = Values::read(&texts());
        assert_eq!((v.width, v.height), (1920, 1080));
        assert_eq!(v.window, Window::Fullscreen);
        assert!(v.vsync);
        assert_eq!(v.shadow, 3);
        assert_eq!(v.anisotropy, 8);
        assert_eq!(v.fov, 75);
        assert_eq!(v.volume, 80);
        assert!((v.sensitivity - 5.0).abs() < 1e-9);
        assert!(!v.invert_y);
    }

    #[test]
    fn the_values_of_the_lines_are_clamped_to_the_page() {
        let t = Texts {
            fallout: "[Display]\r\nfShadowDistance=99999\r\n".into(),
            prefs:
                "[Audio]\r\nfAudioMasterVolume=7\r\n[Controls]\r\nfMouseHeadingSensitivity=1\r\n"
                    .into(),
            custom: "[Display]\r\nsLookPreset=Modern\r\nbEnableUpscaler=1\r\n".into(),
        };
        let v = Values::read(&t);
        assert_eq!(v.shadow, 5);
        assert_eq!(v.volume, 100);
        assert!((v.sensitivity - 10.0).abs() < 1e-9);
        assert_eq!(v.look, Look::Modern);
        assert!(v.upscaling);
    }

    #[test]
    fn applying_the_same_values_twice_changes_nothing_the_second_time() {
        let t = texts();
        let once = Values::read(&t).apply(&t);
        assert_eq!(Values::read(&once).apply(&once), once);
    }

    #[test]
    fn the_values_the_files_hold_are_kept_on_a_save() {
        let t = texts();
        let v = Values::read(&t);
        let out = v.apply(&t);
        assert_eq!(Values::read(&out), v);
    }

    #[test]
    fn a_change_edits_its_lines_and_keeps_every_other_line() {
        let t = texts();
        let v = Values {
            width: 2560,
            height: 1440,
            window: Window::Windowed,
            vsync: false,
            fov: 90,
            ..Values::read(&t)
        };
        let out = v.apply(&t);
        assert!(out.prefs.contains("iSize W=2560\r\n"));
        assert!(out.prefs.contains("iSize H=1440\r\n"));
        assert!(out.fallout.contains("iPresentInterval=0\r\n"));
        assert!(out.fallout.contains("fGamma=1.0000 ; kept\r\n"));
        assert!(out.fallout.contains("bBorderless=1\r\n"));
        assert!(out.prefs.contains("bFull Screen=0\r\n"));
        assert!(out.prefs.contains("fDefaultFOV=90\r\n"));
        assert!(out.prefs.contains("sD3DDevice=\"A Card\"\r\n"));
        // The sizes are in FalloutPrefs.ini; the frame cap is in Fallout.ini; the sizes were there already.
        assert_eq!(out.fallout.lines().count(), t.fallout.lines().count());

        assert!(out.custom.contains("bEnableUpscaler=0"));
        assert!(out.custom.contains("sLookPreset=Original"));
    }

    #[test]
    fn the_mapped_values_are_written_in_the_game_s_units() {
        let v = Values {
            shadow: 4,
            volume: 65,
            sensitivity: 2.5,
            anisotropy: 16,
            frame_cap: 0,
            ..Values::default()
        };
        let out = v.apply(&Texts::default());
        assert!(out.fallout.contains("fShadowDistance=6000\n"));
        assert!(out.prefs.contains("fAudioMasterVolume=0.65"));
        assert!(out.prefs.contains("fMouseHeadingSensitivity=0.00175\n"));
        assert!(out.fallout.contains("iMaxAnisotropy=16"));
        assert!(out.fallout.contains("iFrameLimit=0"));
        assert!(out.prefs.contains("iSize W=1920"));
    }

    #[test]
    fn the_unverified_keys_are_never_written() {
        let out = Values::default().apply(&Texts::default());
        for (_, lines) in OPTIONS {
            for line in lines.iter().filter(|l| !l.written) {
                assert!(
                    !out.file(line.file).contains(line.key),
                    "{} written",
                    line.key
                );
            }
        }
    }

    #[test]
    fn a_hand_edit_is_written_as_typed_and_its_option_is_left_to_the_file() {
        let t = texts();
        let mut v = Values::read(&t);
        v.hand.insert("shadow".to_owned(), vec!["4500".to_owned()]);
        v.shadow = 5;
        let out = v.apply(&t);
        assert!(out.fallout.contains("fShadowDistance=4500\r\n"));
        v.hand.clear();
        v.hand
            .insert("res".to_owned(), vec!["1600".to_owned(), "900".to_owned()]);
        let out = v.apply(&t);
        assert!(out.prefs.contains("iSize W=1600\r\n"));
        assert!(out.prefs.contains("iSize H=900\r\n"));
    }

    #[test]
    fn a_line_with_no_option_is_written_only_when_it_has_a_text() {
        let mut v = Values::default();
        assert!(!v.apply(&Texts::default()).fallout.contains("uGridsToLoad"));
        v.other.insert(
            other_id(File::Fallout, "General", "uGridsToLoad"),
            "7".to_owned(),
        );
        assert!(
            v.apply(&Texts::default())
                .fallout
                .contains("uGridsToLoad=7")
        );
        let back = Values::read(&v.apply(&Texts::default()));
        assert_eq!(
            back.other
                .get(&other_id(File::Fallout, "General", "uGridsToLoad"))
                .map(String::as_str),
            Some("7")
        );
    }

    #[test]
    fn a_borderless_window_is_written_as_a_window_until_its_key_is_verified() {
        let v = Values {
            window: Window::Borderless,
            ..Values::default()
        };
        let out = v.apply(&Texts::default());
        assert!(out.prefs.contains("bFull Screen=0"));
        assert!(!out.prefs.contains("bBorderless"));
    }

    #[test]
    fn the_sensitivity_reads_back_to_the_step_it_was_written_from() {
        for step in 10..=100 {
            let sensitivity = f64::from(step) / 10.0;
            let v = Values {
                sensitivity,
                ..Values::default()
            };
            let back = Values::read(&v.apply(&Texts::default()));
            assert!(
                (back.sensitivity - sensitivity).abs() < 1e-9,
                "{sensitivity}"
            );
        }
    }

    #[test]
    fn an_unreadable_switch_reads_as_the_default() {
        let t = Texts {
            prefs: "[Audio]\r\nbMusicEnabled=maybe\r\n".into(),
            ..Texts::default()
        };
        assert!(Values::read(&t).music);
    }

    #[test]
    fn the_modern_look_is_written_by_its_name() {
        let v = Values {
            look: Look::Modern,
            ..Values::default()
        };
        assert!(
            v.apply(&Texts::default())
                .custom
                .contains("sLookPreset=Modern")
        );
    }

    #[test]
    fn an_unknown_option_has_no_lines() {
        assert_eq!(Values::default().texts("nope").len(), 0);
        assert!(
            OPTIONS
                .iter()
                .all(|(_, lines)| lines.iter().all(|l| !l.key.is_empty()))
        );
    }

    #[test]
    fn a_file_that_cannot_be_read_as_text_refuses_the_read() {
        let run = nvdata_testkit::TempDir::new("game-read-run");
        let folder = nvmod_plan::my_games(&run.path().join("userdata"));
        std::fs::create_dir_all(folder.join("Fallout.ini")).unwrap();
        assert!(read_run(run.path()).is_err());
    }
    #[test]
    fn a_bench_copy_takes_the_custom_options_and_leaves_the_player_text_as_it_was() {
        let player = texts();
        let before = player.clone();
        let custom = Values {
            width: 1280,
            height: 720,
            window: Window::Windowed,
            ..Values::read(&player)
        };
        let copy = bench_texts("[Archive]\r\nbUseArchives=1\r\n", &player, Some(&custom));
        assert_eq!(
            get(&copy.prefs, DISPLAY, "iSize W").as_deref(),
            Some("1280")
        );
        assert_eq!(get(&copy.prefs, DISPLAY, "iSize H").as_deref(), Some("720"));
        assert_eq!(
            get(&copy.prefs, DISPLAY, "bFull Screen").as_deref(),
            Some("0")
        );
        // The seed is the copy's own Fallout.ini, and the lines no option owns stay.
        assert_eq!(
            get(&copy.fallout, "Archive", "bUseArchives").as_deref(),
            Some("1")
        );
        assert_eq!(
            get(&copy.prefs, "Audio", "fAudioMasterVolume").as_deref(),
            Some("0.80")
        );
        assert_eq!(player, before);
    }

    #[test]
    fn a_bench_copy_without_custom_options_has_the_options_of_the_player_files() {
        let player = texts();
        let copy = bench_texts("", &player, None);
        assert_eq!(Values::read(&copy), Values::read(&player));
    }

    #[test]
    fn the_texts_of_a_run_folder_are_read_and_a_missing_file_is_empty() {
        let run = nvdata_testkit::TempDir::new("game-read-texts");
        assert_eq!(read_run_texts(run.path()), Ok(Texts::default()));
        let folder = nvmod_plan::my_games(&run.path().join("userdata"));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("FalloutPrefs.ini"), PREFS).unwrap();
        assert_eq!(read_run_texts(run.path()).unwrap().prefs, PREFS);
    }
}
