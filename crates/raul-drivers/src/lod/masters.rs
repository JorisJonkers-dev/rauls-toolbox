// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-drivers
//! Plugins whose masters are not in the Load order. The game cannot load such a plugin, and lodwright refuses a Load
//! order that holds one, so a run would fail outright with the master's name and no word of the plugin that needs it.
//! The run leaves these plugins out, and every plugin that needs one of them, builds from the rest, and says so by name.

use std::collections::HashSet;
use std::path::Path;

use lodwright_api::load::find_plugin;
use serde::{Deserialize, Serialize};

/// Why a plugin cannot be loaded: one master it needs and what is wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct Needed {
    /// The master's file name, as the plugin names it.
    pub master: String,
    /// What is wrong: `not_installed` (no such file in the Data folder), `not_enabled` (the file is there, the Load
    /// order does not have it) or `left_out` (it is in the Load order, but is left out itself).
    pub why: String,
}

/// A plugin left out of the LOD.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct LeftOut {
    /// The plugin.
    pub plugin: String,
    /// The masters it needs that are not there.
    pub needs: Vec<Needed>,
}

impl LeftOut {
    /// The line a run and the pages say: `Left out of the LOD: A.esp (needs B.esm, which is not installed)`.
    #[must_use]
    pub fn words(&self) -> String {
        let needs: Vec<String> = self
            .needs
            .iter()
            .map(|n| {
                let why = match n.why.as_str() {
                    "not_enabled" => "which is not enabled",
                    "left_out" => "which is left out too",
                    _ => "which is not installed",
                };
                format!("{}, {why}", n.master)
            })
            .collect();
        format!(
            "Left out of the LOD: {} (needs {})",
            self.plugin,
            needs.join("; ")
        )
    }
}

/// The masters a plugin file names, in order; none when the file cannot be read as a plugin.
#[must_use]
pub fn masters_of(path: &Path) -> Vec<String> {
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    masters_in(&bytes)
}

fn masters_in(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    if bytes.len() < 24 || &bytes[..4] != b"TES4" {
        return out;
    }
    let size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
    let end = (24 + size).min(bytes.len());
    let mut at = 24;
    while at + 6 <= end {
        let kind = &bytes[at..at + 4];
        let len = usize::from(u16::from_le_bytes([bytes[at + 4], bytes[at + 5]]));
        let data = &bytes[(at + 6).min(end)..(at + 6 + len).min(end)];
        if kind == b"MAST" {
            let name = data.split(|b| *b == 0).next().unwrap_or(&[]);
            out.push(String::from_utf8_lossy(name).into_owned());
        }
        at += 6 + len;
    }
    out
}

