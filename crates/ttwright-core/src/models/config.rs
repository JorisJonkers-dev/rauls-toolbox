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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_folder_of_each_game_is_below_its_own_folder() {
        let config = InstallConfig {
            fallout3_root: "a".to_owned(),
            falloutnv_root: "b".to_owned(),
            oblivion_root: "c".to_owned(),
            ..InstallConfig::default()
        };
        let folders = [
            config.fallout3_data(),
            config.falloutnv_data(),
            config.oblivion_data(),
        ];
        assert_eq!(
            folders,
            ["a", "b", "c"].map(|root| Path::new(root).join("Data"))
        );
    }
}
