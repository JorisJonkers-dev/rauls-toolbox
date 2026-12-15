// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! The registry that ties every GUI action to the `raul` command that does the same.
//!
//! The rule of the design (ADR-0003) is that the GUI cannot do anything the command line cannot.
//! [`Action`] lists the commands the GUI drives; [`coverage`] answers for every screen either with the action
//! behind it or with an explicit [`Coverage::Planned`] gap. Both matches are exhaustive, so a new screen or a new
//! action does not compile until it is placed, and the parity test in `tests/parity.rs` checks the table against
//! the real command line (`raul nvmod-help`) and against the palette.

use raul_ui_model::Screen;

/// A command of the real command line that the GUI drives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Action {
    /// `raul setup`: the first run, base copy to a modded Instance. The GUI runs the setup job of `raul-core` as a
    /// streaming job in process ([`crate::direct::setup`]); the command line is its equivalent.
    Setup,
    /// `raul import-mo2`: a new Instance from an MO2 profile.
    ImportMo2,
    /// `raul install`: one Mod from an archive, with FOMOD answers.
    InstallMod,
    /// `raul rollback`: undo the last install, sort or mods change. The GUI runs it as a typed job in process
    /// ([`crate::direct`]); the command line stays as its equivalent.
    Rollback,
    /// `raul sort`: the load order.
    Sort,
    /// `raul ttw`: Tale of Two Wastelands.
    Ttw,
    /// `raul doctor`: the checks.
    Doctor,
    /// `raul verify`: confirm an install.
    Verify,
    /// `raul tools`: the pinned tools.
    Tools,
    /// `raul target`: what the Instance runs on.
    Target,
    /// `raul mods`: list, enable, disable and reorder the Mods of a profile.
    Mods,
    /// `raul conflicts`: the file-level conflicts of a profile (read only).
    Conflicts,
    /// `raul tree`: the virtual Data folder (read only).
    Tree,
    /// `raul plugins`: list, enable, disable, move and lock the plugins of a profile.
    Plugins,
    /// `raul config`: the game folders, the TTW package and the storage folder.
    Config,
    /// `raul init`: an Instance skeleton for a base copy of the game.
    Init,
    /// `raul lod`: plan and generate distant land with lodwright.
    Lod,
    /// `raul addons`: raul's add-ons for the mods a profile has; the Mods page reads `addons list` to tag them.
    Addons,
    /// `raul run`: start the game on nv-rs, only through the memory-capped run guard.
    Run,
    /// `raul version`: the Toolbox version.
    Version,
    /// `raul update check`: look for a newer Toolbox release; downloads nothing.
    Update,
    /// `raul detect`: find New Vegas and Fallout 3 copies, or check one folder.
    Detect,
    /// `raul space`: the free space on the storage a folder is on; read only.
    Space,
    /// `raul profile create`: the default profile of an Instance that has none. Setup makes it with its own
    /// steps; this action is the one place a screen asks for it when an Instance made another way has none.
    Profile,
    /// `raul nexus key`: the Nexus Mods API key. The GUI runs it as a typed job in process ([`crate::nexus`]); the key
    /// is read from standard input on the command line and is never an argument.
    Nexus,
    /// `raul scene run`: the location pictures of the places, one start per variant. The GUI runs them as a typed job
    /// in process (`crate::pictures`, with the `scene` feature); the command line is its equivalent.
    Scene,
    /// `raul stability`: the stability test, the sweep over the place lists raul carries (`raul scene sweep` runs the
    /// same one). The GUI runs it as a typed job in process (`crate::stability`, with the `scene` feature); the command line is its equivalent.
    /// Its own command word, because `raul sweep` is the nvmod command that sweeps the Staging tree.
    Stability,
    /// `raul bench game`: the in-engine benchmark. The GUI runs it as a typed job in process (`crate::benchmark`, with the `scene` feature);
    /// the command line is its equivalent.
    Bench,
    /// `raul display`: a Profile's game display settings (the window size and mode, V-sync and the frame rate cap).
    /// The GUI runs it as a typed job in process ([`crate::direct::display`]).
    Display,
    /// `raul game`: the Game settings page's options, in the game's INI files of a Profile (or of every Profile). The GUI
    /// runs it as a typed job in process ([`crate::direct::game`]).
    Game,
    /// `raul stable`: the last stable point of a profile and the way back to it. The GUI runs it as a typed job in
    /// process ([`crate::direct::stable`]).
    Stable,
    /// `raul modlist install`: the Mods of a Mod list whose archive is in the downloads folder go into a Profile; with
    /// `--dry-run` it only says what would. The setup wizard's starting profile uses both.
    Modlist,
    /// `raul report bug -o <file>`: the bug report zip; read only, it writes the file the person picks.
    Report,
    /// `raul versions`: the saved versions of a profile (ADR-0025): list, save, update, revert, discard and delete.
    Versions,
}

