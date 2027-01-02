// SPDX-License-Identifier: GPL-3.0-only

//! Parts of the replies about a list: where a Mod comes from, and what each list does that a list is made of.

use raul_modlist::plan::Acquire;
use raul_modlist::stack::LayerInfo;
use schemars::JsonSchema;
use serde::Serialize;

/// Which way a mod is got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum GetKind {
    /// From Nexus Mods.
    Nexus,
    /// From an address.
    Link,
    /// The person has to find it.
    Manual,
    /// A Component makes it from the game files of the person.
    Tool,
    /// A Component makes it when the other mods are in.
    Generated,
    /// Raul makes it.
    Addon,
}

/// Where a mod comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct Get {
    /// Which way it is got.
    pub how: GetKind,
    /// The page or the address to open.
    pub page: Option<String>,
    /// The number of the file at Nexus Mods, as text.
    pub file_id: Option<String>,
    /// The name of the archive.
    pub file_name: Option<String>,
    /// Its size in bytes.
    pub size: Option<u64>,
    /// What to know before.
    pub note: Option<String>,
    /// The Component or the add-on that makes it.
    pub maker: Option<String>,
}

impl From<Acquire> for Get {
    fn from(from: Acquire) -> Self {
        let only = |how| Self {
            how,
            page: None,
            file_id: None,
            file_name: None,
            size: None,
            note: None,
            maker: None,
        };
        let made = |how, by| Self {
            maker: Some(by),
            ..only(how)
        };
        match from {
            Acquire::Nexus {
                page,
                file_id,
                file_name,
                size,
            } => Self {
                page: Some(page),
                file_id: file_id.map(|id| id.to_string()),
                file_name,
                size,
                ..only(GetKind::Nexus)
            },
            Acquire::Link {
                url,
                file_name,
                note,
            } => Self {
                page: Some(url),
                file_name,
                note,
                ..only(GetKind::Link)
            },
            Acquire::Manual { file_name, note } => Self {
                file_name,
                note,
                ..only(GetKind::Manual)
            },
            Acquire::Tool { tool } => made(GetKind::Tool, tool),
            Acquire::Generated { tool } => made(GetKind::Generated, tool),
            Acquire::Addon { id } => made(GetKind::Addon, id),
        }
    }
}

impl Get {
    /// The same for a person.
    pub fn text(&self) -> String {
        let by = self.maker.as_deref().unwrap_or_default();
        let from = match self.how {
            GetKind::Nexus | GetKind::Link | GetKind::Manual => self
                .page
                .as_deref()
                .unwrap_or("find it yourself; the list knows no page")
                .to_owned(),
            GetKind::Tool => format!("{by} makes it from your own game files"),
            GetKind::Generated => format!("{by} makes it when the other mods are in"),
            GetKind::Addon => format!("Raul makes it (the add-on {by})"),
        };
        let file = self
            .file_name
            .iter()
            .map(|name| format!(", the file {name}"));
        let note = self.note.iter().map(|note| format!(" ({note})"));
        std::iter::once(from).chain(file).chain(note).collect()
    }
}

/// A mod that a list takes out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListTakesOut {
    /// Its name in the list below.
    pub id: String,
    /// The name of its folder in an Instance.
    pub name: String,
    /// Why it is out.
    pub why: String,
}

/// What one of the lists does that a list is made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
pub struct ListLayer {
    /// The name that the commands take.
    pub id: String,
    /// The name for a person.
    pub name: String,
    /// The lists that it is based on.
    pub based_on: Vec<String>,
    /// How many mods it adds.
    pub adds: usize,
    /// The mods of the lists below that it says something else of, by their ids.
    pub changes: Vec<String>,
    /// How many mods of the lists below it only gives another place.
    pub moves: usize,
    /// The mods of the lists below that it takes out.
    pub removes: Vec<ListTakesOut>,
}

impl From<LayerInfo> for ListLayer {
    fn from(layer: LayerInfo) -> Self {
        let removes = layer.removes.into_iter().map(|out| ListTakesOut {
            id: out.id,
            name: out.name,
            why: out.why,
        });
        Self {
            removes: removes.collect(),
            id: layer.id,
            name: layer.name,
            based_on: layer.based_on,
            adds: layer.adds,
            changes: layer.changes,
            moves: layer.moves,
        }
    }
}

impl ListLayer {
    /// What it does, for a person.
    pub fn lines(&self) -> Vec<String> {
        let mut does = vec![format!(
            "adds {}",
            crate::instance::plural(self.adds, "mod")
        )];
        if !self.changes.is_empty() {
            does.push(format!("changes {}", self.changes.join(", ")));
        }
        if self.moves > 0 {
            does.push(format!("puts {} in another place", self.moves));
        }
        let head = format!("  {} ({}): {}", self.name, self.id, does.join(", "));
        let out = self.removes.iter();
        std::iter::once(head)
            .chain(out.map(|out| format!("    without {}: {}", out.name, out.why)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_comes_from_a_link_keeps_its_name() {
        let get = Get::from(Acquire::Link {
            url: "https://example.invalid/roads".to_owned(),
            file_name: Some("Roads.zip".to_owned()),
            note: None,
        });
        assert_eq!(get.file_name.as_deref(), Some("Roads.zip"));
    }
}
