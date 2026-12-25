// SPDX-License-Identifier: GPL-3.0-only

//! The two ways a request names the plugins that LOD is built from: a Profile, or files.

use std::path::{Path, PathBuf};

use nvbase_jobs::Failure;

use lodwright_contract::Request;

use super::{failure, opened_staged};
use crate::env::Env;

/// The parameters of a request that say where the plugins are.
#[derive(Debug, Clone, Copy)]
pub(super) struct Names<'a> {
    pub instance: Option<&'a str>,
    pub profile: Option<&'a str>,
    pub data: Option<&'a Path>,
    pub plugins: Option<&'a Path>,
    /// Plugins by name, after those of the file.
    pub plugin: &'a [String],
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
    /// What a run for the Profile would be asked, with its LOD settings. None for files.
    pub request: Option<Request>,
}

/// `path` from the root of the disk, so that it means the same later.
pub(super) fn absolute(path: &Path) -> Result<PathBuf, Failure> {
    std::path::absolute(path)
        .map_err(|error| Failure::invalid(format!("a path cannot be used: {error}")))
}

impl Names<'_> {
    /// The plugins of a request that names files, or nothing when it names a Profile.
    pub fn named_files(&self) -> Result<Option<Plugins>, Failure> {
        let data = match (self.data, self.plugins, self.plugin) {
            (None, None, []) => return Ok(None),
            (Some(data), Some(_), _) | (Some(data), None, [_, ..]) => data,
            _ => {
                return Err(Failure::invalid(
                    "`--data` goes together with `--plugins` or `--plugin`: the folder with the plugins, and the \
                     `plugins.txt` with their order or the plugins by name",
                ));
            }
        };
        if self.instance.is_some() || self.profile.is_some() {
            return Err(Failure::invalid(
                "name an Instance or the files `--data` and `--plugins`, not both",
            ));
        }
        let mut names = match self.plugins {
            Some(file) => lodwright_api::load::read_load_order(file).map_err(|e| failure(&e))?,
            None => Vec::new(),
        };
        // A plugin that the file has too keeps its place there.
        for plugin in self.plugin {
            if !names.iter().any(|known| known.eq_ignore_ascii_case(plugin)) {
                names.push(plugin.clone());
            }
        }
        if names.is_empty() {
            return Err(Failure::refused("the `plugins.txt` names no plugin"));
        }
        Ok(Some(Plugins {
            data: absolute(data)?,
            names,
            output: None,
            request: None,
        }))
    }

    /// The plugins of either.
    pub fn read(&self, env: &Env) -> Result<Plugins, Failure> {
        if let Some(files) = self.named_files()? {
            return Ok(files);
        }
        let profile = opened_staged(env, self.instance, self.profile)?;
        // Where the output may be does not matter here: nothing is written.
        let plan = profile.plan(&[], true).map_err(Failure::refused)?;
        let request: Request = serde_json::from_value(plan.request)
            .map_err(|error| Failure::internal(error.to_string()))?;
        Ok(Plugins {
            request: Some(request),
            data: plan.data_folder,
            names: plan.plugins,
            output: Some(plan.output_dir),
        })
    }
}
