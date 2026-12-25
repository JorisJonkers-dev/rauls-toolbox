// SPDX-License-Identifier: GPL-3.0-only
//! Which plugins wait for a master that is not there, and which Mod of a list brings it. Nothing here reads a disk: the
//! caller says what each plugin needs.

use crate::ModList;

/// A master that a plugin needs and the Profile does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Waits {
    /// The master, as the plugin spells it.
    pub master: String,
    /// The plugins that need it.
    pub plugins: Vec<String>,
    /// The folder name of the Mod that brings it, when the list says so.
    pub brought_by: Option<String>,
}

/// The masters in `missing`, pairs of a plugin and a master that it needs and that is not there, each once and in the
/// order in which they come. `list` says which Mod brings one. The names of files are compared without regard to case.
#[must_use]
pub fn waiting(list: Option<&ModList>, missing: &[(String, String)]) -> Vec<Waits> {
    let mut out: Vec<Waits> = Vec::new();
    for (plugin, master) in missing {
        if let Some(known) = out
            .iter_mut()
            .find(|waits| waits.master.eq_ignore_ascii_case(master))
        {
            known.plugins.push(plugin.clone());
            continue;
        }
        let brings = |list: &ModList| {
            let has = |plugins: &[String]| plugins.iter().any(|p| p.eq_ignore_ascii_case(master));
            let entry = list.mods.iter().find(|entry| has(&entry.plugins))?;
            Some(entry.name.clone())
        };
        out.push(Waits {
            master: master.clone(),
            plugins: vec![plugin.clone()],
            brought_by: list.and_then(brings),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = r#"
schema = "raul-modlist/1"
id = "made-up"
name = "Made up"
game = "fnv"
target = "vanilla"
plugins = "loot"

[[mods]]
id = "base"
name = "Base of roads"
plugins = ["Roads.esm"]
source = { type = "manual" }
"#;

    #[test]
    fn a_missing_master_is_told_once_with_who_needs_it_and_who_brings_it() {
        let list = ModList::parse(LIST).unwrap();
        let pair = |plugin: &str, master: &str| (plugin.to_owned(), master.to_owned());
        let missing = [
            pair("A.esp", "ROADS.esm"),
            pair("A.esp", "Other.esm"),
            pair("B.esp", "Roads.esm"),
        ];
        let waits = waiting(Some(&list), &missing);
        assert_eq!(waits.len(), 2);
        assert_eq!(waits[0].plugins, ["A.esp", "B.esp"]);
        assert_eq!(waits[0].brought_by.as_deref(), Some("Base of roads"));
        assert_eq!(waits[1].brought_by, None);
        assert_eq!(waiting(None, &missing)[0].brought_by, None);
    }
}
