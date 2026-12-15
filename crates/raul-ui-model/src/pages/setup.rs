// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
// Seeded-Long-File: 2026-12-14
//! The toolkit-free state of the setup wizard (UI-RULES P2): the eight steps of the demo, Welcome, Game, Storage,
//! Engine, TTW, Profile, LOD and Done.
//!
//! The wizard writes nothing to a game folder. It saves the paths with `raul config set`, reads the free space of the
//! storage folder with `raul space`, makes the Instance with `raul init` in the storage folder when there is none and
//! points it at the engine built into raul with `raul target nv-rs` (there is nothing to download, so the Engine step
//! has no download stages), asks the profile's name, and offers the first LOD build as the LOD page runs it. It can
//! be skipped, and what it decided is remembered ([`Progress`]) so it resumes at the step it was left on. TTW itself
//! is set up in its own flow; the wizard only asks whether it is wanted and for the Fallout 3 folder.

use super::settings::{Command, Config, Fetch, Field, Key, Save};
use crate::dialog::{NameError, validate_name};
use crate::wizard::DEFAULT_PROFILE;
use serde::{Deserialize, Serialize};

/// A step of the wizard.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Step {
    /// What the setup does.
    #[default]
    Welcome,
    /// Where the game is.
    Game,
    /// Where the Toolbox keeps its files, and the space there.
    Storage,
    /// The Instance: made when there is none, and pointed at the engine built into raul.
    Engine,
    /// Whether TTW is wanted, and the Fallout 3 folder if so.
    Ttw,
    /// The name of the first profile.
    Profile,
    /// The Mods of a collection profile: installed now, or left for later. Only there when the profile is a list.
    Mods,
    /// The first far-view (LOD) build, or later.
    Lod,
    /// What was set up.
    Done,
}

impl Step {
    /// Every step, in order.
    pub const ALL: [Step; 9] = [
        Step::Welcome,
        Step::Game,
        Step::Storage,
        Step::Engine,
        Step::Ttw,
        Step::Profile,
        Step::Mods,
        Step::Lod,
        Step::Done,
    ];

    /// Its number, from 1.
    pub fn number(self) -> usize {
        Step::ALL.iter().position(|s| *s == self).unwrap_or(0) + 1
    }

    fn next(self) -> Option<Step> {
        Step::ALL.get(self.number()).copied()
    }

    fn previous(self) -> Option<Step> {
        self.number().checked_sub(2).map(|i| Step::ALL[i])
    }
}

/// A choice the wizard asks once and remembers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Choice {
    /// Not asked yet.
    #[default]
    Undecided,
    /// Taken: TTW wanted, or the far view built.
    Chosen,
    /// Left for later: it shows on Home as not set up.
    Skipped,
}

/// What the wizard remembers between runs, in the state file, so it resumes where it was left (CORE-06).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)]
pub struct Progress {
    /// The step it was left on.
    pub step: Step,
    /// TTW: wanted, or skipped for now.
    pub ttw: Choice,
    /// The far view: built, or later.
    pub lod: Choice,
    /// The name given to the first profile, once the Profile step went on.
    pub profile: Option<String>,
    /// The starting profile that was chosen, once the Profile step went on.
    pub starting: Option<Starting>,
    /// The wizard was started (Start was pressed). A state file from before this field has none, so it never asks
    /// setup to reopen on its own.
    pub started: bool,
    /// The player left setup on purpose (the logo, a number key or the palette) without finishing it.
    pub left: bool,
    /// The wizard reached its end; opening it again starts over.
    pub finished: bool,
    /// The Mods step was skipped with Skip for now; the Mods wait for the Mods page.
    #[serde(default)]
    pub mods_later: bool,
}

impl Progress {
    /// Whether setup was started and neither finished nor left on purpose: the next start opens it again where it
    /// stopped.
    pub fn unfinished(&self) -> bool {
        self.started && !self.finished && !self.left
    }
}

/// The starting profiles the Profile step offers: the Mod list raul carries, and an empty one. There is no Vanilla+
/// or Hardcore list in `lists/`, so none is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Starting {
    /// The bundled Beautiful list ([ADR-0023](../../../../../docs/adr/0023-mod-lists-are-toml-files-of-references-and-beautiful-ships-flat.md)).
    #[default]
    Beautiful,
    /// Every mod off.
    Empty,
    /// The profile the Instance has already, with its Mods and its name. Offered only when it has Mods.
    Keep,
}

impl Starting {
    /// The cards of a first run, in the order they are shown; [`Starting::Keep`] is added when the profile has Mods.
    pub const ALL: [Starting; 2] = [Starting::Beautiful, Starting::Empty];

    /// The name the profile gets.
    pub fn name(self) -> &'static str {
        match self {
            Starting::Beautiful => "Beautiful",
            Starting::Empty => FIRST_PROFILE,
            // The name the profile has; the page puts it in `State::profile`.
            Starting::Keep => "",
        }
    }

    /// The title of its card (the demo calls the empty one "Empty"; the profile made from it is "My profile").
    pub fn card(self) -> &'static str {
        match self {
            Starting::Beautiful => "Beautiful",
            Starting::Empty => "Empty",
            Starting::Keep => "Keep my profile",
        }
    }

    /// The id of the Mod list, when the card has one.
    pub fn list(self) -> Option<&'static str> {
        match self {
            Starting::Beautiful => Some("beautiful"),
            Starting::Empty | Starting::Keep => None,
        }
    }

    /// Whether the profile has mods that setup fetches and installs, which is what the Mods step is for. Keep and
    /// Empty have none to fetch; a Mod list that ships later (Vanilla+, Hardcore) plugs in through [`Starting::list`].
    pub fn fetches_mods(self) -> bool {
        self.list().is_some()
    }
}

/// What a dry run of `raul modlist install` says the list comes to in this Instance.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ListPlan {
    /// The Mods whose archive is in the downloads folder now, so the install would put them in.
    pub installable: usize,
    /// The Mods the list wants whose archive is not in the downloads folder: the player downloads them from Nexus.
    pub to_download: usize,
    /// The Mods the Instance has already.
    pub present: usize,
    /// The Mods built elsewhere (a generated LOD, an add-on); they need no download.
    pub elsewhere: usize,
    /// The Mods with an archive that did not go in: a FOMOD that needs answers, or an install that failed.
    pub held: usize,
}

impl ListPlan {
    /// Every Mod the list names, counted once.
    pub fn total(&self) -> usize {
        self.installable + self.to_download + self.present + self.elsewhere + self.held
    }
}

/// What the install of the list reported, after it ran.
pub type ListInstall = ListPlan;

