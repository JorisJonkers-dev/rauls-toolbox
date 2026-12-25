// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use super::StreamingBsaBuilder;
use crate::services::runtime::Containment;
use anyhow::{Context, Result};
use ba2::tes4::{ArchiveFlags, ArchiveTypes, Version};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tracing::info;

/// Where the archive `name` is written in `dest_dir`.
///
/// # Errors
/// When the path resolves outside the folder, for example through a link of that name.
pub fn archive_output_path(dest_dir: &Path, name: &str) -> Result<PathBuf> {
    let path = dest_dir.join(name);
    Containment::new(dest_dir).check(&path)?;
    Ok(path)
}

/// The name without the prefix that a manifest uses to tell archives apart. It is not part of the file name.
fn strip_bsa_prefix(name: &str) -> &str {
    // Common prefixes used in MPI manifests to identify BSA sources/targets
    // Check case-insensitively
    let name_lower = name.to_lowercase();

    // NOTE: "new " is NOT stripped - it's part of the actual filename (e.g., "New Fallout - Textures2.bsa")
    // Only strip prefixes that are purely internal identifiers
    const PREFIXES: &[&str] = &[
        "ttw ",  // Tale of Two Wastelands internal identifier
        "fo3 ",  // Fallout 3 source identifier
        "fnv ",  // Fallout New Vegas source identifier
        "tes4 ", // Oblivion source identifier
    ];

    for prefix in PREFIXES {
        if name_lower.starts_with(prefix) {
            return &name[prefix.len()..];
        }
    }
    name
}
/// Manages multiple BSA archives being built during installation
/// Uses streaming builders to keep RAM usage low (~5MB vs ~10GB for 50k files)
pub struct BsaWriterManager {
    /// BSA builders keyed by location index
    /// Uses StreamingBsaBuilder for disk-backed storage instead of RAM
    builders: HashMap<i32, (String, StreamingBsaBuilder)>, // (bsa_name, builder)
    /// Directory for staging files (uses output dir, not temp)
    staging_dir: PathBuf,
}

impl BsaWriterManager {
    pub fn new(staging_dir: PathBuf) -> Self {
        Self {
            builders: HashMap::new(),
            staging_dir,
        }
    }

    /// Register a BSA target location
    /// Parameters from manifest:
    /// - archive_type: BSA version (1=v103/Oblivion, 2=v104/FO3+FNV, 3=v105/SSE)
    /// - archive_flags: Header flags
    /// - file_flags: Content type flags
    /// - archive_compressed: Whether to compress files
    pub fn register_bsa(
        &mut self,
        location_index: i32,
        bsa_name: &str,
        archive_type: Option<u16>,
        archive_flags: Option<u32>,
        file_flags: Option<u32>,
        archive_compressed: Option<bool>,
    ) -> Result<()> {
        // Strip common prefixes from BSA name for output filename
        // An archive is always written into the destination, as a file of its own name: never below a folder.
        let output_name = strip_bsa_prefix(bsa_name);
        let output_name = output_name
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(output_name);
        let name_lower = output_name.to_lowercase();

        // Determine version - prioritize name-based detection as it's more reliable
        // Then fall back to archive_type if name doesn't give a clear answer
        let is_oblivion = name_lower.contains("oblivion")
            || name_lower.contains("shiveringisles")
            || name_lower.contains("dlcshiveringisles")
            || name_lower.contains("dlcbattlehorn")
            || name_lower.contains("dlcfrostcrag")
            || name_lower.contains("dlchorse")
            || name_lower.contains("dlcorrery")
            || name_lower.contains("dlcthievesden")
            || name_lower.contains("dlcvilelair")
            || name_lower.contains("knights");

        let version = if is_oblivion {
            Version::v103 // Oblivion
        } else {
            // Use archive_type for non-Oblivion, or default to v104
            match archive_type {
                Some(103) => Version::v103, // Direct version number
                Some(104) => Version::v104,
                Some(105) => Version::v105,
                _ => Version::v104, // Default to FO3/FNV
            }
        };

        // Use manifest flags if provided, otherwise use sensible defaults
        let mut flags = if let Some(f) = archive_flags {
            ArchiveFlags::from_bits_truncate(f)
        } else {
            // Default flags based on game version
            if version == Version::v103 {
                ArchiveFlags::DIRECTORY_STRINGS | ArchiveFlags::FILE_STRINGS
            } else {
                ArchiveFlags::DIRECTORY_STRINGS
                    | ArchiveFlags::FILE_STRINGS
                    | ArchiveFlags::COMPRESSED
                    | ArchiveFlags::RETAIN_DIRECTORY_NAMES
                    | ArchiveFlags::RETAIN_FILE_NAMES
                    | ArchiveFlags::RETAIN_FILE_NAME_OFFSETS
            }
        };

        // Override compression based on manifest's archive_compressed field
        if let Some(compressed) = archive_compressed {
            if compressed {
                flags |= ArchiveFlags::COMPRESSED;
            } else {
                flags &= !ArchiveFlags::COMPRESSED;
            }
        }

        // Use manifest file types if provided, otherwise detect from name
        let types = if let Some(t) = file_flags {
            ArchiveTypes::from_bits_truncate(t as u16)
        } else if name_lower.contains("meshes") {
            ArchiveTypes::MESHES
        } else if name_lower.contains("textures") {
            ArchiveTypes::TEXTURES
        } else if name_lower.contains("menuvoices") {
            ArchiveTypes::MENUS | ArchiveTypes::VOICES
        } else if name_lower.contains("voices") {
            ArchiveTypes::VOICES
        } else if name_lower.contains("sound") {
            ArchiveTypes::SOUNDS
        } else {
            // Default to MISC for main, misc, or unrecognized types
            ArchiveTypes::MISC
        };

        // Create streaming builder (writes to staging file in output dir, not temp)
        let builder = StreamingBsaBuilder::with_settings(&self.staging_dir, flags, types, version)
            .with_context(|| format!("Failed to create streaming BSA builder for {}", bsa_name))?;

        // Get version string for logging
        let version_str = match version {
            Version::v103 => "v103 (Oblivion)",
            Version::v104 => "v104 (FO3/FNV)",
            Version::v105 => "v105 (SSE)",
        };

        info!(
            "Registered BSA target: Location[{}] = {} -> {} [{}, flags=0x{:x}, types=0x{:x}]",
            location_index,
            bsa_name,
            output_name,
            version_str,
            flags.bits(),
            types.bits()
        );

        self.builders
            .insert(location_index, (output_name.to_string(), builder));
        Ok(())
    }