impl Action {
    /// Every action.
    pub const ALL: [Action; 34] = [
        Action::Setup,
        Action::ImportMo2,
        Action::InstallMod,
        Action::Rollback,
        Action::Sort,
        Action::Ttw,
        Action::Doctor,
        Action::Verify,
        Action::Tools,
        Action::Target,
        Action::Mods,
        Action::Conflicts,
        Action::Tree,
        Action::Plugins,
        Action::Config,
        Action::Init,
        Action::Lod,
        Action::Addons,
        Action::Run,
        Action::Version,
        Action::Update,
        Action::Detect,
        Action::Space,
        Action::Profile,
        Action::Nexus,
        Action::Scene,
        Action::Stability,
        Action::Bench,
        Action::Display,
        Action::Game,
        Action::Stable,
        Action::Modlist,
        Action::Report,
        Action::Versions,
    ];

    /// The subcommand word of the command line.
    pub fn command(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::ImportMo2 => "import-mo2",
            Self::InstallMod => "install",
            Self::Rollback => "rollback",
            Self::Sort => "sort",
            Self::Ttw => "ttw",
            Self::Doctor => "doctor",
            Self::Verify => "verify",
            Self::Tools => "tools",
            Self::Target => "target",
            Self::Mods => "mods",
            Self::Conflicts => "conflicts",
            Self::Tree => "tree",
            Self::Plugins => "plugins",
            Self::Config => "config",
            Self::Init => "init",
            Self::Lod => "lod",
            Self::Addons => "addons",
            Self::Run => "run",
            Self::Version => "version",
            Self::Update => "update",
            Self::Detect => "detect",
            Self::Space => "space",
            Self::Profile => "profile",
            Self::Nexus => "nexus",
            Self::Scene => "scene",
            Self::Stability => "stability",
            Self::Bench => "bench",
            Self::Display => "display",
            Self::Game => "game",
            Self::Stable => "stable",
            Self::Modlist => "modlist",
            Self::Report => "report",
            Self::Versions => "versions",
        }
    }

    /// Whether a run of it can be stopped from the GUI: the long ones that write. A Mod list is one of them: the
    /// download of its missing files ends at the next file and `raul modlist install` ends between two Mods, leaving
    /// the Mods it finished in place.
    pub fn cancellable(self) -> bool {
        matches!(
            self,
            Self::Setup
                | Self::Ttw
                | Self::InstallMod
                | Self::Lod
                | Self::Scene
                | Self::Stability
                | Self::Bench
                | Self::Modlist
        )
    }

    /// Whether the run of it with the words `args` can be stopped from the GUI: [`Action::cancellable`].
    pub fn cancellable_run(self, _args: &[String]) -> bool {
        self.cancellable()
    }

    /// Whether the command takes `--json`. `init`, `profile`, `target`, `scene` and `stability` print text only.
    /// `bench` is not among them although the window never appends the flag to it (its job runs typed in process):
    /// `raul bench --json` is refused as a usage error, where the parity test's bare `raul bench` would run the
    /// synthetic suite and write its reports.
    pub fn takes_json(self) -> bool {
        !matches!(
            self,
            Self::Init | Self::Profile | Self::Target | Self::Scene | Self::Stability
        )
    }

    /// What the GUI calls it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Setup => "First run",
            Self::ImportMo2 => "Import from MO2",
            Self::InstallMod => "Install a Mod",
            Self::Rollback => "Undo the last change",
            Self::Sort => "Sort the load order",
            Self::Ttw => "Install Tale of Two Wastelands",
            Self::Doctor => "Run the Doctor",
            Self::Verify => "Verify the install",
            Self::Tools => "Pinned tools",
            Self::Target => "Choose the runtime",
            Self::Mods => "Manage the Mods",
            Self::Conflicts => "Show the file conflicts",
            Self::Tree => "Explore the virtual Data folder",
            Self::Plugins => "Manage the plugins",
            Self::Config => "Game folders",
            Self::Init => "Create the Instance",
            Self::Lod => "Distant land",
            Self::Addons => "raul's add-ons",
            Self::Run => "Play",
            Self::Version => "Versions",
            Self::Update => "Check for updates",
            Self::Detect => "Find the games",
            Self::Space => "Check the free space",
            Self::Profile => "Make the default profile",
            Self::Nexus => "Nexus Mods API key",
            Self::Scene => "Take pictures",
            Self::Stability => "Stability test",
            Self::Bench => "Benchmark",
            Self::Display => "Game display settings",
            Self::Game => "Game settings",
            Self::Stable => "Revert to last stable",
            Self::Modlist => "Install a Mod list",
            Self::Report => "Make a bug report",
            Self::Versions => "Versions of the profile",
        }
    }

    /// The command line start, `raul <command>`.
    pub fn invocation(self) -> String {
        format!("raul {}", self.command())
    }
}

