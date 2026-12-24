// SPDX-License-Identifier: GPL-3.0-only

//! The LOD of a Profile, asked for by the folder of its Instance. The Instance is opened without writing anything, so
//! this is what a command calls that only looks, and what a preview calls before a run.

use std::path::{Path, PathBuf};

use nvmod_instance::NvmodInstance;

use super::generate::check_name;
use super::settings::{self, Change, ProfileSettings, Refusal, SettingsDoc};
use super::{LodEstimate, LodMods, Plan, Staleness, masters, stale};

/// One Profile of an Instance.
#[derive(Debug)]
pub struct ProfileLod {
    instance: NvmodInstance,
    profile: String,
}

impl ProfileLod {
    /// The Profile called `profile` of the Instance in `root`, or without a name the one that is active or the only
    /// one.
    ///
    /// # Errors
    ///
    /// The Instance cannot be read, or has no such Profile; in words.
    pub fn open(root: &Path, profile: Option<&str>) -> Result<Self, String> {
        let instance = NvmodInstance::open_read_only(root).map_err(|e| e.to_string())?;
        let profile = instance
            .resolve_profile(profile)
            .map_err(|e| e.to_string())?;
        Ok(Self { instance, profile })
    }

    /// The name of the Profile.
    #[must_use]
    pub fn profile(&self) -> &str {
        &self.profile
    }

    /// The folder that a run writes in.
    #[must_use]
    pub fn output_dir(&self) -> PathBuf {
        super::output_dir(&self.instance.root, &self.profile)
    }

    /// What a run would build, as [`super::plan`] says it.
    ///
    /// # Errors
    ///
    /// As [`super::plan`].
    pub fn plan(&self, worlds: &[String], allow_in_repo: bool) -> Result<Plan, String> {
        super::plan(&self.instance, &self.profile, worlds, allow_in_repo)
    }

    /// [`ProfileLod::plan`], refused as well when a run would find a Mod in its way that is not generated LOD.
    ///
    /// # Errors
    ///
    /// As [`super::plan`], and the name of the Mod.
    pub fn plan_of_run(&self, worlds: &[String], allow_in_repo: bool) -> Result<Plan, String> {
        check_name(
            &self.instance.root.join("mods"),
            &super::mod_name(&self.profile),
        )?;
        self.plan(worlds, allow_in_repo)
    }

    /// The size and the time of a run.
    ///
    /// # Errors
    ///
    /// As [`super::estimate`].
    pub fn estimate(&self, worlds: &[String], allow_in_repo: bool) -> Result<LodEstimate, String> {
        super::estimate_of(&self.instance, &self.profile, worlds, allow_in_repo)
    }

    /// The plugins that a run leaves out because a master is missing.
    ///
    /// # Errors
    ///
    /// As [`super::left_out`].
    pub fn left_out(&self) -> Result<Vec<masters::LeftOut>, String> {
        super::left_out(&self.instance, &self.profile)
    }

    /// The generated LOD Mods that the Profile lists.
    #[must_use]
    pub fn mods(&self) -> LodMods {
        super::generated_mods(&self.instance, &self.profile)
    }

    /// How out of date the LOD is.
    #[must_use]
    pub fn staleness(&self) -> Staleness {
        stale::check(&self.instance, &self.profile)
    }

    /// Where the LOD settings of the Profile are.
    ///
    /// # Errors
    ///
    /// The Profile is gone.
    pub fn settings(&self) -> Result<ProfileSettings, Refusal> {
        ProfileSettings::of(&self.instance, Some(&self.profile))
    }

    /// The LOD settings of the Profile now and what they would quietly build nothing for, after `change` when there
    /// was one.
    ///
    /// # Errors
    ///
    /// The settings cannot be read, or hold something that is refused.
    pub fn settings_document(&self, change: Option<Change>) -> Result<SettingsDoc, Refusal> {
        let at = self.settings()?;
        settings::show(&at)?;
        Ok(settings::document(
            &self.instance.root,
            Some(&at),
            Ok(change),
            super::settings_warnings(&self.instance, &self.profile),
        ))
    }
}
