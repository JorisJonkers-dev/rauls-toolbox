// SPDX-License-Identifier: GPL-3.0-only

//! `raul settings display` and `raul settings game`: the settings of the game, in the INI files of a Profile. Both show
//! and change the same lines through `raul_core::game_settings`; `display` has the four options of the picture and
//! `game` has every option. Only the lines of the options that are named are written, only in the folder of the
//! Profile, and a plan says for each line what it was and what it will be.

use std::path::Path;
use std::sync::Arc;

use nvbase_jobs::{Failure, Outcome};
use nvmod_instance::{Game, values};
use raul_core::display::{Refusal, parse_resolution};
use raul_core::game_settings::{
    Held, LineChange, Look, Named, RunChange, Values, Window, held_in, ini_folders, options_of,
    plan_in,
};
use raul_job::{Entry, Job, JobSpec, Planned, SpecError};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::env::{Env, KnownInstance};
use crate::family::Family;
use crate::instance::{clean, names_instance};
use crate::on_instance::{NamesInstance, on_instance};
use crate::profile::OnOff;

const PAGE: &str = "game-settings";

/// The options: the id in `raul_core::game_settings::OPTIONS`, the name on the command line, and whether it is one of
/// the picture.
const OPTIONS: [(&str, &str, bool); 16] = [
    ("res", "resolution", true),
    ("win", "window", true),
    ("vsync", "vsync", true),
    ("cap", "frame-rate", true),
    ("up", "upscaling", false),
    ("look", "look", false),
    ("shadow", "shadow", false),
    ("aniso", "anisotropy", false),
    ("fov", "fov", false),
    ("subs", "subtitles", false),
    ("vol", "volume", false),
    ("music", "music", false),
    ("sens", "sensitivity", false),
    ("accel", "mouse-acceleration", false),
    ("vsame", "vertical-match", false),
    ("invy", "invert-y", false),
];

/// How the game is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum WindowMode {
    /// The whole screen.
    Fullscreen,
    /// In a window.
    Windowed,
}

/// The look of the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum LookPreset {
    /// The light of the original game.
    Original,
    /// The modern preset.
    Modern,
}

/// What `settings display show` and `settings game show` are asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct SettingsShowRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
}

/// What `settings display set` is asked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct DisplaySetRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Change every Profile of the Instance.
    pub all_profiles: bool,
    /// The size of the picture, such as `1920x1080`. A side has 320 to 16384 pixels.
    pub resolution: Option<String>,
    /// `fullscreen` or `windowed`.
    pub window: Option<WindowMode>,
    /// Whether the picture waits for the display: `on` or `off`.
    pub vsync: Option<OnOff>,
    /// Frames a second at most, up to 1000. 0 is no limit.
    pub frame_rate: Option<u32>,
}

/// What `settings game set` is asked.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct GameSetRequest {
    /// The name of the Instance. Without it, the current Instance.
    pub instance: Option<String>,
    /// The name of the Profile. Without it, the active Profile of the Instance, or the only one it has.
    pub profile: Option<String>,
    /// Change every Profile of the Instance.
    pub all_profiles: bool,
    /// The size of the picture, such as `1920x1080`. A side has 320 to 16384 pixels.
    pub resolution: Option<String>,
    /// `fullscreen` or `windowed`.
    pub window: Option<WindowMode>,
    /// Whether the picture waits for the display: `on` or `off`.
    pub vsync: Option<OnOff>,
    /// Frames a second at most, up to 1000. 0 is no limit.
    pub frame_rate: Option<u32>,
    /// Whether the picture is made larger from a smaller one: `on` or `off`.
    pub upscaling: Option<OnOff>,
    /// The look of the picture: `original` or `modern`.
    pub look: Option<LookPreset>,
    /// How far shadows are drawn, from 1, near, to 5, very far.
    pub shadow: Option<u8>,
    /// The filtering of textures: 1 for off, 4, 8 or 16.
    pub anisotropy: Option<u32>,
    /// The field of view, 60 to 110 degrees.
    pub fov: Option<u32>,
    /// Whether subtitles are shown: `on` or `off`.
    pub subtitles: Option<OnOff>,
    /// The volume of everything, 0 to 100.
    pub volume: Option<u32>,
    /// Whether music plays: `on` or `off`.
    pub music: Option<OnOff>,
    /// The sensitivity of the mouse, 1 to 10 in steps of 0.1.
    pub sensitivity: Option<f64>,
    /// Whether the mouse accelerates: `on` or `off`.
    pub mouse_acceleration: Option<OnOff>,
    /// Whether the mouse is as fast up and down as it is sideways: `on` or `off`.
    pub vertical_match: Option<OnOff>,
    /// Whether up and down are swapped for the mouse: `on` or `off`.
    pub invert_y: Option<OnOff>,
}

