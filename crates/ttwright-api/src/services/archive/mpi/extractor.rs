// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use anyhow::{Context, Result};
use ba2::tes4::FileCompressionOptions;
use nvdata_bsa::installer_archive::open_file;
use rayon::prelude::*;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use ttwright_contract::ErrorCode;

use super::{LARGEST_FILE, package_files, unpack_file};
use crate::app::{CancelToken, InstallError};
use ttwright_core::path_utils::safe_join;

/// Extracts .mpi files (BSA archives) to a temporary directory
pub struct MpiExtractor;

impl MpiExtractor {
    /// Check if the path is a package file that needs extraction: a `.mpi` file, or any file that starts with the
    /// package's `BSA\0` header, whatever its name.
    pub fn is_mpi_file(path: &Path) -> bool {
        path.is_file()
            && (path
                .extension()
                .map(|e| e.eq_ignore_ascii_case("mpi"))
                .unwrap_or(false)
                || Self::header(path).is_some_and(|h| h.starts_with(b"BSA\0")))
    }

    fn header(path: &Path) -> Option<Vec<u8>> {
        use std::io::Read;
        let mut buf = Vec::new();
        fs::File::open(path)
            .ok()?
            .take(8)
            .read_to_end(&mut buf)
            .ok()?;
        Some(buf)
    }

    /// What to tell the user about an existing file that is not a package, by its header: what it is and what to
    /// do. `None` when `path` is not an existing file.
    pub fn not_a_package_message(path: &Path) -> Option<String> {
        if !path.is_file() {
            return None;
        }
        let header = Self::header(path).unwrap_or_default();
        let kind = if header.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
            Some("a 7-Zip archive")
        } else if header.starts_with(b"PK\x03\x04") {
            Some("a ZIP archive")
        } else if header.starts_with(b"Rar!") {
            Some("a RAR archive")
        } else {
            None
        };
        let name = path.display();
        Some(match kind {
            Some(kind) => format!(
                "{name} is {kind}, not a TTW package. If it is the download, extract it and give the .mpi file inside it"
            ),
            None => format!(
                "{name} is not a TTW package: it is not a .mpi file and does not start with the package header (BSA\\0). \
                 If it is the download archive, extract it and give the .mpi file inside it"
            ),
        })
    }

    /// Extract the package at `mpi_path` into the folder `output_dir`, on all cores, and give that folder.
    ///
    /// # Errors
    /// When the package cannot be opened or is damaged, a file does not unpack, or a file cannot be written (`io`). A
    /// folder that was made for the files is removed again.
    pub fn extract_to(mpi_path: &Path, output_dir: &Path) -> Result<PathBuf> {
        Self::extract_until(mpi_path, output_dir, &CancelToken::new())
    }

    /// [`Self::extract_to`] that stops at the next file once `cancel` is set, with the error `cancelled`.
    ///
    /// # Errors
    /// Those of [`Self::extract_to`], and `cancelled`.
    pub fn extract_until(
        mpi_path: &Path,
        output_dir: &Path,
        cancel: &CancelToken,
    ) -> Result<PathBuf> {
        if !mpi_path.exists() {
            anyhow::bail!("MPI file not found: {}", mpi_path.display());
        }
        tracing::info!(
            "Extracting {} to {}",
            mpi_path.display(),
            output_dir.display()
        );
        let made = !output_dir.exists();
        let extracted = Self::extract_files(mpi_path, output_dir, cancel);
        if made && extracted.is_err() {
            let _ = fs::remove_dir_all(output_dir);
        }
        extracted.map(|()| output_dir.to_path_buf())
    }

    fn extract_files(mpi_path: &Path, output_dir: &Path, cancel: &CancelToken) -> Result<()> {
        let (archive, options) = open_file(mpi_path)
            .with_context(|| format!("Failed to open MPI archive {}", mpi_path.display()))?;
        let compression = FileCompressionOptions::from(&options);
        let entries = package_files(&archive)
            .map(|(path, file)| Ok((safe_join(output_dir, &path)?, path, file)))
            .collect::<Result<Vec<_>>>()?;
        // The folders first: many files share one.
        let folders: HashSet<&Path> = entries.iter().filter_map(|(to, ..)| to.parent()).collect();
        for folder in folders {
            fs::create_dir_all(folder).map_err(|e| not_written(folder, &e))?;
        }
        entries.par_iter().try_for_each(|(to, path, file)| {
            if cancel.is_cancelled() {
                return Err(
                    InstallError::new(ErrorCode::Cancelled, "The unpacking was cancelled").into(),
                );
            }
            let bytes = unpack_file(path, file, &compression, LARGEST_FILE)?;
            fs::write(to, bytes).map_err(|e| not_written(to, &e).into())
        })
    }

    /// Clean up a temporary extraction directory
    pub fn cleanup_temp(temp_dir: &Path) -> Result<()> {
        // Safety check - only delete our temp directories
        let dir_name = temp_dir.file_name().and_then(|n| n.to_str()).unwrap_or("");

        // Allow various temp directory patterns we use
        let is_safe = dir_name.starts_with("ttw_mpi_")
            || dir_name.starts_with(".ttw_mpi_")
            || dir_name == ".mpi_package"
            || dir_name.starts_with("mpi_extracted_");

        if !is_safe {
            anyhow::bail!(
                "Refusing to delete directory that doesn't match expected MPI temp pattern: {}",
                dir_name
            );
        }

        if temp_dir.exists() {
            tracing::info!("\nCleaning up temporary files...");
            fs::remove_dir_all(temp_dir)?;
        }

        Ok(())
    }
}

