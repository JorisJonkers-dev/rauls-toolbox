// SPDX-License-Identifier: GPL-3.0-only

//! The list model.

use std::cmp::Ordering;
use std::collections::{BTreeSet, HashMap};
use std::fmt;
use std::hash::{Hash, Hasher};

/// A plugin file name, such as `Made.esp`.
///
/// Two names that differ only in case are the same plugin: they compare equal and hash alike.
/// The spelling the name was created with is kept for writing.
#[derive(Debug, Clone)]
pub struct PluginName {
    spelling: String,
    key: String,
}

/// Why a text is not a plugin file name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidName {
    /// The text is empty or only white space.
    Empty,
    /// The text has a line break or another control character.
    ControlCharacter,
    /// The text has a path separator. A load order holds file names, not paths.
    PathSeparator,
    /// The text starts with `#` or `*`, which the files give a meaning.
    ReservedFirstCharacter,
}

impl PluginName {
    /// A name from its text. White space around the text is dropped.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidName`] when the text cannot be a line of a load order file.
    pub fn new(text: &str) -> Result<Self, InvalidName> {
        let spelling = text.trim();
        if spelling.is_empty() {
            return Err(InvalidName::Empty);
        }
        if spelling.chars().any(char::is_control) {
            return Err(InvalidName::ControlCharacter);
        }
        if spelling.contains(['/', '\\']) {
            return Err(InvalidName::PathSeparator);
        }
        if spelling.starts_with(['#', '*']) {
            return Err(InvalidName::ReservedFirstCharacter);
        }
        Ok(Self {
            spelling: spelling.to_owned(),
            key: spelling.to_lowercase(),
        })
    }

    /// The name as it was spelled.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.spelling
    }

    /// The name in lower case: what names are compared by.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }
}

impl PartialEq for PluginName {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for PluginName {}

impl Hash for PluginName {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

impl PartialOrd for PluginName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for PluginName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

impl fmt::Display for PluginName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.spelling)
    }
}

/// One plugin in a load order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The plugin.
    pub name: PluginName,
    /// Whether the game loads it.
    pub active: bool,
}

/// A load order: every plugin once, earliest loaded first.
#[derive(Clone, Default)]
pub struct LoadOrder {
    entries: Vec<Entry>,
    /// The place of each entry, by the key of its name. A list is built one name at a time, and each name asks
    /// whether it is listed: without this the time grows with the square of the length.
    places: HashMap<String, usize>,
}

// The places follow from the entries, so they are not compared and not shown.
impl PartialEq for LoadOrder {
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl Eq for LoadOrder {}

impl fmt::Debug for LoadOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadOrder")
            .field("entries", &self.entries)
            .finish_non_exhaustive()
    }
}

/// Something wrong in a load order or in a file that stores one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// A plugin is listed more than once. The first listing counts.
    Duplicate {
        /// The name as the repeated line spells it.
        name: String,
        /// The line of the repeat, counted from 1.
        line: usize,
    },
    /// A line is not a plugin file name. The line is skipped.
    InvalidLine {
        /// The line, counted from 1.
        line: usize,
        /// What is wrong with it.
        reason: InvalidName,
    },
    /// A plugin is active but has no place in the order. It is put at the end.
    ActiveButNotOrdered {
        /// The plugin.
        name: String,
    },
    /// A master comes after a plugin that is not a master.
    MasterAfterPlugin {
        /// The master.
        master: String,
        /// The first plugin before it that is not a master.
        after: String,
    },
}

impl LoadOrder {
    /// An empty load order.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a plugin at the end. Returns `false`, and changes nothing, when the plugin is
    /// already listed.
    pub fn push(&mut self, name: PluginName, active: bool) -> bool {
        if self.contains(&name) {
            return false;
        }
        self.places
            .insert(name.key().to_owned(), self.entries.len());
        self.entries.push(Entry { name, active });
        true
    }

    /// The entries, earliest loaded first.
    #[must_use]
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Whether the plugin is listed.
    #[must_use]
    pub fn contains(&self, name: &PluginName) -> bool {
        self.position(name).is_some()
    }

    /// The place of the plugin in the order, counted from 0.
    #[must_use]
    pub fn position(&self, name: &PluginName) -> Option<usize> {
        self.places.get(name.key()).copied()
    }

    /// The active plugins, earliest loaded first.
    pub fn active(&self) -> impl Iterator<Item = &PluginName> {
        self.entries
            .iter()
            .filter(|entry| entry.active)
            .map(|entry| &entry.name)
    }

    /// Sets whether a plugin is active. Returns `false` when the plugin is not listed.
    pub fn set_active(&mut self, name: &PluginName, active: bool) -> bool {
        match self.position(name) {
            Some(at) => {
                self.entries[at].active = active;
                true
            }
            None => false,
        }
    }

