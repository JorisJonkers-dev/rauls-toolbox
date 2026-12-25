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
use anyhow::{Context, Result, ensure};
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

/// The most bytes that one file of a package unpacks to: 1 GiB. The file table of an archive has 30 bits for the size of a
/// file as it is stored, so neither a package nor an archive that an install makes can hold a larger one as it is. A file
/// that wants more is damaged, or made to use up the memory: an LZ4 frame can unpack to 255 times its stored size.
pub(crate) const LARGEST_FILE: u64 = 1 << 30;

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

/// How many bytes `file` unpacks to, as the file table gives it.
fn stated_len(file: &File<'_>) -> u64 {
    file.decompressed_len()
        .unwrap_or_else(|| file.as_bytes().len()) as u64
}

/// The bytes of the file `path` of a package, which may be `most`.
///
/// # Errors
/// When the file does not unpack, or to more than `most` (then [`TooLarge`] is in the error). The error names the file.
fn unpack_file(
    path: &str,
    file: &File<'_>,
    compression: &FileCompressionOptions,
    most: u64,
) -> Result<Vec<u8>> {
    if file.is_compressed() && file.as_bytes().starts_with(&LZ4_FRAME_MAGIC) {
        unpack_lz4(file, most)
    } else if stated_len(file) > most {
        Err(TooLarge(most).into())
    } else {
        unpack(file, compression)
    }
    .with_context(|| format!("`{path}` in the package"))
}

/// A package may store a file as an LZ4 frame, which the format of the archive does not know. The frame does not say how
/// long it is, and the file table may be wrong about it, so it is read until `most`.
fn unpack_lz4(file: &File<'_>, most: u64) -> Result<Vec<u8>> {
    let stored = file.as_bytes();
    let likely = stated_len(file)
        .min(most)
        .min((stored.len() as u64).saturating_mul(255));
    let mut unpacked = Vec::with_capacity(usize::try_from(likely)?);
    lz4_flex::frame::FrameDecoder::new(stored)
        .take(most.saturating_add(1))
        .read_to_end(&mut unpacked)
        .context("the file is damaged: its LZ4 data does not unpack")?;
    ensure!(unpacked.len() as u64 <= most, TooLarge(most));
    Ok(unpacked)
}

/// A file that unpacks to more bytes than it may.
#[derive(Debug)]
struct TooLarge(u64);

impl std::fmt::Display for TooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the file is damaged: it unpacks to more than {} bytes",
            self.0
        )
    }
}

impl std::error::Error for TooLarge {}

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
            return unpack_file(name, file, &compression, LARGEST_FILE)
                .map_err(|e| damaged_package(&e));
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
    use super::*;
    use ba2::CompressableFrom;
    use std::io::Write;

    /// A file of a package, stored as an LZ4 frame of `content`, whose place in the file table says `stated`.
    fn frame(content: &[u8], stated: usize) -> File<'static> {
        let mut packed = lz4_flex::frame::FrameEncoder::new(Vec::new());
        packed.write_all(content).unwrap();
        File::from_compressed(packed.finish().unwrap().into_boxed_slice(), stated)
    }

    fn unpacked(file: &File<'_>, most: u64) -> Result<Vec<u8>> {
        unpack_file(
            "sound/a.wav",
            file,
            &FileCompressionOptions::default(),
            most,
        )
    }

    #[test]
    fn a_frame_that_unpacks_past_the_limit_is_refused_by_name() {
        let content = vec![7; 100_000];
        // What the file table says about it makes no difference.
        for stated in [100_000, 10, u32::MAX as usize] {
            let file = frame(&content, stated);
            assert!(file.as_bytes().len() < 1000);
            assert_eq!(unpacked(&file, 100_000).unwrap(), content);
            let error = unpacked(&file, 99_999).unwrap_err();
            assert_eq!(
                format!("{error:#}"),
                "`sound/a.wav` in the package: the file is damaged: it unpacks to more than 99999 bytes"
            );
            assert!(error.downcast_ref::<TooLarge>().is_some());
        }
    }

    #[test]
    fn any_other_file_past_the_limit_is_refused_before_it_is_unpacked() {
        let plain = File::from_decompressed(vec![1; 10].into_boxed_slice());
        assert_eq!(unpacked(&plain, 10).unwrap(), [1; 10]);
        assert!(unpacked(&plain, 9).is_err());
        // The table alone says how long it is; its bytes are not looked at.
        let packed = File::from_compressed(vec![0; 10].into_boxed_slice(), 1 << 31);
        let error = format!("{:#}", unpacked(&packed, LARGEST_FILE).unwrap_err());
        assert!(error.contains("more than 1073741824 bytes"), "{error}");
    }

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