names_instance!(SettingsShowRequest, DisplaySetRequest, GameSetRequest);

/// One line of an INI file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct IniLine {
    /// The name of the file.
    pub file: String,
    /// The section, without brackets.
    pub section: String,
    /// The key.
    pub key: String,
    /// The text of the value. None when the file has no such line.
    pub value: Option<String>,
}

/// One option of the game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct OptionShown {
    /// Its name, as `set` takes it.
    pub option: String,
    /// Its value in the words that `set` takes. None when the files do not say it, or in words of their own.
    pub value: Option<String>,
    /// The lines of the files that hold it.
    pub lines: Vec<IniLine>,
}

/// The options of the game in a Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct SettingsShown {
    /// The Profile.
    pub profile: String,
    /// The options.
    pub options: Vec<OptionShown>,
}

/// The lines that change in the files of one Profile.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ProfileChange {
    /// The Profile.
    pub profile: String,
    /// The lines. None when the options have these values already.
    pub lines: Vec<LineChange>,
    /// Why nothing is changed in this Profile, when it is left alone.
    pub left_alone: Option<String>,
}

/// What `set` changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SettingsChanged {
    /// Each Profile that was asked for.
    pub profiles: Vec<ProfileChange>,
}

impl SettingsChanged {
    /// A line for each line that changes, with the Profile when there are several. Empty when nothing changes.
    fn lines(&self) -> Vec<String> {
        if self.profiles.iter().all(|one| one.lines.is_empty()) {
            return Vec::new();
        }
        let several = self.profiles.len() > 1;
        let mut lines = Vec::new();
        for one in &self.profiles {
            let place = if several {
                format!("Profile `{}`: ", one.profile)
            } else {
                String::new()
            };
            lines.extend(one.lines.iter().map(|line| format!("{place}{line}")));
            lines.extend(
                one.left_alone
                    .iter()
                    .map(|why| format!("{place}left alone: {why}")),
            );
        }
        lines
    }

    fn text(&self) -> String {
        let lines = self.lines();
        if lines.is_empty() {
            let why = self
                .profiles
                .iter()
                .filter_map(|one| one.left_alone.as_ref())
                .map(|why| format!("\n  {why}"));
            return format!("nothing to change{}", why.collect::<String>());
        }
        format!("changed\n  {}", lines.join("\n  "))
    }
}

fn failure(refusal: &Refusal) -> Failure {
    match refusal {
        Refusal::Io(why) => Failure::failed(why.clone()),
        Refusal::Invalid(_) | Refusal::NoFile(_) => Failure::refused(refusal.to_string()),
    }
}

impl SettingsShown {
    fn of(profile: String, held: &[Held], display_only: bool) -> Self {
        let options = OPTIONS
            .iter()
            .filter(|(_, _, display)| *display || !display_only)
            .filter_map(|(id, name, _)| {
                let held = held.iter().find(|held| held.id == *id)?;
                Some(OptionShown {
                    option: (*name).to_owned(),
                    value: held.value.clone(),
                    lines: held
                        .lines
                        .iter()
                        .map(|(line, value)| IniLine {
                            file: line.file.name().to_owned(),
                            section: line.section.to_owned(),
                            key: line.key.to_owned(),
                            value: value.clone(),
                        })
                        .collect(),
                })
            })
            .collect();
        Self { profile, options }
    }

