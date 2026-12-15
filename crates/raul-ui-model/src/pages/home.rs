// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The toolkit-free state of Home: readiness, what needs attention, and the launch panel (UI-RULES G2, G3).
//!
//! Home owns no data (UI-RULES P3): it reads the paths of Settings and shows them, each
//! row one click from the page that fixes it. Play is blocked only for a blocking problem, and the reason says
//! which. Play runs `raul run nv-rs`.
//!
//! [`State::readiness`] is the one definition of "ready to play": the game folder is found, the storage folder is
//! set, the Instance folder exists, and the load order is valid. The engine is linked into `raul` (ADR-0016), so there
//! is nothing of it to install or check. Nothing that Home has not read counts as read: while a read is on its way Home is checking, and when a
//! read cannot be asked for at all it has stopped checking and names what is missing.

use super::load_order;
use super::settings::{Command, Config, Fetch, Key};
use super::{PageId, Severity, View};
use serde::Deserialize;

#[derive(Deserialize)]
struct DoctorOrderDoc {
    findings: Vec<DoctorOrderFinding>,
}

#[derive(Deserialize)]
struct DoctorOrderFinding {
    #[serde(default)]
    code: String,
    #[serde(default)]
    severity: String,
}

/// How many errors of the load order (`loadorder.*`, as a master loading after its dependant) the Doctor's report
/// holds: `raul doctor --instance <dir> --json`.
///
/// # Errors
/// When it is not that document.
pub fn parse_order_errors(stdout: &str) -> Result<usize, String> {
    let doc: DoctorOrderDoc = serde_json::from_str(stdout.trim())
        .map_err(|e| format!("not a raul doctor report: {e}"))?;
    Ok(doc
        .findings
        .iter()
        .filter(|f| f.severity == "error" && f.code.starts_with("loadorder."))
        .count())
}

/// `raul doctor --instance <dir>`: read only; Home reads the load order's errors from it.
pub fn doctor_command(instance: &str) -> Command {
    Command::read("doctor", 1, &["doctor", "--instance", instance])
}

/// A readiness row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RowId {
    /// The New Vegas folder.
    NewVegas,
    /// The Toolbox storage folder, which holds the Instance.
    Storage,
    /// Tale of Two Wastelands: optional, set up in its own flow.
    Ttw,
    /// The plugin order, on Load order.
    LoadOrder,
    /// Distant land, on LOD.
    Lod,
}

impl RowId {
    /// Every row, in the order Home shows them.
    pub const ALL: [RowId; 5] = [
        RowId::NewVegas,
        RowId::Storage,
        RowId::Ttw,
        RowId::LoadOrder,
        RowId::Lod,
    ];

    /// The view that owns this row's data and fixes it.
    pub fn home(self) -> View {
        match self {
            RowId::NewVegas | RowId::Storage => View::Page(PageId::Settings),
            RowId::Ttw => View::Flow(super::Flow::Ttw),
            RowId::LoadOrder => View::Page(PageId::LoadOrder),
            RowId::Lod => View::Page(PageId::Lod),
        }
    }
}

/// How a row stands (UI-RULES C3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Level {
    /// Fine.
    Ok,
    /// Worth a look; does not block.
    Warning,
    /// Blocks Play.
    Problem,
    /// Not set up, and that is allowed.
    NotSet,
    /// Home does not check it; its page does.
    Elsewhere,
    /// Being read.
    Checking,
}

/// What a row shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Which row.
    pub id: RowId,
    /// How it stands.
    pub level: Level,
    /// Why, for the detail line.
    pub why: Why,
}

/// Why a row stands as it does; the page turns it into words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// A path that is set.
    Path(String),
    /// The value is not set.
    NotSet,
    /// Still being read.
    Checking,
    /// The read failed; its message.
    Unreadable(String),
    /// TTW: the Fallout 3 folder and the installer are both set.
    TtwReady,
    /// TTW: something it needs is not set.
    TtwNeedsSources,
    /// Shown and fixed on its own page.
    OnItsPage,
    /// TTW: the Tale of Two Wastelands Mod is in the Instance's mod list.
    TtwInstalled,
    /// Load order: the plugin list reads and the Doctor finds no error in it.
    OrderValid,
    /// LOD: the Profile lists a generated LOD Mod.
    LodGenerated,
    /// LOD: the generated LOD Mod is older than the mods, the load order or the settings it was built from.
    LodStale,
    /// LOD: plugins need masters that are not installed, so the LOD is built without them.
    LodMasters,
}

