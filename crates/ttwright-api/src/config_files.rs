// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
//! The file-reading side of [`InstallConfig`]: checking the folders it names, and loading and saving it as JSON.
//! The type lives in `ttwright-core`; these methods read and write files, so they sit here.

use anyhow::{Result, bail};
use std::path::Path;
use ttwright_core::models::InstallConfig;

use crate::services::MpiExtractor;

/// Methods of [`InstallConfig`] that read or write files.
pub trait InstallConfigFiles: Sized {
    /// Validate configuration
    fn validate(&self) -> Result<()>;
    /// Load configuration from a JSON file
    fn from_file(config_path: &Path) -> Result<Self>;
    /// Save configuration to a JSON file
    fn save_to_file(&self, config_path: &Path) -> Result<()>;
}

impl InstallConfigFiles for InstallConfig {
    fn validate(&self) -> Result<()> {
        // Validate Fallout 3 path if provided
        if !self.fallout3_root.is_empty() {
            let root = Path::new(&self.fallout3_root);
            if !root.exists() {
                bail!("Fallout 3 directory not found: {}", self.fallout3_root);
            }
            if !root.join("Fallout3.exe").exists() && !root.join("Fallout3").exists() {
                bail!("Fallout3.exe not found in: {}", self.fallout3_root);
            }
        }

        // Validate Fallout New Vegas path if provided
        if !self.falloutnv_root.is_empty() {
            let root = Path::new(&self.falloutnv_root);
            if !root.exists() {
                bail!(
                    "Fallout New Vegas directory not found: {}",
                    self.falloutnv_root
                );
            }
            if !root.join("FalloutNV.exe").exists() && !root.join("FalloutNV").exists() {
                bail!("FalloutNV.exe not found in: {}", self.falloutnv_root);
            }
        }

        // Validate Oblivion path if provided
        if !self.oblivion_root.is_empty() {
            let root = Path::new(&self.oblivion_root);
            if !root.exists() {
                bail!("Oblivion directory not found: {}", self.oblivion_root);
            }
            if !root.join("Oblivion.exe").exists() && !root.join("Oblivion").exists() {
                bail!("Oblivion.exe not found in: {}", self.oblivion_root);
            }
        }

        // Destination path is always required
        if self.destination_path.is_empty() {
            bail!("Destination path is required");
        }

        // MPI package path is always required
        if self.mpi_package_path.is_empty() {
            bail!("MPI package path is required");
        }

        let mpi_path = Path::new(&self.mpi_package_path);
        let is_mpi_file = MpiExtractor::is_mpi_file(mpi_path);
        let is_directory = mpi_path.is_dir();

        if !is_mpi_file
            && !is_directory
            && let Some(message) = MpiExtractor::not_a_package_message(mpi_path)
        {
            bail!("{message}");
        }
        if !is_mpi_file && !is_directory {
            bail!("MPI package not found: {}", self.mpi_package_path);
        }

        // If it's a directory, validate index.json exists
        if is_directory && !mpi_path.join("_package").join("index.json").exists() {
            bail!("index.json not found in MPI package directory (_package/index.json)");
        }

        Ok(())
    }

    fn from_file(config_path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(config_path)?;
        let config: InstallConfig = serde_json::from_str(&json)?;
        Ok(config)
    }

    fn save_to_file(&self, config_path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(config_path, json)?;
        Ok(())
    }
}
