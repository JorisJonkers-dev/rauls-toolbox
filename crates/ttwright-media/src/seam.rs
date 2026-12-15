// SPDX-License-Identifier: GPL-3.0-only
//! The implementation of the install service's media seam: [`ttwright_api::media::AssetMedia`].

use std::sync::Arc;

use anyhow::Result;
use ttwright_api::media::{AssetJob, AssetMedia, AssetRun, AudioRefusal};
use ttwright_api::services::ProcessingStats;
use ttwright_contract::RedirectedFile;
use ttwright_core::models::Asset;

use crate::processing::{AssetProcessor, AudioFormat, AudioProcessor, XdeltaManager};

/// The media work of an install, done with the audio, patch and archive code of this crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct Media;

struct Run(AssetProcessor);

impl AssetRun for Run {
    fn archive_locations(&self) -> Vec<i32> {
        self.0.archive_locations()
    }

    fn redirected_assets(&self, assets: &[Asset]) -> Vec<RedirectedFile> {
        self.0.redirected_assets(assets)
    }

    fn process_assets(
        &self,
        assets: &[Asset],
        progress: &(dyn Fn(usize, usize, &str) + Send + Sync),
    ) -> Result<ProcessingStats> {
        self.0
            .process_assets_streaming_with_callback(assets, progress)
    }
}

impl AssetMedia for Media {
    fn start(&self, job: AssetJob<'_>) -> Result<Box<dyn AssetRun>> {
        let xdelta = XdeltaManager::ensure_available(job.work_dir.clone())?;
        let mut processor = AssetProcessor::new(
            job.resolver,
            xdelta,
            job.mpi_dir,
            job.work_dir,
            job.locations,
            job.bsa_targets,
        )?
        .with_dry_run(job.dry_run)
        .with_cancel(job.cancel)
        .with_journal(Arc::clone(&job.journal));
        if let Some(store) = job.mpi_store {
            processor = processor.with_mpi_store(store);
        }
        if let Some(index) = job.mpi_index {
            processor = processor.with_mpi_index(index);
        }
        Ok(Box::new(Run(processor)))
    }

    fn check_audio(
        &self,
        params: &str,
        output_extension: Option<&str>,
    ) -> Result<(), AudioRefusal> {
        let processor =
            AudioProcessor::new()
                .with_params(params)
                .map_err(|e| AudioRefusal::Parameter {
                    message: e.to_string(),
                    token: e.token,
                })?;
        let Some(extension) = output_extension else {
            return Ok(());
        };
        let Some(format) = AudioFormat::from_extension(extension) else {
            return Err(AudioRefusal::Format {
                extension: extension.to_owned(),
            });
        };
        processor
            .check_output(format)
            .map_err(|e| AudioRefusal::Output {
                message: e.to_string(),
            })
    }
}
