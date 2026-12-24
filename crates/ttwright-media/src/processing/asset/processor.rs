// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tracing::{info, warn};

use super::stats::OpType;
use crate::processing::XdeltaManager;
use ttwright_api::app::{CancelToken, Journal};
use ttwright_api::services::{
    BsaWriterManager, ERRORS_KEPT, LocationResolver, MpiPathIndex, MpiStore, ProcessingStats,
    archive_key, archive_output_path, entry_key,
};
use ttwright_core::models::{Asset, Location};

/// Processes assets from TTW manifest (thread-safe)
pub struct AssetProcessor {
    pub(super) resolver: Arc<LocationResolver>,
    pub(super) bsa_writer: Arc<Mutex<BsaWriterManager>>,
    pub(super) xdelta: Arc<XdeltaManager>,
    /// In-memory MPI package (if loaded). Used for instant file lookups.
    pub(super) mpi_store: Option<Arc<MpiStore>>,
    /// Extracted MPI files keyed by normalized, case-insensitive path.
    pub(super) mpi_index: Option<Arc<MpiPathIndex>>,
    pub(super) mpi_dir: PathBuf,
    pub(super) dest_dir: PathBuf,
    pub(super) dry_run: bool,
    /// Checked between assets; a cancelled run stops and leaves the journal to resume from.
    pub(super) cancel: CancelToken,
    /// Finished loose files and archives, for `--resume`.
    pub(super) journal: Arc<Journal>,
}

impl AssetProcessor {
    pub fn new(
        resolver: LocationResolver,
        xdelta: XdeltaManager,
        mpi_dir: PathBuf,
        dest_dir: PathBuf,
        locations: &[Location],
        bsa_targets: &[Location], // Separate BSA target locations (may come from different profile)
    ) -> Result<Self> {
        let mut bsa_writer = BsaWriterManager::new(dest_dir.clone());

        let mut type_counts = std::collections::HashMap::new();
        for loc in locations.iter() {
            *type_counts.entry(loc.loc_type).or_insert(0) += 1;
        }
        tracing::info!("\nLocation type counts: {:?}", type_counts);

        // Build a mapping from BSA name to location index in the main locations array
        // This is needed because assets reference location indices, not names
        let mut bsa_name_to_index: HashMap<String, i32> = HashMap::new();
        for (i, loc) in locations.iter().enumerate() {
            let name = loc.name.as_deref().unwrap_or("");
            if name.starts_with("NEW ") || name.to_lowercase().ends_with(".bsa") {
                bsa_name_to_index.insert(name.to_lowercase(), i as i32);
            }
        }

        // Register BSA targets using the proper configuration from bsa_targets
        // These may come from a different profile (e.g., Profile 1 for Windows)
        // but the location indices are matched by name to the current profile
        if !bsa_targets.is_empty() {
            tracing::info!(
                "\nRegistering {} BSA targets with manifest flags:",
                bsa_targets.len()
            );
            for bsa_loc in bsa_targets {
                let name = bsa_loc.name.as_deref().unwrap_or("");
                let value = bsa_loc.value.as_deref().unwrap_or("");

                // Find matching location index in the main profile
                let name_lower = name.to_lowercase();
                let location_idx =
                    bsa_name_to_index
                        .get(&name_lower)
                        .copied()
                        .unwrap_or_else(|| {
                            // Try without "NEW " prefix
                            let stripped = name
                                .strip_prefix("NEW ")
                                .map(|s| s.to_lowercase())
                                .unwrap_or_else(|| name_lower.clone());
                            bsa_name_to_index.get(&stripped).copied().unwrap_or(-1)
                        });

                if location_idx >= 0 {
                    // Extract filename from Value path for the output name
                    let normalized = value.replace('\\', "/");
                    let bsa_filename = normalized.rsplit('/').next().unwrap_or(&normalized);

                    tracing::info!(
                        "  BSA: {} -> loc[{}] type={:?} flags={:?} types={:?} compressed={:?}",
                        bsa_filename,
                        location_idx,
                        bsa_loc.archive_type,
                        bsa_loc.archive_flags,
                        bsa_loc.files_flags,
                        bsa_loc.archive_compressed
                    );

                    bsa_writer.register_bsa(
                        location_idx,
                        bsa_filename,
                        bsa_loc.archive_type,
                        bsa_loc.archive_flags,
                        bsa_loc.files_flags,
                        bsa_loc.archive_compressed,
                    )?;
                }
            }
        } else {
            // Fallback: detect BSA targets from main locations array
            tracing::info!("\nNo separate BSA targets provided, detecting from locations...");
            for (i, loc) in locations.iter().enumerate() {
                let name = loc.name.as_deref().unwrap_or("");
                let value = loc.value.as_deref().unwrap_or("");

                let is_bsa_name = name.to_lowercase().ends_with(".bsa");
                let is_bsa_value = value.to_lowercase().ends_with(".bsa");
                let has_new_prefix = name.starts_with("NEW ") || name.starts_with("new ");

                // Format 1: Type 0 with .bsa in NAME (TTW 3.4 style)
                if loc.loc_type == 0 && is_bsa_name {
                    bsa_writer.register_bsa(
                        i as i32,
                        name,
                        loc.archive_type,
                        loc.archive_flags,
                        loc.files_flags,
                        loc.archive_compressed,
                    )?;
                }
                // Format 2: Type 2 with .bsa in VALUE (original MPI format)
                else if loc.loc_type == 2 && is_bsa_value {
                    let normalized = value.replace('\\', "/");
                    let bsa_name = normalized.rsplit('/').next().unwrap_or(&normalized);
                    bsa_writer.register_bsa(
                        i as i32,
                        bsa_name,
                        loc.archive_type,
                        loc.archive_flags,
                        loc.files_flags,
                        loc.archive_compressed,
                    )?;
                }
                // Format 3: Type 1 with "NEW " prefix
                else if loc.loc_type == 1 && has_new_prefix && is_bsa_value {
                    bsa_writer.register_bsa(
                        i as i32,
                        name,
                        loc.archive_type,
                        loc.archive_flags,
                        loc.files_flags,
                        loc.archive_compressed,
                    )?;
                }
            }
        }

        Ok(Self {
            resolver: Arc::new(resolver),
            bsa_writer: Arc::new(Mutex::new(bsa_writer)),
            xdelta: Arc::new(xdelta),
            mpi_store: None,
            mpi_index: None,
            mpi_dir,
            dest_dir,
            dry_run: false,
            cancel: CancelToken::new(),
            journal: Arc::new(Journal::in_memory()),
        })
    }

