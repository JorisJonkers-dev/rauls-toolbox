// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-modlist
//! The `raul-modlist/1` data model. Unknown fields are refused, so a typo is an error and not a silent omission.

use nvmod_core::games::{GameValues, values};
use serde::{Deserialize, Serialize};

/// The schema name every list must carry.
pub const SCHEMA: &str = "raul-modlist/1";

/// The game a list is for, as the word of a list. [`Game::values`] is everything else about it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Game {
    /// Fallout: New Vegas, also for a list that names no game.
    #[default]
    Fnv,
    /// Fallout 3.
    Fo3,
}

impl Game {
    /// Both games.
    pub const ALL: [Self; 2] = [Self::Fnv, Self::Fo3];

    /// The word of `game` in a list.
    #[must_use]
    pub const fn of(game: nvmod_core::Game) -> Self {
        match game {
            nvmod_core::Game::NewVegas => Self::Fnv,
            nvmod_core::Game::Fallout3 => Self::Fo3,
        }
    }

    /// What belongs to the game.
    #[must_use]
    pub const fn values(self) -> &'static GameValues {
        values(match self {
            Self::Fnv => nvmod_core::Game::NewVegas,
            Self::Fo3 => nvmod_core::Game::Fallout3,
        })
    }

    /// The word itself, as `requires` has it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Fnv => "fnv",
            Self::Fo3 => "fo3",
        }
    }
}

/// The base game a list builds on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    /// The game alone.
    Vanilla,
    /// Tale of Two Wastelands, which is played in New Vegas.
    Ttw,
}

/// How the Plugins are ordered after the list is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PluginOrder {
    /// loot-rs sorts them; a Mod's `plugins` are the names it brings.
    Loot,
}

/// A heading for a run of Mods, for display and for leaving a run out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// Unique slug.
    pub id: String,
    /// What a person reads.
    pub title: String,
}

/// Where a Mod comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase", deny_unknown_fields)]
pub enum Source {
    /// A file on Nexus Mods.
    Nexus {
        /// Nexus's game domain, for example `newvegas`.
        game: String,
        /// The Nexus mod id.
        #[serde(rename = "mod")]
        mod_id: u64,
        /// The Nexus file id; absent when only the upload time is known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file: Option<u64>,
        /// The archive's name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file_name: Option<String>,
        /// A pattern for the archive's name instead of one exact name: `*` for any text, `?` for one character and
        /// `{version}` for a version number, compared without regard to case and with spaces as underscores
        /// (`Vanilla_UI_Plus_New_Vegas_*.7z`, `Gamma_Mod_{version}.7z`). With a name and a pattern, the name is
        /// tried first. Of several files the pattern fits, the newest version is taken.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file_pattern: Option<String>,
        /// The archive's size in bytes.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<u64>,
        /// The archive's md5, lower case hex.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        md5: Option<String>,
        /// The upload time (Unix seconds), which names the file when the id is not known.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        uploaded: Option<u64>,
    },
    /// A direct download from another host; the hash is required.
    Url {
        /// An `https` address of the file itself.
        url: String,
        /// The file's SHA-256, lower case hex.
        sha256: String,
        /// The archive's name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file_name: Option<String>,
        /// A pattern for the archive's name instead of one exact name: `*` for any text, `?` for one character and
        /// `{version}` for a version number, compared without regard to case and with spaces as underscores
        /// (`Vanilla_UI_Plus_New_Vegas_*.7z`, `Gamma_Mod_{version}.7z`). With a name and a pattern, the name is
        /// tried first. Of several files the pattern fits, the newest version is taken.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file_pattern: Option<String>,
    },
    /// A file the person finds or already has; raul only lists it.
    Manual {
        /// Where to look (a page, not necessarily the file).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        url: Option<String>,
        /// The archive's name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file_name: Option<String>,
        /// A pattern for the archive's name instead of one exact name: `*` for any text, `?` for one character and
        /// `{version}` for a version number, compared without regard to case and with spaces as underscores
        /// (`Vanilla_UI_Plus_New_Vegas_*.7z`, `Gamma_Mod_{version}.7z`). With a name and a pattern, the name is
        /// tried first. Of several files the pattern fits, the newest version is taken.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        file_pattern: Option<String>,
        /// What the person needs to know.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        note: Option<String>,
    },
    /// Built by a Component from the person's own files, for example Tale of Two Wastelands.
    Tool {
        /// The Component.
        tool: String,
        /// What it reads.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        inputs: Vec<String>,
    },
    /// Generated last by a Component, for example the LOD.
    Generated {
        /// The Component.
        tool: String,
    },
    /// One of the add-ons raul carries (`raul addons`).
    Addon {
        /// The add-on's id.
        id: String,
    },
}