/// `raul modlist install <list> --instance <dir> [--profile <name>] --dry-run`: what the list would put in; nothing is
/// written.
pub fn list_preview_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    let mut words = vec!["modlist", "install", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    words.push("--dry-run");
    Command::read("modlist-preview", 2, &words)
}

/// `raul modlist install <list> --instance <dir> [--profile <name>] --no-sort`: puts in the Mods whose archive is in
/// the downloads folder, in the list's order. The sort is the Load order page's.
pub fn list_install_command(list: &str, instance: &str, profile: Option<&str>) -> Command {
    let mut words = vec!["modlist", "install", list, "--instance", instance];
    words.extend(profile.into_iter().flat_map(|p| ["--profile", p]));
    // A line as each Mod begins and ends, so the bar moves with each Mod.
    words.extend(["--no-sort", "--progress"]);
    Command::write("modlist-install", 2, &words)
}

/// Reads what `raul modlist install --json` printed (a dry run or a run).
///
/// # Errors
/// When it is not that document.
pub fn parse_list_plan(stdout: &str) -> Result<ListPlan, String> {
    let v: serde_json::Value =
        serde_json::from_str(crate::events::without_install_stream(stdout).trim())
            .map_err(|e| format!("not a Mod list install answer: {e}"))?;
    let count = |key: &str| v.get(key).and_then(|a| a.as_array()).map_or(0, Vec::len);
    let installed = v
        .get("steps")
        .and_then(|a| a.as_array())
        .map_or(0, |steps| {
            steps
                .iter()
                .filter(|s| {
                    matches!(
                        s.get("result").and_then(|r| r.as_str()),
                        Some("installed" | "would-install")
                    )
                })
                .count()
        });
    let present = v
        .get("present")
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| "the answer has no count of present Mods".to_owned())?;
    Ok(ListPlan {
        installable: installed,
        to_download: count("missing"),
        present,
        elsewhere: count("elsewhere"),
        held: count("steps") - installed,
    })
}

/// The Profile the Mod list would go into, as `raul mods list` resolves it: the preview and the install both name it
/// with `--profile`, so they cannot land in different ones.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Existing {
    /// Its name.
    pub profile: String,
    /// The Mods it has already.
    pub mods: usize,
}

/// Whether the starting profile was left as it came or the player pressed a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pick {
    /// The card that came selected.
    #[default]
    Default,
    /// The player chose it, or setup resumed with their choice.
    Clicked,
}

/// Where the search for the TTW installer file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackageSearch {
    /// Not started, or it found a file.
    #[default]
    Idle,
    /// It looks in the usual download folders.
    Looking,
    /// It ended without a file.
    NotFound,
}

/// Where the TTW install of the wizard is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TtwRun {
    /// Not started.
    #[default]
    Idle,
    /// `raul ttw` runs: the share done, 0 to 100, and what it is doing, once known.
    Installing(Option<u8>, String),
    /// The install did not finish; what it said. The Instance is as it was.
    Failed(String),
}

/// What the game folder holds, as `raul detect --folder` reads it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GameInfo {
    /// The version of `FalloutNV.exe` from its version resource, when it has one.
    pub version: Option<String>,
    /// The DLC whose files are not in the Data folder.
    pub missing_dlc: Vec<String>,
}

impl GameInfo {
    /// The line under the game row: `Version 1.4.0.525 · all DLC found`. What is not known is left out.
    pub fn line(&self) -> String {
        let dlc = if self.missing_dlc.is_empty() {
            "all DLC found".to_owned()
        } else {
            format!("missing DLC: {}", self.missing_dlc.join(", "))
        };
        self.version.as_ref().map_or_else(
            || {
                let mut s = dlc.clone();
                s[..1].make_ascii_uppercase();
                s
            },
            |v| format!("Version {v} · {dlc}"),
        )
    }
}

/// `raul detect --folder <dir>`: reads the game in one folder; nothing is written.
pub fn detect_folder_command(folder: &str) -> Command {
    Command::read("detect", 1, &["detect", "--folder", folder])
}

#[derive(Deserialize)]
struct Found {
    game: String,
    version: Option<String>,
    #[serde(default)]
    missing_dlc: Vec<String>,
}

/// The New Vegas copy in the answer of `raul detect --folder`, with its version and missing DLC.
///
/// # Errors
/// When it is not a `raul detect` list.
pub fn parse_game_info(stdout: &str) -> Result<Option<GameInfo>, String> {
    let copies: Vec<Found> =
        serde_json::from_str(stdout.trim()).map_err(|e| format!("not a raul detect list: {e}"))?;
    Ok(copies
        .into_iter()
        .find(|c| c.game == "new-vegas")
        .map(|c| GameInfo {
            version: c.version.filter(|v| !v.trim().is_empty()),
            missing_dlc: c.missing_dlc,
        }))
}

/// `raul target nv-rs --instance <dir>`: makes the Instance run on the engine that is built into raul. Nothing is
/// installed or downloaded; the engine's capabilities are written for the Doctor.
pub fn target_command(instance: &str) -> Command {
    Command::write(
        "target-nv-rs",
        2,
        &["target", "nv-rs", "--instance", instance],
    )
}

/// Where the Instance step of the wizard is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum InstanceStep {
    /// Not started.
    #[default]
    Idle,
    /// `raul init` makes the Instance.
    Initialising,
    /// `raul target nv-rs` runs.
    Targeting,
    /// The Instance is made and runs on the engine built into raul.
    Made,
    /// A step failed; what it said. Nothing in the game folder changed.
    Failed(String),
}

/// What Next waits for, said under the disabled Next (UI-RULES G3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    /// The New Vegas folder is not saved.
    Game,
    /// The storage folder is not saved.
    Storage,
    /// A path is being saved.
    Saving,
    /// The Instance is not made yet.
    Instance,
    /// TTW is neither added nor skipped.
    Ttw,
    /// The profile's name is empty, too long or taken.
    ProfileName,
    /// The far view is neither built nor left for later.
    Far,
    /// The far view is being built.
    Building,
    /// TTW is being installed.
    TtwInstalling,
    /// The Mods of the list are being put in.
    ModsInstalling,
    /// The Mods of the list are neither installed nor skipped.
    ModsLeft,
}

#[derive(Deserialize)]
struct Copy {
    game: String,
    path: String,
}

/// The first copy of `game` (`new-vegas` or `fallout3`) that `raul detect --json` found.
///
/// # Errors
/// When it is not that document.
pub fn parse_detect(stdout: &str, game: &str) -> Result<Option<String>, String> {
    let copies: Vec<Copy> =
        serde_json::from_str(stdout.trim()).map_err(|e| format!("not a raul detect list: {e}"))?;
    Ok(copies.into_iter().find(|c| c.game == game).map(|c| c.path))
}

