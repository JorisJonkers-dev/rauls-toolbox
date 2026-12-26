// SPDX-License-Identifier: GPL-3.0-only

//! The launch plan: everything an engine needs to start.
//!
//! A launcher writes the plan; the engine reads it. Paths are absolute and written as UTF-8
//! text, as the launcher's operating system spells them. The plan holds lists and paths only:
//! no file contents and no text from game files.
//!
//! # Order
//!
//! Every list is in priority order, lowest first. A later entry wins over an earlier one.
//!
//! # Digest
//!
//! [`LaunchPlan::digest`] covers every other field. It lets the engine notice a plan that was
//! changed after it was written. It does not cover the files the plan points to.
//!
//! It is of one computer: the folders, the ownership record and every setting are in it. So it
//! never says whether two players play the same. A session compares what is played, which is the
//! game and the plugins in their order with the digest of each file.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::describe::SettingValue;
use crate::digest::Digest;
use crate::document::{ReadError, read};
use crate::game::{Game, Played};
use crate::protocol::SCHEMA_VERSION;

/// One pick of an asset group (ADR 0054): in this plan, the mod folder `mod` wins the files of `group`. Picks are
/// listed strongest first within a group. A plan holds the choice, never a file of a mod.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct AssetPick {
    /// The asset group's id, such as `roads`.
    pub group: String,
    /// The folder of the mod that wins it, as it appears in `data_folders`.
    #[serde(rename = "mod")]
    pub mod_folder: String,
}

/// The games of a plan that does not say them. Such a plan is from before a plan could say it, when there
/// was only New Vegas.
fn not_said() -> Vec<Game> {
    vec![Game::NewVegas]
}

/// Whether a plan leaves its games out.
fn is_not_said(games: &Vec<Game>) -> bool {
    *games == not_said()
}

/// Everything an engine needs to start the game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LaunchPlan {
    /// The schema version of this document.
    pub schema_version: u32,
    /// Folders of loose files, lowest priority first: the game's own data folder, then each
    /// mod folder.
    pub data_folders: Vec<String>,
    /// Archive files, lowest priority first.
    pub archives: Vec<String>,
    /// Plugin file names in load order. Every plugin listed is active.
    pub plugins: Vec<String>,
    /// INI files, lowest priority first.
    pub inis: Vec<String>,
    /// The folder saves are read from and written to.
    pub saves_folder: String,
    /// The folder that receives every file the game or a mod writes at run time.
    pub overwrite_folder: String,
    /// Setting values the player changed, by setting key. Settings not named keep the
    /// engine's default.
    pub setting_overrides: BTreeMap<String, SettingValue>,
    /// The text encoding of the game's data files, as a label such as `windows-1252`.
    pub text_encoding: String,
    /// The path of the ownership record.
    pub ownership_record: String,
    /// The picks of asset groups, in order. Absent from a plan that has none, and then the digest is what it was
    /// before picks existed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asset_picks: Vec<AssetPick>,
    /// The games that are played: `["new-vegas"]`, `["fallout3"]`, or `["new-vegas", "fallout3"]` for both in one,
    /// where the plugins of Fallout 3 were converted for New Vegas. A plan for New Vegas leaves it out, and then the
    /// digest is what it was before a plan could say it.
    #[serde(default = "not_said", skip_serializing_if = "is_not_said")]
    pub games: Vec<Game>,
    /// The digest of every field above, as [`LaunchPlan::compute_digest`] writes it.
    pub digest: String,
}

/// Something wrong with a plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanProblem {
    /// The plan lists no data folder, so there is no game to load.
    NoDataFolder,
    /// A path is empty.
    EmptyPath(&'static str),
    /// Nothing can be played with these games in this order.
    Games(Vec<Game>),
    /// A plugin is listed twice. Plugin names compare without regard to case.
    DuplicatePlugin(String),
    /// The digest in the plan is not the digest of its fields.
    DigestMismatch {
        /// The digest the plan carries.
        found: String,
        /// The digest of the plan's fields.
        computed: String,
    },
}

