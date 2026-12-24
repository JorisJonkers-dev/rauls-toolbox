// SPDX-License-Identifier: GPL-3.0-only
//! What can be asked of a package without installing it.

use std::path::Path;

use anyhow::Result;
use ttwright_contract::ErrorCode;
use ttwright_core::models::TtwManifest;

use crate::app::{InstallError, find_manifest};
use crate::services::{ManifestLoader, MpiExtractor, read_manifest};

/// The manifest of the package at `path`: a package file, of which nothing else is unpacked, or the folder that one was
/// unpacked into.
///
/// # Errors
/// `mpi_not_found`, `not_a_package`, `mpi_invalid` for a damaged package, `manifest_missing` and `manifest_invalid`.
pub fn load_manifest(path: &Path) -> Result<TtwManifest> {
    if path.is_dir() {
        return ManifestLoader::load_from_file(&find_manifest(path)?);
    }
    if MpiExtractor::is_mpi_file(path) {
        return ManifestLoader::load_from_bytes(&read_manifest(path)?);
    }
    Err(match MpiExtractor::not_a_package_message(path) {
        Some(message) => InstallError::new(ErrorCode::NotAPackage, message),
        None => InstallError::new(
            ErrorCode::MpiNotFound,
            format!("MPI package not found: {}", path.display()),
        ),
    }
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use ttwright_testkit::{TempDir, mpi_package, write};

    fn title(manifest: &TtwManifest) -> &str {
        manifest.package.as_ref().unwrap().title.as_deref().unwrap()
    }

    fn code(path: &Path) -> ErrorCode {
        let error = load_manifest(path).unwrap_err();
        error.downcast_ref::<InstallError>().unwrap().code
    }

    #[test]
    fn the_manifest_comes_from_the_package_file_or_from_its_folder() {
        let dir = TempDir::new("package-manifest");
        let manifest = json!({"Package": {"Title": "Synthetic"}});
        write(
            &dir.join("a.mpi"),
            &mpi_package(&manifest, &[("text/a.txt", b"synthetic")]),
        );
        assert_eq!(
            title(&load_manifest(&dir.join("a.mpi")).unwrap()),
            "Synthetic"
        );
        write(
            &dir.join("b/_package/index.json"),
            manifest.to_string().as_bytes(),
        );
        assert_eq!(title(&load_manifest(&dir.join("b")).unwrap()), "Synthetic");
    }

    #[test]
    fn a_package_with_several_manifests_gives_the_same_one_from_the_file_and_from_its_folder() {
        let dir = TempDir::new("package-manifests");
        let mut names = vec!["index.json", "ttw.manifest.json", "manifest.json"];
        let file = |name: &str| json!({"Package": {"Title": name}}).to_string();
        while let Some(first) = names.last().copied() {
            let mut builder = crate::services::BsaBuilder::new();
            let folder = dir.join(first);
            for name in &names {
                builder.add_file(name, file(name).into_bytes());
                write(&folder.join(name), file(name).as_bytes());
            }
            let package = dir.join("several.mpi");
            write(&package, &builder.build_to_bytes().unwrap());
            assert_eq!(title(&load_manifest(&package).unwrap()), first);
            assert_eq!(title(&load_manifest(&folder).unwrap()), first);
            names.pop();
        }
    }

    #[test]
    fn each_reason_to_refuse_a_package_has_its_code() {
        let dir = TempDir::new("package-refused");
        assert_eq!(code(&dir.join("none")), ErrorCode::MpiNotFound);
        assert_eq!(code(dir.path()), ErrorCode::ManifestMissing);
        write(&dir.join("a.7z"), b"7z\xBC\xAF\x27\x1C");
        assert_eq!(code(&dir.join("a.7z")), ErrorCode::NotAPackage);
        let whole = mpi_package(&json!({}), &[]);
        write(&dir.join("cut.mpi"), &whole[..whole.len() / 2]);
        assert_eq!(code(&dir.join("cut.mpi")), ErrorCode::MpiInvalid);
        write(&dir.join("bad/index.json"), b"{");
        assert_eq!(code(&dir.join("bad")), ErrorCode::ManifestInvalid);
    }
}
