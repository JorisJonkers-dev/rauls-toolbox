// SPDX-License-Identifier: GPL-3.0-only

//! From the launch plan of a game to what plays it.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nvengine_actors::FilesOfPeople;
use nvengine_assets::Layers;
use nvengine_loop::{PluginFiles, PluginFilesError, PluginProblem};
use nvplay_contract::plan::LaunchPlan;
use nvsim_time::FirstDay;

use super::{Enters, Play, Starts};
use crate::Names;

/// How many things that are wrong with the plugins get a line of their own in the run log.
const MOST_LINES: usize = 100;

impl Play {
    /// The game of a launch plan, which begins there. The plugins are looked for now, and read when the player begins.
    ///
    /// People look as their records say, and whoever wants somebody to look otherwise puts their files in. Things, people and
    /// places have the names of their records.
    ///
    /// # Errors
    ///
    /// Returns [`PluginFilesError`] like [`PluginFiles::find`].
    pub fn of_plan(plan: &LaunchPlan, enters: Enters) -> Result<Self, PluginFilesError> {
        Self::of_plan_on(plan, enters, None)
    }

    /// Like [`Play::of_plan`], but the first game begins on `first_day` when one is given, instead of the day of the
    /// game that is played. For a world of its own, whose day no table says; a real game keeps the day of its table.
    ///
    /// # Errors
    ///
    /// Returns [`PluginFilesError`] like [`PluginFiles::find`].
    pub fn of_plan_on(
        plan: &LaunchPlan,
        enters: Enters,
        first_day: Option<FirstDay>,
    ) -> Result<Self, PluginFilesError> {
        let plugins = PluginFiles::find(plan)?;
        let plugins = match first_day {
            Some(day) => plugins.begins_on(day),
            None => plugins,
        };
        let played = plugins.played();
        Ok(Self {
            game: played.runs(),
            name: played.name.to_owned(),
            files: files_of(plan),
            inis: plan.inis.iter().map(PathBuf::from).collect(),
            starts: starts(plugins.clone()),
            enters,
            people: FilesOfPeople::default(),
            names: Names::default(),
            plugins: Some(plugins),
            settings: None,
            chosen: plan.setting_overrides.clone(),
            saves: PathBuf::from(&plan.saves_folder),
            pictures: None,
        })
    }
}

/// The first game reads the plugins of the plan, and the next ones take what it read ([`PluginFiles::start`]).
fn starts(plugins: PluginFiles) -> Starts {
    Arc::new(move |grants| {
        let started = plugins.start(Vec::new(), grants);
        let (simulation, problems) = started.map_err(|why| why.to_string())?;
        log(&problems);
        Ok(simulation)
    })
}

/// Writes what is wrong with the plugins to the run log. Nobody is stopped by it.
fn log(problems: &[PluginProblem]) {
    for problem in problems.iter().take(MOST_LINES) {
        let problem = problem.to_string();
        tracing::warn!(problem, "something is wrong with a plugin");
    }
    let more = problems.len().saturating_sub(MOST_LINES);
    if more > 0 {
        tracing::warn!(more, "there is more like that in the plugins");
    }
}

/// The files of the plan, in its order. A folder has the name of its last part, as it is the folder of a mod.
fn files_of(plan: &LaunchPlan) -> Layers {
    let name = |folder: &String| {
        let last = Path::new(folder).file_name();
        last.map_or_else(
            || folder.clone(),
            |last| last.to_string_lossy().into_owned(),
        )
    };
    let folders = plan.data_folders.iter();
    let overwrite = Some(&plan.overwrite_folder).filter(|folder| !folder.is_empty());
    Layers {
        folders: folders
            .map(|folder| (name(folder), PathBuf::from(folder)))
            .collect(),
        // Of two archives with the same file the one that is loaded first wins, and the plan has the weakest first.
        archives: plan.archives.iter().rev().map(PathBuf::from).collect(),
        overwrite: overwrite.map(PathBuf::from),
    }
}