/// The refusal when `path` cannot be written: not a fault of the package.
fn not_written(path: &Path, why: &std::io::Error) -> InstallError {
    InstallError::new(
        ErrorCode::Io,
        format!(
            "The package cannot be unpacked: {} cannot be written: {why}",
            path.display()
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ttwright_testkit::{TempDir, mpi_package, write};

    #[test]
    fn a_package_is_known_by_its_name_or_its_first_bytes_and_another_archive_is_named() {
        let dir = TempDir::new("mpi-kind");
        let file = |name: &str, bytes: &[u8]| {
            write(&dir.join(name), bytes);
            dir.join(name)
        };
        assert!(MpiExtractor::is_mpi_file(&file("a.MPI", b"")));
        assert!(MpiExtractor::is_mpi_file(&file(
            "renamed.bin",
            b"BSA\0rest"
        )));
        assert!(!MpiExtractor::is_mpi_file(&file("a.7z", b"BS")));
        assert!(!MpiExtractor::is_mpi_file(dir.path()));
        for (header, kind) in [
            (&b"7z\xBC\xAF\x27\x1C"[..], "a 7-Zip archive"),
            (b"PK\x03\x04", "a ZIP archive"),
            (b"Rar!", "a RAR archive"),
            (b"text", "does not start with the package header"),
        ] {
            let message = MpiExtractor::not_a_package_message(&file("x", header)).unwrap();
            assert!(message.contains(kind), "{message}");
        }
        assert_eq!(MpiExtractor::not_a_package_message(&dir.join("none")), None);
    }

    #[test]
    fn a_file_that_cannot_be_written_is_no_fault_of_the_package() {
        let dir = TempDir::new("mpi-unwritable");
        let package = dir.join("whole.mpi");
        write(
            &package,
            &mpi_package(&serde_json::json!({}), &[("text/a.txt", b"synthetic")]),
        );
        let out = dir.join("out");
        let extracted = MpiExtractor::extract_to(&package, &out).unwrap();
        assert_eq!(
            fs::read(extracted.join("text/a.txt")).unwrap(),
            b"synthetic"
        );
        // A folder stands where the file goes. The other files of that folder are not ours to remove.
        fs::remove_file(out.join("text/a.txt")).unwrap();
        fs::create_dir(out.join("text/a.txt")).unwrap();
        let error = MpiExtractor::extract_to(&package, &out).unwrap_err();
        assert_eq!(
            error.downcast_ref::<InstallError>().unwrap().code,
            ErrorCode::Io
        );
        assert!(out.join("text/a.txt").is_dir());
        assert!(MpiExtractor::extract_to(&dir.join("none.mpi"), &out).is_err());
    }

    #[test]
    fn only_a_folder_that_was_made_for_a_package_is_cleaned_up() {
        let dir = TempDir::new("mpi-cleanup");
        for (name, ours) in [
            (".mpi_package", true),
            ("ttw_mpi_package_1", true),
            ("Data", false),
        ] {
            let folder = dir.join(name);
            write(&folder.join("a.txt"), b"synthetic");
            assert_eq!(MpiExtractor::cleanup_temp(&folder).is_ok(), ours, "{name}");
            assert_eq!(folder.exists(), !ours, "{name}");
        }
        MpiExtractor::cleanup_temp(&dir.join(".mpi_package")).unwrap();
    }
}