    /// The locations whose files go into an archive (BSA) this processor writes.
    pub fn archive_locations(&self) -> Vec<i32> {
        self.bsa_writer
            .lock()
            .map(|w| w.bsa_location_indices())
            .unwrap_or_default()
    }

    /// Stop between assets when `cancel` is set.
    pub fn with_cancel(mut self, cancel: CancelToken) -> Self {
        self.cancel = cancel;
        self
    }

    /// Record finished loose files and archives in `journal`.
    pub fn with_journal(mut self, journal: Arc<Journal>) -> Self {
        self.journal = journal;
        self
    }

    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    /// Attach an in-memory MPI store for instant file lookups.
    pub fn with_mpi_store(mut self, store: MpiStore) -> Self {
        self.mpi_store = Some(Arc::new(store));
        self
    }

    /// Attach an index for case-insensitive extracted MPI file lookups.
    pub fn with_mpi_index(mut self, index: MpiPathIndex) -> Self {
        self.mpi_index = Some(Arc::new(index));
        self
    }

    /// Do `assets`: first those that read an archive of a game, one archive after the other, then those that read a
    /// folder or the package, each group on all cores. An archive of the destination is built on a thread of its own as
    /// soon as its last file is staged. `callback` gets how many assets are done, how many there are, and a message.
    ///
    /// Every asset ends as a success or as a failure, unless the run is cancelled. An archive with a file that failed
    /// is not built: the journal would call it done, and a resumed install would leave the file out.
    ///
    /// # Errors
    /// When the thread that builds the archives cannot be started, or ended early.
    pub fn process_assets<F>(&self, assets: &[Asset], callback: F) -> Result<ProcessingStats>
    where
        F: Fn(usize, usize, &str) + Send + Sync,
    {
        let run = AssetsRun {
            total: assets.len(),
            callback,
            success: AtomicUsize::new(0),
            failed: AtomicUsize::new(0),
            errors: Mutex::new(Vec::new()),
        };
        let mut by_archive: HashMap<PathBuf, Vec<&Asset>> = HashMap::new();
        let mut others: Vec<&Asset> = Vec::new();
        for asset in assets {
            // A new file comes from the package, whatever the manifest gives as its source location.
            let new = OpType::from_i32(asset.op_type) == Some(OpType::New);
            if new || !self.resolver.is_bsa_location(asset.source_loc) {
                others.push(asset);
                continue;
            }
            match self.resolver.get_bsa_path(asset.source_loc) {
                Ok(archive) => by_archive.entry(archive).or_default().push(asset),
                Err(e) => run.asset_failed(asset, &e),
            }
        }
        let staging = {
            let writer = self
                .bsa_writer
                .lock()
                .map_err(|_| anyhow::anyhow!("BSA writer lock poisoned"))?;
            Staging::new(
                assets
                    .iter()
                    .filter(|a| writer.is_bsa_location(a.target_loc)),
            )
        };

        let (ready, to_build) = crossbeam_channel::unbounded::<i32>();
        let built = std::thread::scope(|scope| {
            let builder = std::thread::Builder::new()
                .name("bsa-builder".into())
                .spawn_scoped(scope, || self.build_archives(&to_build, &run))
                .context("Failed to spawn BSA builder thread")?;

            // The largest archive first: its files are ready earliest, and the end of the run is even.
            let mut by_archive: Vec<_> = by_archive.into_iter().collect();
            by_archive.sort_by_key(|(archive, _)| {
                std::cmp::Reverse(fs::metadata(archive).map_or(0, |m| m.len()))
            });
            let archives = by_archive.len();
            run.tell(&format!("Processing {archives} BSAs..."));
            let done = |asset: &Asset, result: Result<()>| {
                match result {
                    Ok(()) => {
                        run.success.fetch_add(1, Ordering::Relaxed);
                        if !staging.is_archive(asset.target_loc) {
                            self.journal.record_asset(asset.index);
                        } else if staging.staged(asset.target_loc) {
                            // The receiver lives until this sender is dropped.
                            let _ = ready.send(asset.target_loc);
                        }
                    }
                    Err(e) => run.asset_failed(asset, &e),
                }
            };
            for (at, (archive, wanted)) in by_archive.into_iter().enumerate() {
                if self.cancel.is_cancelled() {
                    break;
                }
                let name = archive
                    .file_name()
                    .map_or_else(|| "unknown".into(), |n| n.to_string_lossy());
                let place = format!("BSA {}/{archives}", at + 1);
                run.tell(&format!("{place}: {name} ({} files)", wanted.len()));
                self.process_archive(&archive, wanted, &run, &|asset, result| {
                    done(asset, result);
                    run.tell_now_and_then(&place);
                });
            }
            if !others.is_empty() {
                run.tell("Processing directory assets...");
            }
            others.par_iter().for_each(|asset| {
                if !self.cancel.is_cancelled() {
                    done(asset, self.process_asset(asset));
                    run.tell_now_and_then("Processing loose files");
                }
            });
            drop(ready);
            builder
                .join()
                .map_err(|_| anyhow::anyhow!("BSA builder thread panicked"))
        })?;

        let cancelled = self.cancel.is_cancelled();
        let mut left_out = 0;
        if !cancelled && !self.dry_run {
            let writer = self
                .bsa_writer
                .lock()
                .map_err(|_| anyhow::anyhow!("BSA writer lock poisoned"))?;
            for (location, missing, expected) in staging.incomplete() {
                left_out += 1;
                let name = writer.bsa_name(location).unwrap_or("an archive");
                run.note(format!(
                    "{name} was not written: {missing} of its {expected} files failed"
                ));
            }
        }
        let (success, failed) = (run.success.into_inner(), run.failed.into_inner());
        if failed > 0 {
            warn!("Processing complete: {success} succeeded, {failed} failed");
        }
        Ok(ProcessingStats {
            success,
            failed,
            bsa_success: built.success,
            bsa_failed: built.failed + left_out,
            errors: run
                .errors
                .into_inner()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            cancelled,
        })
    }