/// How a screen is covered by the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coverage {
    /// The command line does what the screen does.
    Cli(Action),
    /// The command line has no equivalent yet; the note says what is missing. A screen listed here must not offer
    /// an action that changes anything.
    Planned(&'static str),
}

/// The command line behind a screen.
pub fn coverage(screen: Screen) -> Coverage {
    match screen {
        Screen::Home => Coverage::Planned("a status command that summarises the Instance"),
        Screen::FirstRun => Coverage::Cli(Action::Setup),
        Screen::ImportMo2 => Coverage::Cli(Action::ImportMo2),
        Screen::Mods => Coverage::Cli(Action::Mods),
        Screen::Install | Screen::Fomod => Coverage::Cli(Action::InstallMod),
        Screen::Plugins => Coverage::Cli(Action::Plugins),
        Screen::SortDiff => Coverage::Cli(Action::Sort),
        Screen::Graph => {
            Coverage::Planned("a command that prints the dependency and conflict graph")
        }
        Screen::Ttw => Coverage::Cli(Action::Ttw),
        Screen::Doctor => Coverage::Cli(Action::Doctor),
        Screen::Verify => Coverage::Cli(Action::Verify),
        Screen::Runtimes => Coverage::Cli(Action::Target),
        Screen::History => Coverage::Cli(Action::Rollback),
        Screen::Jobs => Coverage::Planned("a command that follows the jobs of other processes"),
        Screen::Oracle => Coverage::Planned("the private real-data status, owner builds only"),
    }
}

/// The screens that have no command line equivalent yet, in the order of the inventory.
pub fn planned_screens() -> Vec<Screen> {
    Screen::ALL
        .into_iter()
        .filter(|s| matches!(coverage(*s), Coverage::Planned(_)))
        .collect()
}

/// Whether `help` (the output of `raul nvmod-help`, whose lines name the program `nvmod`) lists the action's
/// command. `raul` runs every nvmod command in process, so either program name counts.
pub fn help_lists(help: &str, action: Action) -> bool {
    help_block(help, &action.invocation()).is_some()
}

/// The `raul` command a command string such as `raul ttw --instance <dir>` starts, if it is one of the
/// registered actions.
pub fn action_of(command_line: &str) -> Option<Action> {
    let mut words = command_line.split_whitespace();
    if words.next()? != "raul" {
        return None;
    }
    let sub = words.next()?;
    Action::ALL.into_iter().find(|a| a.command() == sub)
}

/// One command line a page starts: the action, the words after it, and the flags the page passes. The parity
/// tests check each against the help of the real command line and run it against fixtures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Command {
    /// A stable name, unique in [`COMMANDS`], such as `sort-apply`; pages look a command up by it.
    pub id: &'static str,
    /// The command.
    pub action: Action,
    /// The words after the command word, such as `["get"]` for `raul config get`.
    pub words: &'static [&'static str],
    /// The flags a page may pass; each is in the command's help.
    pub flags: &'static [&'static str],
    /// Whether it writes: only one writing job runs at a time.
    pub writes: bool,
    /// The pull request that adds the command to `raul`, while it is not merged; the parity tests skip it and
    /// fail once the help lists it, so the mark is removed then.
    pub awaits: Option<&'static str>,
}

impl Command {
    /// The command line start, such as `raul config get`.
    pub fn line(&self) -> String {
        let mut line = self.action.invocation();
        for w in self.words {
            line.push(' ');
            line.push_str(w);
        }
        line
    }