    /// A load order with the order of `order` and the active state of `active`.
    ///
    /// A plugin is active when `active` lists it as active. A plugin that is active but not in
    /// `order` is put at the end, in the order `active` lists it, and reported.
    #[must_use]
    pub fn from_files(order: &Self, active: &Self) -> (Self, Vec<Problem>) {
        let on: BTreeSet<&PluginName> = active.active().collect();
        let mut merged = Self::new();
        for entry in &order.entries {
            merged.push(entry.name.clone(), on.contains(&entry.name));
        }
        let mut problems = Vec::new();
        for name in active.active() {
            if merged.push(name.clone(), true) {
                problems.push(Problem::ActiveButNotOrdered {
                    name: name.as_str().to_owned(),
                });
            }
        }
        (merged, problems)
    }
}

/// Whether the name ends in `.esm`, without regard to case.
///
/// This is an approximation. `[hypothesis]` The game decides by the master flag in the plugin
/// header; a file named `.esp` can carry the flag. Callers that have the header pass their own
/// function to [`masters_after_plugins`].
#[must_use]
pub fn is_master_by_extension(name: &PluginName) -> bool {
    // The key is already lower case.
    name.key().strip_suffix(".esm").is_some()
}

/// The masters that come after a plugin that is not a master.
///
/// This is a check. It changes nothing and suggests no order.
pub fn masters_after_plugins(
    order: &LoadOrder,
    is_master: impl Fn(&PluginName) -> bool,
) -> Vec<Problem> {
    let mut first_plugin: Option<&PluginName> = None;
    let mut problems = Vec::new();
    for entry in order.entries() {
        match (is_master(&entry.name), first_plugin) {
            (true, Some(after)) => problems.push(Problem::MasterAfterPlugin {
                master: entry.name.as_str().to_owned(),
                after: after.as_str().to_owned(),
            }),
            (false, None) => first_plugin = Some(&entry.name),
            _ => {}
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(text: &str) -> PluginName {
        PluginName::new(text).unwrap()
    }

    #[test]
    fn names_compare_without_regard_to_case_and_keep_their_spelling() {
        assert_eq!(name("Made.ESP"), name("made.esp"));
        assert_ne!(name("Made.esp"), name("Made.esm"));
        assert_eq!(name("  Made.ESP \r").as_str(), "Made.ESP");
        assert_eq!(name("Made.ESP").key(), "made.esp");
    }

    #[test]
    fn text_that_cannot_be_a_line_is_not_a_name() {
        assert_eq!(PluginName::new("  ").unwrap_err(), InvalidName::Empty);
        assert_eq!(
            PluginName::new("a\nb.esp").unwrap_err(),
            InvalidName::ControlCharacter
        );
        assert_eq!(
            PluginName::new("sub/a.esp").unwrap_err(),
            InvalidName::PathSeparator
        );
        assert_eq!(
            PluginName::new("sub\\a.esp").unwrap_err(),
            InvalidName::PathSeparator
        );
        assert_eq!(
            PluginName::new("#a.esp").unwrap_err(),
            InvalidName::ReservedFirstCharacter
        );
        assert_eq!(
            PluginName::new("*a.esp").unwrap_err(),
            InvalidName::ReservedFirstCharacter
        );
    }

    #[test]
    fn a_plugin_is_listed_once() {
        let mut order = LoadOrder::new();
        assert!(order.push(name("A.esm"), true));
        assert!(!order.push(name("a.ESM"), false));
        assert_eq!(order.entries().len(), 1);
        assert!(order.entries()[0].active);
        assert_eq!(order.position(&name("a.esm")), Some(0));
        assert!(order.set_active(&name("A.ESM"), false));
        assert!(!order.set_active(&name("B.esp"), true));
        assert_eq!(order.active().count(), 0);
    }

    #[test]
    fn a_master_after_a_plugin_is_reported_and_nothing_is_moved() {
        let mut order = LoadOrder::new();
        for text in ["A.esm", "B.esp", "C.ESM", "D.esp", "E.esm"] {
            order.push(name(text), true);
        }
        let before = order.clone();
        assert_eq!(
            masters_after_plugins(&order, is_master_by_extension),
            vec![
                Problem::MasterAfterPlugin {
                    master: "C.ESM".to_owned(),
                    after: "B.esp".to_owned()
                },
                Problem::MasterAfterPlugin {
                    master: "E.esm".to_owned(),
                    after: "B.esp".to_owned()
                },
            ]
        );
        assert_eq!(order, before);
    }

    #[test]
    fn the_master_decision_belongs_to_the_caller() {
        let mut order = LoadOrder::new();
        order.push(name("Flagged.esp"), true);
        order.push(name("Plain.esp"), true);
        order.push(name("Late.esm"), true);
        let flagged = |plugin: &PluginName| plugin.key() == "flagged.esp";
        assert_eq!(masters_after_plugins(&order, flagged), Vec::new());
        assert_eq!(
            masters_after_plugins(&order, is_master_by_extension).len(),
            1
        );
    }
}