impl Source {
    /// The archive's exact name, when the source gives one.
    #[must_use]
    pub fn file_name(&self) -> Option<&str> {
        match self {
            Source::Nexus { file_name, .. }
            | Source::Url { file_name, .. }
            | Source::Manual { file_name, .. } => file_name.as_deref(),
            Source::Tool { .. } | Source::Generated { .. } | Source::Addon { .. } => None,
        }
    }

    /// The pattern for the archive's name, when the source gives one (`file_pattern`).
    #[must_use]
    pub fn file_pattern(&self) -> Option<&str> {
        match self {
            Source::Nexus { file_pattern, .. }
            | Source::Url { file_pattern, .. }
            | Source::Manual { file_pattern, .. } => file_pattern.as_deref(),
            Source::Tool { .. } | Source::Generated { .. } | Source::Addon { .. } => None,
        }
    }
}

/// A pick of an asset group (ADR 0054): in this list, the Mod `mod` wins the files of `group`. It names a group and a Mod
/// of the list, never a file. Within a group the earlier pick is the stronger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListPick {
    /// The asset group's id, such as `roads`.
    pub group: String,
    /// The `id` of a Mod of this list.
    #[serde(rename = "mod")]
    pub mod_id: String,
}

fn yes() -> bool {
    true
}

/// One Mod of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModEntry {
    /// Unique slug.
    pub id: String,
    /// The Mod folder name in the Instance.
    pub name: String,
    /// The [`Group`] it belongs to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// `false` lists the Mod but leaves it switched off; `why_off` then says why.
    #[serde(default = "yes")]
    pub enabled: bool,
    /// Why a disabled Mod is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why_off: Option<String>,
    /// The version a person reads; the file id is what is fetched.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The Plugins the Mod brings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plugins: Vec<String>,
    /// Files inside the Mod to hide, relative to the Mod.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide: Vec<String>,
    /// Where it comes from.
    pub source: Source,
    /// What the person does to get the Mod, in words for them: the page, the file to take, the steps after the
    /// download. This is the only text of a Mod the Toolbox shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub how: Option<String>,
    /// A remark for the list's maintainers (where the Mod came from, open questions). Never shown to a person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The choices of the Mod's FOMOD installer the list recommends (ADR-0034); absent for a Mod with no installer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fomod: Option<crate::fomod::Choices>,
}

/// A whole Mod list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModList {
    /// Always [`SCHEMA`].
    pub schema: String,
    /// Unique slug of the list.
    pub id: String,
    /// What a person reads.
    pub name: String,
    /// One paragraph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The game. A list without one is for New Vegas.
    #[serde(default)]
    pub game: Game,
    /// The base game it builds on.
    pub target: Target,
    /// How Plugins are ordered.
    pub plugins: PluginOrder,
    /// The games a person must own, as `fnv` and `fo3`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// The headings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Group>,
    /// The Mods in priority order, lowest first: a later Mod wins a file conflict.
    #[serde(default)]
    pub mods: Vec<ModEntry>,
    /// The picks of asset groups (ADR 0054), strongest first within a group. A reader older than this field refuses
    /// the list, because unknown fields are refused.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<ListPick>,
}
