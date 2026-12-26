// SPDX-License-Identifier: GPL-3.0-only
//! A Mod list as its file has it. It can be whole, or build on other lists (`based_on`) and hold only what it adds, what it
//! changes (`[[overrides]]`) and what it takes out (`[[removes]]`). [`crate::stack::resolve`] makes the whole list of it.
//!
//! All of this is `raul-modlist/1`. A list that uses none of it reads as before. A Raul from before there were layers
//! refuses one that does, because it refuses every field that it does not know; it says which one, and installs nothing.

use std::collections::BTreeSet;

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize};

use crate::error::Error;
use crate::export::with_head;
use crate::graphics::Graphics;
use crate::model::{Game, Group, ListPick, ModEntry, ModList, PluginOrder, SCHEMA, Source, Target};
use crate::parse::is_slug;

/// The most entries of a file. The largest list that Raul carries has 332 Mods, and a file with far more would only take time.
const MOST: usize = 20_000;

/// A Mod or a group, and where it goes among those of the lists below.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Placed<T> {
    /// The id of what it goes right behind. An empty one puts it before all others. Without one it goes behind what this list
    /// adds before it, and the first behind all of the lists below.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// The Mod or the group.
    #[serde(flatten)]
    pub item: T,
}

impl<T> From<T> for Placed<T> {
    fn from(item: T) -> Self {
        Self { after: None, item }
    }
}

/// Takes `key`, a text, out of `table`.
fn take(table: &mut toml::Table, key: &str) -> Result<Option<String>, String> {
    match table.remove(key) {
        None => Ok(None),
        Some(toml::Value::String(text)) => Ok(Some(text)),
        Some(_) => Err(format!("`{key}` is not a text")),
    }
}

// By hand, because a flattened field would let a misspelt one pass.
impl<'de, T: DeserializeOwned> Deserialize<'de> for Placed<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let mut table = toml::Table::deserialize(from)?;
        let after = take(&mut table, "after").map_err(D::Error::custom)?;
        let item = table.try_into().map_err(D::Error::custom)?;
        Ok(Self { after, item })
    }
}

/// A Mod of the lists below that this list does not have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Remove {
    /// The id of the Mod.
    #[serde(rename = "mod")]
    pub mod_id: String,
    /// Why it is out, for a person.
    pub why: String,
}

/// What this list says otherwise of a Mod of the lists below. Each field that it has takes the place of that field, whole:
/// new answers for an installer replace all answers that the Mod had.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Override {
    /// The id of the Mod.
    #[serde(rename = "mod")]
    pub mod_id: String,
    /// Where it goes now, as in [`Placed`]. Without it, the Mod stays where it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    /// The fields of [`ModEntry`] that change.
    #[serde(flatten)]
    pub fields: toml::Table,
}

impl<'de> Deserialize<'de> for Override {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        let mut fields = toml::Table::deserialize(from)?;
        let named = take(&mut fields, "mod").map_err(D::Error::custom)?;
        let after = take(&mut fields, "after").map_err(D::Error::custom)?;
        let own = Self {
            mod_id: named.ok_or_else(|| D::Error::missing_field("mod"))?,
            after,
            fields,
        };
        if own.fields.contains_key("id") {
            return Err(D::Error::custom(
                "an override cannot change the `id` of a Mod",
            ));
        }
        // On a Mod that is nothing but a name: so a misspelt field is found also when the lists below are not there.
        own.applied(&ModEntry::named(&own.mod_id))
            .map_err(D::Error::custom)?;
        Ok(own)
    }
}

impl ModEntry {
    /// A Mod of which nothing but the name is known.
    pub(crate) fn named(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            name: id.to_owned(),
            group: None,
            enabled: true,
            why_off: None,
            version: None,
            plugins: Vec::new(),
            hide: Vec::new(),
            source: Source::Manual {
                url: None,
                file_name: None,
                file_pattern: None,
                note: None,
            },
            how: None,
            note: None,
            fomod: None,
        }
    }
}

impl Override {
    /// `entry` with what this says of it.
    ///
    /// # Errors
    /// A field that no Mod has, or a value that does not fit it.
    pub fn applied(&self, entry: &ModEntry) -> Result<ModEntry, String> {
        let said = |error: String| format!("the override of `{}`: {error}", self.mod_id);
        let mut whole = toml::Table::try_from(entry).map_err(|error| said(error.to_string()))?;
        whole.extend(self.fields.clone());
        let mut entry: ModEntry = whole
            .try_into()
            .map_err(|error: toml::de::Error| said(error.message().to_owned()))?;
        if entry.enabled {
            entry.why_off = None;
        }
        Ok(entry)
    }
}

/// A Mod list as its file has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    /// Always [`SCHEMA`].
    pub schema: String,
    /// Unique slug of the list.
    pub id: String,
    /// What a person reads.
    pub name: String,
    /// One paragraph.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The ids of the lists that it builds on. Of two that say different things the later one counts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub based_on: Vec<String>,
    /// The game. Without it, the one of the lists below; a list on no other one is then for New Vegas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Game>,
    /// The base game. Without it, the one of the lists below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    /// How Plugins are ordered. Without it, as in the lists below.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugins: Option<PluginOrder>,
    /// The games a person must own. Without them, those of the lists below.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<String>,
    /// The settings of the engine of this project that it is made for. The original game does not know them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graphics: Option<Graphics>,
    /// The headings that it adds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<Placed<Group>>,
    /// The Mods that it takes out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removes: Vec<Remove>,
    /// What it says otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overrides: Vec<Override>,
    /// The Mods that it adds. One with the id or the folder name of a Mod below takes its place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<Placed<ModEntry>>,
    /// The picks of asset groups. They are stronger than those of the lists below.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub picks: Vec<ListPick>,
}