/// `raul detect`: looks in the usual Steam, GOG and Epic libraries; read only.
pub fn detect_command() -> Command {
    Command::read("detect", 1, &["detect"])
}

/// `raul init --base <game> --instance <dir>`: makes the Instance; refuses one that exists.
pub fn init_command(base: &str, instance: &str) -> Command {
    Command::write("init", 1, &["init", "--base", base, "--instance", instance])
}

/// `raul profile create --name Default --instance <dir>`: the profile the Mods and the load order live in, made
/// right after the Instance so no step ever asks for one. Running it on an Instance that has the profile already
/// changes nothing.
pub fn profile_command(instance: &str) -> Command {
    Command::write(
        "profile-create",
        2,
        &[
            "profile",
            "create",
            "--name",
            DEFAULT_PROFILE,
            "--instance",
            instance,
        ],
    )
}

/// The two commands a first run's Instance step runs, in order: `raul init` and the default profile.
pub fn init_and_profile_commands(base: &str, instance: &str) -> [Command; 2] {
    [init_command(base, instance), profile_command(instance)]
}

/// The same two commands as one job, for the equivalent-command strip: `raul init ... && raul profile create ...`.
pub fn init_and_profile_command(base: &str, instance: &str) -> Command {
    let [init, profile] = init_and_profile_commands(base, instance);
    // Only the line a person reads: the second command follows the first after `&&`, which `shown` leaves bare.
    let mut words = init.words.clone();
    words.push("&&".to_owned());
    words.push("raul".to_owned());
    words.extend(profile.words);
    Command { words, ..init }
}

/// A storage folder to suggest when none is set: the user's data folder, then `raul`.
pub fn suggest_storage(
    xdg_data_home: Option<&str>,
    home: Option<&str>,
    local_app_data: Option<&str>,
) -> Option<String> {
    let trim = |p: &str| p.trim_end_matches(['/', '\\']).to_owned();
    if let Some(d) = xdg_data_home.filter(|d| !d.is_empty()) {
        return Some(format!("{}/raul", trim(d)));
    }
    if let Some(d) = local_app_data.filter(|d| !d.is_empty()) {
        return Some(format!("{}\\raul", trim(d)));
    }
    home.filter(|h| !h.is_empty())
        .map(|h| format!("{}/.local/share/raul", trim(h)))
}

/// Where the first far-view build is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Far {
    /// Not decided.
    #[default]
    Undecided,
    /// `raul lod generate` runs.
    Building,
    /// Built.
    Built,
    /// Left for later.
    Later,
    /// The build did not finish; what it said.
    Failed(String),
}

/// How many bytes make a gigabyte on the Storage step.
pub const GB: u64 = 1_000_000_000;

/// What the mods, LOD and TTW need together, in GB, said on the Storage step.
pub const NEEDED_GB: u64 = 30;

/// Below this many GB free the Storage step warns.
pub const LOW_GB: u64 = 20;

/// The name the first profile starts with when none was given.
pub const FIRST_PROFILE: &str = "My profile";

/// The state of the wizard.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct State {
    /// The step shown.
    pub step: Step,
    /// The configuration as read when the wizard opened.
    pub config: Fetch<Config>,
    /// The New Vegas folder.
    pub game: Field,
    /// The storage folder.
    pub storage: Field,
    /// The free bytes where the storage folder is (or would be made).
    pub space: Fetch<u64>,
    /// TTW: wanted, or skipped for now.
    pub ttw: Choice,
    /// The Fallout 3 folder, asked only when TTW is wanted.
    pub fallout3: Field,
    /// The TTW installer file (`ttw.package`), asked only when TTW is wanted.
    pub ttw_package: Field,
    /// The search for the installer file.
    pub package_search: PackageSearch,
    /// The install of TTW.
    pub ttw_run: TtwRun,
    /// What `raul detect --folder` read from the game folder.
    pub game_info: Option<GameInfo>,
    /// The starting profile chosen.
    pub starting: Starting,
    /// The Profile of the Instance and what it holds, once read.
    pub existing: Fetch<Existing>,
    /// Whether the starting profile was picked by the player.
    pub pick: Pick,
    /// What the chosen Mod list comes to in this Instance, once read.
    pub list_plan: Fetch<ListPlan>,
    /// What the install of the list did, once it ran.
    pub list_install: Fetch<ListInstall>,
    /// Add TTW was pressed and waits for the save of the Fallout 3 folder.
    pub adding: bool,
    /// Next was pressed and waits for the saves of the step.
    pub advancing: bool,
    /// The folder a Find is looking for now.
    pub finding: Option<Key>,
    /// The last Find: `Some(None)` when it found nothing.
    pub found: Option<Option<String>>,
    /// Why Find failed, when it did.
    pub find_failed: Option<String>,
    /// The Engine step.
    pub instance_step: InstanceStep,
    /// The name typed for the first profile.
    pub profile: String,
    /// The names of the other profiles, which the first one may not take.
    pub other_profiles: Vec<String>,
    /// The Mods step was skipped with Skip for now: the list's Mods are left for the Mods page.
    pub mods_later: bool,
    /// The far view.
    pub far: Far,
    /// The far-view build's share done, 0 to 100, once known.
    pub far_percent: Option<u8>,
    /// What the far-view build is doing, as the LOD page names its phases.
    pub far_phase: String,
    /// The wizard reached its end.
    pub finished: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            step: Step::Welcome,
            config: Fetch::Idle,
            game: Field::new(Key::NewVegas, None),
            storage: Field::new(Key::StorageRoot, None),
            space: Fetch::Idle,
            ttw: Choice::Undecided,
            fallout3: Field::new(Key::Fallout3, None),
            ttw_package: Field::new(Key::TtwPackage, None),
            package_search: PackageSearch::Idle,
            ttw_run: TtwRun::Idle,
            game_info: None,
            starting: Starting::Beautiful,
            existing: Fetch::Idle,
            pick: Pick::Default,
            list_plan: Fetch::Idle,
            list_install: Fetch::Idle,
            adding: false,
            advancing: false,
            finding: None,
            found: None,
            find_failed: None,
            instance_step: InstanceStep::Idle,
            profile: Starting::Beautiful.name().to_owned(),
            other_profiles: Vec::new(),
            far: Far::Undecided,
            far_percent: None,
            far_phase: String::new(),
            finished: false,
            mods_later: false,
        }
    }
}

