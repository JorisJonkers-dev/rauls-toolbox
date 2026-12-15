// SPDX-License-Identifier: GPL-3.0-only
// Ported-From: ttwright-rs/ttwright-core
use crate::lod_path::normalise;
use crate::lod_reader::{Archive, Options, Versions};
use anyhow::Result;
use std::collections::HashMap;
use std::io::BufReader;
use std::path::Path;

/// Get file sizes from a BSA without extracting the data
/// Returns a map of file_path -> uncompressed size in bytes
///
/// The archive is read by the shared reader of this crate ([`Archive`], versions 103 to 105), and a path is looked up
/// by the one name rule (`lod_path`): case and separator style do not matter, and a file the installer's builder put
/// in the root folder (stored as `.`) is found by the name it was added with. The size is what is stored, without an
/// embedded path; for a compressed file it is the stored stream (without its 4-byte length word) times three, an
/// estimate that errs on the large side (real ratios run from two to four for textures). A file that is not in the
/// archive is left out; a file whose entry lies outside the archive is left out too.
///
/// # Errors
/// When the archive cannot be opened or its directory is refused.
pub fn get_bsa_file_sizes(bsa_path: &Path, file_paths: &[&str]) -> Result<HashMap<String, usize>> {
    let context = || format!("Failed to open BSA for size query: {}", bsa_path.display());
    let mut file = BufReader::new(
        std::fs::File::open(bsa_path).map_err(|e| anyhow::Error::new(e).context(context()))?,
    );
    let options = Options {
        versions: Versions::V103To105,
        ..Options::default()
    };
    let archive = Archive::open_with(&mut file, options)
        .map_err(|e| anyhow::Error::new(e).context(context()))?;
    let mut sizes = HashMap::new();
    for wanted in file_paths {
        let key = normalise(wanted);
        let found = archive
            .find(&key)
            .or_else(|| archive.find(&format!(".\\{key}")));
        let Some(entry) = found else {
            continue;
        };
        let Ok(stored) = archive.stored_data_size(&mut file, entry) else {
            continue;
        };
        let stored = usize::try_from(stored).unwrap_or(usize::MAX);
        let size = if entry.is_compressed() {
            stored.saturating_sub(4).saturating_mul(3)
        } else {
            stored
        };
        sizes.insert((*wanted).to_owned(), size);
    }
    Ok(sizes)
}