    /// Check if a location is a registered BSA target
    pub fn is_bsa_location(&self, location_index: i32) -> bool {
        self.builders.contains_key(&location_index)
    }

    /// Get all registered BSA location indices
    pub fn bsa_location_indices(&self) -> Vec<i32> {
        self.builders.keys().copied().collect()
    }

    /// Get the output name for a BSA location
    pub fn bsa_name(&self, location_index: i32) -> Option<&str> {
        self.builders
            .get(&location_index)
            .map(|(name, _)| name.as_str())
    }

    /// Add a file to a BSA (thread-safe, writes to disk immediately)
    pub fn add_file(&self, location_index: i32, file_path: &str, data: Vec<u8>) -> Result<()> {
        let (_, builder) = self
            .builders
            .get(&location_index)
            .ok_or_else(|| anyhow::anyhow!("Location {} is not a BSA target", location_index))?;

        builder.add_file(file_path, data)
    }

    /// Take a builder out of the manager for independent building.
    /// Returns (bsa_name, builder) if the location exists and has files.
    pub fn take_builder(&mut self, location_index: i32) -> Option<(String, StreamingBsaBuilder)> {
        self.builders
            .remove(&location_index)
            .filter(|(_, b)| !b.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::BsaHandler;
    use ttwright_testkit::TempDir;

    /// Register `name` with the settings of a manifest, build it with one file, and give its name and its bytes.
    fn built(
        name: &str,
        kind: Option<u16>,
        flags: Option<u32>,
        packed: Option<bool>,
    ) -> (String, Vec<u8>) {
        let dir = TempDir::new("writer");
        let mut manager = BsaWriterManager::new(dir.path().to_path_buf());
        manager
            .register_bsa(7, name, kind, flags, None, packed)
            .unwrap();
        assert!(manager.is_bsa_location(7) && !manager.is_bsa_location(0));
        assert_eq!(manager.bsa_location_indices(), [7]);
        manager
            .add_file(7, r"text\a.txt", vec![b'a'; 4096])
            .unwrap();
        assert!(manager.add_file(0, "a", Vec::new()).is_err());
        let output = manager.bsa_name(7).unwrap().to_owned();
        let (name, builder) = manager.take_builder(7).unwrap();
        assert_eq!(name, output);
        let path = archive_output_path(dir.path(), &name).unwrap();
        builder.build(&path).unwrap();
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(
            BsaHandler::extract_from_bytes(&bytes, "text/a.txt").unwrap(),
            [b'a'; 4096]
        );
        (name, bytes)
    }

    /// The version field of the header.
    fn version(bytes: &[u8]) -> u32 {
        u32::from_le_bytes(bytes[4..8].try_into().unwrap())
    }

    #[test]
    fn an_archive_gets_its_file_name_without_the_mark_and_the_folders_of_the_manifest() {
        for (given, name) in [
            ("TTW Synthetic - Main.bsa", "Synthetic - Main.bsa"),
            ("New Synthetic.bsa", "New Synthetic.bsa"),
            (r"C:\elsewhere\Synthetic.bsa", "Synthetic.bsa"),
            ("../../Synthetic.bsa", "Synthetic.bsa"),
        ] {
            assert_eq!(built(given, None, None, None).0, name);
        }
    }

    #[test]
    fn the_version_comes_from_the_name_of_an_oblivion_archive_or_from_the_manifest() {
        assert_eq!(version(&built("Synthetic.bsa", None, None, None).1), 104);
        assert_eq!(
            version(&built("Synthetic.bsa", Some(105), None, None).1),
            105
        );
        assert_eq!(
            version(&built("Oblivion - Main.bsa", Some(104), None, None).1),
            103
        );
    }

    #[test]
    fn the_manifest_says_whether_the_files_are_packed() {
        let packed = built("Synthetic.bsa", None, Some(0x3), Some(true)).1;
        let plain = built("Synthetic.bsa", None, Some(0x7), Some(false)).1;
        assert!(packed.len() < 1024 && plain.len() > 4096);
    }

    #[test]
    fn an_archive_without_files_is_not_built() {
        let dir = TempDir::new("writer-empty");
        let mut manager = BsaWriterManager::new(dir.path().to_path_buf());
        manager
            .register_bsa(1, "Synthetic.bsa", None, None, None, None)
            .unwrap();
        assert!(manager.take_builder(1).is_none() && manager.take_builder(1).is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_destination_is_not_written_through() {
        let dir = TempDir::new("writer-link");
        let destination = dir.join("out");
        std::fs::create_dir_all(&destination).unwrap();
        std::os::unix::fs::symlink(dir.join("elsewhere.bsa"), destination.join("Out.bsa")).unwrap();
        assert!(archive_output_path(&destination, "Out.bsa").is_err());
        assert!(archive_output_path(&destination, "Other.bsa").is_ok());
    }
}
