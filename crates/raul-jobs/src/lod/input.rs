// SPDX-License-Identifier: GPL-3.0-only

//! The two ways a request names the plugins that LOD is built from: a Profile, or files.

use std::path::{Path, PathBuf};

use nvbase_jobs::Failure;

use lodwright_contract::{LevelRequest, Request};

use super::{failure, opened};
use crate::env::Env;

/// The parameters of a request that say where the plugins are.
#[derive(Debug, Clone, Copy)]
pub(super) struct Names<'a> {
    pub instance: Option<&'a str>,
    pub profile: Option<&'a str>,
    pub data: Option<&'a Path>,
    pub plugins: Option<&'a Path>,
}

/// The plugins, in load order, and where they are.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Plugins {
    /// The `Data` folder.
    pub data: PathBuf,
    /// The names, in load order.
    pub names: Vec<String>,
    /// The folder with the LOD of the Profile. None for files.
    pub output: Option<PathBuf>,
    /// The terrain levels as the LOD settings of the Profile have them. None for files.
    pub levels: Vec<LevelRequest>,
}

/// `path` from the root of the disk, so that it means the same later.
pub(super) fn absolute(path: &Path) -> Result<PathBuf, Failure> {
    std::path::absolute(path)
        .map_err(|error| Failure::invalid(format!("a path cannot be used: {error}")))
}

impl Names<'_> {
    /// The plugins of a request that names files, or nothing when it names a Profile.
    pub fn named_files(&self) -> Result<Option<Plugins>, Failure> {
        let (data, plugins) = match (self.data, self.plugins) {
            (None, None) => return Ok(None),
            (Some(data), Some(plugins)) => (data, plugins),
            _ => {
                return Err(Failure::invalid(
                    "`--data` and `--plugins` go together: the folder with the plugins and the `plugins.txt` with \
                     their order",
                ));
            }
        };
        if self.instance.is_some() || self.profile.is_some() {
            return Err(Failure::invalid(
                "name an Instance or the files `--data` and `--plugins`, not both",
            ));
        }
        let names = lodwright_api::load::read_load_order(plugins).map_err(|e| failure(&e))?;
        if names.is_empty() {
            return Err(Failure::refused("the `plugins.txt` names no plugin"));
        }
        Ok(Some(Plugins {
            data: absolute(data)?,
            names,
            output: None,
            levels: Vec::new(),
        }))
    }

    /// The plugins of either.
    pub fn read(&self, env: &Env) -> Result<Plugins, Failure> {
        if let Some(files) = self.named_files()? {
            return Ok(files);
        }
        let profile = opened(env, self.instance, self.profile)?;
        // Where the output may be does not matter here: nothing is written.
        let plan = profile.plan(&[], true).map_err(Failure::refused)?;
        let request: Request = serde_json::from_value(plan.request)
            .map_err(|error| Failure::internal(error.to_string()))?;
        Ok(Plugins {
            levels: request.terrain.levels,
            data: plan.data_folder,
            names: plan.plugins,
            output: Some(plan.output_dir),
        })
    }
}
