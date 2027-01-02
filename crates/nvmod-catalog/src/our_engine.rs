// SPDX-License-Identifier: GPL-3.0-only
//! How the known Mods stand with `nvengine`, the engine of this project: the table `nvengine-mods.toml`, and the
//! column `[plugin.nvengine]` of the catalogue of plugins. Both are data with a reason, a public page and the rows of
//! the feature catalogue (`catalogue/nvengine/`) that a verdict hangs on.
//!
//! A verdict never says more than the feature catalogue does. The loader refuses "works" without a proof and "built
//! in" without a row, and a test of this crate reads the rows themselves.

use crate::{CatalogError, fail};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// The table shipped with the program.
pub const ENGINE_MODS: &str = include_str!("../nvengine-mods.toml");

/// What the player has to do to have what only the original game gives.
pub const PLAY_THE_ORIGINAL: &str = "to have what only the original game gives, play this Profile with it: `raul play --engine original`";

/// How a Mod stands with the engine of this project, in the order in which a player wants to read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// What it does is there only with the original game.
    OnlyOriginal,
    /// Nobody can say it.
    NotKnown,
    /// A part of it does what it does in the original game.
    WorksInPart,
    /// It does all that it does in the original game.
    Works,
    /// The engine does the same by itself.
    BuiltIn,
    /// It helps the original program with something that this engine does not need help with.
    NotNeeded,
}

impl Verdict {
    /// Every verdict, in report order.
    pub const ALL: [Verdict; 6] = [
        Verdict::OnlyOriginal,
        Verdict::NotKnown,
        Verdict::WorksInPart,
        Verdict::Works,
        Verdict::BuiltIn,
        Verdict::NotNeeded,
    ];

    /// The words that a person reads.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Verdict::OnlyOriginal => "only with the original game",
            Verdict::NotKnown => "not known",
            Verdict::WorksInPart => "works in part",
            Verdict::Works => "works",
            Verdict::BuiltIn => "built in",
            Verdict::NotNeeded => "not needed",
        }
    }
}

/// How sure the claim about a Mod is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tag {
    /// The page was read, and it says what the Mod does.
    Documented,
    /// The page was not read, or it does not say how the Mod does it.
    Hypothesis,
}

/// The verdict on one Mod, with all that stands behind it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    /// The verdict.
    pub verdict: Verdict,
    /// Why, in one or two short sentences for the player, which go on after the name of the Mod.
    pub reason: String,
    /// What the player has to do, when it is not what the verdict says already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub todo: Option<String>,
    /// The settings of the engine that do the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settings: Vec<String>,
    /// The rows of `catalogue/nvengine/` that the verdict hangs on, as `capability.set.item`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<String>,
    /// The test in this repository that shows it, as a path from its root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<String>,
    /// The public page that says what the mod does. Only "not known" goes without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// How sure the claim is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<Tag>,
}

impl Stand {
    /// Whether the verdict is what the engine should do, and nobody has seen it with the Mod itself.
    #[must_use]
    pub fn is_expected(&self) -> bool {
        matches!(self.verdict, Verdict::Works | Verdict::WorksInPart) && self.proof.is_none()
    }

    /// Whether the engine is to do by itself what the Mod does only for the original game.
    #[must_use]
    pub fn is_planned(&self) -> bool {
        self.verdict == Verdict::OnlyOriginal && !self.rows.is_empty()
    }

    /// The whole sentence for the player, which goes on after the name of the Mod.
    #[must_use]
    pub fn says(&self) -> String {
        let mut text = self.reason.clone();
        if self.is_planned() {
            text += ". It is planned for this engine and not finished";
        }
        if self.is_expected() {
            text += ". This is expected: nobody has tried it with this engine yet";
        }
        if !self.settings.is_empty() {
            let named: Vec<String> = self.settings.iter().map(|one| format!("`{one}`")).collect();
            text += ". Where to set it in the engine: ";
            text += &named.join(" and ");
        }
        text
    }

    /// What the player has to do, if anything.
    #[must_use]
    pub fn to_do(&self) -> Option<&str> {
        let only_original = self.verdict == Verdict::OnlyOriginal;
        self.todo
            .as_deref()
            .or_else(|| only_original.then_some(PLAY_THE_ORIGINAL))
    }