/// Split the Load order `plugins` (Data folder `data`) into the plugins to build from and the ones left out: a plugin
/// that names a master no active plugin provides, and every plugin that needs a plugin left out. A master that loads
/// after its plugin is the order's mistake, not a missing master, and stays for lodwright to refuse.
#[must_use]
pub fn split(plugins: Vec<String>, data: &Path) -> (Vec<String>, Vec<LeftOut>) {
    let active: HashSet<String> = plugins.iter().map(|p| p.to_ascii_lowercase()).collect();
    let masters: Vec<Vec<String>> = plugins
        .iter()
        .map(|p| find_plugin(data, p).map_or_else(|_| Vec::new(), |path| masters_of(&path)))
        .collect();
    let mut gone: HashSet<String> = HashSet::new();
    let mut left = Vec::new();
    // A plugin's masters come before it, so one pass in Load order sees every master's fate first.
    for (plugin, wanted) in plugins.iter().zip(&masters) {
        let needs: Vec<Needed> = wanted
            .iter()
            .filter_map(|m| {
                let key = m.to_ascii_lowercase();
                let why = if gone.contains(&key) {
                    "left_out"
                } else if active.contains(&key) {
                    return None;
                } else if find_plugin(data, m).is_ok() {
                    "not_enabled"
                } else {
                    "not_installed"
                };
                Some(Needed {
                    master: m.clone(),
                    why: why.to_owned(),
                })
            })
            .collect();
        if !needs.is_empty() {
            gone.insert(plugin.to_ascii_lowercase());
            left.push(LeftOut {
                plugin: plugin.clone(),
                needs,
            });
        }
    }
    let kept = plugins
        .into_iter()
        .filter(|p| !gone.contains(&p.to_ascii_lowercase()))
        .collect();
    (kept, left)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nvdata_testkit::{TempDir, write_file};

    /// A plugin file with the masters `masters` in its header.
    pub(crate) fn plugin(masters: &[&str]) -> Vec<u8> {
        let mut sub = Vec::new();
        for m in masters {
            let mut name = m.as_bytes().to_vec();
            name.push(0);
            sub.extend_from_slice(b"MAST");
            sub.extend_from_slice(&u16::try_from(name.len()).unwrap().to_le_bytes());
            sub.extend_from_slice(&name);
            sub.extend_from_slice(b"DATA");
            sub.extend_from_slice(&8u16.to_le_bytes());
            sub.extend_from_slice(&[0; 8]);
        }
        let mut v = b"TES4".to_vec();
        v.extend_from_slice(&u32::try_from(sub.len()).unwrap().to_le_bytes());
        v.extend_from_slice(&[0; 16]);
        v.extend(sub);
        v
    }

    fn names(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_masters_of_a_header_are_read_in_order() {
        assert_eq!(
            masters_in(&plugin(&["FalloutNV.esm", "TTW Reputations.esm"])),
            ["FalloutNV.esm", "TTW Reputations.esm"]
        );
        assert_eq!(masters_in(b"not a plugin"), Vec::<String>::new());
    }

    #[test]
    fn a_plugin_with_a_missing_master_and_whatever_needs_it_are_left_out_by_name() {
        let dir = TempDir::new("raul-masters");
        write_file(dir.path(), "FalloutNV.esm", &plugin(&[]));
        write_file(dir.path(), "Good.esp", &plugin(&["FalloutNV.esm"]));
        let patch = "Tale of Bi Wastelands - TTW Reputations patch.esp";
        write_file(
            dir.path(),
            patch,
            &plugin(&["FalloutNV.esm", "TTW Reputations.esm"]),
        );
        write_file(dir.path(), "Needs patch.esp", &plugin(&[patch]));
        // A master that is in the Data folder but not in the Load order.
        write_file(dir.path(), "Off.esm", &plugin(&[]));
        write_file(dir.path(), "Wants off.esp", &plugin(&["Off.esm"]));
        let order = names(&[
            "FalloutNV.esm",
            "Good.esp",
            patch,
            "Needs patch.esp",
            "Wants off.esp",
        ]);
        let (kept, left) = split(order, dir.path());
        assert_eq!(kept, ["FalloutNV.esm", "Good.esp"]);
        assert_eq!(
            left.iter().map(super::LeftOut::words).collect::<Vec<_>>(),
            [
                format!(
                    "Left out of the LOD: {patch} (needs TTW Reputations.esm, which is not installed)"
                ),
                format!(
                    "Left out of the LOD: Needs patch.esp (needs {patch}, which is left out too)"
                ),
                "Left out of the LOD: Wants off.esp (needs Off.esm, which is not enabled)"
                    .to_owned(),
            ]
        );
    }

    #[test]
    fn a_complete_load_order_is_kept_whole() {
        let dir = TempDir::new("raul-masters-whole");
        write_file(dir.path(), "A.esm", &plugin(&[]));
        write_file(dir.path(), "B.esp", &plugin(&["A.esm"]));
        let (kept, left) = split(names(&["A.esm", "B.esp"]), dir.path());
        assert_eq!(kept, ["A.esm", "B.esp"]);
        assert_eq!(left, Vec::new());
    }
}
