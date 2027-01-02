// SPDX-License-Identifier: GPL-3.0-only

//! How the Mods of a list stand with the engine of this project. The verdicts are the data of `nvmod-catalog` that the
//! Doctor uses for a Profile. Here no file of a Mod is there, so a Mod is known by its number or its name alone.

use std::collections::BTreeMap;
use std::path::Path;

use nvmod_catalog::{Catalog, EngineMods, PLAY_THE_ORIGINAL, Stand, Verdict};
use nvmod_instance::NvmodInstance;
use raul_modlist::graphics::Graphics;
use raul_modlist::{Game, ModEntry, ModList, Source};
use schemars::JsonSchema;
use serde::Serialize;

use super::read::ListedMod;
use crate::engine::EngineName;

/// How a mod stands with the engine of this project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct WithOurEngine {
    /// `only-original`, `not-known`, `works-in-part`, `works`, `built-in` or `not-needed`, as the Doctor says it.
    pub verdict: String,
    /// The same for a person: `built in`.
    pub words: String,
    /// The sentence for a person, which goes on after the name of the mod.
    pub says: String,
    /// What the player has to do, if anything.
    pub to_do: Option<String>,
    /// Whether nobody has tried the mod itself with this engine.
    pub expected: bool,
    /// Whether the engine is to do the same by itself, and does not yet.
    pub planned: bool,
    /// The settings of the engine that do the same.
    pub settings: Vec<String>,
    /// The public page that says what the mod does.
    pub source: Option<String>,
}

impl WithOurEngine {
    /// The line for the Mod `name`. None when it works, because then there is nothing to know.
    fn line(&self, name: &str) -> Option<String> {
        if self.words == Verdict::Works.words() {
            return None;
        }
        // What is the same for all is said once, at the end.
        let own = self.to_do.as_ref();
        let own = own.filter(|to_do| *to_do != PLAY_THE_ORIGINAL);
        let own = own.map_or_else(String::new, |to_do| format!("; {to_do}"));
        Some(format!("  [{}] {name}: {}{own}", self.words, self.says))
    }
}

impl From<&Stand> for WithOurEngine {
    fn from(stand: &Stand) -> Self {
        let verdict = serde_json::to_value(stand.verdict).unwrap_or_default();
        Self {
            verdict: verdict.as_str().unwrap_or_default().to_owned(),
            words: stand.verdict.words().to_owned(),
            says: stand.says(),
            to_do: stand.to_do().map(str::to_owned),
            expected: stand.is_expected(),
            planned: stand.is_planned(),
            settings: stand.settings.clone(),
            source: stand.source.clone(),
        }
    }
}

/// How the mods of a list stand together with the engine of this project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListWithOurEngine {
    /// The name of the engine.
    pub engine: EngineName,
    /// How many mods have each verdict, in the words for a person. Only the words that some mod has.
    pub counts: BTreeMap<String, usize>,
    /// How many mods Raul knows nothing about. Most of them are quests, places and rules of the game.
    pub others: usize,
}

/// What is known about the Mods of a list with the engine of this project.
pub(super) struct Known {
    table: EngineMods,
    plugins: Catalog,
}

impl Known {
    /// For a list of `game`. The catalogue of plugins is of New Vegas only.
    pub fn of(game: Game) -> Self {
        Self {
            table: EngineMods::builtin(),
            plugins: match game {
                Game::Fnv => Catalog::builtin(),
                Game::Fo3 => Catalog::empty(),
            },
        }
    }

    /// The verdict on `entry`: that of its number on Nexus Mods, else that of its name. None when nobody wrote one down.
    fn stand(&self, entry: &ModEntry) -> Option<&Stand> {
        let number = match &entry.source {
            Source::Nexus { game, mod_id, .. } => self.table.by_number(game, *mod_id),
            _ => None,
        };
        if let Some(row) = number.or_else(|| self.table.by_name(&entry.name)) {
            return Some(&row.stand);
        }
        let mut plugins = self.plugins.plugins.iter();
        let plugin = plugins.find(|plugin| plugin.name.eq_ignore_ascii_case(&entry.name));
        plugin?.nvengine.as_ref()
    }

    /// The same for a reply.
    pub fn standing(&self, entry: &ModEntry) -> Option<WithOurEngine> {
        self.stand(entry).map(WithOurEngine::from)
    }

    /// The Mods that `list` wants, counted.
    pub fn counted(&self, list: &ModList) -> ListWithOurEngine {
        let mut counts = BTreeMap::new();
        let mut others = 0;
        for entry in list.mods.iter().filter(|entry| entry.enabled) {
            match self.stand(entry) {
                Some(stand) => *counts.entry(stand.verdict.words().to_owned()).or_insert(0) += 1,
                None => others += 1,
            }
        }
        ListWithOurEngine {
            engine: EngineName::NvEngine,
            counts,
            others,
        }
    }
}

impl ListWithOurEngine {
    /// The counts, and a line for each of `mods` that does not just work.
    pub fn lines<'a>(&self, mods: impl Iterator<Item = &'a ListedMod>) -> Vec<String> {
        let mut lines = vec![self.line()];
        let wanted = mods.filter(|entry| entry.enabled);
        lines.extend(wanted.filter_map(|entry| entry.engine.as_ref()?.line(&entry.name)));
        if self.counts.contains_key(Verdict::OnlyOriginal.words()) {
            lines.push(format!("  {PLAY_THE_ORIGINAL}"));
        }
        lines
    }

    /// The same in one line, in the order of the verdicts.
    pub fn line(&self) -> String {
        let counted = Verdict::ALL.iter().filter_map(|verdict| {
            let count = self.counts.get(verdict.words())?;
            Some(format!("{count} {}", verdict.words()))
        });
        let known: Vec<String> = counted.collect();
        format!(
            "with `{}`, the engine of this Instance: {}; Raul knows nothing about the other {}",
            self.engine.word(),
            if known.is_empty() {
                "no mod that it knows".to_owned()
            } else {
                known.join(", ")
            },
            self.others
        )
    }
}

/// What a person has to know about the settings that a list is made for. The engine has no place yet where Raul could set
/// them.
pub(super) fn to_set(graphics: Graphics) -> Option<String> {
    (!graphics.is_empty()).then(|| {
        format!(
            "the list is made for these settings of `{}`, which you choose in the engine yourself: {graphics}",
            EngineName::NvEngine.word()
        )
    })
}

/// Whether the Instance in `folder` is played with the engine of this project. One that cannot be read is not.
pub(super) fn is_ours(folder: &Path) -> bool {
    NvmodInstance::open_read_only(folder)
        .is_ok_and(|instance| EngineName::of(instance.config.target) == EngineName::NvEngine)
}