impl From<ModList> for Layer {
    fn from(list: ModList) -> Self {
        Self {
            schema: list.schema,
            id: list.id,
            name: list.name,
            description: list.description,
            based_on: Vec::new(),
            game: Some(list.game),
            target: Some(list.target),
            plugins: Some(list.plugins),
            requires: list.requires,
            graphics: None,
            groups: list.groups.into_iter().map(Placed::from).collect(),
            removes: Vec::new(),
            overrides: Vec::new(),
            mods: list.mods.into_iter().map(Placed::from).collect(),
            picks: list.picks,
        }
    }
}

impl Layer {
    /// Reads the text of a list. What only the whole list can show is checked by [`crate::stack::resolve`].
    ///
    /// # Errors
    /// [`Error::Syntax`] for text that is not a list, [`Error::Schema`] for another schema version and
    /// [`Error::Invalid`] with every broken rule of the layers at once.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| Error::Syntax(e.to_string()))?;
        match table.get("schema").and_then(toml::Value::as_str) {
            None => return Err(Error::Schema("the Mod list has no `schema` line".into())),
            Some(SCHEMA) => {}
            Some(other) => {
                return Err(Error::Schema(format!(
                    "the Mod list is `{other}` and this raul reads `{SCHEMA}`; update raul or the list"
                )));
            }
        }
        let layer: Self = table
            .try_into()
            .map_err(|e: toml::de::Error| Error::Syntax(e.to_string()))?;
        let problems = layer.problems();
        if problems.is_empty() {
            Ok(layer)
        } else {
            Err(Error::Invalid(problems))
        }
    }

    /// The list as the text of a file, which [`Layer::parse`] reads back.
    ///
    /// # Errors
    /// The message of the serializer, which only fails for a value that TOML cannot hold.
    pub fn to_toml(&self) -> Result<String, String> {
        toml::to_string(self)
            .map(|body| with_head(&body))
            .map_err(|error| error.to_string())
    }

    /// Every rule of the layers that this list breaks, one sentence each.
    fn problems(&self) -> Vec<String> {
        let own = self.mods.len() + self.overrides.len() + self.removes.len();
        let entries = own + self.groups.len() + self.picks.len() + self.based_on.len();
        if entries > MOST {
            return vec![format!(
                "the list has {entries} entries, and a Mod list has {MOST} at most"
            )];
        }
        let mut out = Vec::new();
        if self.graphics.is_some_and(Graphics::is_empty) {
            out.push("`graphics` says neither `style` nor `preset`".to_owned());
        }
        if self.based_on.is_empty() {
            let mut say = |is_wrong: bool, why: &str| {
                if is_wrong {
                    out.push(why.to_owned());
                }
            };
            say(
                self.target.is_none(),
                "the list does not say its `target`: `vanilla`, or `ttw` for Tale of Two Wastelands",
            );
            say(
                self.plugins.is_none(),
                "the list does not say how its plugins are ordered (`plugins = \"loot\"`)",
            );
            say(
                !self.removes.is_empty(),
                "the list takes Mods out (`removes`) and does not say of which list (`based_on`)",
            );
            let is_placed = self.mods.iter().any(|one| one.after.is_some())
                || self.groups.iter().any(|one| one.after.is_some());
            say(
                is_placed,
                "the list puts something behind another one (`after`) and does not say in which list (`based_on`)",
            );
            say(
                !self.overrides.is_empty(),
                "the list changes Mods (`overrides`) and does not say of which list (`based_on`)",
            );
            return out;
        }
        let mut below = BTreeSet::new();
        for id in &self.based_on {
            if !is_slug(id) {
                out.push(format!(
                    "`based_on` names `{id}`, which is not the id of a list (a-z, 0-9 and -)"
                ));
            }
            if *id == self.id {
                out.push(format!("the list `{id}` is based on itself"));
            }
            if !below.insert(id) {
                out.push(format!("`based_on` names `{id}` twice"));
            }
        }
        let mut groups = BTreeSet::new();
        for group in &self.groups {
            if !groups.insert(&group.item.id) {
                out.push(format!("group id `{}` is used twice", group.item.id));
            }
        }
        let mut named = BTreeSet::new();
        let added = self.mods.iter().map(|one| &one.item.id);
        let changed = self.overrides.iter().map(|one| &one.mod_id);
        for id in added
            .chain(changed)
            .chain(self.removes.iter().map(|one| &one.mod_id))
        {
            if !named.insert(id) {
                out.push(format!(
                    "Mod id `{id}` is used twice: a list adds a Mod, changes it or takes it out, and only once"
                ));
            }
        }
        for one in self.removes.iter().filter(|one| one.why.trim().is_empty()) {
            out.push(format!(
                "Mod `{}` is taken out without a reason (`why`)",
                one.mod_id
            ));
        }
        let is_empty = |one: &&Override| one.after.is_none() && one.fields.is_empty();
        for one in self.overrides.iter().filter(is_empty) {
            out.push(format!("the override of `{}` changes nothing", one.mod_id));
        }
        out
    }
}