    fn text(&self) -> String {
        let mut lines = vec![format!("the Profile `{}`", self.profile)];
        for option in &self.options {
            let value = match &option.value {
                Some(value) => value.clone(),
                None if option.lines.iter().all(|line| line.value.is_none()) => {
                    "(not set)".to_owned()
                }
                None => {
                    let written = option.lines.iter().map(|line| {
                        format!("{}={}", line.key, line.value.as_deref().unwrap_or_default())
                    });
                    format!("(other: {})", written.collect::<Vec<_>>().join(", "))
                }
            };
            lines.push(format!("  {:<18} {value}", option.option));
        }
        lines.join("\n")
    }
}

/// The options that a request names, with their values.
trait Asks {
    fn named(&self) -> Result<Named, String>;
    fn profile(&self) -> (Option<&str>, bool);
}

/// Collects the options of a request.
#[derive(Default)]
struct Collect(Named);

impl Collect {
    fn option<T: Copy>(
        mut self,
        id: &'static str,
        asked: Option<T>,
        put: impl FnOnce(&mut Values, T),
    ) -> Self {
        if let Some(value) = asked {
            self.0.ids.push(id);
            put(&mut self.0.values, value);
        }
        self
    }

    fn switch(
        self,
        id: &'static str,
        asked: Option<OnOff>,
        field: fn(&mut Values) -> &mut bool,
    ) -> Self {
        self.option(id, asked, |values, on| *field(values) = on == OnOff::On)
    }
}

impl Asks for DisplaySetRequest {
    fn named(&self) -> Result<Named, String> {
        let size = self
            .resolution
            .as_deref()
            .map(parse_resolution)
            .transpose()?;
        let named = Collect::default()
            .option("res", size, |v, (width, height)| {
                (v.width, v.height) = (width, height);
            })
            .option("win", self.window, |v, mode| {
                v.window = match mode {
                    WindowMode::Fullscreen => Window::Fullscreen,
                    WindowMode::Windowed => Window::Windowed,
                };
            })
            .switch("vsync", self.vsync, |v| &mut v.vsync)
            .option("cap", self.frame_rate, |v, cap| v.frame_cap = cap);
        Ok(named.0)
    }

    fn profile(&self) -> (Option<&str>, bool) {
        (self.profile.as_deref(), self.all_profiles)
    }
}

impl Asks for GameSetRequest {
    fn named(&self) -> Result<Named, String> {
        let display = DisplaySetRequest {
            resolution: self.resolution.clone(),
            window: self.window,
            vsync: self.vsync,
            frame_rate: self.frame_rate,
            ..DisplaySetRequest::default()
        };
        let named = Collect(display.named()?)
            .switch("up", self.upscaling, |v| &mut v.upscaling)
            .option("look", self.look, |v, look| {
                v.look = match look {
                    LookPreset::Original => Look::Original,
                    LookPreset::Modern => Look::Modern,
                };
            })
            .option("shadow", self.shadow, |v, to| v.shadow = to)
            .option("aniso", self.anisotropy, |v, to| v.anisotropy = to)
            .option("fov", self.fov, |v, to| v.fov = to)
            .switch("subs", self.subtitles, |v| &mut v.subtitles)
            .option("vol", self.volume, |v, to| v.volume = to)
            .switch("music", self.music, |v| &mut v.music)
            .option("sens", self.sensitivity, |v, to| v.sensitivity = to)
            .switch("accel", self.mouse_acceleration, |v| &mut v.accel)
            .switch("vsame", self.vertical_match, |v| &mut v.vertical_match)
            .switch("invy", self.invert_y, |v| &mut v.invert_y);
        Ok(named.0)
    }

    fn profile(&self) -> (Option<&str>, bool) {
        (self.profile.as_deref(), self.all_profiles)
    }
}

/// Refuses an option that is not in the INIs of `game`.
fn game_has(game: Game, named: &Named) -> Result<(), Failure> {
    let has = |id: &str| options_of(game).iter().any(|(own, _)| *own == id);
    let not = OPTIONS
        .iter()
        .filter(|(id, _, _)| named.ids.contains(id) && !has(id))
        .map(|(_, name, _)| format!("--{name}"));
    let not: Vec<String> = not.collect();
    if not.is_empty() {
        return Ok(());
    }
    Err(Failure::refused(format!(
        "{} has no such setting in its INI files: {}. Nothing was changed; `raul settings game show` lists the options \
         that it has",
        values(game).name,
        not.join(", ")
    )))
}

