// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-service
//! What the System page reads and changes about the parts that are not the Toolbox's own update: the engine, its
//! builds, the LOOT sorting rules and the Toolbox's release notes.
//!
//! The engine is a program with a contract that does not exist yet (ADR-0026: the contract is the first step, in
//! nv-rs), and no `raul` command updates the LOOT rules yet. [`Unavailable`] is the answer of this build: every call
//! fails with [`UNAVAILABLE`]. [`FakeParts`] answers from the demo's data, so the screens can be drawn and tested
//! until the real source is wired in. Nothing here runs a command.

use std::sync::Mutex;

/// What a person reads when a part cannot be read or changed in this build: plain words, nothing internal.
pub const UNAVAILABLE: &str = "This build cannot read it yet. Nothing changed.";

/// Which engines an update may offer (ADR-0026, decision 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Channel {
    /// Only the engines the Toolbox has tested.
    #[default]
    Stable,
    /// The newest engine, dev builds included.
    Rolling,
}

/// The engine that runs the game, and the update that is out for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnginePart {
    /// The version that runs.
    pub version: String,
    /// The version an update installs, when one is out.
    pub update_to: Option<String>,
    /// Whether the version an update installs is a dev build (Rolling only).
    pub dev_build: bool,
    /// Whether the engine that runs is the one built from source with this Toolbox, which is a development build:
    /// the row says so and no engine update is offered.
    pub built_from_source: bool,
    /// What the update adds, one line each (`What's new`); empty when no update is out or it says nothing.
    pub notes: Vec<NoteLine>,
}

/// The LOOT sorting rules: when they were last updated, and the new messages the last update brought.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LootRules {
    /// Days since the rules were updated; `None` when they have never been updated (the page says "Never updated").
    pub updated_days_ago: Option<u32>,
    /// New messages from the last update.
    pub new_messages: u32,
}

/// One line of a release's change list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteLine {
    /// A feature (true) or a fix (false).
    pub feature: bool,
    /// The line, as a person reads it.
    pub text: String,
}

/// The change list of one Toolbox release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseNote {
    /// The version, without its leading `v`.
    pub version: String,
    /// The day it came out, as the page writes it ("21 Nov").
    pub date: String,
    /// Whether this release is the one an update installs.
    pub with_update: bool,
    /// Whether this release is the one that runs.
    pub installed: bool,
    /// The lines.
    pub lines: Vec<NoteLine>,
}

/// Everything the System page reads besides the Toolbox's own version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartsReport {
    /// The engine that runs the game.
    pub engine: EnginePart,
    /// The engine builds kept on this computer, newest first; the one in use is named by `engine.version`.
    pub builds: Vec<String>,
    /// The channel the engine updates follow.
    pub channel: Channel,
    /// The LOOT sorting rules.
    pub loot: LootRules,
    /// The Toolbox's release notes, newest first.
    pub notes: Vec<ReleaseNote>,
}

/// The source of the parts. The page calls it on a press; a read is answered at once.
pub trait Parts {
    /// What the page shows: the engine, its builds, the LOOT rules and the release notes.
    ///
    /// # Errors
    /// The plain words of why it cannot be read.
    fn read(&self) -> Result<PartsReport, String>;

    /// Installs the engine version `to` next to the one that runs; it takes effect at the next start of the game.
    ///
    /// # Errors
    /// The plain words of why it did not happen.
    fn update_engine(&self, to: &str) -> Result<(), String>;

    /// Makes the build `version` the one that runs at the next start of the game.
    ///
    /// # Errors
    /// The plain words of why it did not happen.
    fn use_build(&self, version: &str) -> Result<(), String>;

    /// Removes the kept engine build `version`.
    ///
    /// # Errors
    /// The plain words of why it did not happen.
    fn remove_build(&self, version: &str) -> Result<(), String>;

    /// Updates the LOOT sorting rules.
    ///
    /// # Errors
    /// The plain words of why it did not happen.
    fn update_loot(&self) -> Result<(), String>;
}

/// The source of a build that cannot read or change the parts yet: every call says so.
#[derive(Debug, Default, Clone, Copy)]
pub struct Unavailable;

impl Parts for Unavailable {
    fn read(&self) -> Result<PartsReport, String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn update_engine(&self, _to: &str) -> Result<(), String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn use_build(&self, _version: &str) -> Result<(), String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn remove_build(&self, _version: &str) -> Result<(), String> {
        Err(UNAVAILABLE.to_owned())
    }

    fn update_loot(&self) -> Result<(), String> {
        Err(UNAVAILABLE.to_owned())
    }
}

/// A source that answers from a fixed report and records what was asked of it.
#[derive(Debug)]
pub struct FakeParts {
    report: Result<PartsReport, String>,
    calls: Mutex<Vec<String>>,
}

impl FakeParts {
    /// A source that reads `report` (or fails with `report`'s error).
    pub fn new(report: Result<PartsReport, String>) -> FakeParts {
        FakeParts {
            report,
            calls: Mutex::new(Vec::new()),
        }
    }

    /// The calls made so far, as `update-engine 0.25.0` and the like.
    pub fn calls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The demo's data: the engine 0.24.0 with 0.25.0 out, two builds, the rules two days old, and two releases.
    pub fn demo() -> FakeParts {
        FakeParts::new(Ok(demo_report()))
    }
}

/// The demo's report: the state of the System page the demo shows with an update out.
pub fn demo_report() -> PartsReport {
    PartsReport {
        engine: EnginePart {
            version: "0.24.0".into(),
            update_to: Some("0.25.0".into()),
            dev_build: false,
            built_from_source: false,
            notes: Vec::new(),
        },
        builds: vec!["0.24.0".into(), "0.23.0".into()],
        channel: Channel::Stable,
        loot: LootRules {
            updated_days_ago: Some(2),
            new_messages: 0,
        },
        notes: vec![
            ReleaseNote {
                version: "0.6.0".into(),
                date: "21 Nov".into(),
                with_update: true,
                installed: false,
                lines: [
                    "Install a mod from an archive, with its install options",
                    "Undo the last change on the Mods page",
                    "Tells when the LOD is out of date",
                    "Profiles: switch the whole setup at once",
                    "Checks free space before the TTW install",
                ]
                .into_iter()
                .map(|t| NoteLine {
                    feature: true,
                    text: t.into(),
                })
                .collect(),
            },
            ReleaseNote {
                version: "0.5.0".into(),
                date: "19 Nov".into(),
                with_update: false,
                installed: true,
                lines: [
                    "Setup installs the engine without a separate program",
                    "LOD built in the app",
                ]
                .into_iter()
                .map(|t| NoteLine {
                    feature: true,
                    text: t.into(),
                })
                .collect(),
            },
        ],
    }
}

impl Parts for FakeParts {
    fn read(&self) -> Result<PartsReport, String> {
        self.report.clone()
    }

    fn update_engine(&self, to: &str) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(format!("update-engine {to}"));
        Ok(())
    }

    fn use_build(&self, version: &str) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(format!("use-build {version}"));
        Ok(())
    }

    fn remove_build(&self, version: &str) -> Result<(), String> {
        self.calls
            .lock()
            .expect("the calls lock")
            .push(format!("remove-build {version}"));
        Ok(())
    }

    fn update_loot(&self) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push("update-loot".into());
        Ok(())
    }
}
