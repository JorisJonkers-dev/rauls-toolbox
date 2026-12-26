// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: nvmod-rs/nvmod-catalog
//! The player's catalogue overlay: `catalogue.d/*.toml` in the config directory. Data only: the same entry schema
//! as the shipped file, a provenance on every entry, no claim beyond `external`, and no shadowing of a shipped
//! entry. A bad file or entry is reported as a [`Note`] and ignored; the rest of the catalogue still loads.

use super::{Catalog, File, Plugin, Source, check_plugin};
use std::collections::HashSet;

/// The most overlay files read.
pub const MAX_FILES: usize = 32;
/// The most bytes of one overlay file.
pub const MAX_FILE_BYTES: u64 = 64 * 1024;
/// The most entries taken from all overlay files together.
pub const MAX_ENTRIES: usize = 256;
/// The folder of overlay files inside the config directory.
pub const OVERLAY_DIR: &str = "catalogue.d";

/// One thing wrong with the overlay. `code` is stable (`catalog.overlay-clash`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// Stable identifier.
    pub code: &'static str,
    /// The file, or the entry in a file (`file.toml: id`).
    pub subject: String,
    /// What was found and what happened to it.
    pub message: String,
}

fn note(code: &'static str, subject: impl Into<String>, message: impl Into<String>) -> Note {
    Note {
        code,
        subject: subject.into(),
        message: message.into(),
    }
}

impl Catalog {
    /// This catalogue plus overlay files given as `(file name, text)`, in order.
    #[must_use]
    pub fn with_overlay(mut self, files: &[(String, String)]) -> Catalog {
        let mut taken = 0usize;
        let mut ids: HashSet<String> = self.plugins.iter().map(|p| p.id.clone()).collect();
        let mut dlls: HashSet<String> = self.plugins.iter().map(|p| p.dll.to_lowercase()).collect();
        for (name, text) in files {
            let entries = match parse_file(text) {
                Ok(entries) => entries,
                Err(why) => {
                    self.notes.push(note(
                        "catalog.overlay-invalid",
                        name,
                        format!("{why}; file ignored"),
                    ));
                    continue;
                }
            };
            // References resolve against the shipped catalogue, earlier files and this file.
            let known: HashSet<&str> = ids
                .iter()
                .map(String::as_str)
                .chain(entries.iter().map(|p| p.id.as_str()))
                .collect();
            if let Some(why) = entries.iter().find_map(|p| unknown_reference(p, &known)) {
                self.notes.push(note(
                    "catalog.overlay-invalid",
                    name,
                    format!("{why}; file ignored"),
                ));
                continue;
            }
            for mut p in entries {
                let subject = format!("{name}: {}", p.id);
                if taken >= MAX_ENTRIES {
                    self.notes.push(note(
                        "catalog.overlay-too-many",
                        subject,
                        format!("more than {MAX_ENTRIES} overlay entries; entry ignored"),
                    ));
                    continue;
                }
                if ids.contains(&p.id) || dlls.contains(&p.dll.to_lowercase()) {
                    self.notes.push(note(
                        "catalog.overlay-clash",
                        subject,
                        "the id or the dll is already in the catalogue; an overlay entry never shadows another; entry ignored",
                    ));
                    continue;
                }
                if p.provided_by.vanilla.kind != crate::Kind::External
                    || p.provided_by.nv_rs.kind != crate::Kind::External
                    || p.nvengine.is_some()
                {
                    self.notes.push(note(
                        "catalog.overlay-claim",
                        subject,
                        "an overlay entry can only be `external`; it cannot say what nv-rs provides or how it stands with nvengine; entry ignored",
                    ));
                    continue;
                }
                taken += 1;
                ids.insert(p.id.clone());
                dlls.insert(p.dll.to_lowercase());
                p.source = Source::User;
                self.plugins.push(p);
            }
        }
        self
    }
}

/// The entries of one overlay file, each checked on its own.
fn parse_file(text: &str) -> Result<Vec<Plugin>, String> {
    let file: File = toml::from_str(text).map_err(|e| e.message().to_owned())?;
    if file.schema != crate::SCHEMA {
        return Err(format!("schema {} is not understood", file.schema));
    }
    if !file.mods.is_empty() {
        return Err("`[[mod]]` entries are not allowed in an overlay".to_owned());
    }
    let mut seen = HashSet::new();
    for p in &file.plugin {
        if p.id.is_empty() || p.dll.is_empty() || !seen.insert(p.id.as_str()) {
            return Err(format!(
                "plugin id `{}` is empty or repeated, or has no dll",
                p.id
            ));
        }
        check_plugin(p).map_err(|e| e.0)?;
    }
    Ok(file.plugin)
}

