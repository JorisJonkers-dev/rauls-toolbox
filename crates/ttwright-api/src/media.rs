// SPDX-License-Identifier: GPL-3.0-only
//! The seam between the install service and the media work it needs: turning the manifest's assets into files
//! (copying, patching, converting audio, writing archives) and checking the audio parameters a manifest asks for.
//! The service owns these traits; `ttwright-media` implements them and `raul-drivers` wires the two.

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use ttwright_contract::RedirectedFile;
use ttwright_core::models::{Asset, Location};

use crate::app::{CancelToken, Journal};
use crate::services::{LocationResolver, MpiPathIndex, MpiStore, ProcessingStats};

/// Why the audio parameters of an asset are refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioRefusal {
    /// A parameter this build does not implement or whose value it refuses.
    Parameter {
        /// The offending token as written in the manifest, e.g. `-b:100`.
        token: String,
        /// The refusal as the parameter parser words it.
        message: String,
    },
    /// The target file has an extension that is not an audio format this build writes.
    Format {
        /// The lower-case extension of the target file.
        extension: String,
    },
    /// The parameters cannot apply to the target file's format.
    Output {
        /// Why, as the checker words it.
        message: String,
    },
}

/// What one install asks of the media work: everything the asset step needs, gathered once.
pub struct AssetJob<'a> {
    /// Resolves location indices to paths and places every file under the destination.
    pub resolver: LocationResolver,
    /// The folder the package was read into.
    pub mpi_dir: PathBuf,
    /// Where staging files go: the destination, or a folder of its own on a dry run.
    pub work_dir: PathBuf,
    /// The locations of the chosen profile.
    pub locations: &'a [Location],
    /// The archive target locations, which may come from another profile.
    pub bsa_targets: &'a [Location],
    /// Run without writing the package's files.
    pub dry_run: bool,
    /// Checked between assets.
    pub cancel: CancelToken,
    /// Records finished files and archives for `--resume`.
    pub journal: Arc<Journal>,
    /// The package held in memory, when it was read that way.
    pub mpi_store: Option<MpiStore>,
    /// The extracted package's files by case-insensitive path, when there is one.
    pub mpi_index: Option<MpiPathIndex>,
}

/// The asset step of one install, started by [`AssetMedia::start`].
pub trait AssetRun {
    /// The locations whose files go into an archive this run writes.
    fn archive_locations(&self) -> Vec<i32>;

    /// The files of `assets` that are written below the redirect folder instead of the folder the manifest meant.
    fn redirected_assets(&self, assets: &[Asset]) -> Vec<RedirectedFile>;

    /// Process `assets`, telling `progress` `(done, total, message)` as it goes.
    ///
    /// # Errors
    /// A failure that stops the whole step; a failed asset is counted in the returned statistics instead.
    fn process_assets(
        &self,
        assets: &[Asset],
        progress: &(dyn Fn(usize, usize, &str) + Send + Sync),
    ) -> Result<ProcessingStats>;
}

/// What the install service needs from the media work, which an adapter provides.
pub trait AssetMedia {
    /// Prepare the asset step of an install.
    ///
    /// # Errors
    /// The step cannot be prepared: a patcher is missing, an archive target is invalid, or a staging store cannot
    /// be created.
    fn start(&self, job: AssetJob<'_>) -> Result<Box<dyn AssetRun>>;

    /// Check the audio parameters `params` of an asset. `output_extension` is the extension of the target file for
    /// an operation that converts to a named format, and `None` for one that keeps the format.
    ///
    /// # Errors
    /// The first reason the parameters are refused.
    fn check_audio(&self, params: &str, output_extension: Option<&str>)
    -> Result<(), AudioRefusal>;
}