    /// Do the assets `wanted` that read the archive of a game at `path`, on all cores. `done` gets each asset with how
    /// it ended.
    fn process_archive<F>(
        &self,
        path: &Path,
        wanted: Vec<&Asset>,
        run: &AssetsRun<F>,
        done: &(dyn Fn(&Asset, Result<()>) + Sync),
    ) where
        F: Fn(usize, usize, &str) + Send + Sync,
    {
        use ba2::tes4::{Archive, ArchiveOptions, File, FileCompressionOptions};
        use ba2::{ByteSlice, Reader};

        let opened: Result<(Archive<'_>, ArchiveOptions), _> = Archive::read(path);
        let (archive, options) = match opened {
            Ok(opened) => opened,
            Err(e) => {
                run.failed.fetch_add(wanted.len(), Ordering::Relaxed);
                run.note(format!(
                    "{}: the archive cannot be opened, and {} files are read from it: {e:#}",
                    path.display(),
                    wanted.len()
                ));
                return;
            }
        };
        let compression = FileCompressionOptions::from(&options);

        let mut by_path: HashMap<String, Vec<&Asset>> = HashMap::new();
        for asset in wanted {
            by_path
                .entry(archive_key(&asset.source_path))
                .or_default()
                .push(asset);
        }
        let mut found: Vec<(Vec<&Asset>, &File<'_>)> = Vec::new();
        for (folder_name, folder) in &archive {
            for (name, file) in folder {
                let key = entry_key(folder_name.name().as_bytes(), name.name().as_bytes());
                if let Some(assets) = by_path.remove(&key) {
                    found.push((assets, file));
                }
            }
        }
        for asset in by_path.into_values().flatten() {
            done(
                asset,
                Err(anyhow::anyhow!(
                    "{} does not hold this file",
                    path.display()
                )),
            );
        }
        found.par_iter().for_each(|(assets, file)| {
            if self.cancel.is_cancelled() {
                return;
            }
            let data = if file.is_decompressed() {
                Ok(file.as_bytes().to_vec())
            } else {
                file.decompress(&compression)
                    .map(|unpacked| unpacked.as_bytes().to_vec())
            };
            for asset in assets {
                done(
                    asset,
                    match &data {
                        Ok(data) => self.process_asset_with_data(asset, data),
                        Err(e) => Err(anyhow::anyhow!("decompression failed: {e:#}")),
                    },
                );
            }
        });
    }

    /// Build each archive of the destination whose location arrives in `to_build`, until no more can come.
    fn build_archives<F>(
        &self,
        to_build: &crossbeam_channel::Receiver<i32>,
        run: &AssetsRun<F>,
    ) -> Built {
        let mut built = Built::default();
        for location in to_build {
            if self.cancel.is_cancelled() {
                continue;
            }
            let taken = match self.bsa_writer.lock() {
                Ok(mut writer) => writer.take_builder(location),
                Err(_) => {
                    run.note("BSA writer lock poisoned".to_owned());
                    built.failed += 1;
                    continue;
                }
            };
            let Some((name, builder)) = taken else {
                continue;
            };
            let files = builder.file_count();
            info!("Building {name} ({files} files)");
            match archive_output_path(&self.dest_dir, &name).and_then(|to| builder.build(&to)) {
                Ok(()) => {
                    built.success += 1;
                    self.journal.record_archive(location);
                    info!("Built {name}");
                }
                Err(e) => {
                    built.failed += 1;
                    run.note(format!("{name} was not written: {e:#}"));
                }
            }
        }
        built
    }
}

/// How many archives of the destination were written, and how many could not be.
#[derive(Default)]
struct Built {
    success: usize,
    failed: usize,
}

/// The counts and the messages of one run over the assets, shared by its threads.
struct AssetsRun<F> {
    total: usize,
    callback: F,
    success: AtomicUsize,
    failed: AtomicUsize,
    errors: Mutex<Vec<String>>,
}

impl<F> AssetsRun<F> {
    /// Keep `message` for the report of the install.
    fn note(&self, message: String) {
        warn!("{message}");
        let mut errors = self
            .errors
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if errors.len() < ERRORS_KEPT {
            errors.push(message);
        }
    }

    fn asset_failed(&self, asset: &Asset, reason: &anyhow::Error) {
        self.failed.fetch_add(1, Ordering::Relaxed);
        self.note(format!(
            "{} (op={}): {reason:#}",
            asset.source_path, asset.op_type
        ));
    }
}

impl<F: Fn(usize, usize, &str)> AssetsRun<F> {
    fn done(&self) -> usize {
        self.success.load(Ordering::Relaxed) + self.failed.load(Ordering::Relaxed)
    }

    fn tell(&self, message: &str) {
        (self.callback)(self.done(), self.total, message);
    }

    /// Tell about the first assets, every hundredth and the last: an install has tens of thousands.
    fn tell_now_and_then(&self, message: &str) {
        let done = self.done();
        if done <= 5 || done.is_multiple_of(100) || done == self.total {
            (self.callback)(done, self.total, message);
        }
    }
}

/// How many files each archive of the destination gets in this run, and how many are staged.
struct Staging(HashMap<i32, (usize, AtomicUsize)>);

impl Staging {
    fn new<'a>(for_archives: impl Iterator<Item = &'a Asset>) -> Self {
        let mut counts: HashMap<i32, (usize, AtomicUsize)> = HashMap::new();
        for asset in for_archives {
            counts.entry(asset.target_loc).or_default().0 += 1;
        }
        Self(counts)
    }

    fn is_archive(&self, location: i32) -> bool {
        self.0.contains_key(&location)
    }

    /// Count a staged file. True for the last one: the archive can be built.
    fn staged(&self, location: i32) -> bool {
        self.0.get(&location).is_some_and(|(expected, staged)| {
            staged.fetch_add(1, Ordering::Relaxed) + 1 == *expected
        })
    }

    /// The archives that miss files: the location, how many are missing and how many it should have.
    fn incomplete(&self) -> Vec<(i32, usize, usize)> {
        let mut left: Vec<_> = self
            .0
            .iter()
            .map(|(location, (expected, staged))| {
                (
                    *location,
                    expected - staged.load(Ordering::Relaxed),
                    *expected,
                )
            })
            .filter(|(_, missing, _)| *missing > 0)
            .collect();
        left.sort_unstable();
        left
    }
}

#[cfg(test)]
#[path = "processor_tests.rs"]
mod tests;
