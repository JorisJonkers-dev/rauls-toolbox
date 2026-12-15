// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Installation configuration and paths
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstallConfig {
    /// Fallout 3 root directory
    #[serde(default)]
    pub fallout3_root: String,
    /// Fallout New Vegas root directory
    #[serde(default)]
    pub falloutnv_root: String,
    /// Oblivion root directory
    #[serde(default)]
    pub oblivion_root: String,
    /// Destination directory for installation output
    #[serde(default)]
    pub destination_path: String,
    /// Path to MPI package file or extracted directory
    #[serde(default)]
    pub mpi_package_path: String,
}

impl InstallConfig {
    /// Get Fallout 3 Data directory
    pub fn fallout3_data(&self) -> PathBuf {
        Path::new(&self.fallout3_root).join("Data")
    }

    /// Get Fallout New Vegas Data directory
    pub fn falloutnv_data(&self) -> PathBuf {
        Path::new(&self.falloutnv_root).join("Data")
    }

    /// Get Oblivion Data directory
    pub fn oblivion_data(&self) -> PathBuf {
        Path::new(&self.oblivion_root).join("Data")
    }

    /// Print configuration summary
    pub fn print_summary(&self) {
        tracing::info!("Installation Configuration:");
        if !self.fallout3_root.is_empty() {
            tracing::info!("  Fallout 3:   {}", self.fallout3_root);
        }
        if !self.falloutnv_root.is_empty() {
            tracing::info!("  Fallout NV:  {}", self.falloutnv_root);
        }
        if !self.oblivion_root.is_empty() {
            tracing::info!("  Oblivion:    {}", self.oblivion_root);
        }
        tracing::info!("  Output:      {}", self.destination_path);
        tracing::info!("  MPI Package: {}", self.mpi_package_path);
    }
}