impl State {
    /// The wizard on its first step, its fields filled from `config` and the storage folder from `suggestion`
    /// when none is set. A suggestion is typed in, not saved: Next saves it.
    pub fn opened(config: Config, suggestion: Option<&str>) -> State {
        let mut storage = Field::new(Key::StorageRoot, config.get(Key::StorageRoot));
        if storage.saved.is_none()
            && let Some(s) = suggestion
        {
            s.clone_into(&mut storage.draft);
        }
        State {
            game: Field::new(Key::NewVegas, config.get(Key::NewVegas)),
            fallout3: Field::new(Key::Fallout3, config.get(Key::Fallout3)),
            ttw_package: Field::new(Key::TtwPackage, config.get(Key::TtwPackage)),
            storage,
            config: Fetch::Ready(config),
            ..State::default()
        }
    }

    /// What the wizard remembers.
    pub fn progress(&self) -> Progress {
        Progress {
            step: self.step,
            ttw: self.ttw,
            lod: match self.far {
                Far::Built => Choice::Chosen,
                Far::Later => Choice::Skipped,
                _ => Choice::Undecided,
            },
            profile: Some(self.profile.trim().to_owned())
                .filter(|p| !p.is_empty() && self.step > Step::Profile),
            starting: (self.step > Step::Profile || self.pick == Pick::Clicked)
                .then_some(self.starting),
            started: self.step > Step::Welcome || self.finished,
            left: false,
            finished: self.finished,
            mods_later: self.mods_later,
        }
    }

    /// Takes up what was remembered: the step, the choices and the profile's name. A wizard that reached its end
    /// starts over. The step is held back to the first one whose earlier work is not there ([`State::clamp`]).
    pub fn resume(&mut self, progress: &Progress) {
        if progress.finished {
            return;
        }
        self.step = progress.step;
        self.ttw = progress.ttw;
        self.far = match progress.lod {
            Choice::Chosen => Far::Built,
            Choice::Skipped => Far::Later,
            Choice::Undecided => Far::Undecided,
        };
        if let Some(name) = &progress.profile {
            name.clone_into(&mut self.profile);
        }
        if let Some(starting) = progress.starting {
            self.starting = starting;
            self.pick = Pick::Clicked;
        }
        self.mods_later = progress.mods_later;
        self.clamp();
    }

    /// Holds the step back to the first one whose earlier work is missing: no game folder, no storage folder or no
    /// Instance on the engine.
    pub fn clamp(&mut self) {
        let have_game = self.game.saved.is_some();
        let have_storage = self.storage.saved.is_some();
        let have_engine = self.instance_step == InstanceStep::Made;
        let limit = if self.step <= Step::Game || !have_game {
            Step::Game
        } else if !have_storage {
            Step::Storage
        } else if !have_engine {
            Step::Engine
        } else {
            Step::Done
        };
        if self.step > limit {
            self.step = limit;
        }
    }

    /// The fields of the step shown, in the order they are saved.
    pub fn step_fields(&self) -> Vec<Key> {
        match self.step {
            Step::Game => vec![Key::NewVegas],
            Step::Storage => vec![Key::StorageRoot],
            Step::Ttw if self.adding || self.ttw == Choice::Chosen => {
                vec![Key::Fallout3, Key::TtwPackage]
            }
            _ => Vec::new(),
        }
    }

    /// The field of `key`.
    pub fn field(&self, key: Key) -> Option<&Field> {
        match key {
            Key::NewVegas => Some(&self.game),
            Key::StorageRoot => Some(&self.storage),
            Key::Fallout3 => Some(&self.fallout3),
            Key::TtwPackage => Some(&self.ttw_package),
            Key::Instance => None,
        }
    }

    /// The field of `key`, to change.
    pub fn field_mut(&mut self, key: Key) -> Option<&mut Field> {
        match key {
            Key::NewVegas => Some(&mut self.game),
            Key::StorageRoot => Some(&mut self.storage),
            Key::Fallout3 => Some(&mut self.fallout3),
            Key::TtwPackage => Some(&mut self.ttw_package),
            Key::Instance => None,
        }
    }

    /// Whether a save runs.
    pub fn saving(&self) -> bool {
        [&self.game, &self.storage, &self.fallout3, &self.ttw_package]
            .iter()
            .any(|f| f.save == Save::Saving)
    }

    /// The next field of the step to save on the way to Next: one with a change that was not refused.
    pub fn next_save(&self) -> Option<Key> {
        self.step_fields().into_iter().find(|k| {
            self.field(*k)
                .is_some_and(|f| f.changed() && matches!(f.save, Save::Idle))
        })
    }

    /// The Instance, once the storage folder is saved.
    pub fn instance(&self) -> Option<String> {
        self.storage
            .saved
            .as_deref()
            .map(|root| format!("{}/instance", root.trim_end_matches(['/', '\\'])))
    }

    /// The free space as the Storage step words it: `None` while it is not read.
    pub fn free_gb(&self) -> Option<u64> {
        self.space.ready().map(|b| *b / GB)
    }

    /// Whether the storage folder has less room than [`LOW_GB`].
    pub fn low_space(&self) -> bool {
        self.free_gb().is_some_and(|g| g < LOW_GB)
    }

    /// The first profile's name as it will be saved, or why it cannot be.
    ///
    /// # Errors
    /// The [`NameError`] of the first rule the name breaks.
    pub fn profile_name(&self) -> Result<String, NameError> {
        let others: Vec<&str> = self.other_profiles.iter().map(String::as_str).collect();
        validate_name(&self.profile, &others, None)
    }

    /// What keeps Next from moving on, if anything. A change Next would save does not keep it.
    pub fn missing(&self) -> Option<Missing> {
        if self.saving() {
            return Some(Missing::Saving);
        }
        let ready = |f: &Field| f.saved.is_some() || (f.changed() && f.save == Save::Idle);
        match self.step {
            Step::Game if !ready(&self.game) => Some(Missing::Game),
            Step::Storage if !ready(&self.storage) => Some(Missing::Storage),
            Step::Engine if self.instance_step != InstanceStep::Made => Some(Missing::Instance),
            Step::Ttw if matches!(self.ttw_run, TtwRun::Installing(..)) => {
                Some(Missing::TtwInstalling)
            }
            Step::Ttw if self.ttw == Choice::Undecided => Some(Missing::Ttw),
            Step::Profile if self.profile_name().is_err() => Some(Missing::ProfileName),
            Step::Mods if self.list_install == Fetch::Loading => Some(Missing::ModsInstalling),
            Step::Mods if !self.mods_later && self.mods_left() != Some(0) => {
                Some(Missing::ModsLeft)
            }
            Step::Lod if self.mods_waiting() => None,
            Step::Lod if self.far == Far::Building => Some(Missing::Building),
            Step::Lod if !matches!(self.far, Far::Built | Far::Later) => Some(Missing::Far),
            _ => None,
        }
    }