/// Why Play is blocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// The settings could not be read.
    Unreadable,
    /// No New Vegas folder.
    NoGame,
    /// No storage folder, so no Instance.
    NoStorage,
}

impl Block {
    /// The page whose control fixes it.
    pub fn fix(self) -> View {
        match self {
            Block::Unreadable | Block::NoGame | Block::NoStorage => View::Page(PageId::Settings),
        }
    }
}

/// The first thing that stands between the person and a game that starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// No New Vegas folder.
    Game,
    /// No storage folder, so no Instance.
    Storage,
    /// The Instance folder does not exist yet.
    Instance,
    /// The load order cannot be read or is not valid.
    LoadOrder,
}

impl Step {
    /// The page that fixes it.
    pub fn fix(self) -> View {
        match self {
            Step::Game | Step::Storage => View::Page(PageId::Settings),
            Step::Instance => View::Flow(super::Flow::Setup),
            Step::LoadOrder => View::Page(PageId::LoadOrder),
        }
    }
}

/// Whether the game can start, defined in one place: [`State::readiness`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readiness {
    /// Still reading; nothing is claimed.
    Checking,
    /// Everything holds.
    Ready,
    /// The first missing step.
    Next(Step),
}

/// Where a launch is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Launch {
    /// Not asked for.
    #[default]
    Idle,
    /// `raul run` runs.
    Starting,
    /// `raul run` started the game and returned.
    Started,
    /// The game that was started has ended; `stopped` says the person asked it to stop first.
    Ended {
        /// Whether Stop was pressed before it ended.
        stopped: bool,
    },
    /// It refused or failed; what it said.
    Failed(String),
}

/// `raul run nv-rs --instance <dir>`: the game on the nv-rs engine, through nvmod's run command, which stages the
/// Profile first.
pub fn run_command(instance: &str) -> Command {
    Command::write("run", 1, &["run", "nv-rs", "--instance", instance])
}

/// `raul run --stop --instance <dir>`: asks the running game to stop between two frames. It writes nothing in the
/// Instance, so it does not take the Instance lock the running game holds.
pub fn stop_command(instance: &str) -> Command {
    Command::read("run-stop", 2, &["run", "--stop", "--instance", instance])
}

/// `raul plugins list`: Home asks it to know whether the load order is valid.
pub fn load_order_command(instance: &str) -> Command {
    load_order::list_command(instance)
}

/// The state of Home.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State {
    /// The paths, from Settings.
    pub config: Fetch<Config>,
    /// Whether the Instance folder exists; `None` until known.
    pub instance_exists: Option<bool>,
    /// Whether the Profile's load order can be listed; `Failed` carries why not.
    pub load_order: Fetch<()>,
    /// How many errors of the load order the Doctor reports (a master after the plugin that needs it); `Idle`
    /// until asked.
    pub order_errors: Fetch<usize>,
    /// The launch.
    pub launch: Launch,
    /// Whether Home already opened the setup wizard this session, so it does so once.
    pub offered_setup: bool,
    /// Whether the Instance's mod list holds the Tale of Two Wastelands Mod; `None` until it was read.
    pub ttw_installed: Option<bool>,
    /// Whether the Profile lists a generated LOD Mod; `None` until it was read.
    pub lod_generated: Option<bool>,
    /// How up to date the generated LOD is, as the LOD page last checked it; `None` until it did. The LOD page checks
    /// again whenever the mods or the load order change, so this follows them without the page being open.
    pub lod_freshness: Option<super::lod::Freshness>,
    /// How many plugins the LOD leaves out because a master they need is not installed, as the LOD page last read.
    pub lod_masters: usize,
}

/// The name TTW's install gives its Mod.
pub const TTW_MOD: &str = "Tale of Two Wastelands";

impl State {
    /// Home showing `config`.
    pub fn ready(config: Config) -> State {
        State {
            config: Fetch::Ready(config),
            instance_exists: Some(true),
            load_order: Fetch::Ready(()),
            order_errors: Fetch::Ready(0),
            ..State::default()
        }
    }

