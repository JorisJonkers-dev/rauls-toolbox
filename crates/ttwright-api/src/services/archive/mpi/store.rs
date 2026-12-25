// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use anyhow::{Context, Result};
use ba2::tes4::{Archive, ArchiveOptions, File, FileCompressionOptions};
use nvdata_bsa::installer_archive::{open_bytes, open_file};
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::Path;

use super::{
    LARGEST_FILE, MANIFEST_NAMES, TooLarge, normalize_mpi_path, package_files, stated_len,
    unpack_file,
};

/// In-memory MPI package store.
///
/// Holds all extracted files in a HashMap for instant lookups, avoiding a
/// 27k+ file extraction pass and case-insensitive filesystem crawling.
pub struct MpiStore {
    /// Files stored by lowercase normalized path -> data
    files: HashMap<String, Vec<u8>>,
    /// Total bytes stored
    total_bytes: usize,
}

impl MpiStore {
    /// Load an MPI file entirely into memory, whatever it takes. [`Self::load_within`] keeps to a limit.
    ///
    /// # Errors
    /// When the package is not there, cannot be opened or is damaged, or a file does not unpack.
    pub fn load(mpi_path: &Path) -> Result<Self> {
        let (archive, options) = Self::open(mpi_path)?;
        Self::from_archive(&archive, &options, |_| LARGEST_FILE)
    }

    /// Load an MPI file into memory when its files take `room` bytes there at most.
    ///
    /// Gives `None` when they take more by the file table of the package, and also when a file turns out to be larger
    /// than the table says: then nobody knows how much memory the package needs. No more than `room` is used to find out.
    ///
    /// # Errors
    /// Those of [`Self::load`].
    pub fn load_within(mpi_path: &Path, room: u64) -> Result<Option<Self>> {
        let (archive, options) = Self::open(mpi_path)?;
        let needed = package_files(&archive).map(|(_, file)| stated_len(file));
        if needed.fold(0, u64::saturating_add) > room {
            return Ok(None);
        }
        match Self::from_archive(&archive, &options, |file| {
            stated_len(file).min(LARGEST_FILE)
        }) {
            Err(error)
                if error
                    .downcast_ref::<TooLarge>()
                    .is_some_and(|TooLarge(most)| *most < LARGEST_FILE) =>
            {
                Ok(None)
            }
            loaded => loaded.map(Some),
        }
    }

    fn open(mpi_path: &Path) -> Result<(Archive<'static>, ArchiveOptions)> {
        if !mpi_path.exists() {
            anyhow::bail!("MPI file not found: {}", mpi_path.display());
        }

        tracing::info!(
            "\nReading the MPI package {}",
            mpi_path.file_name().unwrap_or_default().to_string_lossy()
        );

        open_file(mpi_path)
            .with_context(|| format!("Failed to open MPI archive {}", mpi_path.display()))
    }