/// Works out what `request` changes in the Instance in `folder`: the change of each Profile, and what the plan says.
fn work_out(
    folder: &Path,
    request: &impl Asks,
) -> Result<(SettingsChanged, Vec<RunChange>), Failure> {
    let named = request.named().map_err(Failure::invalid)?;
    if named.ids.is_empty() {
        return Err(Failure::invalid(
            "name at least one option to change; `--help` lists them",
        ));
    }
    let (profile, all) = request.profile();
    if all && profile.is_some() {
        return Err(Failure::invalid(
            "a Profile and all Profiles cannot both be asked for",
        ));
    }
    let (mut profiles, mut changes) = (Vec::new(), Vec::new());
    for (profile, found) in ini_folders(folder, profile, all).map_err(Failure::refused)? {
        if let Ok(found) = &found {
            game_has(found.game, &named)?;
        }
        let (lines, left_alone) = match found.and_then(|found| plan_in(&found, &named)) {
            Ok(change) => {
                let lines = change.lines().to_vec();
                changes.push(change);
                (lines, None)
            }
            // One Profile that has never been started is no reason to leave the others as they are.
            Err(missing @ Refusal::NoFile(_)) if all => (Vec::new(), Some(missing.to_string())),
            Err(refusal) => return Err(failure(&refusal)),
        };
        profiles.push(ProfileChange {
            profile,
            lines,
            left_alone,
        });
    }
    if profiles.is_empty() {
        return Err(Failure::refused(
            "the Instance has no Profile yet; make one with `raul profile create`",
        ));
    }
    Ok((SettingsChanged { profiles }, changes))
}

fn write(planned: SettingsChanged, changes: &[RunChange]) -> Result<SettingsChanged, Failure> {
    for (at, change) in changes.iter().enumerate() {
        change.write().map_err(|refusal| {
            let failure = failure(&refusal);
            if at == 0 {
                return failure;
            }
            Failure::new(
                failure.kind,
                format!(
                    "{}. The Profiles before it have the new values; run the command again when this is solved",
                    failure.summary
                ),
            )
        })?;
    }
    Ok(planned)
}

fn setting<R>(env: &Env, spec: JobSpec) -> Result<Arc<dyn Job>, SpecError>
where
    R: Asks + NamesInstance + DeserializeOwned + 'static,
{
    on_instance(
        env,
        spec,
        |instance: &KnownInstance, request: &R, _progress, _cancel| {
            Outcome::from_result(
                work_out(&instance.folder, request).map(|(changed, _)| Planned {
                    changes: changed.lines(),
                    data: changed,
                }),
            )
        },
        |instance: &KnownInstance, request: R, planned: SettingsChanged, _progress, _cancel| {
            Outcome::from_result(work_out(&instance.folder, &request).and_then(|(now, changes)| {
                if now != planned {
                    return Err(Failure::refused(
                        "the plan is out of date: the settings changed since it was made. Nothing was done; make the \
                         plan again",
                    ));
                }
                write(planned, &changes)
            }))
        },
        SettingsChanged::text,
        clean,
    )
}

fn showing(env: &Env, spec: JobSpec, display_only: bool) -> Arc<dyn Job> {
    let env = env.clone();
    let show = move |request: &SettingsShowRequest| -> Result<SettingsShown, Failure> {
        let instance = env.resolve_instance(request.instance.as_deref())?;
        let mut found = ini_folders(&instance.folder, request.profile.as_deref(), false)
            .map_err(Failure::refused)?;
        let (profile, found) = found.remove(0);
        let held = found
            .and_then(|found| held_in(&found))
            .map_err(|refusal| failure(&refusal))?;
        Ok(SettingsShown::of(profile, &held, display_only))
    };
    Arc::new(Entry::new(
        spec,
        move |request: SettingsShowRequest, _progress, _cancel| {
            Outcome::from_result(show(&request))
        },
        SettingsShown::text,
        clean,
    ))
}

const DISPLAY_SHOW_HELP: &str = "Shows the size of the picture, full screen or a window, whether the picture waits for \
the display, and the frame rate limit, as the INI files of the Profile hold them. An option that the files do not say is \
shown as not set: the game then uses its own value. It reads only.";