    /// Moves on when nothing is missing and nothing is left to save. Returns whether it moved.
    pub fn advance(&mut self) -> bool {
        if self.missing().is_some() || self.next_save().is_some() {
            return false;
        }
        let blocked =
            |f: &Field| f.changed() || matches!(f.save, Save::Refused(_) | Save::Failed(_));
        if self
            .step_fields()
            .iter()
            .any(|k| self.field(*k).is_some_and(blocked))
        {
            return false;
        }
        self.advancing = false;
        match self.next_step() {
            Some(next) => {
                self.step = next;
                self.found = None;
                self.find_failed = None;
                true
            }
            None => false,
        }
    }

    /// Goes back a step; the Engine and LOD steps keep what they did.
    pub fn back(&mut self) {
        if let Some(previous) = self.previous_step() {
            self.step = previous;
            self.advancing = false;
            self.adding = false;
            self.found = None;
            self.find_failed = None;
        }
    }

    /// Whether the Mods step is there: the starting profile has mods to fetch.
    pub fn has_mods_step(&self) -> bool {
        self.starting.fetches_mods()
    }

    /// The step after this one, skipping Mods when the profile has none.
    fn next_step(&self) -> Option<Step> {
        let mut next = self.step.next();
        while let Some(step) = next {
            if step != Step::Mods || self.has_mods_step() {
                break;
            }
            next = step.next();
        }
        next
    }

    /// The step before this one, skipping Mods when the profile has none.
    fn previous_step(&self) -> Option<Step> {
        let mut previous = self.step.previous();
        while let Some(step) = previous {
            if step != Step::Mods || self.has_mods_step() {
                break;
            }
            previous = step.previous();
        }
        previous
    }

    /// The Mods the list still has to put in: the ones to download and the ones held, once it was installed; the
    /// ones ready as well, before. `None` until the list was read.
    pub fn mods_left(&self) -> Option<usize> {
        match (&self.list_install, &self.list_plan) {
            (Fetch::Ready(p), _) => Some(p.to_download + p.held),
            (_, Fetch::Ready(p)) => Some(p.installable + p.to_download + p.held),
            _ => None,
        }
    }

    /// Whether the far view waits for Mods the player skipped: the LOD step says so and builds nothing.
    pub fn mods_waiting(&self) -> bool {
        self.mods_later && self.has_mods_step() && self.mods_left() != Some(0)
    }

    /// Skip for now on the Mods step: the Mods stay for the Mods page and setup goes on to LOD.
    pub fn skip_mods(&mut self) {
        self.mods_later = true;
    }

    /// Skipping TTW is undone: the choice is open again.
    pub fn ask_ttw_again(&mut self) {
        self.ttw = Choice::Undecided;
    }

    /// The Profile the Mod list goes into: the one the Instance resolved, when it was read.
    pub fn target_profile(&self) -> Option<&str> {
        self.existing.ready().map(|e| e.profile.as_str())
    }

    /// Whether the Instance's profile has Mods that setup must not replace.
    pub fn profile_has_mods(&self) -> bool {
        self.existing.ready().is_some_and(|e| e.mods > 0)
    }

    /// Whether finishing the Profile step gives the profile the name of its card: not when it has Mods or the card
    /// keeps it.
    pub fn renames_profile(&self) -> bool {
        self.starting != Starting::Keep && !self.profile_has_mods()
    }

    /// The wizard renamed the profile: the Mod list goes into the name it has now, not the one it had when read.
    pub fn profile_renamed(&mut self, name: &str) {
        if let Fetch::Ready(existing) = &mut self.existing {
            name.clone_into(&mut existing.profile);
        }
    }

    /// The name the first profile has once the wizard is done, as the Done step and the top bar show it: the name
    /// the Profile step gave it when the wizard renames it, else the name the profile already has (`active_name`).
    #[must_use]
    pub fn named_profile(&self, active_name: &str) -> String {
        if self.renames_profile() {
            self.profile_name()
                .unwrap_or_else(|_| FIRST_PROFILE.to_owned())
        } else {
            active_name.to_owned()
        }
    }

    /// The Profile was read: a profile with Mods stays as it is unless the player picked a card.
    pub fn existing_read(&mut self, existing: Existing, active_name: &str) {
        let has_mods = existing.mods > 0;
        self.existing = Fetch::Ready(existing);
        if has_mods && self.pick == Pick::Default {
            self.starting = Starting::Keep;
            active_name.clone_into(&mut self.profile);
        }
    }

    /// The player pressed a starting-profile card.
    pub fn choose_starting(&mut self, starting: Starting, active_name: &str) {
        self.pick = Pick::Clicked;
        self.starting = starting;
        let name = if starting == Starting::Keep {
            active_name
        } else {
            starting.name()
        };
        name.clone_into(&mut self.profile);
        self.list_install = Fetch::Idle;
    }