    /// The checks that one verdict passes on its own. `what` names it in the error.
    pub(crate) fn check(&self, what: &str) -> Result<(), CatalogError> {
        let sentence = |text: &str| !text.trim().is_empty() && !text.ends_with('.');
        if !sentence(&self.reason) || self.todo.as_deref().is_some_and(|todo| !sentence(todo)) {
            return fail(format!(
                "{what}: a reason and what to do are texts without a full stop at the end"
            ));
        }
        if self.verdict == Verdict::Works && self.proof.is_none() {
            return fail(format!(
                "{what}: `works` needs a proof, the test that shows it"
            ));
        }
        if self.verdict == Verdict::BuiltIn && self.rows.is_empty() {
            return fail(format!(
                "{what}: `built-in` needs the rows of the catalogue that are done"
            ));
        }
        for row in &self.rows {
            if row.split('.').count() != 3 || row.split('.').any(str::is_empty) {
                return fail(format!(
                    "{what}: `{row}` is no row like rendering.sky.stars"
                ));
            }
        }
        let known = self.verdict != Verdict::NotKnown;
        if known && (self.source.is_none() || self.tag.is_none()) {
            return fail(format!("{what}: a verdict needs its source and its tag"));
        }
        let page =
            |address: &str| address.starts_with("https://") || address.starts_with("http://");
        if self.source.as_deref().is_some_and(|source| !page(source)) {
            return fail(format!("{what}: the source is no public page"));
        }
        Ok(())
    }
}

/// What a file says about a Mod that no row knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sign {
    /// The library of the script extender beside the program of the game.
    Extender,
    /// A plugin of the script extender that the catalogue does not know.
    ExtenderPlugin,
    /// A library in front of the graphics driver.
    DriverLibrary,
    /// Shader files.
    ShaderFiles,
    /// Files of the menus.
    MenuFiles,
}

impl Sign {
    /// Every sign.
    pub const ALL: [Sign; 5] = [
        Sign::Extender,
        Sign::ExtenderPlugin,
        Sign::DriverLibrary,
        Sign::ShaderFiles,
        Sign::MenuFiles,
    ];
}

/// Which files are a sign. Names and folders are in lower case.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Files {
    /// Names of files, in any folder.
    #[serde(default)]
    pub names: Vec<String>,
    /// A folder of the data folder: every file below it counts that has one of `endings`.
    #[serde(default)]
    pub folder: Option<String>,
    /// The endings of the files in `folder`, without the dot.
    #[serde(default)]
    pub endings: Vec<String>,
}

impl Files {
    /// Whether the file at `path` is one of them. `path` has `/` between its parts, in any case.
    #[must_use]
    pub fn have(&self, path: &str) -> bool {
        let path = path.to_ascii_lowercase();
        let name = path.rsplit('/').next().unwrap_or(&path);
        if self.names.iter().any(|one| one == name) {
            return true;
        }
        let below = |folder: &String| {
            path.strip_prefix(folder.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
        };
        let ending = name.rsplit_once('.').map_or("", |(_, ending)| ending);
        self.folder.as_ref().is_some_and(below) && self.endings.iter().any(|one| one == ending)
    }
}

/// A way in which Mods work, with the verdict on all that work in it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    /// Stable identifier.
    pub id: String,
    /// The sign by which a Mod without a row of its own is known to work in this way.
    #[serde(default)]
    pub sign: Option<Sign>,
    /// The files that are the sign.
    #[serde(default)]
    pub files: Files,
    /// The verdict.
    pub nvengine: Stand,
}

/// A row of the file: a Mod with a verdict of its own, or with the one of its way.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    name: String,
    #[serde(default)]
    also: Vec<String>,
    #[serde(default)]
    nexus: BTreeMap<String, u64>,
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    changes_the_program: bool,
    #[serde(default)]
    way: Option<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    tag: Option<Tag>,
    #[serde(default)]
    nvengine: Option<Stand>,
}

/// A Mod or a tool that is known by its number, its name or its files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineMod {
    /// Stable identifier.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Other names that the folder of the Mod may have.
    pub also: Vec<String>,
    /// Its number on Nexus Mods, by the name of the game in an address there.
    pub nexus: BTreeMap<String, u64>,
    /// Files, in lower case, that only it has.
    pub files: Vec<String>,
    /// Whether it is a changed program of the game, which can use more memory.
    pub changes_the_program: bool,
    /// The verdict.
    pub stand: Stand,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Table {
    schema: u32,
    #[serde(default)]
    way: Vec<Way>,
    #[serde(default, rename = "mod")]
    mods: Vec<Row>,
}

/// The loaded, checked table.
#[derive(Debug, Clone)]
pub struct EngineMods {
    /// The ways, in file order.
    pub ways: Vec<Way>,
    /// The Mods, in file order.
    pub mods: Vec<EngineMod>,
}