    /// Whether any read is still on its way.
    ///
    /// A settings file that could not be read ends the reading: every other read runs against the paths it holds,
    /// so those reads cannot even be asked for. Waiting for them anyway would leave Home saying "Checking" with no
    /// read running, its Check again disabled forever.
    pub fn reading(&self) -> bool {
        if matches!(self.config, Fetch::Failed(_)) {
            return false;
        }
        if self.config.is_pending() {
            return true;
        }
        // The Instance folder and the load order are read only when the settings name an Instance; without one
        // they are never asked for, so they are not on their way either.
        let has_instance = self
            .config
            .ready()
            .is_some_and(|c| c.get(Key::Instance).is_some());
        has_instance
            && (self.instance_exists.is_none()
                || self.load_order.is_pending()
                || self.order_errors.is_pending())
    }

    /// The one definition of "ready to play": the game is found, the storage folder is set, the Instance exists,
    /// and the load order is valid. Otherwise the first missing
    /// step. A step whose read has not been asked for, has not come back, or came back unread is not met.
    pub fn readiness(&self) -> Readiness {
        if self.reading() {
            // A known missing step is still worth naming while other reads run.
            return match self.first_missing() {
                Some(step) => Readiness::Next(step),
                None => Readiness::Checking,
            };
        }
        self.first_missing()
            .map_or(Readiness::Ready, Readiness::Next)
    }

    fn first_missing(&self) -> Option<Step> {
        match &self.config {
            Fetch::Ready(c) => {
                if c.get(Key::NewVegas).is_none() {
                    return Some(Step::Game);
                }
                if c.get(Key::Instance).is_none() {
                    return Some(Step::Storage);
                }
            }
            Fetch::Failed(_) => return Some(Step::Storage),
            _ => return None,
        }
        if self.instance_exists == Some(false) {
            return Some(Step::Instance);
        }
        match (&self.load_order, &self.order_errors) {
            (Fetch::Failed(_), _) | (_, Fetch::Failed(_)) => Some(Step::LoadOrder),
            (_, Fetch::Ready(n)) if *n > 0 => Some(Step::LoadOrder),
            _ => None,
        }
    }

    fn path_row(&self, id: RowId, key: Key) -> Row {
        let (level, why) = match &self.config {
            Fetch::Idle | Fetch::Loading => (Level::Checking, Why::Checking),
            Fetch::Failed(m) => (Level::Warning, Why::Unreadable(m.clone())),
            Fetch::Ready(c) => match c.get(key) {
                Some(p) => (Level::Ok, Why::Path(p.to_owned())),
                None => (Level::Problem, Why::NotSet),
            },
        };
        Row { id, level, why }
    }

    fn ttw_row(&self) -> Row {
        let (level, why) = match &self.config {
            Fetch::Idle | Fetch::Loading => (Level::Checking, Why::Checking),
            Fetch::Failed(m) => (Level::Warning, Why::Unreadable(m.clone())),
            Fetch::Ready(c) => {
                if self.ttw_installed == Some(true) {
                    (Level::Ok, Why::TtwInstalled)
                } else if c.get(Key::Fallout3).is_some() && c.get(Key::TtwPackage).is_some() {
                    (Level::NotSet, Why::TtwReady)
                } else {
                    (Level::NotSet, Why::TtwNeedsSources)
                }
            }
        };
        Row {
            id: RowId::Ttw,
            level,
            why,
        }
    }

