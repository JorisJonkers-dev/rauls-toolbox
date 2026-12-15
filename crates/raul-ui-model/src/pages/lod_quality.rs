// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: rauls-trusty-toolbox/raul-ui-model
//! The quality presets of the LOD page and the texture size of its fine-tune view, as values of lodwright's
//! settings.
//!
//! lodwright has no preset concept: a preset is a set of its settings. The table [`PRESETS`] is the mapping. What
//! lodwright builds today is the texture size of distant land (the colour and shading textures of every terrain
//! level); the distance, the tree density and the far desert plants of the design are not settings of lodwright yet,
//! so a preset sets none of them. lodwright gives no size or time estimate either, so none is shown.

use super::lod_settings::{Doc, OptionRow, set_command};
use super::settings::Command;
use serde_json::Value;

/// The terrain levels of lodwright, by cells per block edge.
pub const LEVELS: [u32; 4] = [4, 8, 16, 32];

/// The texture sizes the fine-tune view offers, in pixels.
pub const TEXTURE_SIZES: [u32; 3] = [256, 512, 1024];

/// A quality preset of the design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    /// Smaller textures.
    Performance,
    /// The middle.
    Balanced,
    /// Sharper textures.
    High,
}

/// What a preset sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PresetRow {
    /// The preset.
    pub preset: Preset,
    /// Its name on the page.
    pub name: &'static str,
    /// The texture size of every terrain level, in pixels.
    pub texture: u32,
}

/// The presets and the lodwright values they stand for, in the order the page lists them.
pub const PRESETS: [PresetRow; 3] = [
    PresetRow {
        preset: Preset::Performance,
        name: "Performance",
        texture: 256,
    },
    PresetRow {
        preset: Preset::Balanced,
        name: "Balanced",
        texture: 512,
    },
    PresetRow {
        preset: Preset::High,
        name: "High",
        texture: 1024,
    },
];

impl Preset {
    /// Its row of the table.
    pub fn row(self) -> &'static PresetRow {
        PRESETS
            .iter()
            .find(|r| r.preset == self)
            .unwrap_or(&PRESETS[0])
    }

    /// Its name.
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// The preset that sets `texture`, if one does.
    pub fn of_texture(texture: u32) -> Option<Preset> {
        PRESETS
            .iter()
            .find(|r| r.texture == texture)
            .map(|r| r.preset)
    }
}

/// The keys the texture size sets: the colour and the shading texture of every terrain level.
pub fn texture_keys() -> Vec<String> {
    LEVELS
        .iter()
        .flat_map(|n| ["diffuse_size", "normal_size"].map(|field| format!("levels.{n}.{field}")))
        .collect()
}

fn size_of(row: &OptionRow) -> Option<u32> {
    row.value.as_u64().and_then(|n| u32::try_from(n).ok())
}

/// The texture size every terrain level has, or `None` when the levels differ.
pub fn texture_size(doc: &Doc) -> Option<u32> {
    let keys = texture_keys();
    let mut sizes = keys
        .iter()
        .map(|k| doc.options.iter().find(|o| o.key == *k).and_then(size_of));
    let first = sizes.next()??;
    sizes.all(|s| s == Some(first)).then_some(first)
}

/// The preset the settings stand for, or `None` for custom values.
pub fn preset_of(doc: &Doc) -> Option<Preset> {
    texture_size(doc).and_then(Preset::of_texture)
}

/// Whether the file sets a texture size that no preset stands for: choosing a preset would replace it.
pub fn custom_texture(doc: &Doc) -> bool {
    preset_of(doc).is_none()
        && doc
            .options
            .iter()
            .any(|o| o.overridden && texture_keys().contains(&o.key))
}

/// The commands that set the texture size of every terrain level, one after the other.
pub fn texture_commands(instance: &str, size: u32) -> Vec<Command> {
    texture_keys()
        .iter()
        .map(|k| set_command(instance, k, &[size.to_string()]))
        .collect()
}

/// The commands that apply `preset`.
pub fn preset_commands(instance: &str, preset: Preset) -> Vec<Command> {
    texture_commands(instance, preset.row().texture)
}

/// The key of the tree density: the share of the distant trees that are built, from 0 to 1.
pub const TREE_DENSITY_KEY: &str = "trees.density";

/// The tree densities the fine-tune view offers, with the share of the trees each keeps. Dense is lodwright's own
/// default (every tree).
pub const TREE_DENSITIES: [(&str, f64); 3] = [("Sparse", 0.35), ("Normal", 0.7), ("Dense", 1.0)];