impl fmt::Display for PlanProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoDataFolder => f.write_str("the launch plan lists no data folder"),
            Self::EmptyPath(name) => write!(f, "`{name}` in the launch plan is empty"),
            Self::Games(games) => {
                let words: Vec<_> = games.iter().map(|game| game.own().word).collect();
                write!(
                    f,
                    "the launch plan is for the games [{}], and there is no such game",
                    words.join(", ")
                )
            }
            Self::DuplicatePlugin(name) => write!(f, "{name} is in the launch plan twice"),
            Self::DigestMismatch { .. } => {
                f.write_str("the launch plan was changed after it was written")
            }
        }
    }
}

impl LaunchPlan {
    /// The digest of every field except `digest` itself.
    #[must_use]
    pub fn compute_digest(&self) -> String {
        let mut digest = Digest::new();
        digest.write(&self.schema_version.to_le_bytes());
        for list in [
            &self.data_folders,
            &self.archives,
            &self.plugins,
            &self.inis,
        ] {
            digest.write_list(list.iter().map(String::as_str));
        }
        digest.write_field(&self.saves_folder);
        digest.write_field(&self.overwrite_folder);
        digest.write(&(self.setting_overrides.len() as u64).to_le_bytes());
        for (key, value) in &self.setting_overrides {
            digest.write_field(key);
            match value {
                SettingValue::Bool(flag) => digest.write(&[0, u8::from(*flag)]),
                SettingValue::Integer(number) => {
                    digest.write(&[1]);
                    digest.write(&number.to_le_bytes());
                }
                SettingValue::Text(text) => {
                    digest.write(&[2]);
                    digest.write_field(text);
                }
            }
        }
        digest.write_field(&self.text_encoding);
        digest.write_field(&self.ownership_record);
        // Only a plan with picks writes them, so that the digest of a plan without picks is the one it always was.
        if !self.asset_picks.is_empty() {
            digest.write(&(self.asset_picks.len() as u64).to_le_bytes());
            for pick in &self.asset_picks {
                digest.write_field(&pick.group);
                digest.write_field(&pick.mod_folder);
            }
        }
        // The same for the games. An engine from before then finds another digest and does not start, because it would
        // read every plugin as one of New Vegas.
        if !is_not_said(&self.games) {
            digest.write_field("games");
            digest.write_list(self.games.iter().map(|game| game.own().word));
        }
        digest.text()
    }

    /// Sets `digest` to the digest of the other fields. Call it last, after every change.
    #[must_use]
    pub fn sealed(mut self) -> Self {
        self.digest = self.compute_digest();
        self
    }

    /// What is played, with everything that depends on it. Nothing when [`Self::games`] are no game that there is,
    /// which [`Self::problems`] tells.
    #[must_use]
    pub fn played(&self) -> Option<&'static Played> {
        Played::of(&self.games)
    }

    /// Problems of the plan on its own, without looking at the disk.
    #[must_use]
    pub fn problems(&self) -> Vec<PlanProblem> {
        let mut problems = Vec::new();
        if self.data_folders.is_empty() {
            problems.push(PlanProblem::NoDataFolder);
        }
        let lists = [
            ("data_folders", &self.data_folders),
            ("archives", &self.archives),
            ("plugins", &self.plugins),
            ("inis", &self.inis),
        ];
        for (name, list) in lists {
            if list.iter().any(String::is_empty) {
                problems.push(PlanProblem::EmptyPath(name));
            }
        }
        let single = [
            ("saves_folder", &self.saves_folder),
            ("overwrite_folder", &self.overwrite_folder),
            ("ownership_record", &self.ownership_record),
        ];
        for (name, path) in single {
            if path.is_empty() {
                problems.push(PlanProblem::EmptyPath(name));
            }
        }
        if self.played().is_none() {
            problems.push(PlanProblem::Games(self.games.clone()));
        }
        let mut seen = BTreeSet::new();
        for plugin in &self.plugins {
            if !seen.insert(plugin.to_lowercase()) {
                problems.push(PlanProblem::DuplicatePlugin(plugin.clone()));
            }
        }
        let computed = self.compute_digest();
        if computed != self.digest {
            problems.push(PlanProblem::DigestMismatch {
                found: self.digest.clone(),
                computed,
            });
        }
        problems
    }

    /// Reads a plan from JSON text. It does not check the plan: call [`Self::problems`].
    ///
    /// # Errors
    ///
    /// Returns [`ReadError`] when the version is not accepted or the document is malformed.
    pub fn from_json(json: &str) -> Result<Self, ReadError> {
        read(json)
    }

    /// The plan as JSON text.
    ///
    /// # Panics
    ///
    /// Never: the document is made of strings, integers and booleans.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("a plan always serialises")
    }
}