fn unknown_reference(p: &Plugin, known: &HashSet<&str>) -> Option<String> {
    p.requires
        .iter()
        .chain(&p.conflicts)
        .chain(p.replaced_by.iter())
        .find(|t| !known.contains(t.as_str()))
        .map(|t| format!("plugin {}: refers to unknown plugin `{t}`", p.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvmod_testkit::{covers, ids};
    use std::fmt::Write as _;

    const PROV: &str =
        "[plugin.provenance]\nsource = \"s\"\nverified_on = \"2026-11-14\"\nverified = false\n";

    fn entry(id: &str, dll: &str, extra: &str) -> String {
        format!(
            "schema = 1\n[[plugin]]\nid = \"{id}\"\nname = \"N\"\ndll = \"{dll}\"\n{extra}\n{PROV}"
        )
    }

    fn with(files: &[(&str, String)]) -> Catalog {
        let files: Vec<(String, String)> = files
            .iter()
            .map(|(n, t)| ((*n).to_owned(), t.clone()))
            .collect();
        Catalog::builtin().with_overlay(&files)
    }

    #[test]
    fn an_overlay_entry_is_recognised_and_marked_as_user() {
        covers(&[ids::doctor::nvse::OVERLAY]);
        let c = with(&[("a.toml", entry("mine", "Mine.dll", ""))]);
        assert!(c.notes.is_empty(), "{:?}", c.notes);
        let p = c.by_dll("mine.DLL").unwrap();
        assert_eq!(p.source, Source::User);
        assert_eq!(c.plugin("xnvse").unwrap().source, Source::Shipped);
        assert_eq!(c.plugins.len(), Catalog::builtin().plugins.len() + 1);
    }

    #[test]
    fn an_invalid_file_is_a_note_and_the_rest_still_loads() {
        let c = with(&[
            (
                "bad.toml",
                "schema = 1\n[[plugin]]\nid = \"x\"\n".to_owned(),
            ),
            ("good.toml", entry("mine", "Mine.dll", "")),
        ]);
        assert_eq!(c.notes.len(), 1);
        assert_eq!(c.notes[0].code, "catalog.overlay-invalid");
        assert!(c.plugin("mine").is_some());
    }

    #[test]
    fn an_entry_without_provenance_a_user_source_field_or_a_mod_table_is_refused() {
        let no_prov = "schema = 1\n[[plugin]]\nid = \"x\"\nname = \"N\"\ndll = \"x.dll\"\n";
        let sets_source = entry("x", "x.dll", "source = \"shipped\"");
        let mods = format!(
            "{}\n[[mod]]\nname = \"M\"\nnexus_mod_id = 1\n[mod.provenance]\nsource = \"s\"\nverified_on = \"2026-11-14\"\nverified = false\n",
            entry("x", "x.dll", "")
        );
        for text in [no_prov.to_owned(), sets_source, mods] {
            let c = with(&[("f.toml", text)]);
            assert_eq!(c.notes.len(), 1, "{:?}", c.notes);
            assert!(c.plugin("x").is_none());
        }
    }

    #[test]
    fn an_overlay_never_shadows_a_shipped_entry() {
        covers(&[ids::doctor::nvse::OVERLAY_CANNOT_SHADOW]);
        let shipped = Catalog::builtin().plugins[0].clone();
        let by_id = entry(&shipped.id, "other.dll", "");
        let by_dll = entry("fresh", &shipped.dll.to_uppercase(), "");
        let c = with(&[("a.toml", by_id), ("b.toml", by_dll)]);
        assert_eq!(
            c.notes.iter().map(|n| n.code).collect::<Vec<_>>(),
            ["catalog.overlay-clash", "catalog.overlay-clash"]
        );
        assert_eq!(c.plugins.len(), Catalog::builtin().plugins.len());
        assert_eq!(c.plugin(&shipped.id), Some(&shipped));
    }

    #[test]
    fn an_overlay_cannot_claim_more_than_external() {
        covers(&[ids::doctor::nvse::OVERLAY_CANNOT_SHADOW]);
        for claim in [
            "[plugin.provided_by.nv-rs]\nkind = \"builtin-full\"\nextender = \"xnvse\"",
            "[plugin.nvengine]\nverdict = \"not-known\"\nreason = \"nobody knows it\"",
        ] {
            let c = with(&[("f.toml", entry("x", "x.dll", claim))]);
            assert_eq!(c.notes[0].code, "catalog.overlay-claim", "{claim}");
            assert!(c.plugin("x").is_none());
        }
    }

    #[test]
    fn references_resolve_against_the_shipped_entries_and_unknown_ones_refuse_the_file() {
        let ok = entry("x", "x.dll", "requires = [\"xnvse\"]");
        let bad = entry("y", "y.dll", "requires = [\"nobody\"]");
        let c = with(&[("ok.toml", ok), ("bad.toml", bad)]);
        assert!(c.plugin("x").is_some() && c.plugin("y").is_none());
        assert_eq!(c.notes.len(), 1);
    }

    #[test]
    fn the_entry_cap_is_enforced() {
        covers(&[ids::doctor::nvse::OVERLAY_CAPS]);
        let mut many = String::new();
        for i in 0..MAX_ENTRIES + 3 {
            writeln!(
                many,
                "[[plugin]]\nid = \"p{i}\"\nname = \"N\"\ndll = \"p{i}.dll\"\n{PROV}"
            )
            .unwrap();
        }
        let c = with(&[("big.toml", format!("schema = 1\n{many}"))]);
        let added = c.plugins.len() - Catalog::builtin().plugins.len();
        assert_eq!(added, MAX_ENTRIES);
        assert_eq!(c.notes.len(), 3);
        assert!(c.notes.iter().all(|n| n.code == "catalog.overlay-too-many"));
    }
}