    /// The readiness rows, in [`RowId::ALL`] order.
    pub fn rows(&self) -> Vec<Row> {
        let elsewhere = |id| Row {
            id,
            level: Level::Elsewhere,
            why: Why::OnItsPage,
        };
        let has_instance = self.instance_exists == Some(true)
            && self
                .config
                .ready()
                .is_some_and(|c| c.get(Key::Instance).is_some());
        let load_order = if has_instance
            && matches!(self.load_order, Fetch::Ready(()))
            && matches!(self.order_errors, Fetch::Ready(0))
        {
            Row {
                id: RowId::LoadOrder,
                level: Level::Ok,
                why: Why::OrderValid,
            }
        } else {
            elsewhere(RowId::LoadOrder)
        };
        let lod = if self.lod_masters > 0 {
            Row {
                id: RowId::Lod,
                level: Level::Warning,
                why: Why::LodMasters,
            }
        } else if self.lod_generated == Some(true) {
            if self
                .lod_freshness
                .is_some_and(super::lod::Freshness::needs_rebuild)
            {
                Row {
                    id: RowId::Lod,
                    level: Level::Warning,
                    why: Why::LodStale,
                }
            } else {
                Row {
                    id: RowId::Lod,
                    level: Level::Ok,
                    why: Why::LodGenerated,
                }
            }
        } else {
            elsewhere(RowId::Lod)
        };
        vec![
            self.path_row(RowId::NewVegas, Key::NewVegas),
            self.path_row(RowId::Storage, Key::StorageRoot),
            self.ttw_row(),
            load_order,
            lod,
        ]
    }

    /// The rows that need attention: problems first, then warnings (UI-RULES G2).
    pub fn attention(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = self
            .rows()
            .into_iter()
            .filter(|r| matches!(r.level, Level::Problem | Level::Warning))
            .collect();
        rows.sort_by_key(|r| r.level != Level::Problem);
        rows
    }

    /// The sidebar chip: how many rows need attention and how urgent the worst is.
    pub fn chip(&self) -> Option<(Severity, u32)> {
        let rows = self.attention();
        let worst = rows.first()?;
        let severity = if worst.level == Level::Problem {
            Severity::Problem
        } else {
            Severity::Warning
        };
        Some((severity, u32::try_from(rows.len()).unwrap_or(u32::MAX)))
    }

    /// Why Play is blocked, if it is; `None` also while Home is still reading (UI-RULES G3: only a known blocking
    /// problem blocks).
    ///
    /// What the game needs to start is [`State::readiness`]'s business: a step no row marks as a problem, a
    /// missing Instance folder or a load order that cannot be read, still keeps Play from starting anything.
    pub fn block(&self) -> Option<Block> {
        match &self.config {
            Fetch::Failed(_) => Some(Block::Unreadable),
            Fetch::Ready(c) if c.get(Key::NewVegas).is_none() => Some(Block::NoGame),
            Fetch::Ready(c) if c.get(Key::Instance).is_none() => Some(Block::NoStorage),
            _ => None,
        }
    }

    /// The command Play runs, once the Instance is known.
    pub fn run_command(&self) -> Option<Command> {
        self.config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(run_command)
    }

    /// The command Stop runs, once the Instance is known.
    pub fn stop_command(&self) -> Option<Command> {
        self.config
            .ready()
            .and_then(|c| c.get(Key::Instance))
            .map(stop_command)
    }

    /// Whether Play can start the game now: readiness holds in full, nothing blocks and no launch runs. Play
    /// never starts a game that readiness says cannot start.
    pub fn can_play(&self) -> bool {
        self.block().is_none()
            && self.readiness() == Readiness::Ready
            && self.launch != Launch::Starting
            && self.run_command().is_some()
    }