impl Default for LaunchPlan {
    /// An empty plan with this crate's schema version. It is not valid until it has a data
    /// folder and its paths, and is sealed.
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            data_folders: Vec::new(),
            archives: Vec::new(),
            plugins: Vec::new(),
            inis: Vec::new(),
            saves_folder: String::new(),
            overwrite_folder: String::new(),
            setting_overrides: BTreeMap::new(),
            text_encoding: "windows-1252".to_owned(),
            ownership_record: String::new(),
            asset_picks: Vec::new(),
            games: not_said(),
            digest: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> LaunchPlan {
        LaunchPlan {
            data_folders: vec![
                "/made/up/game/Data".to_owned(),
                "/made/up/mods/a".to_owned(),
            ],
            archives: vec!["/made/up/game/Data/Base.bsa".to_owned()],
            plugins: vec!["Base.esm".to_owned(), "Extra.esp".to_owned()],
            inis: vec!["/made/up/profile/game.ini".to_owned()],
            saves_folder: "/made/up/profile/saves".to_owned(),
            overwrite_folder: "/made/up/profile/overwrite".to_owned(),
            setting_overrides: BTreeMap::from([(
                "render.fov".to_owned(),
                SettingValue::Integer(90),
            )]),
            ownership_record: "/made/up/ownership.json".to_owned(),
            ..LaunchPlan::default()
        }
        .sealed()
    }

    #[test]
    fn a_sealed_plan_has_no_problems_and_round_trips() {
        let plan = plan();
        assert_eq!(plan.problems(), Vec::new());
        assert_eq!(LaunchPlan::from_json(&plan.to_json()), Ok(plan));
    }

    #[test]
    fn the_digest_is_stable() {
        // A fixed value: the digest is part of the contract, so a change here is a change of
        // the schema version.
        assert_eq!(plan().digest, plan().compute_digest());
        assert_eq!(plan().digest.len(), "sha256:".len() + 64);
        assert!(plan().digest.starts_with("sha256:"));
    }

    #[test]
    fn a_problem_has_words_for_a_player() {
        let mut plan = LaunchPlan::default().sealed();
        plan.plugins = vec!["A.esp".to_owned(), "a.esp".to_owned()];
        let words: Vec<_> = plan.problems().iter().map(ToString::to_string).collect();
        assert_eq!(words[0], "the launch plan lists no data folder");
        assert!(words.contains(&"`saves_folder` in the launch plan is empty".to_owned()));
        assert!(words.contains(&"a.esp is in the launch plan twice".to_owned()));
        assert_eq!(
            words.last().unwrap(),
            "the launch plan was changed after it was written"
        );
    }