    /// Read an MPI package held in memory.
    ///
    /// # Errors
    /// When the bytes are not an MPI (TES4 archive) at all, its file table is damaged, or a file does not unpack.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let (archive, options) = open_bytes(bytes).context("Failed to open MPI archive")?;
        Self::from_archive(&archive, &options, |_| LARGEST_FILE)
    }

    /// Unpack every file; `most` says how large each may be.
    fn from_archive(
        archive: &Archive<'_>,
        options: &ArchiveOptions,
        most: impl Fn(&File<'_>) -> u64 + Sync,
    ) -> Result<Self> {
        let compression = FileCompressionOptions::from(options);
        let entries: Vec<_> = package_files(archive).collect();
        tracing::info!("  {} files in archive, decompressing...", entries.len());
        // One file that does not unpack stops the install: without it the result would be incomplete.
        let files: HashMap<String, Vec<u8>> = entries
            .par_iter()
            .map(|(path, file)| {
                Ok((
                    normalize_mpi_path(path),
                    unpack_file(path, file, &compression, most(file))?,
                ))
            })
            .collect::<Result<_>>()?;
        let store = Self {
            total_bytes: files.values().map(Vec::len).sum(),
            files,
        };
        tracing::info!(
            "  MPI loaded: {} files, {:.1} MB in memory",
            store.files.len(),
            store.total_bytes as f64 / 1024.0 / 1024.0
        );
        Ok(store)
    }

    /// Get a file by path (case-insensitive, handles both / and \ separators).
    pub fn get(&self, path: &str) -> Option<&[u8]> {
        let normalized = normalize_mpi_path(path);
        self.files.get(&normalized).map(|v| v.as_slice())
    }

    /// Get the manifest file (tries common locations).
    pub fn get_manifest(&self) -> Option<&[u8]> {
        MANIFEST_NAMES.iter().find_map(|name| self.get(name))
    }

    /// Total bytes stored in memory.
    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    /// Number of files stored.
    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

#[cfg(test)]
mod tests {
    use super::MpiStore;
    use crate::services::BsaBuilder;

    #[test]
    fn a_package_in_memory_reads_back_case_insensitively() {
        let mut builder = BsaBuilder::new();
        builder.add_file(
            "_package\\index.json",
            br#"{"Package":{"Title":"Synthetic"}}"#.to_vec(),
        );
        builder.add_file("data/Synthetic.esm.xd3", vec![1, 2, 3]);
        let store = MpiStore::from_bytes(&builder.build_to_bytes().unwrap()).unwrap();
        assert_eq!(store.file_count(), 2);
        assert_eq!(store.total_bytes(), 33 + 3);
        assert_eq!(store.get("DATA\\synthetic.ESM.xd3"), Some(&[1u8, 2, 3][..]));
        assert!(store.get_manifest().unwrap().starts_with(b"{\"Package\""));
        assert!(store.get("data/other").is_none());
    }

    #[test]
    fn garbage_is_not_a_package() {
        assert!(MpiStore::from_bytes(b"BSA\0garbage").is_err());
        assert!(MpiStore::from_bytes(&[]).is_err());
    }
}

#[cfg(test)]
mod disk_tests {
    use super::MpiStore;
    use crate::services::{BsaBuilder, MpiExtractor};

    #[test]
    fn a_damaged_package_is_an_error_that_names_the_file_and_the_damage() {
        let dir = nvdata_testkit::TempDir::new("mpi-damaged");
        let mut builder = BsaBuilder::new();
        builder.add_file("_package/index.json", b"{}".to_vec());
        let mut bytes = builder.build_to_bytes().unwrap();
        // The size of the only file: behind the header, one folder record, the folder name and the hash of the file.
        let size_at = 36 + 16 + 1 + "_package\0".len() + 8;
        bytes[size_at..size_at + 4].copy_from_slice(&0u32.to_le_bytes());
        nvdata_testkit::write_file(dir.path(), "made-up.mpi", &bytes);
        let path = dir.path().join("made-up.mpi");

        let loaded = MpiStore::load(&path).err().unwrap();
        let extracted = MpiExtractor::extract_to(&path, &dir.path().join("out")).unwrap_err();
        let read = crate::services::read_manifest(&path).unwrap_err();
        for error in [loaded, extracted, read] {
            let text = format!("{error:#}");
            assert!(text.contains(&path.display().to_string()), "{text}");
            assert!(text.contains("the file is damaged"), "{text}");
        }
        assert!(!dir.path().join("out").exists());
    }

    /// A package with the manifest and one more file, whose data is damaged.
    fn with_a_damaged_file() -> Vec<u8> {
        // Bytes without a pattern, so that they stand in the packed data as they are and can be found there.
        let mut state = 1_u32;
        let content: Vec<u8> = std::iter::repeat_with(|| {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            state.to_be_bytes()[0]
        })
        .take(4096)
        .collect();
        let mut builder = BsaBuilder::new();
        builder.add_file("_package/index.json", b"{}".to_vec());
        builder.add_file("text/synthetic.txt", content.clone());
        let mut bytes = builder.build_to_bytes().unwrap();
        let at = bytes
            .windows(16)
            .position(|part| part == &content[2000..2016])
            .unwrap();
        bytes[at] ^= 0x55;
        bytes
    }

    #[test]
    fn a_file_that_does_not_unpack_stops_the_package_and_is_named() {
        let dir = nvdata_testkit::TempDir::new("mpi-damaged-file");
        let bytes = with_a_damaged_file();
        nvdata_testkit::write_file(dir.path(), "made-up.mpi", &bytes);
        let path = dir.path().join("made-up.mpi");
        let out = dir.path().join("out");
        for error in [
            MpiStore::from_bytes(&bytes).err().unwrap(),
            MpiStore::load(&path).err().unwrap(),
            MpiExtractor::extract_to(&path, &out).unwrap_err(),
        ] {
            let text = format!("{error:#}");
            assert!(
                text.contains("`text/synthetic.txt` in the package"),
                "{text}"
            );
            assert!(text.contains("the file is damaged"), "{text}");
        }
        assert!(
            !out.exists(),
            "a package that did not unpack leaves nothing"
        );
        // The manifest alone is whole.
        assert_eq!(crate::services::read_manifest(&path).unwrap(), b"{}");
    }

    #[test]
    fn a_package_on_disk_loads_like_one_in_memory() {
        let dir = std::env::temp_dir().join(format!("ttwright_mpi_store_{}", std::process::id()));
        let path = dir.join("synthetic.mpi");
        let mut builder = BsaBuilder::new();
        builder.add_file("_package/index.json", b"{}".to_vec());
        builder.build(&path).unwrap();
        let store = MpiStore::load(&path).unwrap();
        assert_eq!(store.get_manifest(), Some(&b"{}"[..]));
        assert!(MpiStore::load(&dir.join("missing.mpi")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_package_is_loaded_when_there_is_room_for_its_unpacked_files() {
        let dir = nvdata_testkit::TempDir::new("mpi-room");
        let path = dir.path().join("made-up.mpi");
        let mut builder = BsaBuilder::new();
        builder.add_file("_package/index.json", b"{}".to_vec());
        builder.add_file("text/long.txt", vec![b'x'; 10_000]);
        builder.build(&path).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() < 5_000);
        let loaded = MpiStore::load_within(&path, 10_002).unwrap().unwrap();
        assert_eq!(loaded.total_bytes(), 10_002);
        assert!(MpiStore::load_within(&path, 10_001).unwrap().is_none());
        assert!(MpiStore::load_within(&dir.path().join("none.mpi"), 1).is_err());
    }

    #[test]
    fn a_package_that_is_larger_than_its_table_says_is_not_loaded_within_a_limit() {
        use ba2::tes4::{Archive, ArchiveKey, ArchiveOptions, Directory, DirectoryKey, File};
        use ba2::{CompressableFrom, tes4::ArchiveFlags};
        use std::io::Write;
        let dir = nvdata_testkit::TempDir::new("mpi-lies");
        let path = dir.path().join("made-up.mpi");
        let mut frame = lz4_flex::frame::FrameEncoder::new(Vec::new());
        frame.write_all(&vec![7; 100_000]).unwrap();
        // The table says 10 bytes.
        let file = File::from_compressed(frame.finish().unwrap().into_boxed_slice(), 10);
        let mut folder = Directory::default();
        folder.insert(DirectoryKey::from(&b"a.txt"[..]), file);
        let mut archive = Archive::default();
        archive.insert(ArchiveKey::from(&b"text"[..]), folder);
        let options = ArchiveOptions::builder()
            .flags(ArchiveFlags::DIRECTORY_STRINGS | ArchiveFlags::FILE_STRINGS)
            .build();
        archive
            .write(&mut std::fs::File::create(&path).unwrap(), &options)
            .unwrap();
        assert!(MpiStore::load_within(&path, 1 << 20).unwrap().is_none());
        assert_eq!(MpiStore::load(&path).unwrap().total_bytes(), 100_000);
        let out = MpiExtractor::extract_to(&path, &dir.path().join("out")).unwrap();
        let on_disk = std::fs::metadata(out.join("text").join("a.txt")).unwrap();
        assert_eq!(on_disk.len(), 100_000);
    }

    #[test]
    fn an_empty_builder_builds_nothing() {
        assert!(BsaBuilder::new().build_to_bytes().is_err());
    }
}