    /// Whether this is a first run Home should hand to the setup wizard: the settings were read, no New Vegas
    /// folder is set, and the wizard was not offered yet this session.
    pub fn wants_setup(&self) -> bool {
        !self.offered_setup
            && self
                .config
                .ready()
                .is_some_and(|c| c.get(Key::NewVegas).is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_set() -> Config {
        Config::with(
            "/c",
            &[
                (Key::NewVegas, "/games/nv"),
                (Key::StorageRoot, "/s"),
                (Key::Instance, "/s/instance"),
            ],
        )
    }

    fn row(s: &State, id: RowId) -> Row {
        s.rows().into_iter().find(|r| r.id == id).unwrap()
    }

    #[test]
    fn plugins_that_need_missing_masters_are_a_warning_on_the_lod_row_built_or_not() {
        let mut s = State::ready(all_set());
        for generated in [None, Some(false), Some(true)] {
            s.lod_generated = generated;
            s.lod_masters = 2;
            assert_eq!(row(&s, RowId::Lod).why, Why::LodMasters);
            assert_eq!(row(&s, RowId::Lod).level, Level::Warning);
            s.lod_masters = 0;
            assert_ne!(row(&s, RowId::Lod).why, Why::LodMasters);
        }
    }

    #[test]
    fn a_generated_lod_that_is_out_of_date_is_a_warning_on_its_row() {
        use super::super::lod::Freshness;
        let mut s = State::ready(all_set());
        s.lod_generated = Some(true);
        for (fresh, level) in [
            (None, Level::Ok),
            (Some(Freshness::Current), Level::Ok),
            (Some(Freshness::MayBeStale), Level::Warning),
            (Some(Freshness::Stale), Level::Warning),
        ] {
            s.lod_freshness = fresh;
            assert_eq!(row(&s, RowId::Lod).level, level, "{fresh:?}");
        }
        assert_eq!(row(&s, RowId::Lod).why, Why::LodStale);
        assert!(s.attention().iter().any(|r| r.id == RowId::Lod));
        // A LOD that is not generated has nothing to be out of date.
        s.lod_generated = Some(false);
        assert_eq!(row(&s, RowId::Lod).level, Level::Elsewhere);
    }

    #[test]
    fn the_ttw_load_order_and_lod_rows_follow_the_instance() {
        // Nothing read yet from the mod list: TTW is not set, the LOD row is on its page.
        let mut s = State::ready(all_set());
        assert_eq!(row(&s, RowId::Ttw).why, Why::TtwNeedsSources);
        assert_eq!(row(&s, RowId::Lod).level, Level::Elsewhere);
        // The Doctor found no error in a list that reads: that row is fine.
        assert_eq!(row(&s, RowId::LoadOrder).level, Level::Ok);
        assert_eq!(row(&s, RowId::LoadOrder).why, Why::OrderValid);
        // The mod list holds TTW and a generated LOD Mod.
        s.ttw_installed = Some(true);
        s.lod_generated = Some(true);
        assert_eq!(row(&s, RowId::Ttw).level, Level::Ok);
        assert_eq!(row(&s, RowId::Ttw).why, Why::TtwInstalled);
        assert_eq!(row(&s, RowId::Lod).why, Why::LodGenerated);
        // Errors in the order, or a list that does not read, are not called fine.
        s.order_errors = Fetch::Ready(2);
        assert_eq!(row(&s, RowId::LoadOrder).level, Level::Elsewhere);
        s.order_errors = Fetch::Ready(0);
        s.load_order = Fetch::Failed("no list".into());
        assert_eq!(row(&s, RowId::LoadOrder).level, Level::Elsewhere);
        // Rows that are fine need no attention.
        assert!(State::ready(all_set()).attention().is_empty());
    }

    #[test]
    fn a_ready_setup_blocks_nothing_and_needs_no_attention() {
        let s = State::ready(all_set());
        assert_eq!(s.block(), None);
        assert!(s.can_play());
        assert!(s.attention().is_empty());
        assert_eq!(s.chip(), None);
        assert_eq!(
            s.run_command().unwrap().shown(),
            "raul run nv-rs --instance /s/instance"
        );
        assert_eq!(
            s.stop_command().unwrap().shown(),
            "raul run --stop --instance /s/instance"
        );
        assert_eq!(s.rows().len(), RowId::ALL.len());
        assert_eq!(
            run_command("/i").rest(),
            ["nv-rs", "--instance", "/i"],
            "the target is the first value after `raul run`"
        );
        assert_eq!(stop_command("/i").shown(), "raul run --stop --instance /i");
        assert!(State::default().stop_command().is_none());
    }

    #[test]
    fn each_blocking_problem_names_its_fix() {
        let none = State::ready(Config::with("/c", &[]));
        assert_eq!(none.block(), Some(Block::NoGame));
        assert_eq!(Block::NoGame.fix(), View::Page(PageId::Settings));
        let no_storage = State::ready(Config::with("/c", &[(Key::NewVegas, "/nv")]));
        assert_eq!(no_storage.block(), Some(Block::NoStorage));
        let unreadable = State {
            config: Fetch::Failed("bad".into()),
            ..State::default()
        };
        assert_eq!(unreadable.block(), Some(Block::Unreadable));
    }

    #[test]
    fn nothing_blocks_while_home_is_still_reading_but_play_waits() {
        let s = State::default();
        assert_eq!(s.block(), None);
        assert!(!s.can_play());
        assert!(s.rows()[..3].iter().all(|r| r.level == Level::Checking));
    }

    #[test]
    fn problems_come_before_warnings_and_set_the_chip() {
        let s = State {
            config: Fetch::Ready(Config::with("/c", &[(Key::StorageRoot, "/s")])),
            ..State::default()
        };
        let ids: Vec<RowId> = s.attention().iter().map(|r| r.id).collect();
        assert_eq!(ids, [RowId::NewVegas]);
        assert_eq!(s.chip(), Some((Severity::Problem, 1)));
        let unreadable = State {
            config: Fetch::Failed("bad".into()),
            ..State::default()
        };
        assert_eq!(unreadable.chip().map(|c| c.0), Some(Severity::Warning));
    }

    #[test]
    fn ttw_is_optional_and_never_needs_attention() {
        let mut c = all_set();
        let s = State::ready(c.clone());
        assert_eq!(s.rows()[2].why, Why::TtwNeedsSources);
        c.put(Key::Fallout3, Some("/games/fo3".into()));
        c.put(Key::TtwPackage, Some("/d/ttw.mpi".into()));
        let s = State::ready(c);
        assert_eq!(s.rows()[2].why, Why::TtwReady);
        assert!(s.attention().is_empty());
        assert_eq!(RowId::Ttw.home(), View::Flow(super::super::Flow::Ttw));
    }

    #[test]
    fn the_wizard_is_offered_once_on_a_first_run() {
        let mut s = State::ready(Config::with("/c", &[]));
        assert!(s.wants_setup());
        s.offered_setup = true;
        assert!(!s.wants_setup());
        assert!(!State::default().wants_setup(), "not before the read");
        assert!(!State::ready(all_set()).wants_setup());
    }

    #[test]
    fn a_running_launch_is_not_started_twice() {
        let mut s = State::ready(all_set());
        s.launch = Launch::Starting;
        assert!(!s.can_play());
    }

    #[test]
    fn readiness_is_ready_only_when_every_condition_holds() {
        let s = State::ready(all_set());
        assert_eq!(s.readiness(), Readiness::Ready);
    }

    #[test]
    fn readiness_names_the_first_missing_step() {
        let ready = || State::ready(all_set());
        let no_game = State::ready(Config::with("/c", &[]));
        assert_eq!(no_game.readiness(), Readiness::Next(Step::Game));
        let no_storage = State::ready(Config::with("/c", &[(Key::NewVegas, "/nv")]));
        assert_eq!(no_storage.readiness(), Readiness::Next(Step::Storage));
        let no_instance = State {
            instance_exists: Some(false),
            ..ready()
        };
        assert_eq!(no_instance.readiness(), Readiness::Next(Step::Instance));
        assert_eq!(Step::Instance.fix(), View::Flow(super::super::Flow::Setup));
        let bad_order = State {
            load_order: Fetch::Failed("no profile".into()),
            ..ready()
        };
        assert_eq!(bad_order.readiness(), Readiness::Next(Step::LoadOrder));
        assert_eq!(Step::LoadOrder.fix(), View::Page(PageId::LoadOrder));
        let checking = State {
            load_order: Fetch::Loading,
            ..ready()
        };
        assert_eq!(checking.readiness(), Readiness::Checking);
        assert_eq!(State::default().readiness(), Readiness::Checking);
    }

    /// Everything readiness asks of a setup, so a test can break exactly one condition.
    fn sound() -> State {
        State::ready(all_set())
    }

    #[test]
    fn not_ready_without_a_game_folder_and_play_does_not_run() {
        let no_game = State::ready(Config::with("/c", &[(Key::Instance, "/s/instance")]));
        assert_eq!(no_game.readiness(), Readiness::Next(Step::Game));
        assert_eq!(no_game.first_missing(), Some(Step::Game));
        assert_eq!(no_game.block(), Some(Block::NoGame));
        assert!(!no_game.can_play());
    }

    #[test]
    fn not_ready_without_a_storage_folder_and_play_does_not_run() {
        let no_storage = State::ready(Config::with("/c", &[(Key::NewVegas, "/nv")]));
        assert_eq!(no_storage.readiness(), Readiness::Next(Step::Storage));
        assert_eq!(no_storage.first_missing(), Some(Step::Storage));
        assert_eq!(no_storage.block(), Some(Block::NoStorage));
        assert!(!no_storage.can_play());
    }

    #[test]
    fn not_ready_when_the_instance_folder_is_missing_and_play_does_not_run() {
        // The one condition no row marks as a problem, so only readiness can keep Play from starting a game that
        // cannot start. It used to run it anyway.
        let mut no_instance = sound();
        no_instance.instance_exists = Some(false);
        assert_eq!(no_instance.readiness(), Readiness::Next(Step::Instance));
        assert_eq!(no_instance.block(), None);
        assert!(no_instance.attention().is_empty());
        assert!(!no_instance.can_play());
    }

    #[test]
    fn not_ready_when_the_load_order_cannot_be_read_and_play_does_not_run() {
        let mut unread_order = sound();
        unread_order.load_order = Fetch::Failed("the load order could not be read".into());
        assert_eq!(unread_order.readiness(), Readiness::Next(Step::LoadOrder));
        assert_eq!(unread_order.block(), None);
        assert!(!unread_order.can_play());
    }

    #[test]
    fn not_ready_while_the_load_order_has_not_been_read_and_play_does_not_run() {
        // An order that was never asked for, or is still on its way, is not an order that is valid. Play used to
        // start the game on the strength of the paths alone.
        for order in [Fetch::Idle, Fetch::Loading] {
            let mut unread = sound();
            unread.load_order = order;
            assert!(unread.reading());
            assert_eq!(unread.readiness(), Readiness::Checking);
            assert!(!unread.can_play());
        }
    }

    #[test]
    fn not_ready_while_the_doctor_reports_load_order_errors() {
        // The state right after a TTW install that did not sort: masters after their dependants.
        let mut unsorted = sound();
        unsorted.order_errors = Fetch::Ready(21);
        assert_eq!(unsorted.readiness(), Readiness::Next(Step::LoadOrder));
        assert!(!unsorted.can_play());
        unsorted.order_errors = Fetch::Ready(0);
        assert_eq!(unsorted.readiness(), Readiness::Ready);
        unsorted.order_errors = Fetch::Loading;
        assert_eq!(unsorted.readiness(), Readiness::Checking);
    }

    #[test]
    fn only_load_order_errors_of_the_doctor_count() {
        let doc = r#"{"findings":[
            {"code":"loadorder.missing-master","severity":"error","subject":"A.esm","message":"m"},
            {"code":"loadorder.missing-master","severity":"error","subject":"B.esm","message":"m"},
            {"code":"loadorder.note","severity":"warning","subject":"C.esm","message":"m"},
            {"code":"game.exe","severity":"error","subject":"x","message":"m"}],
            "summary":{"errors":3,"warnings":1}}"#;
        assert_eq!(parse_order_errors(doc), Ok(2));
        assert!(parse_order_errors("nope").is_err());
        assert_eq!(doctor_command("/i").shown(), "raul doctor --instance /i");
    }

    #[test]
    fn home_stops_reading_when_the_settings_could_not_be_read() {
        // The paths every other read runs against live in the settings, so without them nothing is on its way
        // any more. Home used to wait forever: "Checking" with no read running and Check again disabled.
        let mut unreadable = sound();
        unreadable.config = Fetch::Failed("the settings file could not be read".into());
        unreadable.load_order = Fetch::Idle;
        assert!(!unreadable.reading());
        assert_eq!(unreadable.readiness(), Readiness::Next(Step::Storage));
        assert_eq!(unreadable.block(), Some(Block::Unreadable));
        assert!(!unreadable.can_play());
    }

    #[test]
    fn home_stops_reading_when_the_settings_hold_no_paths() {
        // A settings answer that read as empty is a read that came back; the other reads were never asked for.
        let mut no_paths = sound();
        no_paths.config = Fetch::Ready(Config::with("/c", &[]));
        no_paths.load_order = Fetch::Idle;
        assert!(!no_paths.reading());
        assert_eq!(no_paths.readiness(), Readiness::Next(Step::Game));
        assert!(!no_paths.can_play());
    }
}