    #[test]
    fn every_field_changes_the_digest() {
        let base = plan();
        let changes: Vec<fn(&mut LaunchPlan)> = vec![
            |plan| plan.schema_version -= 1,
            |plan| plan.data_folders.reverse(),
            |plan| plan.archives.push("/made/up/b.bsa".to_owned()),
            |plan| plan.plugins.reverse(),
            |plan| plan.inis.clear(),
            |plan| plan.saves_folder.push('x'),
            |plan| plan.overwrite_folder.push('x'),
            |plan| {
                plan.setting_overrides
                    .insert("render.fov".to_owned(), SettingValue::Integer(91));
            },
            |plan| plan.text_encoding = "windows-1251".to_owned(),
            |plan| plan.ownership_record.push('x'),
            |plan| plan.asset_picks.push(pick("roads", "mod-a")),
            |plan| plan.games = vec![Game::Fallout3],
            |plan| plan.games = vec![Game::NewVegas, Game::Fallout3],
            |plan| plan.games = Vec::new(),
        ];
        for (index, change) in changes.into_iter().enumerate() {
            let mut other = base.clone();
            change(&mut other);
            assert_ne!(other.compute_digest(), base.digest, "change {index}");
            assert!(
                other
                    .problems()
                    .iter()
                    .any(|problem| matches!(problem, PlanProblem::DigestMismatch { .. })),
                "change {index}"
            );
        }
    }

    fn pick(group: &str, mod_folder: &str) -> AssetPick {
        AssetPick {
            group: group.to_owned(),
            mod_folder: mod_folder.to_owned(),
        }
    }

    fn with_picks(list: &[(&str, &str)]) -> LaunchPlan {
        LaunchPlan {
            asset_picks: list.iter().map(|(g, m)| pick(g, m)).collect(),
            ..plan()
        }
        .sealed()
    }

    #[test]
    fn a_changed_pick_changes_the_digest_and_a_plan_without_picks_keeps_the_digest_it_had() {
        let base = with_picks(&[("roads", "mod-a")]);
        assert_ne!(base.digest, plan().digest, "a pick is part of the digest");
        for other in [
            with_picks(&[("roads", "mod-b")]),
            with_picks(&[("rocks", "mod-a")]),
            with_picks(&[("roads", "mod-a"), ("rocks", "mod-a")]),
            with_picks(&[]),
        ] {
            assert_ne!(other.digest, base.digest);
        }
        // the order of picks of one group is part of the choice
        assert_ne!(
            with_picks(&[("roads", "a"), ("roads", "b")]).digest,
            with_picks(&[("roads", "b"), ("roads", "a")]).digest
        );
        // the group and the mod are separate fields
        assert_ne!(
            with_picks(&[("ab", "c")]).digest,
            with_picks(&[("a", "bc")]).digest
        );
        // no picks: the digest does not depend on the new field at all
        assert_eq!(with_picks(&[]).digest, plan().digest);
        assert_eq!(
            plan().digest,
            "sha256:706bc2580894f34f9c945e8d09a0098a8732bddc7f56d90c4a5b7684f6372321"
        );
    }

