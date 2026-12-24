// SPDX-License-Identifier: GPL-3.0-only

//! Facts per group and mod, for the conflict view: what each mod offers in each group.
//!
//! The facts are input, read from the files as data by whoever calls (an edge), so this module
//! holds no reader. Only the files of the first version, textures and meshes, are counted.

use std::collections::BTreeMap;

use nvdata_precedence::VPath;

use crate::classify::Classification;
use crate::id::{FileKind, GroupId, ModId};

/// What a texture file says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureFacts {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// The pixel format, as the reader names it.
    pub format: String,
}

/// The facts of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFacts {
    /// Size in bytes.
    pub size: u64,
    /// Texture facts, for a texture the reader could open.
    pub texture: Option<TextureFacts>,
}

/// One copy of a file that a mod offers. Each offering counts once: a mod that has the same
/// path loose and in an archive offers two.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offering {
    /// The mod.
    pub mod_id: ModId,
    /// The path, in any spelling.
    pub path: String,
    /// The facts.
    pub facts: FileFacts,
}

/// What one mod offers in one group.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModFacts {
    /// How many files.
    pub files: u64,
    /// Their total size in bytes.
    pub bytes: u64,
    /// How many textures have each (width, height).
    pub dimensions: BTreeMap<(u32, u32), u64>,
    /// How many textures have each format.
    pub formats: BTreeMap<String, u64>,
}

/// The result of [`preview`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    /// Group, then mod.
    pub groups: BTreeMap<GroupId, BTreeMap<ModId, ModFacts>>,
    /// Offerings of files that are not textures or meshes, are not paths, or are not in the
    /// classification: counted nowhere.
    pub skipped: u64,
}

/// Totals the offerings per group and mod. The result does not depend on the order of the
/// offerings.
#[must_use]
pub fn preview(offerings: &[Offering], classification: &Classification) -> Preview {
    let mut result = Preview::default();
    for offering in offerings {
        let placed = VPath::new(&offering.path)
            .ok()
            .and_then(|path| classification.get(path.as_str()));
        let Some(placed) = placed.filter(|placed| placed.kind != FileKind::Other) else {
            result.skipped += 1;
            continue;
        };
        let entry = result
            .groups
            .entry(placed.group.clone())
            .or_default()
            .entry(offering.mod_id.clone())
            .or_default();
        entry.files += 1;
        entry.bytes += offering.facts.size;
        if let Some(texture) = &offering.facts.texture {
            *entry
                .dimensions
                .entry((texture.width, texture.height))
                .or_default() += 1;
            *entry.formats.entry(texture.format.clone()).or_default() += 1;
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{UseTable, classify};
    use crate::ruleset::RuleSet;

    const RULES: &str = r#"
schema_version = 1
id = "t"
rule_set_version = 1
title = "T"
[file_kinds]
texture = ["dds"]
mesh = ["nif"]
[[group]]
id = "other"
title = "Other"
[[group]]
id = "roads"
title = "Roads"
[[rule]]
group = "roads"
folder = "roads"
"#;

    fn offering(
        mod_id: &str,
        path: &str,
        size: u64,
        texture: Option<(u32, u32, &str)>,
    ) -> Offering {
        Offering {
            mod_id: ModId::new(mod_id).unwrap(),
            path: path.to_owned(),
            facts: FileFacts {
                size,
                texture: texture.map(|(width, height, format)| TextureFacts {
                    width,
                    height,
                    format: format.to_owned(),
                }),
            },
        }
    }

    fn classification(offerings: &[Offering]) -> Classification {
        classify(
            offerings.iter().map(|o| o.path.as_str()),
            &RuleSet::parse(RULES).unwrap(),
            &UseTable::new(),
        )
    }

    #[test]
    fn facts_are_totalled_per_group_and_mod() {
        let offerings = [
            offering("a", "roads/1.dds", 100, Some((512, 512, "dxt1"))),
            offering("a", "roads/2.dds", 300, Some((1024, 1024, "dxt5"))),
            offering("a", "Roads\\3.DDS", 50, Some((512, 512, "dxt1"))),
            offering("a", "roads/m.nif", 7, None),
            offering("b", "roads/1.dds", 10, Some((256, 256, "dxt1"))),
            offering("b", "free/x.dds", 5, Some((4, 4, "dxt1"))),
        ];
        let result = preview(&offerings, &classification(&offerings));
        let roads = &result.groups[&GroupId::new("roads").unwrap()];
        let a = &roads[&ModId::new("a").unwrap()];
        assert_eq!((a.files, a.bytes), (4, 457));
        assert_eq!(a.dimensions[&(512, 512)], 2);
        assert_eq!(a.dimensions[&(1024, 1024)], 1);
        assert_eq!(a.formats["dxt1"], 2);
        assert_eq!(a.formats["dxt5"], 1);
        let b = &roads[&ModId::new("b").unwrap()];
        assert_eq!((b.files, b.bytes), (1, 10));
        let other = &result.groups[&GroupId::other()][&ModId::new("b").unwrap()];
        assert_eq!(other.files, 1);
        assert_eq!(result.skipped, 0);
    }

    #[test]
    fn files_that_are_not_textures_or_meshes_or_not_paths_or_unknown_are_skipped() {
        let offerings = [
            offering("a", "roads/s.wav", 1, None),
            offering("a", "../bad.dds", 1, None),
            offering("a", "roads/ok.dds", 1, None),
        ];
        let known = classify(
            ["roads/s.wav", "roads/ok.dds"],
            &RuleSet::parse(RULES).unwrap(),
            &UseTable::new(),
        );
        let result = preview(&offerings, &known);
        assert_eq!(result.skipped, 2);
        assert_eq!(result.groups.len(), 1);
        assert_eq!(
            preview(&[offering("a", "roads/unknown.dds", 1, None)], &known).skipped,
            1
        );
    }

    #[test]
    fn the_totals_do_not_depend_on_the_order_of_the_offerings() {
        let mut offerings = vec![
            offering("a", "roads/1.dds", 100, Some((8, 8, "x"))),
            offering("b", "roads/1.dds", 10, Some((8, 8, "y"))),
            offering("a", "roads/2.dds", 3, None),
        ];
        let classification = classification(&offerings);
        let forward = preview(&offerings, &classification);
        offerings.reverse();
        assert_eq!(forward, preview(&offerings, &classification));
        assert_eq!(preview(&[], &classification), Preview::default());
    }
}