const GAME_SHOW_HELP: &str = "Shows the options of the game as the INI files of the Profile hold them, in the words \
that `raul settings game set` takes. An option that the files do not say is shown as not set: the game then uses its own \
value. With --json, each option has the lines of the files it is in. It reads only.";

const DISPLAY_SET_HELP: &str = "Changes the options of the picture that you name, in the INI files of the Profile. The \
command shows each line with its old and its new value and asks first; --yes does not ask and --dry-run only shows. No \
other line changes, and only the files in the folder of the Profile are written, never those of another program. The \
files must be there: start the game once from the Profile. With --all-profiles a Profile without files is left alone. \
Exit code 2 when a value is out of range, a file is missing, or the game has no such option: Fallout 3 has no frame rate \
limit of its own.";

const GAME_SET_HELP: &str = "Changes the options of the game that you name, in the INI files of the Profile. The \
command shows each line with its old and its new value and asks first; --yes does not ask and --dry-run only shows. No \
other line changes, and only the files in the folder of the Profile are written, never those of another program. The \
files must be there: start the game once from the Profile. With --all-profiles a Profile without files is left alone. \
Fallout 3 has the size, the window, vsync, anisotropy, the field of view, \
subtitles, the sensitivity and invert-y in its INIs, and no other option. Exit code 2 when a value is out of range, a file \
is missing, or the game has no such option.";

/// Adds the jobs of `raul settings` to `family`.
pub(super) fn jobs(env: &Env, family: Family) -> Result<Family, SpecError> {
    let show = |path: &[&str], summary, help| {
        JobSpec::of::<SettingsShowRequest, SettingsShown>(path, summary, help, PAGE).finish()
    };
    let display_show = show(
        &["settings", "display", "show"],
        "Show the display settings of a Profile.",
        DISPLAY_SHOW_HELP,
    )?;
    let game_show = show(
        &["settings", "game", "show"],
        "Show the game settings of a Profile.",
        GAME_SHOW_HELP,
    )?;
    let display_set = JobSpec::of::<DisplaySetRequest, SettingsChanged>(
        &["settings", "display", "set"],
        "Change the display settings of a Profile.",
        DISPLAY_SET_HELP,
        PAGE,
    )
    .changes(true)
    .finish()?;
    let game_set = JobSpec::of::<GameSetRequest, SettingsChanged>(
        &["settings", "game", "set"],
        "Change the game settings of a Profile.",
        GAME_SET_HELP,
        PAGE,
    )
    .changes(true)
    .finish()?;
    Ok(family
        .group(
            &["settings", "display"],
            "The size of the picture, the window, the wait for the display and the frame rate.",
        )
        .group(
            &["settings", "game"],
            "Every option of the game that Raul knows.",
        )
        .job(showing(env, display_show, true))
        .job(setting::<DisplaySetRequest>(env, display_set)?)
        .job(showing(env, game_show, false))
        .job(setting::<GameSetRequest>(env, game_set)?))
}

#[cfg(test)]
mod tests {
    use nvbase_jobs::FailureKind;
    use serde_json::{Value, json};

    use super::*;
    use crate::instance::tests::World;

    const FOLDER: &str = "userdata/Documents/My Games/FalloutNV";
    const PREFS: &str = "[Display]\r\niSize W=1920\r\niSize H=1080\r\nbFull Screen=1\r\n; mine\r\n";
    const INI: &str = "[Display]\r\niPresentInterval=1\r\nfShadowDistance=4000.0000\r\n";

    fn path(profile: &str, file: &str) -> String {
        format!("run/{profile}/{FOLDER}/{file}")
    }

    /// The made-up Instance with a second Profile, `Other`. `Default` has the files that a first start makes.
    fn world() -> World {
        let world = World::new();
        world.ok(&["profile", "create"], json!({"name": "Other"}));
        world.write(&path("Default", "FalloutPrefs.ini"), PREFS.as_bytes());
        world.write(&path("Default", "Fallout.ini"), INI.as_bytes());
        world
    }

    fn prefs(world: &World, profile: &str) -> String {
        let file = world.folder().join(path(profile, "FalloutPrefs.ini"));
        std::fs::read_to_string(file).unwrap()
    }