/// `name` without all that people write in different ways: only its letters and digits, in lower case.
fn plain(name: &str) -> String {
    name.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

impl EngineMods {
    /// The table shipped with the program.
    ///
    /// # Panics
    /// Never in a released build: a test loads the shipped file.
    #[must_use]
    pub fn builtin() -> EngineMods {
        EngineMods::parse(ENGINE_MODS).expect("the shipped table is valid (tested)")
    }

    /// Parse and check a table.
    ///
    /// # Errors
    /// Invalid TOML, an unknown field or schema, a repeated id, name, number or file, a way that is not there, a sign
    /// without a way, or a verdict that does not pass its checks.
    pub fn parse(text: &str) -> Result<EngineMods, CatalogError> {
        let table: Table =
            toml::from_str(text).map_err(|e| CatalogError(e.message().to_owned()))?;
        if table.schema != crate::SCHEMA {
            return fail(format!("schema {} is not understood", table.schema));
        }
        let mut taken = HashSet::new();
        let mut take = |what: String| {
            if taken.insert(what.clone()) {
                Ok(())
            } else {
                fail(format!("{what} is repeated"))
            }
        };
        for way in &table.way {
            let files = &way.files;
            let texts = files
                .names
                .iter()
                .chain(&files.folder)
                .chain(&files.endings);
            if let Some(text) = texts
                .into_iter()
                .find(|text| **text != text.to_ascii_lowercase())
            {
                return fail(format!("way {}: `{text}` is not in lower case", way.id));
            }
            take(format!("id {}", way.id))?;
            way.nvengine.check(&format!("way {}", way.id))?;
            if let Some(sign) = way.sign {
                take(format!("sign {sign:?}"))?;
            }
        }
        if let Some(sign) = Sign::ALL
            .into_iter()
            .find(|sign| table.way.iter().all(|way| way.sign != Some(*sign)))
        {
            return fail(format!("no way has the sign {sign:?}"));
        }
        let mut mods = Vec::new();
        for row in table.mods {
            take(format!("id {}", row.id))?;
            for name in std::iter::once(&row.name).chain(&row.also) {
                take(format!("name {}", plain(name)))?;
            }
            for (game, number) in &row.nexus {
                take(format!("number {number} of {game}"))?;
            }
            for file in &row.files {
                take(format!("file {}", file.to_ascii_lowercase()))?;
            }
            let stand = stand_of(&row, &table.way)?;
            stand.check(&format!("mod {}", row.id))?;
            mods.push(EngineMod {
                files: row.files.iter().map(|f| f.to_ascii_lowercase()).collect(),
                id: row.id,
                name: row.name,
                also: row.also,
                nexus: row.nexus,
                changes_the_program: row.changes_the_program,
                stand,
            });
        }
        Ok(EngineMods {
            ways: table.way,
            mods,
        })
    }

    /// The Mod with this number on Nexus Mods. `game` is the name of the game in an address there.
    #[must_use]
    pub fn by_number(&self, game: &str, number: u64) -> Option<&EngineMod> {
        self.mods
            .iter()
            .find(|one| one.nexus.get(game) == Some(&number))
    }

    /// The Mod whose name is `name`, whatever else than letters and digits is in it. No two games have a Mod with one name
    /// here, and in Tale of Two Wastelands a Mod can be of either game.
    #[must_use]
    pub fn by_name(&self, name: &str) -> Option<&EngineMod> {
        let wanted = plain(name);
        let is_named = |one: &&EngineMod| {
            std::iter::once(&one.name)
                .chain(&one.also)
                .any(|own| plain(own) == wanted)
        };
        self.mods.iter().find(is_named)
    }

    /// The Mod that alone has a file with the name at the end of `path`.
    #[must_use]
    pub fn by_file(&self, path: &str) -> Option<&EngineMod> {
        let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
        self.mods.iter().find(|one| one.files.contains(&name))
    }

    /// The way whose sign is `sign`. The loader refuses a table without one.
    #[must_use]
    pub fn way_of(&self, sign: Sign) -> Option<&Way> {
        self.ways.iter().find(|way| way.sign == Some(sign))
    }

    /// The sign that the file at `path` in a data folder is, without a plugin of the script extender.
    #[must_use]
    pub fn sign_of(&self, path: &str) -> Option<Sign> {
        self.ways
            .iter()
            .filter(|way| way.files.have(path))
            .find_map(|way| way.sign)
    }
}

/// The verdict of `row`: its own, or the one of its way with the source of the row.
fn stand_of(row: &Row, ways: &[Way]) -> Result<Stand, CatalogError> {
    match (&row.way, &row.nvengine) {
        (None, Some(own)) if row.source.is_none() && row.tag.is_none() => Ok(own.clone()),
        (Some(way), None) => {
            let Some(way) = ways.iter().find(|one| one.id == *way) else {
                return fail(format!("mod {}: there is no way `{way}`", row.id));
            };
            Ok(Stand {
                source: row.source.clone(),
                tag: row.tag,
                ..way.nvengine.clone()
            })
        }
        _ => fail(format!(
            "mod {}: it has either a way with a source and a tag, or a verdict of its own",
            row.id
        )),
    }
}

#[cfg(test)]
mod tests;