    #[test]
    fn picks_round_trip_and_a_plan_without_them_does_not_write_the_key() {
        let with = with_picks(&[("roads", "mod-a"), ("roads", "mod-b")]);
        assert_eq!(LaunchPlan::from_json(&with.to_json()), Ok(with.clone()));
        assert!(
            with.to_json().contains(r#""mod": "mod-a""#),
            "{}",
            with.to_json()
        );
        assert!(!plan().to_json().contains("asset_picks"));
        // a plan written before picks existed reads as a plan with none, and its digest still holds
        let old = plan().to_json();
        let read = LaunchPlan::from_json(&old).unwrap();
        assert_eq!(read.asset_picks, Vec::new());
        assert_eq!(read.problems(), Vec::new());
    }

    fn with_games(games: &[Game]) -> LaunchPlan {
        LaunchPlan {
            games: games.to_vec(),
            ..plan()
        }
        .sealed()
    }

    #[test]
    fn a_plan_that_does_not_say_its_games_is_new_vegas_with_the_digest_it_had() {
        // What a launcher wrote before a plan could say its games, with the digest it wrote.
        let old = r#"{
            "schema_version": 2,
            "data_folders": ["/made/up/game/Data", "/made/up/mods/a"],
            "archives": ["/made/up/game/Data/Base.bsa"],
            "plugins": ["Base.esm", "Extra.esp"],
            "inis": ["/made/up/profile/game.ini"],
            "saves_folder": "/made/up/profile/saves",
            "overwrite_folder": "/made/up/profile/overwrite",
            "setting_overrides": {"render.fov": 90},
            "text_encoding": "windows-1252",
            "ownership_record": "/made/up/ownership.json",
            "digest": "sha256:706bc2580894f34f9c945e8d09a0098a8732bddc7f56d90c4a5b7684f6372321"
        }"#;
        let read = LaunchPlan::from_json(old).unwrap();
        assert_eq!(read.problems(), []);
        assert_eq!(read.games, [Game::NewVegas]);
        assert_eq!(read.played().unwrap().name, "Fallout: New Vegas");
        assert_eq!(read, plan());
        // A plan of today for New Vegas is the same document.
        let said = with_games(&[Game::NewVegas]);
        assert_eq!(said.digest, read.digest);
        assert!(!said.to_json().contains("games"));
        // And one that writes the word all the same is that plan too.
        let written = old.replacen('{', r#"{"games": ["new-vegas"],"#, 1);
        assert_eq!(LaunchPlan::from_json(&written).unwrap(), read);
    }

    #[test]
    fn the_games_round_trip_and_each_has_its_own_digest() {
        let fallout3 = with_games(&[Game::Fallout3]);
        let both = with_games(&[Game::NewVegas, Game::Fallout3]);
        for plan in [&fallout3, &both] {
            assert_eq!(plan.problems(), []);
            assert_eq!(LaunchPlan::from_json(&plan.to_json()).as_ref(), Ok(plan));
        }
        assert_ne!(fallout3.digest, both.digest);
        assert_eq!(fallout3.played().unwrap().name, "Fallout 3");
        assert_eq!(both.played().unwrap().name, "Tale of Two Wastelands");
        // The words cannot be taken for picks.
        let picked = LaunchPlan {
            asset_picks: vec![pick("new-vegas", "fallout3")],
            ..plan()
        };
        assert_ne!(picked.compute_digest(), both.digest);
    }

    #[test]
    fn games_that_nobody_can_play_are_a_problem() {
        for games in [&[][..], &[Game::Fallout3, Game::NewVegas]] {
            let plan = with_games(games);
            assert_eq!(plan.played(), None);
            assert_eq!(plan.problems(), [PlanProblem::Games(games.to_vec())]);
        }
        let told = PlanProblem::Games(vec![Game::Fallout3, Game::NewVegas]).to_string();
        assert_eq!(
            told,
            "the launch plan is for the games [fallout3, new-vegas], and there is no such game"
        );
        let unknown = plan().to_json().replacen('{', r#"{"games": ["chess"],"#, 1);
        assert!(matches!(
            LaunchPlan::from_json(&unknown),
            Err(ReadError::Shape(_))
        ));
    }

    #[test]
    fn moving_an_entry_between_lists_changes_the_digest() {
        let mut left = plan();
        left.archives = vec!["x".to_owned()];
        left.plugins = Vec::new();
        let mut right = plan();
        right.archives = Vec::new();
        right.plugins = vec!["x".to_owned()];
        assert_ne!(left.compute_digest(), right.compute_digest());
    }

    #[test]
    fn an_empty_plan_and_a_duplicate_plugin_are_reported() {
        let problems = LaunchPlan::default().sealed().problems();
        assert_eq!(
            problems,
            vec![
                PlanProblem::NoDataFolder,
                PlanProblem::EmptyPath("saves_folder"),
                PlanProblem::EmptyPath("overwrite_folder"),
                PlanProblem::EmptyPath("ownership_record"),
            ]
        );
        let mut plan = plan();
        plan.plugins.push("BASE.ESM".to_owned());
        assert_eq!(
            plan.sealed().problems(),
            vec![PlanProblem::DuplicatePlugin("BASE.ESM".to_owned())]
        );
    }

    #[test]
    fn a_plan_of_a_newer_version_is_refused() {
        let mut plan = plan();
        plan.schema_version = SCHEMA_VERSION + 1;
        assert!(matches!(
            LaunchPlan::from_json(&plan.to_json()),
            Err(ReadError::Version(_))
        ));
    }
}
