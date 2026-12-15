// SPDX-License-Identifier: GPL-3.0-only

//! A builder for launch plans.

use std::path::Path;

use nvplay_contract::describe::SettingValue;
use nvplay_contract::plan::LaunchPlan;

/// Builds a sealed [`LaunchPlan`].
///
/// A new builder already gives a plan without problems: one data folder and the three single
/// paths, all below `/made-up`.
#[derive(Debug, Clone)]
pub struct PlanBuilder {
    plan: LaunchPlan,
}

impl Default for PlanBuilder {
    fn default() -> Self {
        Self::new()
    }
}

fn text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

impl PlanBuilder {
    /// A plan with made-up paths and no mods.
    #[must_use]
    pub fn new() -> Self {
        Self {
            plan: LaunchPlan {
                data_folders: vec!["/made-up/game/Data".to_owned()],
                saves_folder: "/made-up/profile/saves".to_owned(),
                overwrite_folder: "/made-up/profile/overwrite".to_owned(),
                ownership_record: "/made-up/ownership.json".to_owned(),
                ..LaunchPlan::default()
            },
        }
    }

    /// A plan whose paths all lie below `root`, for tests that create the folders.
    #[must_use]
    pub fn rooted_at(root: &Path) -> Self {
        Self {
            plan: LaunchPlan {
                data_folders: vec![text(&root.join("game").join("Data"))],
                saves_folder: text(&root.join("profile").join("saves")),
                overwrite_folder: text(&root.join("profile").join("overwrite")),
                ownership_record: text(&root.join("ownership.json")),
                ..LaunchPlan::default()
            },
        }
    }

    /// Adds a folder of loose files above the ones already added.
    #[must_use]
    pub fn data_folder(mut self, path: impl AsRef<Path>) -> Self {
        self.plan.data_folders.push(text(path.as_ref()));
        self
    }

    /// Adds an archive above the ones already added.
    #[must_use]
    pub fn archive(mut self, path: impl AsRef<Path>) -> Self {
        self.plan.archives.push(text(path.as_ref()));
        self
    }

    /// Adds a plugin at the end of the load order.
    #[must_use]
    pub fn plugin(mut self, name: &str) -> Self {
        self.plan.plugins.push(name.to_owned());
        self
    }

    /// Adds an INI file above the ones already added.
    #[must_use]
    pub fn ini(mut self, path: impl AsRef<Path>) -> Self {
        self.plan.inis.push(text(path.as_ref()));
        self
    }

    /// Sets one setting override.
    #[must_use]
    pub fn setting(mut self, key: &str, value: SettingValue) -> Self {
        self.plan.setting_overrides.insert(key.to_owned(), value);
        self
    }

    /// The plan, sealed with its digest.
    #[must_use]
    pub fn build(self) -> LaunchPlan {
        self.plan.sealed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_builder_gives_a_plan_without_problems() {
        assert_eq!(PlanBuilder::new().build().problems(), Vec::new());
    }

    #[test]
    fn additions_keep_their_order_and_the_plan_stays_sealed() {
        let plan = PlanBuilder::new()
            .data_folder("/made-up/mods/a")
            .data_folder("/made-up/mods/b")
            .plugin("Base.esm")
            .plugin("Extra.esp")
            .archive("/made-up/game/Data/Base.bsa")
            .ini("/made-up/profile/game.ini")
            .setting("render.fov", SettingValue::Integer(90))
            .build();
        assert_eq!(plan.problems(), Vec::new());
        assert_eq!(plan.data_folders.len(), 3);
        assert_eq!(plan.data_folders[2], "/made-up/mods/b");
        assert_eq!(plan.plugins, ["Base.esm", "Extra.esp"]);
    }
}
