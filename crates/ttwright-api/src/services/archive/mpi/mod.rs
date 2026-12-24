// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
mod extractor;
mod index;
mod store;

pub use extractor::*;
pub use index::*;
pub use store::*;

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

use crate::app::InstallError;
use anyhow::{Context, Result};
use ba2::ByteSlice;
use ba2::tes4::{Archive, File, FileCompressionOptions};
use nvdata_bsa::installer_archive::{open_file, unpack};
use ttwright_contract::ErrorCode;

/// Normalize an MPI path for Windows-style, case-insensitive lookup.
pub(crate) fn normalize_mpi_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim_start_matches("./")
        .trim_start_matches('/')
        .to_lowercase()
}

/// LZ4 frame magic number.
const LZ4_FRAME_MAGIC: [u8; 4] = [0x04, 0x22, 0x4D, 0x18];

/// Where a package keeps its manifest: the first of these that it holds, as in a folder that it was unpacked into
/// ([`crate::app::find_manifest`]).
const MANIFEST_NAMES: [&str; 4] = [
    "_package/index.json",
    "manifest.json",
    "ttw.manifest.json",
    "index.json",
];

/// The files of an open package, each with its path in the package, written with `/`.
fn package_files<'a, 'b>(archive: &'a Archive<'b>) -> impl Iterator<Item = (String, &'a File<'b>)> {
    archive.iter().flat_map(|(folder_name, folder)| {
        let folder_name = String::from_utf8_lossy(folder_name.name().as_bytes()).replace('\\', "/");
        folder.iter().map(move |(name, file)| {
            let name = String::from_utf8_lossy(name.name().as_bytes());
            let path = if folder_name.is_empty() || folder_name == "." {
                name.into_owned()
            } else {
                format!("{folder_name}/{name}")
            };
            (path, file)
        })
    })
}

/// The bytes of the file `path` of a package. A package may store a file as an LZ4 frame, which the format of the
/// archive does not know; a frame unpacks to less than 256 times its stored size.
///
/// # Errors
/// When the file does not unpack. The error names it.
fn unpack_file(
    path: &str,
    file: &File<'_>,
    compression: &FileCompressionOptions,
) -> Result<Vec<u8>> {
    let stored = file.as_bytes();
    if file.is_compressed() && stored.starts_with(&LZ4_FRAME_MAGIC) {
        let mut unpacked = Vec::new();
        lz4_flex::frame::FrameDecoder::new(stored)
            .read_to_end(&mut unpacked)
            .context("the file is damaged: its LZ4 data does not unpack")
            .map(|_| unpacked)
    } else {
        unpack(file, compression)
    }
    .with_context(|| format!("`{path}` in the package"))
}

/// The bytes of the manifest of the package at `path`, without unpacking anything else.
///
/// # Errors
/// `mpi_invalid` when the package cannot be opened, is damaged, or its manifest does not unpack, and
/// `manifest_missing` when it holds none.
pub fn read_manifest(path: &Path) -> Result<Vec<u8>> {
    let (archive, options) =
        open_file(path).map_err(|e| damaged_package(&e.context(path.display().to_string())))?;
    let compression = FileCompressionOptions::from(&options);
    let files: HashMap<String, _> = package_files(&archive)
        .map(|(path, file)| (normalize_mpi_path(&path), file))
        .collect();
    for name in MANIFEST_NAMES {
        if let Some(file) = files.get(name) {
            return unpack_file(name, file, &compression).map_err(|e| damaged_package(&e));
        }
    }
    Err(no_manifest().into())
}

/// The refusal of a package that cannot be read, with what a player can do about it. An error that has a code already,
/// such as a full disk, keeps it.
pub(crate) fn damaged_package(error: &anyhow::Error) -> anyhow::Error {
    if let Some(known) = error.downcast_ref::<InstallError>() {
        return known.clone().into();
    }
    InstallError::new(
        ErrorCode::MpiInvalid,
        format!(
            "The MPI package cannot be read: {error:#}. A download that did not finish or a disk that fails looks like \
             this: download the package again"
        ),
    )
    .into()
}

/// The refusal of a package without a manifest.
pub(crate) fn no_manifest() -> InstallError {
    InstallError::new(
        ErrorCode::ManifestMissing,
        "No manifest found in MPI package (_package/index.json)",
    )
}

#[cfg(test)]
mod tests {
    use super::normalize_mpi_path;

    #[test]
    fn normalizes_manifest_paths_like_windows() {
        assert_eq!(
            normalize_mpi_path(r"textures\characters\FaceMods\FalloutNV.esm\00030A41_0.dds"),
            "textures/characters/facemods/falloutnv.esm/00030a41_0.dds"
        );
        assert_eq!(
            normalize_mpi_path("./Video/B30.bik.xd3"),
            "video/b30.bik.xd3"
        );
    }
}