    /// Whether TTW is wanted.
    pub fn want_ttw(&self) -> bool {
        self.ttw == Choice::Chosen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::pages::settings::Answer;

    fn saved(state: &mut State, key: Key, value: &str) {
        if let Some(f) = state.field_mut(key) {
            f.saved_as(&Answer::Entries(Config::with("", &[(key, value)])));
        }
    }

    fn at(step: Step) -> State {
        State {
            step,
            ..State::default()
        }
    }

    #[test]
    fn the_target_command_names_the_instance_and_installs_nothing() {
        let c = target_command("/storage/instance");
        assert_eq!(c.id, "target-nv-rs");
        assert!(c.writes);
        assert_eq!(
            c.words,
            ["target", "nv-rs", "--instance", "/storage/instance"]
        );
        assert_eq!(c.rest(), ["--instance", "/storage/instance"]);
    }

    #[test]
    fn the_mods_step_is_only_there_for_a_mod_list() {
        let mut s = at(Step::Profile);
        s.starting = Starting::Empty;
        assert_eq!(s.next_step(), Some(Step::Lod));
        s.starting = Starting::Beautiful;
        assert_eq!(s.next_step(), Some(Step::Mods));
        s.step = Step::Mods;
        assert_eq!(s.next_step(), Some(Step::Lod));
        assert_eq!(s.previous_step(), Some(Step::Profile));
        s.starting = Starting::Empty;
        s.step = Step::Lod;
        assert_eq!(
            s.previous_step(),
            Some(Step::Profile),
            "Back skips a Mods step there is none of"
        );
    }

    #[test]
    fn next_on_the_mods_step_waits_until_the_list_is_read_and_in_or_skipped() {
        let mut s = at(Step::Mods);
        s.starting = Starting::Beautiful;
        assert_eq!(
            s.missing(),
            Some(Missing::ModsLeft),
            "unread counts as left"
        );
        s.list_plan = Fetch::Ready(ListPlan {
            installable: 2,
            to_download: 3,
            present: 1,
            elsewhere: 0,
            held: 0,
        });
        assert_eq!(s.missing(), Some(Missing::ModsLeft));
        s.skip_mods();
        assert_eq!(s.missing(), None, "Skip for now leaves the Mods for later");
        s.list_plan = Fetch::Idle;
        s.mods_later = false;
        s.list_install = Fetch::Ready(ListPlan {
            installable: 0,
            to_download: 0,
            present: 6,
            elsewhere: 0,
            held: 0,
        });
        assert_eq!(s.missing(), None, "nothing left once every Mod is in");
    }

    #[test]
    fn lod_says_it_waits_for_the_skipped_mods() {
        let mut s = at(Step::Lod);
        s.starting = Starting::Beautiful;
        s.mods_later = true;
        s.list_plan = Fetch::Ready(ListPlan {
            installable: 0,
            to_download: 317,
            present: 0,
            elsewhere: 0,
            held: 0,
        });
        assert!(s.mods_waiting());
        assert_eq!(
            s.missing(),
            None,
            "LOD needs no decision while the Mods wait"
        );
    }

    #[test]
    fn there_are_nine_steps_in_the_demos_order() {
        let names: Vec<_> = Step::ALL.iter().map(|s| format!("{s:?}")).collect();
        assert_eq!(
            names,
            [
                "Welcome", "Game", "Storage", "Engine", "Ttw", "Profile", "Mods", "Lod", "Done"
            ]
        );
        assert_eq!(Step::Welcome.number(), 1);
        assert_eq!(Step::Done.number(), 9);
        assert_eq!(Step::Done.next(), None);
        assert_eq!(Step::Welcome.previous(), None);
        assert_eq!(Step::Storage.previous(), Some(Step::Game));
    }

    #[test]
    fn welcome_needs_nothing_and_the_game_step_needs_the_game_folder() {
        let mut s = State::opened(Config::with("", &[]), None);
        assert_eq!(s.missing(), None);
        assert!(s.advance());
        assert_eq!(s.step, Step::Game);
        assert_eq!(s.missing(), Some(Missing::Game));
        assert!(!s.advance());
        s.game.draft = "/games/nv".into();
        assert_eq!(s.missing(), None, "Next saves what is typed");
        assert_eq!(s.next_save(), Some(Key::NewVegas));
        assert!(!s.advance(), "not before the save");
        saved(&mut s, Key::NewVegas, "/games/nv");
        assert!(s.advance());
        assert_eq!(s.step, Step::Storage);
    }

    #[test]
    fn the_storage_step_needs_the_storage_folder_and_names_the_instance() {
        let mut s = State::opened(Config::with("", &[(Key::NewVegas, "/g")]), None);
        s.step = Step::Storage;
        assert_eq!(s.missing(), Some(Missing::Storage));
        s.storage.draft = "/s".into();
        assert_eq!(s.next_save(), Some(Key::StorageRoot));
        saved(&mut s, Key::StorageRoot, "/s");
        assert!(s.advance());
        assert_eq!(s.step, Step::Engine);
        assert_eq!(s.instance().as_deref(), Some("/s/instance"));
    }

    #[test]
    fn a_refused_path_stops_next_until_it_is_changed() {
        let mut s = State::opened(Config::with("", &[]), None);
        s.step = Step::Game;
        s.game.draft = "/downloads".into();
        s.game.save = Save::Refused("not a New Vegas folder".into());
        assert_eq!(s.next_save(), None);
        assert!(!s.advance());
        assert_eq!(s.step, Step::Game);
    }

    #[test]
    fn a_suggested_storage_folder_is_typed_not_saved() {
        let s = State::opened(Config::with("", &[]), Some("/home/p/.local/share/raul"));
        assert_eq!(s.storage.draft, "/home/p/.local/share/raul");
        assert_eq!(s.storage.saved, None);
        assert!(s.storage.changed());
        let kept = State::opened(Config::with("", &[(Key::StorageRoot, "/mine")]), Some("/x"));
        assert_eq!(kept.storage.draft, "/mine");
    }

    #[test]
    fn the_free_space_is_low_under_twenty_gb() {
        let mut s = State::default();
        assert_eq!(s.free_gb(), None);
        assert!(!s.low_space(), "an unread space is not low");
        s.space = Fetch::Ready(19 * GB + 5);
        assert_eq!((s.free_gb(), s.low_space()), (Some(19), true));
        s.space = Fetch::Ready(20 * GB);
        assert!(!s.low_space());
    }

    #[test]
    fn the_engine_step_holds_next_until_the_instance_runs_on_the_engine() {
        let mut s = at(Step::Engine);
        assert_eq!(s.missing(), Some(Missing::Instance));
        s.instance_step = InstanceStep::Failed("no".into());
        assert_eq!(s.missing(), Some(Missing::Instance));
        s.instance_step = InstanceStep::Made;
        assert!(s.advance());
        assert_eq!(s.step, Step::Ttw);
    }

    #[test]
    fn the_done_step_names_the_profile_the_instance_has() {
        let mut s = at(Step::Profile);
        s.profile = "My profile".into();
        s.starting = Starting::Empty;
        assert_eq!(s.named_profile("Default"), "My profile");
        s.starting = Starting::Keep;
        assert_eq!(s.named_profile("Default"), "Default");
        s.starting = Starting::Empty;
        s.existing = Fetch::Ready(Existing {
            profile: "Default".into(),
            mods: 3,
        });
        assert_eq!(
            s.named_profile("Default"),
            "Default",
            "a profile with Mods keeps its name"
        );
    }

    #[test]
    fn ttw_is_decided_before_next_and_asks_for_fallout3_only_when_added() {
        let mut s = at(Step::Ttw);
        assert!(s.step_fields().is_empty());
        assert_eq!(s.missing(), Some(Missing::Ttw));
        s.adding = true;
        assert_eq!(s.step_fields(), [Key::Fallout3, Key::TtwPackage]);
        s.adding = false;
        s.ttw = Choice::Chosen;
        assert_eq!(s.step_fields(), [Key::Fallout3, Key::TtwPackage]);
        assert_eq!(s.missing(), None, "the Fallout 3 folder can be set later");
        assert!(s.advance());
        assert_eq!(s.step, Step::Profile);
        let mut skipped = at(Step::Ttw);
        skipped.ttw = Choice::Skipped;
        assert!(skipped.step_fields().is_empty());
        assert!(skipped.advance());
        skipped.back();
        skipped.ask_ttw_again();
        assert_eq!(skipped.missing(), Some(Missing::Ttw));
    }

    #[test]
    fn the_profile_name_follows_the_rules_of_the_name_dialog() {
        let mut s = at(Step::Profile);
        assert_eq!(s.profile, "Beautiful");
        assert_eq!(s.profile_name().as_deref(), Ok("Beautiful"));
        s.profile = "   ".into();
        assert_eq!(s.profile_name(), Err(NameError::Empty));
        assert_eq!(s.missing(), Some(Missing::ProfileName));
        s.profile = "x".repeat(41);
        assert_eq!(s.profile_name(), Err(NameError::TooLong));
        s.other_profiles = vec!["Hardcore".into()];
        s.profile = " hardcore ".into();
        assert_eq!(s.profile_name(), Err(NameError::Duplicate));
        s.profile = " Beautiful ".into();
        assert_eq!(s.profile_name().as_deref(), Ok("Beautiful"));
        assert!(s.advance());
        assert_eq!(
            s.step,
            Step::Mods,
            "the Beautiful card goes on to its Mods step"
        );
        s.skip_mods();
        assert!(s.advance());
        assert_eq!(s.step, Step::Lod);
    }

    #[test]
    fn the_far_view_is_built_or_left_for_later_before_next() {
        let mut s = at(Step::Lod);
        assert_eq!(s.missing(), Some(Missing::Far));
        s.far = Far::Building;
        assert_eq!(s.missing(), Some(Missing::Building));
        s.far = Far::Failed("it stopped".into());
        assert_eq!(
            s.missing(),
            Some(Missing::Far),
            "a failed build can be left for later"
        );
        s.far = Far::Later;
        assert_eq!(s.missing(), None);
        assert!(s.advance());
        assert_eq!(s.step, Step::Done);
        assert_eq!(s.missing(), None);
        assert!(!s.advance(), "Done is the end");
        s.back();
        assert_eq!(s.step, Step::Lod);
    }

    #[test]
    fn the_wizard_remembers_its_step_and_what_it_skipped_and_resumes_there() {
        let mut s = State::opened(
            Config::with("", &[(Key::NewVegas, "/g"), (Key::StorageRoot, "/s")]),
            None,
        );
        s.instance_step = InstanceStep::Made;
        s.step = Step::Lod;
        s.ttw = Choice::Skipped;
        s.far = Far::Later;
        s.profile = " Mine ".into();
        let p = s.progress();
        assert_eq!(
            p,
            Progress {
                step: Step::Lod,
                ttw: Choice::Skipped,
                lod: Choice::Skipped,
                profile: Some("Mine".into()),
                starting: Some(Starting::Beautiful),
                started: true,
                left: false,
                finished: false,
                mods_later: false,
            }
        );
        let json = serde_json::to_string(&p).unwrap();
        let back: Progress = serde_json::from_str(&json).unwrap();
        let mut fresh = State::opened(
            Config::with("", &[(Key::NewVegas, "/g"), (Key::StorageRoot, "/s")]),
            None,
        );
        fresh.instance_step = InstanceStep::Made;
        fresh.resume(&back);
        assert_eq!(fresh.step, Step::Lod);
        assert_eq!(
            (fresh.ttw, fresh.far.clone()),
            (Choice::Skipped, Far::Later)
        );
        assert_eq!(fresh.profile, "Mine");
        assert_eq!(
            serde_json::from_str::<Progress>("{}").unwrap(),
            Progress::default(),
            "a state file from before the wizard remembered anything reads as a fresh start"
        );
    }

    #[test]
    fn a_resume_stops_at_the_first_step_whose_earlier_work_is_gone() {
        let remembered = Progress {
            step: Step::Profile,
            ..Progress::default()
        };
        let mut no_game = State::opened(Config::with("", &[]), None);
        no_game.resume(&remembered);
        assert_eq!(no_game.step, Step::Game);
        let mut no_storage = State::opened(Config::with("", &[(Key::NewVegas, "/g")]), None);
        no_storage.resume(&remembered);
        assert_eq!(no_storage.step, Step::Storage);
        let mut no_instance = State::opened(
            Config::with("", &[(Key::NewVegas, "/g"), (Key::StorageRoot, "/s")]),
            None,
        );
        no_instance.resume(&remembered);
        assert_eq!(no_instance.step, Step::Engine);
        no_instance.instance_step = InstanceStep::Made;
        no_instance.step = Step::Profile;
        no_instance.clamp();
        assert_eq!(no_instance.step, Step::Profile);
    }

    #[test]
    fn a_finished_wizard_starts_over_and_forgets_nothing_it_never_saved() {
        let mut s = State::opened(Config::with("", &[(Key::NewVegas, "/g")]), None);
        s.resume(&Progress {
            step: Step::Done,
            ttw: Choice::Chosen,
            finished: true,
            ..Progress::default()
        });
        assert_eq!(s.step, Step::Welcome);
        assert_eq!(s.ttw, Choice::Undecided);
    }

    #[test]
    fn detect_is_read() {
        let list = r#"[{"game":"fallout3","path":"/g/fo3","storefront":"Steam","version":null,"supported_version":null,"missing_dlc":[]},{"game":"new-vegas","path":"/g/nv","storefront":"GOG","version":"1.4.0.525","supported_version":true,"missing_dlc":[]}]"#;
        assert_eq!(
            parse_detect(list, "new-vegas").unwrap().as_deref(),
            Some("/g/nv")
        );
        assert_eq!(
            parse_detect(list, "fallout3").unwrap().as_deref(),
            Some("/g/fo3")
        );
        assert_eq!(parse_detect("[]", "new-vegas").unwrap(), None);
        assert!(parse_detect("{}", "new-vegas").is_err());
    }

    #[test]
    fn commands_show_as_typed() {
        assert_eq!(
            init_command("/g/nv", "/s/instance").shown(),
            "raul init --base /g/nv --instance /s/instance"
        );
        assert_eq!(detect_command().shown(), "raul detect");
        assert!(init_command("/a", "/b").writes);
    }

    #[test]
    fn the_instance_step_makes_the_default_profile_with_it() {
        let [init, profile] = init_and_profile_commands("/g/nv", "/s/instance");
        assert_eq!(
            init.shown(),
            "raul init --base /g/nv --instance /s/instance"
        );
        assert_eq!(
            profile.shown(),
            "raul profile create --name Default --instance /s/instance"
        );
        assert!(profile.writes);
        assert_eq!(profile.id, "profile-create");
        assert_eq!(
            init_and_profile_command("/g/nv", "/s/instance").shown(),
            "raul init --base /g/nv --instance /s/instance && raul profile create --name Default --instance /s/instance"
        );
    }

    #[test]
    fn the_storage_suggestion_follows_the_platform_folders() {
        assert_eq!(
            suggest_storage(Some("/x/data/"), Some("/home/p"), None).as_deref(),
            Some("/x/data/raul")
        );
        assert_eq!(
            suggest_storage(None, Some("/home/p"), None).as_deref(),
            Some("/home/p/.local/share/raul")
        );
        assert_eq!(
            suggest_storage(None, None, Some(r"C:\Users\p\AppData\Local")).as_deref(),
            Some(r"C:\Users\p\AppData\Local\raul")
        );
        assert_eq!(suggest_storage(Some(""), None, None), None);
    }

    #[test]
    fn the_game_line_says_what_was_read_and_leaves_out_what_is_not_known() {
        let list = r#"[{"game":"new-vegas","path":"/g","storefront":"Steam","version":"1.4.0.525","supported_version":true,"missing_dlc":[]}]"#;
        let info = parse_game_info(list).unwrap().unwrap();
        assert_eq!(info.line(), "Version 1.4.0.525 · all DLC found");
        let unknown = GameInfo {
            version: None,
            missing_dlc: vec![],
        };
        assert_eq!(unknown.line(), "All DLC found");
        let short = GameInfo {
            version: Some("1.3.0.0".into()),
            missing_dlc: vec!["Dead Money".into(), "Old World Blues".into()],
        };
        assert_eq!(
            short.line(),
            "Version 1.3.0.0 · missing DLC: Dead Money, Old World Blues"
        );
        // A folder with no game in it, a blank version and a fallout3 copy are not a New Vegas version.
        assert_eq!(parse_game_info("[]"), Ok(None));
        let blank = r#"[{"game":"new-vegas","path":"/g","storefront":"Steam","version":" ","missing_dlc":[]}]"#;
        assert_eq!(parse_game_info(blank).unwrap().unwrap().version, None);
        assert!(parse_game_info("nope").is_err());
        assert_eq!(
            detect_folder_command("/g").shown(),
            "raul detect --folder /g"
        );
    }

    #[test]
    fn the_mod_list_plan_counts_what_is_ready_what_needs_a_download_and_what_is_held() {
        let doc = r#"{"list":"beautiful","present":2,"steps":[{"result":"would-install"},{"result":"installed"},{"result":"needs-answers"},{"result":"failed"}],"missing":[{"id":"a"},{"id":"b"},{"id":"c"}],"elsewhere":[{"id":"d"}]}"#;
        let plan = parse_list_plan(doc).unwrap();
        assert_eq!(
            plan,
            ListPlan {
                installable: 2,
                to_download: 3,
                present: 2,
                elsewhere: 1,
                held: 2,
            }
        );
        assert_eq!(plan.total(), 10);
        assert!(parse_list_plan("{}").is_err());
        assert!(parse_list_plan("nope").is_err());
        assert_eq!(
            list_preview_command("beautiful", "/i", Some("Default")).shown(),
            "raul modlist install beautiful --instance /i --profile Default --dry-run"
        );
        assert!(!list_preview_command("beautiful", "/i", None).writes);
        let install = list_install_command("beautiful", "/i", None);
        assert!(install.writes);
        assert_eq!(
            install.shown(),
            "raul modlist install beautiful --instance /i --no-sort --progress"
        );
    }

    #[test]
    fn the_mods_step_is_for_a_starting_profile_with_mods_to_fetch() {
        // Keep and Empty have no mods to fetch, so no Mods step; a Mod list does, and so will a list that ships later.
        assert!(Starting::Beautiful.fetches_mods());
        assert!(!Starting::Empty.fetches_mods());
        assert!(!Starting::Keep.fetches_mods());
        let state = State {
            starting: Starting::Keep,
            ..State::default()
        };
        assert!(!state.has_mods_step());
        assert!(State::default().has_mods_step());
    }

    #[test]
    fn only_the_cards_with_a_real_list_or_none_are_offered() {
        assert_eq!(Starting::ALL, [Starting::Beautiful, Starting::Empty]);
        assert_eq!(Starting::Beautiful.list(), Some("beautiful"));
        assert_eq!(Starting::Empty.list(), None);
        assert_eq!(Starting::Empty.card(), "Empty");
        assert_eq!(Starting::Empty.name(), FIRST_PROFILE);
        assert_eq!(State::default().starting, Starting::Beautiful);
        assert_eq!(State::default().profile, "Beautiful");
    }

    #[test]
    fn next_waits_while_ttw_or_the_list_is_being_put_in() {
        let mut s = at(Step::Ttw);
        s.ttw_run = TtwRun::Installing(Some(10), String::new());
        assert_eq!(s.missing(), Some(Missing::TtwInstalling));
        s.ttw_run = TtwRun::Failed("no".into());
        assert_eq!(s.missing(), Some(Missing::Ttw));
        let mut p = at(Step::Mods);
        p.list_install = Fetch::Loading;
        assert_eq!(p.missing(), Some(Missing::ModsInstalling));
        assert_eq!(
            at(Step::Ttw).step_fields(),
            Vec::<Key>::new(),
            "no field is saved until TTW is added"
        );
        let mut adding = at(Step::Ttw);
        adding.adding = true;
        assert_eq!(
            adding.step_fields(),
            vec![Key::Fallout3, Key::TtwPackage],
            "Install TTW saves the Fallout 3 folder and the installer file"
        );
    }
}

#[cfg(test)]
mod reopen_tests {
    use super::*;

    #[test]
    fn setup_is_unfinished_only_when_started_and_neither_finished_nor_left() {
        let started = Progress {
            started: true,
            ..Progress::default()
        };
        assert!(started.unfinished());
        assert!(
            !Progress::default().unfinished(),
            "an older file has no started"
        );
        assert!(
            !Progress {
                finished: true,
                ..started.clone()
            }
            .unfinished()
        );
        assert!(
            !Progress {
                left: true,
                ..started
            }
            .unfinished()
        );
        // An older file reads, with the new fields off.
        let old: Progress = serde_json::from_str(r#"{"step":"Lod","ttw":"Skipped"}"#).unwrap();
        assert!(!old.started && !old.left && !old.unfinished());
    }

    #[test]
    fn the_wizard_says_it_started_once_it_is_past_welcome() {
        let mut s = State::default();
        assert!(!s.progress().started);
        s.step = Step::Game;
        assert!(s.progress().started && s.progress().unfinished());
    }
}