/// The tree density the settings hold, or `None` when the option is not listed (an older generator).
pub fn tree_density(doc: &Doc) -> Option<f64> {
    doc.options
        .iter()
        .find(|o| o.key == TREE_DENSITY_KEY)
        .and_then(|o| o.value.as_f64())
}

/// Which of [`TREE_DENSITIES`] a density is, within a hundredth, or `None` for a value of the person's own.
pub fn density_choice(density: f64) -> Option<usize> {
    TREE_DENSITIES
        .iter()
        .position(|(_, share)| (share - density).abs() < 0.01)
}

/// A density in words: the name of the choice it is, else its share in percent.
pub fn density_text(density: f64) -> String {
    match density_choice(density) {
        Some(i) => TREE_DENSITIES[i].0.to_owned(),
        None => format!("{} %", (density * 100.0).round()),
    }
}

/// The value a texture setting has as text, for a summary.
pub fn size_text(size: u32) -> String {
    format!("{size} px")
}

/// What a value is, for a test fixture.
#[must_use]
pub fn json_size(size: u32) -> Value {
    Value::from(size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::lod_settings::Kind;

    fn doc(size: Option<u32>, odd: bool) -> Doc {
        let options = texture_keys()
            .into_iter()
            .enumerate()
            .map(|(i, key)| OptionRow {
                key,
                tier: 2,
                kind: Kind::TextureSize,
                value: json_size(if odd && i == 0 {
                    128
                } else {
                    size.unwrap_or(256)
                }),
                default: json_size(256),
                overridden: size.is_some(),
                restores: true,
            })
            .collect();
        Doc {
            options,
            restore_point: None,
            warnings: Vec::new(),
            run_in_progress: false,
            change: None,
            error: None,
        }
    }

    #[test]
    fn the_table_orders_the_presets_by_texture_size() {
        let sizes: Vec<u32> = PRESETS.iter().map(|r| r.texture).collect();
        assert_eq!(sizes, TEXTURE_SIZES);
        for r in PRESETS {
            assert!(TEXTURE_SIZES.contains(&r.texture));
            assert_eq!(r.preset.name(), r.name);
        }
    }

    #[test]
    fn the_settings_stand_for_a_preset_when_every_level_has_its_size() {
        assert_eq!(preset_of(&doc(None, false)), Some(Preset::Performance));
        assert_eq!(preset_of(&doc(Some(512), false)), Some(Preset::Balanced));
        assert_eq!(preset_of(&doc(Some(1024), false)), Some(Preset::High));
        assert_eq!(preset_of(&doc(Some(512), true)), None);
        assert_eq!(preset_of(&doc(Some(2048), false)), None);
    }

    #[test]
    fn a_preset_replaces_only_a_texture_size_no_preset_stands_for() {
        assert!(!custom_texture(&doc(None, false)));
        assert!(!custom_texture(&doc(Some(1024), false)));
        assert!(custom_texture(&doc(Some(512), true)));
        assert!(custom_texture(&doc(Some(2048), false)));
    }

    #[test]
    fn the_tree_density_is_read_from_its_row_and_named_by_the_choice_it_is_closest_to() {
        let mut d = doc(None, false);
        assert_eq!(
            tree_density(&d),
            None,
            "an older generator lists no density"
        );
        d.options.push(OptionRow {
            key: TREE_DENSITY_KEY.to_owned(),
            tier: 2,
            kind: Kind::Number,
            value: serde_json::json!(0.35),
            default: serde_json::json!(1.0),
            overridden: true,
            restores: true,
        });
        assert_eq!(tree_density(&d), Some(0.35));
        assert_eq!(density_choice(0.35), Some(0));
        assert_eq!(
            density_choice(0.349_999_994),
            Some(0),
            "stored as a float of 32 bits"
        );
        assert_eq!(density_choice(0.7), Some(1));
        assert_eq!(density_choice(1.0), Some(2));
        assert_eq!(density_choice(0.5), None);
        assert_eq!(density_text(1.0), "Dense");
        assert_eq!(density_text(0.5), "50 %");
        let shares: Vec<f64> = TREE_DENSITIES.iter().map(|(_, s)| *s).collect();
        assert!(
            shares.windows(2).all(|w| w[0] < w[1])
                && shares.iter().all(|s| (0.0..=1.0).contains(s))
        );
    }

    #[test]
    fn a_preset_is_eight_settings_one_after_the_other() {
        let commands = preset_commands("/i", Preset::High);
        assert_eq!(commands.len(), 8);
        assert_eq!(
            commands[0].rest(),
            ["levels.4.diffuse_size", "1024", "--instance", "/i"]
        );
        assert_eq!(commands[7].rest()[0], "levels.32.normal_size");
        assert!(commands.iter().all(|c| c.writes));
    }
}