/// One file of an archive, read with the reader of this crate: the fallback of the installer for an archive that
/// `ba2` refuses (a small dummy archive that mods ship is one). `None` when this reader refuses the archive too, has
/// no such file, or the file is larger than `cap` bytes.
#[must_use]
pub fn extract_file_with_directory_reader(
    bsa_path: &Path,
    file_path: &str,
    cap: u64,
) -> Option<Vec<u8>> {
    let mut file = std::io::BufReader::new(std::fs::File::open(bsa_path).ok()?);
    let archive = crate::lod_reader::Archive::open(&mut file).ok()?;
    let entry = archive.find(file_path)?;
    archive.extract(&mut file, entry, cap).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ba2::tes4::{Archive as Ba2Archive, ArchiveKey, DirectoryKey, File as BsaFile};
    use ba2::{ByteSlice, Reader};
    use nvdata_testkit::lod_bsa::BsaBuilder as ContentBuilder;
    use nvdata_testkit::{TempDir, write_file};
    use proptest::prelude::*;

    /// The query as it was before it read through the shared reader: the `ba2` crate, kept here as the oracle that
    /// the shared reader is held to for every archive the family writes.
    fn sizes_from_ba2(archive: &Ba2Archive, file_paths: &[&str]) -> HashMap<String, usize> {
        // Build set of needed paths (normalized to lowercase with backslashes)
        let needed: std::collections::HashSet<String> = file_paths
            .iter()
            .map(|p| p.replace('/', "\\").to_lowercase())
            .collect();

        // Build lookup for original casing
        let path_lookup: HashMap<String, &str> = file_paths
            .iter()
            .map(|p| (p.replace('/', "\\").to_lowercase(), *p))
            .collect();

        let mut sizes = HashMap::new();

        for (dir_key, folder) in archive.iter() {
            let dir_key: &ArchiveKey = dir_key;
            let dir_name = String::from_utf8_lossy(dir_key.name().as_bytes()).to_lowercase();

            for (file_key, file) in folder.iter() {
                let file_key: &DirectoryKey = file_key;
                let file: &BsaFile = file;
                let file_name = String::from_utf8_lossy(file_key.name().as_bytes()).to_lowercase();
                let full_path = if dir_name.is_empty() || dir_name == "." {
                    file_name.clone()
                } else {
                    format!("{}\\{}", dir_name, file_name)
                };

                if needed.contains(&full_path) {
                    // Get file size - for compressed files, estimate ~3x compression ratio
                    // This is conservative (real ratio is often 2-4x for textures)
                    let size = if file.is_compressed() {
                        file.as_bytes().len() * 3 // Estimate decompressed size
                    } else {
                        file.as_bytes().len()
                    };

                    let original_path = path_lookup
                        .get(&full_path)
                        .map(|s| s.to_string())
                        .unwrap_or(full_path);

                    sizes.insert(original_path, size);
                }
            }
        }

        sizes
    }

    fn query(bytes: &[u8], paths: &[&str]) -> HashMap<String, usize> {
        let dir = TempDir::new("sizes-query");
        write_file(dir.path(), "a.bsa", bytes);
        get_bsa_file_sizes(&dir.path().join("a.bsa"), paths).unwrap()
    }

    fn oracle(bytes: &[u8], paths: &[&str]) -> HashMap<String, usize> {
        let dir = TempDir::new("sizes-oracle");
        write_file(dir.path(), "a.bsa", bytes);
        let (archive, _): (Ba2Archive, _) =
            Ba2Archive::read(dir.path().join("a.bsa").as_path()).unwrap();
        sizes_from_ba2(&archive, paths)
    }

    #[test]
    fn an_ordinary_archive_gives_the_sizes_the_ba2_oracle_gives() {
        let plain = ContentBuilder::new()
            .embed_names()
            .file("meshes/a.nif", &[1, 2, 3])
            .build();
        let packed = ContentBuilder::new()
            .compressed()
            .file("meshes/fake/rock.nif", &[7; 50])
            .build();
        let paths = ["meshes/fake/rock.nif", "missing.bin"];
        assert_eq!(query(&packed, &paths), oracle(&packed, &paths));
        assert_eq!(query(&packed, &paths)["meshes/fake/rock.nif"], (26 - 4) * 3);
        // an embedded path is not counted (the old directory fallback counted it)
        assert_eq!(query(&plain, &["meshes/a.nif"])["meshes/a.nif"], 3);
        assert_eq!(oracle(&plain, &["meshes/a.nif"])["meshes/a.nif"], 3);
    }

    #[test]
    fn the_name_rule_decides_which_spelling_finds_a_file() {
        let bytes = ContentBuilder::new()
            .file("Meshes/Fake/Rock.NIF", &[1; 5])
            .build();
        for spelled in [
            "meshes/fake/rock.nif",
            "MESHES\\Fake\\ROCK.nif",
            "/meshes/fake/rock.nif/",
        ] {
            let found = query(&bytes, &[spelled]);
            assert_eq!(found.get(spelled), Some(&5), "{spelled}");
        }
        assert!(query(&bytes, &["meshes/fake"]).is_empty());
        assert!(query(&bytes, &[]).is_empty());
    }

    #[test]
    fn a_file_in_the_root_is_found_by_either_spelling() {
        let mut installer = crate::installer_archive::BsaBuilder::new();
        installer.add_file("top.txt", b"top".to_vec());
        let bytes = installer.build_to_bytes().unwrap();
        assert_eq!(query(&bytes, &["top.txt"]).len(), 1);
        assert_eq!(query(&bytes, &["./top.txt"]).len(), 1);
    }

    #[test]
    fn an_archive_that_is_refused_gives_an_error_with_the_context() {
        let dir = TempDir::new("sizes-error");
        write_file(dir.path(), "a.bsa", b"not an archive");
        let error = get_bsa_file_sizes(&dir.path().join("a.bsa"), &["a"]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Failed to open BSA for size query")
        );
        let error = get_bsa_file_sizes(&dir.path().join("none.bsa"), &["a"]).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Failed to open BSA for size query")
        );
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(48))]

        #[test]
        fn the_shared_reader_agrees_with_the_oracle_on_generated_archives(
            files in proptest::collection::btree_map(
                "[a-z]{1,6}(/[a-z]{1,6}){0,2}/[a-z0-9]{1,8}\\.[a-z]{3}",
                proptest::collection::vec(any::<u8>(), 1..40),
                1..6,
            ),
            compressed in any::<bool>(),
            embedded in any::<bool>(),
        ) {
            let mut builder = ContentBuilder::new();
            if compressed {
                builder = builder.compressed();
            }
            if embedded {
                builder = builder.embed_names();
            }
            for (path, data) in &files {
                builder = builder.file(path, data);
            }
            let paths: Vec<&str> = files.keys().map(String::as_str).collect();
            let bytes = builder.build();
            prop_assert_eq!(query(&bytes, &paths), oracle(&bytes, &paths));
        }
    }
}
