// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use crate::services::archive::open::{open_bytes, open_file};
use anyhow::{Context, Result, bail};
use ba2::ByteSlice;
use ba2::tes4::Archive;
use std::collections::HashSet;
use std::path::Path;

/// Reads the archives (BSA) of the games.
pub struct BsaHandler;

impl BsaHandler {
    /// Extract a file from a BSA archive held in memory.
    ///
    /// # Errors
    /// When the bytes are not a BSA, or the file is not in it or does not decompress.
    pub fn extract_from_bytes(bytes: &[u8], file_path: &str) -> Result<Vec<u8>> {
        let (archive, options) = open_bytes(bytes).context("Failed to open BSA from memory")?;
        find_in_archive(&archive, &options, file_path)
    }

    /// The files that the archive at `path` holds, each as [`archive_key`] writes it.
    ///
    /// # Errors
    /// When the archive cannot be opened or is damaged.
    pub fn files(path: &Path) -> Result<HashSet<String>> {
        let (archive, _) =
            open_file(path).with_context(|| format!("Failed to open BSA: {}", path.display()))?;
        let mut files = HashSet::new();
        for (folder_name, folder) in &archive {
            for (name, _) in folder {
                files.insert(entry_key(
                    folder_name.name().as_bytes(),
                    name.name().as_bytes(),
                ));
            }
        }
        Ok(files)
    }
}

/// A path in an archive as it is compared: with `\`, and in lower case.
pub fn archive_key(path: &str) -> String {
    path.replace('/', "\\").to_lowercase()
}

/// The [`archive_key`] of a file from the names that an archive stores. A file without a folder is in the folder `.`.
pub fn entry_key(folder: &[u8], name: &[u8]) -> String {
    let (folder, name) = (
        String::from_utf8_lossy(folder),
        String::from_utf8_lossy(name),
    );
    if folder.is_empty() || folder == "." {
        archive_key(&name)
    } else {
        archive_key(&format!("{folder}\\{name}"))
    }
}

/// Find `file_path` (either separator, any case) in an open archive and return its decompressed bytes.
fn find_in_archive(
    archive: &Archive<'_>,
    options: &ba2::tes4::ArchiveOptions,
    file_path: &str,
) -> Result<Vec<u8>> {
    let compression_options: ba2::tes4::FileCompressionOptions = options.into();
    let wanted = archive_key(file_path);
    for (folder_name, folder) in archive {
        for (name, file) in folder {
            if entry_key(folder_name.name().as_bytes(), name.name().as_bytes()) == wanted {
                return if file.is_decompressed() {
                    Ok(file.as_bytes().to_vec())
                } else {
                    Ok(file.decompress(&compression_options)?.as_bytes().to_vec())
                };
            }
        }
    }
    bail!("File not found in BSA: {file_path}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::BsaBuilder;

    fn synthetic_bsa(compressed: bool) -> Vec<u8> {
        let mut builder = BsaBuilder::new();
        if !compressed {
            builder = builder.with_flags(0x3);
        }
        builder.add_file("meshes\\synthetic\\cube.nif", b"cube".to_vec());
        builder.add_file("textures/synthetic/a.dds", vec![7u8; 4096]);
        builder.build_to_bytes().unwrap()
    }

    #[test]
    fn a_file_reads_back_from_an_archive_in_memory() {
        for compressed in [true, false] {
            let bytes = synthetic_bsa(compressed);
            assert_eq!(
                BsaHandler::extract_from_bytes(&bytes, "Meshes/Synthetic/CUBE.nif").unwrap(),
                b"cube"
            );
            assert_eq!(
                BsaHandler::extract_from_bytes(&bytes, "textures\\synthetic\\a.dds").unwrap(),
                vec![7u8; 4096]
            );
        }
    }

    #[test]
    fn a_missing_file_and_garbage_are_errors() {
        let bytes = synthetic_bsa(true);
        let err = BsaHandler::extract_from_bytes(&bytes, "meshes/none.nif").unwrap_err();
        assert!(err.to_string().contains("not found"), "{err}");
        assert!(BsaHandler::extract_from_bytes(b"not an archive", "a").is_err());
        let cut = BsaHandler::extract_from_bytes(&bytes[..bytes.len() / 2], "a").unwrap_err();
        assert!(
            format!("{cut:#}").contains("the file is damaged"),
            "{cut:#}"
        );
    }

    #[test]
    fn the_files_of_an_archive_are_listed_and_one_without_a_folder_is_too() {
        let dir = ttwright_testkit::TempDir::new("extract-list");
        let path = dir.join("synthetic.bsa");
        ttwright_testkit::write(&path, &synthetic_bsa(true));
        let files = BsaHandler::files(&path).unwrap();
        let wanted = ["Meshes/Synthetic/CUBE.nif", r"textures\synthetic\a.dds"].map(archive_key);
        assert_eq!(files, HashSet::from(wanted));
        let error = BsaHandler::files(&dir.join("none.bsa")).unwrap_err();
        assert!(error.to_string().contains("none.bsa"), "{error}");
        assert_eq!(entry_key(b".", b"Root.TXT"), archive_key("root.txt"));
    }
}