    /// The arguments of a job of this command: its words, then `rest` (values and flags).
    pub fn args(&self, rest: impl IntoIterator<Item = String>) -> Vec<String> {
        self.words
            .iter()
            .map(|w| (*w).to_owned())
            .chain(rest)
            .collect()
    }
}

/// The words of a job of `entry` with `--profile <active>` added when the command takes a profile and the words name
/// none. A page works on the profile the window shows (its profile menu), so the command names it: it never falls
/// back to the profile the Instance picks, which may be another one or none.
#[must_use]
pub fn with_active_profile(entry: &Command, mut rest: Vec<String>, active: &str) -> Vec<String> {
    let named = rest.iter().any(|w| w == "--profile");
    if !active.is_empty() && entry.flags.contains(&"--profile") && !named {
        rest.push("--profile".to_owned());
        rest.push(active.to_owned());
    }
    rest
}

/// Every command the pages of the minimum viable Toolbox start (#117).
pub const COMMANDS: &[Command] = &[
    Command {
        id: "verify",
        action: Action::Verify,
        words: &[],
        flags: &["--instance", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "version",
        action: Action::Version,
        words: &[],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "update-check",
        action: Action::Update,
        words: &["check"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "update-status",
        action: Action::Update,
        words: &["status"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "update-download",
        action: Action::Update,
        words: &["download"],
        flags: &["--json", "--tag", "--allow-older"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "update-install",
        action: Action::Update,
        words: &["install"],
        flags: &["--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "update-rollback",
        action: Action::Update,
        words: &["rollback"],
        flags: &["--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "detect",
        action: Action::Detect,
        words: &[],
        flags: &["--folder", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // What a Mod list would put in: nothing is written.
        id: "modlist-preview",
        action: Action::Modlist,
        words: &["install"],
        flags: &["--instance", "--profile", "--dry-run", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The Mod lists raul carries.
        id: "modlist-list",
        action: Action::Modlist,
        words: &["list"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // What a Mod list holds.
        id: "modlist-show",
        action: Action::Modlist,
        words: &["show"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // What the Profile has and lacks of a Mod list.
        id: "modlist-plan",
        action: Action::Modlist,
        words: &["plan"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The plugins of the Mods the Profile has and the masters their headers name.
        id: "modlist-masters",
        action: Action::Modlist,
        words: &["masters"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "modlist-export",
        action: Action::Modlist,
        words: &["export"],
        flags: &[
            "--instance",
            "--profile",
            "--name",
            "--id",
            "--target",
            "-o",
            "--json",
        ],
        writes: false,
        awaits: None,
    },
    Command {
        id: "modlist-nexus-check",
        action: Action::Modlist,
        words: &["nexus"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "modlist-nexus-save",
        action: Action::Modlist,
        words: &["nexus"],
        flags: &["--save", "--all-enabled", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // Takes in the archives a person downloaded by hand: they are copied into the Instance's downloads folder, never
        // into the Instance itself, so it does not hold the writer slot.
        id: "modlist-watch",
        action: Action::Modlist,
        words: &["watch"],
        flags: &["--instance", "--profile", "--once", "--fetch", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "modlist-install",
        action: Action::Modlist,
        words: &["install"],
        flags: &[
            "--instance",
            "--profile",
            "--no-sort",
            "--fomod",
            "--only",
            "--answers",
            "--progress",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        // The FOMOD choices of a list's Mods for the Profile (ADR-0034): the "Installer choices" view reads them, saves
        // the person's own (never into the list), checks them against the archives and installs a Mod again with them.
        id: "modlist-choices",
        action: Action::Modlist,
        words: &["choices"],
        flags: &[
            "--instance",
            "--profile",
            "--downloads",
            "--check",
            "--mod",
            "--json",
        ],
        writes: false,
        awaits: None,
    },
    Command {
        // A change to them: the person's own choices saved or dropped, or the Mod installed again with its choices.
        id: "modlist-choices-change",
        action: Action::Modlist,
        words: &["choices"],
        flags: &[
            "--instance",
            "--profile",
            "--downloads",
            "--mod",
            "--set",
            "--clear",
            "--reinstall",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        // Switches the Mods of a Mod list the Profile has on (or off) as one change, and puts the ones in no group into
        // the list's own groups on the Installed page.
        id: "modlist-enable",
        action: Action::Modlist,
        words: &["enable"],
        flags: &["--off", "--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // Gets the files a Mod list wants and the Profile lacks (Premium downloads them, Free names the pages), then
        // installs the list in order. A writing command: it puts Mods into the Instance.
        id: "modlist-fill",
        action: Action::Modlist,
        words: &["fill"],
        flags: &[
            "--instance",
            "--profile",
            "--downloads",
            "--no-install",
            "--only",
            "--json",
            "--dry-run",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        id: "update-auto",
        action: Action::Update,
        words: &["auto"],
        flags: &["--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "report-bug",
        action: Action::Report,
        words: &["bug"],
        flags: &["-o", "--hide-names", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "space",
        action: Action::Space,
        words: &[],
        flags: &["--folder", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "config-list",
        action: Action::Config,
        words: &["list"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "config-get",
        action: Action::Config,
        words: &["get"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "config-set",
        action: Action::Config,
        words: &["set"],
        flags: &["--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "config-unset",
        action: Action::Config,
        words: &["unset"],
        flags: &["--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "init",
        action: Action::Init,
        words: &[],
        flags: &["--base", "--instance"],
        writes: true,
        awaits: None,
    },
    Command {
        // One Mod from an archive: the archive is the first value, and `--answers` names the FOMOD answers file.
        id: "install",
        action: Action::InstallMod,
        words: &[],
        flags: &[
            "--instance",
            "--profile",
            "--name",
            "--answers",
            "--after",
            "--dry-run",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        id: "mods-list",
        action: Action::Mods,
        words: &["list"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "mods-enable",
        action: Action::Mods,
        words: &["enable"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "mods-disable",
        action: Action::Mods,
        words: &["disable"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "mods-reorder",
        action: Action::Mods,
        words: &["reorder"],
        flags: &[
            "--position",
            "--before",
            "--bottom",
            "--instance",
            "--profile",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        id: "mods-remove",
        action: Action::Mods,
        words: &["remove"],
        flags: &["--instance", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // A group of the Mods page is a separator of `modlist.txt`: one journal entry for each of these.
        id: "mods-separator-add",
        action: Action::Mods,
        words: &["separator", "add"],
        flags: &["--after", "--top", "--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // `--all-profiles`: the label and the folder are shared, so no profile may keep a line whose folder is gone.
        id: "mods-separator-rename",
        action: Action::Mods,
        words: &["separator", "rename"],
        flags: &[
            "--all-profiles",
            "--dry-run",
            "--instance",
            "--profile",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        id: "mods-separator-remove",
        action: Action::Mods,
        words: &["separator", "remove"],
        flags: &[
            "--all-profiles",
            "--dry-run",
            "--instance",
            "--profile",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        // A move changes which files win in one profile, so it never takes `--all-profiles`.
        id: "mods-separator-move",
        action: Action::Mods,
        words: &["separator", "move"],
        flags: &["--before", "--after", "--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "mods-unlisted",
        action: Action::Mods,
        words: &["unlisted"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "mods-adopt",
        action: Action::Mods,
        words: &["adopt"],
        flags: &["--enabled", "--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "plugins-list",
        action: Action::Plugins,
        words: &["list"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "plugins-enable",
        action: Action::Plugins,
        words: &["enable"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "plugins-disable",
        action: Action::Plugins,
        words: &["disable"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "plugins-move",
        action: Action::Plugins,
        words: &["move"],
        flags: &["--instance", "--profile", "--json", "--before", "--after"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "sort-preview",
        action: Action::Sort,
        words: &[],
        flags: &[
            "--instance",
            "--profile",
            "--masterlist",
            "--fetch-masterlist",
            "--json",
        ],
        writes: false,
        awaits: None,
    },
    Command {
        id: "sort-apply",
        action: Action::Sort,
        words: &[],
        flags: &[
            "--instance",
            "--profile",
            "--masterlist",
            "--fetch-masterlist",
            "--apply",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        id: "versions-list",
        action: Action::Versions,
        words: &["list"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "versions-save",
        action: Action::Versions,
        words: &["save"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "versions-update",
        action: Action::Versions,
        words: &["update"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "versions-revert",
        action: Action::Versions,
        words: &["revert"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "versions-discard",
        action: Action::Versions,
        words: &["discard"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "versions-delete",
        action: Action::Versions,
        words: &["delete"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "rollback",
        action: Action::Rollback,
        words: &[],
        flags: &["--instance", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "lod-plan",
        action: Action::Lod,
        words: &["plan"],
        flags: &[
            "--instance",
            "--profile",
            "--world",
            "--allow-in-repo",
            "--json",
        ],
        writes: false,
        awaits: None,
    },
    Command {
        // The size and time lodwright's plan expects (terrain only), shown on the LOD page.
        id: "lod-estimate",
        action: Action::Lod,
        words: &["estimate"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The plugins a run leaves out because a master is missing, shown on the LOD page and on Home.
        id: "lod-masters",
        action: Action::Lod,
        words: &["masters"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "lod-generate",
        action: Action::Lod,
        words: &["generate"],
        flags: &[
            "--instance",
            "--profile",
            "--world",
            "--allow-in-repo",
            "--dry-run",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        // The LOD settings view: the options of a Profile's raul-lod.toml (planned ticket C2).
        id: "lod-settings-show",
        action: Action::Lod,
        words: &["settings", "show"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The LOD settings view: the options of a Profile's raul-lod.toml (planned ticket C2).
        id: "lod-settings-set",
        action: Action::Lod,
        words: &["settings", "set"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // The LOD settings view: the options of a Profile's raul-lod.toml (planned ticket C2).
        id: "lod-settings-unset",
        action: Action::Lod,
        words: &["settings", "unset"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // The LOD settings view: the options of a Profile's raul-lod.toml (planned ticket C2).
        id: "lod-settings-reset",
        action: Action::Lod,
        words: &["settings", "reset"],
        flags: &["--instance", "--profile", "--dry-run", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // The LOD settings view: the options of a Profile's raul-lod.toml (planned ticket C2).
        id: "lod-settings-undo",
        action: Action::Lod,
        words: &["settings", "undo"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        // The Settings page's Game settings card: the Profile's window size, V-sync and frame rate cap.
        id: "display-show",
        action: Action::Display,
        words: &["show"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The Game settings page: the options of the active Profile's game files.
        id: "game-show",
        action: Action::Game,
        words: &["show"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The Game settings page: saves the options into the active Profile, or into every Profile.
        id: "game-set",
        action: Action::Game,
        words: &["set"],
        flags: &["--instance", "--values", "--all-profiles", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "display-set",
        action: Action::Display,
        words: &["set"],
        flags: &[
            "--instance",
            "--profile",
            "--resolution",
            "--window",
            "--vsync",
            "--frame-rate",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        // The untested-setup banner: take the profile back to the setup a stability test passed on.
        id: "stable-revert",
        action: Action::Stable,
        words: &["revert"],
        flags: &["--instance", "--profile", "--json"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "lod-mods",
        action: Action::Lod,
        words: &["mods"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        // The Stability tests page: the Rapid test (`--suite rapid`), or the Extended one: the Mojave sweep, then the Capital
        // Wasteland one with Tale of Two Wastelands.
        id: "stability-sweep",
        action: Action::Stability,
        words: &[],
        flags: &["--instance", "--profile", "--places", "--suite"],
        writes: false,
        awaits: None,
    },
    Command {
        // The Mods page tags raul's add-on Mods (`raul addons list`).
        id: "addons-list",
        action: Action::Addons,
        words: &["list"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "run",
        action: Action::Run,
        // nvmod's `run <title|path|game|nv-rs>`: the target is the first value a page passes; Play passes `nv-rs`.
        words: &[],
        flags: &["--instance", "--dry-run", "--json"],
        // It stages the Profile before the launch and holds the Instance while it does; without --wait it returns
        // once the game has started.
        writes: true,
        awaits: None,
    },
    Command {
        id: "run-stop",
        action: Action::Run,
        // `run --stop`: asks the running game to stop; it creates a file in the run folder and holds no lock.
        words: &["--stop"],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "ttw",
        action: Action::Ttw,
        words: &[],
        flags: &[
            "--instance",
            "--profile",
            "--fallout3",
            "--newvegas",
            "--package",
            "--dry-run",
            "--resume",
            "--json",
        ],
        writes: true,
        awaits: None,
    },
    Command {
        // The pinned tools and the masterlist they name.
        id: "tools-list",
        action: Action::Tools,
        words: &["list"],
        flags: &["--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "profile-create",
        action: Action::Profile,
        words: &["create"],
        flags: &["--name", "--instance"],
        writes: true,
        awaits: None,
    },
    Command {
        id: "doctor",
        action: Action::Doctor,
        words: &[],
        flags: &["--instance", "--profile", "--json"],
        writes: false,
        awaits: None,
    },
    Command {
        id: "target-nv-rs",
        action: Action::Target,
        words: &["nv-rs"],
        flags: &["--instance"],
        writes: true,
        awaits: None,
    },
];

/// The help block of `line` (such as `raul config get`) in `help`: each usage line of it and the lines that continue
/// it, up to the next usage line. A line naming the program `nvmod` counts for `raul`, which runs nvmod's commands.
/// `None` when the help does not list it.
pub fn help_block(help: &str, line: &str) -> Option<String> {
    let rest = line.strip_prefix("raul ")?;
    // A usage line may name two forms (`raul --version | raul version [--json]`); either counts.
    let starts = |l: &str| {
        l.trim_start().split(" | ").any(|form| {
            ["raul ", "nvmod "].iter().any(|p| {
                form.strip_prefix(p).is_some_and(|r| {
                    r == rest
                        || r.starts_with(&format!("{rest} "))
                        || r.starts_with(&format!("{rest}|"))
                        || alternatives_match(r, rest)
                })
            })
        })
    };
    let lines: Vec<&str> = help.lines().collect();
    let mut blocks = Vec::new();
    for (at, first) in lines.iter().enumerate().filter(|(_, l)| starts(l)) {
        let mut block = (*first).to_owned();
        for l in &lines[at + 1..] {
            let t = l.trim_start();
            if t.starts_with("raul ") || t.starts_with("nvmod ") || t.is_empty() {
                break;
            }
            block.push('\n');
            block.push_str(l);
        }
        blocks.push(block);
    }
    (!blocks.is_empty()).then(|| blocks.join("\n"))
}

/// Whether a usage line such as `config list|get <key>|set <key> <path>` names the command `config get`.
fn alternatives_match(usage: &str, command: &str) -> bool {
    let mut words = command.split(' ');
    let (Some(first), Some(sub), None) = (words.next(), words.next(), words.next()) else {
        return false;
    };
    let Some(alts) = usage.strip_prefix(&format!("{first} ")) else {
        return false;
    };
    // A placeholder such as `<title|path|game|nv-rs>` lists the values a positional takes.
    alts.split_whitespace().next().is_some_and(|w| {
        w.trim_matches(['<', '>', '[', ']'])
            .split('|')
            .any(|a| a == sub)
    }) || alts
        .split('|')
        .any(|a| a.split_whitespace().next() == Some(sub))
}

/// The command `id` names in [`COMMANDS`].
pub fn command(id: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.id == id)
}

#[cfg(test)]
mod active_profile_tests {
    use super::*;

    fn entry(id: &str) -> &'static Command {
        command(id).expect("a registry command")
    }

    #[test]
    fn a_profile_scoped_job_names_the_profile_the_window_shows() {
        let words = with_active_profile(
            entry("ttw"),
            vec!["--instance".into(), "/i".into()],
            "My profile",
        );
        assert_eq!(words, ["--instance", "/i", "--profile", "My profile"]);
    }

    #[test]
    fn a_page_that_names_its_profile_keeps_it() {
        let rest = vec!["--profile".into(), "Other".into()];
        assert_eq!(
            with_active_profile(entry("mods-list"), rest.clone(), "My profile"),
            rest
        );
    }

    #[test]
    fn every_profile_page_job_names_the_active_profile() {
        // The Installed, Load order, LOD, Home checks, TTW and Sort pages (their commands are the registry's).
        for id in [
            "mods-list",
            "plugins-list",
            "lod-plan",
            "lod-mods",
            "display-show",
            "doctor",
            "ttw",
            "sort-preview",
        ] {
            let words = with_active_profile(entry(id), Vec::new(), "My profile");
            assert!(
                words
                    .windows(2)
                    .any(|w| w[0] == "--profile" && w[1] == "My profile"),
                "{id}: {words:?}"
            );
        }
    }

    #[test]
    fn a_command_without_a_profile_flag_gets_none_and_no_profile_is_no_change() {
        let rest = vec!["--instance".into(), "/i".into()];
        assert_eq!(
            with_active_profile(entry("config-get"), rest.clone(), "My profile"),
            rest
        );
        assert_eq!(
            with_active_profile(entry("mods-list"), rest.clone(), ""),
            rest
        );
    }
}