    fn value<'a>(shown: &'a Value, option: &str) -> &'a Value {
        let options = shown["options"].as_array().unwrap();
        &options.iter().find(|one| one["option"] == option).unwrap()["value"]
    }

    #[test]
    fn the_display_is_shown_and_changed_line_by_line_with_the_old_and_the_new_value() {
        let world = world();
        let shown = world.ok(
            &["settings", "display", "show"],
            json!({"profile": "Default"}),
        );
        assert_eq!(value(&shown.value, "resolution"), "1920x1080");
        assert_eq!(value(&shown.value, "frame-rate"), &Value::Null);
        assert_eq!(shown.value["options"].as_array().unwrap().len(), 4);
        assert!(
            shown.text.contains("frame-rate         (not set)"),
            "{}",
            shown.text
        );
        let request = json!({
            "profile": "Default", "resolution": "1280x1080", "window": "windowed", "vsync": "on", "frame_rate": 60
        });
        let plan = world.plan(&["settings", "display", "set"], request.clone());
        let lines = [
            "Fallout.ini [Display] iFrameLimit: (not set) -> 60",
            "FalloutPrefs.ini [Display] iSize W: 1920 -> 1280",
            "FalloutPrefs.ini [Display] bFull Screen: 1 -> 0",
        ];
        assert_eq!(plan.changes, lines);
        world.ok(&["settings", "display", "set"], request.clone());
        assert_eq!(
            prefs(&world, "Default"),
            PREFS
                .replace("W=1920", "W=1280")
                .replace("bFull Screen=1", "bFull Screen=0")
        );
        let again = world.ok(&["settings", "display", "set"], request);
        assert_eq!(again.text, "nothing to change");
    }

    #[test]
    fn every_option_of_the_game_can_be_set_and_is_shown_as_it_was_set() {
        let world = world();
        let want = json!({
            "resolution": "800x600", "window": "windowed", "vsync": "off", "frame-rate": 0, "upscaling": "on",
            "look": "modern", "shadow": 5, "anisotropy": 16, "fov": 90, "subtitles": "off", "volume": 35,
            "music": "off", "sensitivity": 7.5, "mouse-acceleration": "on", "vertical-match": "on", "invert-y": "on"
        });
        let mut request = json!({"profile": "Default"});
        for (option, value) in want.as_object().unwrap() {
            request[option.replace('-', "_")] = value.clone();
        }
        world.ok(&["settings", "game", "set"], request);
        let shown = world.ok(&["settings", "game", "show"], json!({"profile": "Default"}));
        assert_eq!(
            shown.value["options"].as_array().unwrap().len(),
            OPTIONS.len()
        );
        for (option, set) in want.as_object().unwrap() {
            let words = set.as_str().map_or_else(|| set.to_string(), str::to_owned);
            assert_eq!(value(&shown.value, option), &json!(words), "{option}");
        }
        let custom = world.folder().join(path("Default", "FalloutCustom.ini"));
        assert_eq!(
            std::fs::read_to_string(custom).unwrap(),
            "[Display]\nbEnableUpscaler=1\nsLookPreset=Modern\n"
        );
    }

    #[test]
    fn all_profiles_are_changed_and_one_that_was_never_started_is_left_alone() {
        let world = world();
        let request = json!({"all_profiles": true, "fov": 80});
        let plan = world.plan(&["settings", "game", "set"], request.clone());
        assert_eq!(
            plan.changes[0],
            "Profile `Default`: FalloutPrefs.ini [Display] fDefaultFOV: (not set) -> 80"
        );
        assert!(
            plan.changes[1].starts_with("Profile `Other`: left alone: "),
            "{:?}",
            plan.changes
        );
        world.write(&path("Other", "FalloutPrefs.ini"), PREFS.as_bytes());
        assert!(world.out_of_date(&["settings", "game", "set"], plan));
        world.ok(&["settings", "game", "set"], request);
        for profile in ["Default", "Other"] {
            assert!(prefs(&world, profile).contains("fDefaultFOV=80\r\n"));
        }
    }

    #[test]
    fn what_cannot_be_done_is_refused_with_the_reason() {
        let world = world();
        let set = ["settings", "game", "set"];
        for (request, words) in [
            (json!({"profile": "Default", "fov": 200}), "out of range"),
            (
                json!({"profile": "Default", "resolution": "1x1"}),
                "out of range",
            ),
            (
                json!({"profile": "Other", "fov": 80}),
                "start the game once",
            ),
            (
                json!({"profile": "Nobody", "fov": 80}),
                "no profile `Nobody`",
            ),
            (json!({"instance": "nobody", "fov": 80}), "nobody"),
        ] {
            let why = world.refused(&set, request);
            assert!(why.contains(words), "{why}");
        }
        for request in [
            json!({"profile": "Default"}),
            json!({"profile": "Default", "all_profiles": true, "fov": 80}),
            json!({"profile": "Default", "resolution": "large"}),
        ] {
            let ended = world.run(&set, request);
            assert!(
                matches!(&ended, Outcome::Failed(failure) if failure.kind == FailureKind::Invalid),
                "{ended:?}"
            );
        }
        let shown = world.ok(&["settings", "game", "show"], json!({"profile": "Other"}));
        assert_eq!(value(&shown.value, "volume"), &Value::Null);
    }

    #[test]
    fn fallout_3_has_its_own_options_in_the_ini_files_of_its_own_engine() {
        let world = World::of(Game::Fallout3);
        // A Profile that keeps its own INIs has them, on every system.
        let own = json!({"switch": "local-settings", "value": "on"});
        world.ok(&["profile", "set"], own);
        world.write("profiles/Default/fallout.ini", INI.as_bytes());
        world.write("profiles/Default/falloutprefs.ini", PREFS.as_bytes());
        if cfg!(windows) {
            let why = world.no_plan(&["settings", "game", "set"], json!({"fov": 80}));
            assert!(why.contains("Documents"), "{why}");
            return;
        }
        let request =
            json!({"resolution": "1280x1080", "fov": 80, "sensitivity": 5, "subtitles": "on"});
        let plan = world.plan(&["settings", "game", "set"], request.clone());
        assert_eq!(
            plan.changes[..2],
            [
                "Fallout.ini [Display] fDefaultFOV: (not set) -> 80",
                "FalloutPrefs.ini [Display] iSize W: 1920 -> 1280",
            ]
        );
        world.ok(&["settings", "game", "set"], request);
        assert!(
            world
                .text("profiles/Default/fallout.ini")
                .contains("fDefaultFOV=80\n")
        );
        assert!(!world.folder().join("run").exists());
        let shown = world.ok(&["settings", "game", "show"], json!({}));
        for (option, set) in [
            ("resolution", "1280x1080"),
            ("fov", "80"),
            ("sensitivity", "5"),
            ("subtitles", "on"),
        ] {
            assert_eq!(value(&shown.value, option), set, "{option}");
        }
    }

    #[test]
    fn an_option_that_fallout_3_lacks_is_refused_by_name_and_changes_nothing() {
        let world = World::of(Game::Fallout3);
        world.ok(
            &["profile", "set"],
            json!({"switch": "local-settings", "value": "on"}),
        );
        world.write("profiles/Default/falloutprefs.ini", PREFS.as_bytes());
        let request = json!({"frame_rate": 60, "fov": 80, "volume": 50});
        let why = world.refused(&["settings", "game", "set"], request);
        assert!(!cfg!(windows) || why.contains("Documents"), "{why}");
        if !cfg!(windows) {
            assert!(
                why.starts_with(
                    "Fallout 3 has no such setting in its INI files: --frame-rate, --volume."
                ),
                "{why}"
            );
        }
    }

    #[test]
    fn a_value_in_other_words_is_shown_as_the_file_says_it() {
        let world = world();
        world.write(
            &path("Default", "FalloutPrefs.ini"),
            b"[Display]\nbFull Screen=maybe\n",
        );
        let shown = world.ok(
            &["settings", "display", "show"],
            json!({"profile": "Default"}),
        );
        assert!(
            shown.text.contains("(other: bFull Screen=maybe)"),
            "{}",
            shown.text
        );
        assert_eq!(value(&shown.value, "window"), &Value::Null);
    }
}
