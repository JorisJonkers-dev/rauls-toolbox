// SPDX-License-Identifier: GPL-3.0-only
//! What can be asked of a package without installing it.

use std::path::Path;

use anyhow::Result;
use ttwright_contract::{ErrorCode, VersionSupport, ttw_version_support};
use ttwright_core::models::TtwManifest;

use crate::app::{
    CancelToken, InstallError, LocationBindings, ManifestNeeds, find_manifest, inspect_manifest,
};
use crate::media::AssetMedia;
use crate::services::{ManifestLoader, MpiExtractor, damaged_package, read_manifest};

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
    Err(not_a_package(path).into())
}

fn not_a_package(path: &Path) -> InstallError {
    match MpiExtractor::not_a_package_message(path) {
        Some(message) => InstallError::new(ErrorCode::NotAPackage, message),
        None => InstallError::new(
            ErrorCode::MpiNotFound,
            format!("MPI package not found: {}", path.display()),
        ),
    }
}

/// What a package says about itself.
#[derive(Debug, Clone)]
pub struct Inspected {
    /// Its title.
    pub title: Option<String>,
    /// Its version.
    pub version: Option<String>,
    /// Who made it.
    pub author: Option<String>,
    /// Whether this build installs this version of Tale of Two Wastelands.
    pub support: VersionSupport,
    /// How many files the install makes.
    pub assets: usize,
    /// The game copies and the other folders it needs, or the feature of the package that this build does not have.
    pub needs: Result<ManifestNeeds, InstallError>,
}

/// What the package at `path` says about itself; see [`load_manifest`] for what `path` can be. `bindings` are the
/// folders and archives given for what it asks for by name. `media` says which sound formats and settings the install
/// can make.
///
/// # Errors
/// Those of [`load_manifest`], and `manifest_invalid` for assets that cannot be read.
pub fn inspect(
    path: &Path,
    bindings: &LocationBindings,
    media: &dyn AssetMedia,
) -> Result<Inspected> {
    let manifest = load_manifest(path)?;
    let assets = ManifestLoader::parse_assets(&manifest)?;
    let profile = ManifestLoader::select_best_profile(&manifest);
    let needs = inspect_manifest(&manifest, &assets, profile, bindings, media);
    let (title, version, author) = manifest.package.map_or((None, None, None), |package| {
        (package.title, package.version, package.author)
    });
    Ok(Inspected {
        support: ttw_version_support(
            title.as_deref().unwrap_or_default(),
            version.as_deref().unwrap_or_default(),
        ),
        title,
        version,
        author,
        assets: assets.len(),
        needs,
    })
}

/// Unpack the package file at `path` into the new folder `into`. Nothing is left there when it stops early.
///
/// # Errors
/// `usage` when `into` is there already, `mpi_not_found`, `not_a_package`, `mpi_invalid` for a damaged package, `io`
/// when a file cannot be written, and `cancelled` once `cancel` is set.
pub fn extract(path: &Path, into: &Path, cancel: &CancelToken) -> Result<()> {
    if into.exists() {
        let why = format!("{} is there already; name a new folder", into.display());
        return Err(InstallError::new(ErrorCode::Usage, why).into());
    }
    if !MpiExtractor::is_mpi_file(path) {
        return Err(not_a_package(path).into());
    }
    MpiExtractor::extract_until(path, into, cancel)
        .map(drop)
        .map_err(|error| damaged_package(&error))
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
    #[test]
    fn a_package_is_unpacked_into_a_new_folder_only_and_a_cancel_leaves_nothing() {
        let dir = TempDir::new("package-extract");
        let package = dir.join("a.mpi");
        write(
            &package,
            &mpi_package(&json!({}), &[("text/a.txt", b"synthetic")]),
        );
        let into = dir.join("out");
        let cancel = CancelToken::new();
        let code = |result: Result<()>| {
            result
                .unwrap_err()
                .downcast_ref::<InstallError>()
                .unwrap()
                .code
        };
        cancel.cancel();
        assert_eq!(
            code(extract(&package, &into, &cancel)),
            ErrorCode::Cancelled
        );
        assert!(!into.exists());
        let go = CancelToken::new();
        extract(&package, &into, &go).unwrap();
        assert_eq!(
            std::fs::read(into.join("text/a.txt")).unwrap(),
            b"synthetic"
        );
        assert_eq!(code(extract(&package, &into, &go)), ErrorCode::Usage);
        assert_eq!(
            code(extract(&dir.join("none"), &dir.join("x"), &go)),
            ErrorCode::MpiNotFound
        );
    }
}
