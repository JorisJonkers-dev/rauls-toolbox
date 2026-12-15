// SPDX-License-Identifier: GPL-3.0-only
//! The readers of BSA archives that this crate holds, fed the same archives:
//!
//! - `read_bytes` (the crate's own directory reader, from the mod manager): names and stored sizes, version 104 only;
//! - `lod_reader::Archive` (from lodwright): entries with their stored size, version 104 only;
//! - `sorter_index::read_archive_from` (from loot): one 64-bit key per file, for versions 103, 104 and 105;
//! - `installer_archive::get_bsa_file_sizes` (from ttwright, on the shared reader): the size of named files, from a path.
//!
//! The archives come from every writer of the family: `nvdata_testkit` (names and sizes, and `lod_bsa` with data),
//! `lod_writer`, `installer_archive::BsaBuilder` and `sorter_index::synthetic_bsa` (tables only).
//!
//! Where the readers must agree (the file list, the sizes, the number of files) the test asserts it. Where they
//! differ, each side's behaviour today is asserted, with the reason in a comment. `docs/components/nvdata.md`
//! ("Readers that overlap") summarises the outcome. Nothing here changes a reader.

use nvdata_bsa::installer_archive::{BsaBuilder as InstallerBuilder, get_bsa_file_sizes};
use nvdata_bsa::lod_error::Error as LodError;
use nvdata_bsa::lod_reader::Archive;
use nvdata_bsa::lod_writer::{PackEntry, PackError, write};
use nvdata_bsa::sorter_index::{ArchiveError, PathIds, read_archive_from, synthetic_bsa};
use nvdata_bsa::{BsaError, read_bytes};
use nvdata_testkit::lod_bsa::BsaBuilder as ContentBuilder;
use nvdata_testkit::{BsaBuilder as SizeBuilder, TempDir, write_file};
use proptest::prelude::*;
use std::collections::BTreeSet;
use std::io::Cursor;

/// One file as a reader reports it: the path (lower case, `\` as the separator), the stored size, compressed or not.
type Fact = (String, u32, bool);

/// What `read_bytes` lists, with its `/` turned into `\` so that it compares with the others.
fn directory(bytes: &[u8]) -> Result<Vec<Fact>, BsaError> {
    read_bytes(bytes).map(|d| {
        d.files
            .iter()
            .map(|f| (f.path.replace('/', "\\"), f.size, f.compressed))
            .collect()
    })
}

/// What `lod_reader::Archive` lists.
fn lodwright(bytes: &[u8]) -> Result<Vec<Fact>, LodError> {
    Archive::open(&mut Cursor::new(bytes)).map(|a| {
        a.entries()
            .iter()
            .map(|e| (e.path().to_owned(), e.stored_size(), e.is_compressed()))
            .collect()
    })
}

/// The keys `sorter_index` reads: how many, and how many different.
fn sorter(bytes: &[u8]) -> Result<(usize, usize), ArchiveError> {
    let mut keys = Vec::new();
    let mut budget = 1_000_000;
    read_archive_from(
        Cursor::new(bytes),
        bytes.len() as u64,
        &PathIds::default(),
        &mut keys,
        &mut budget,
    )?;
    let all = keys.len();
    keys.sort_unstable();
    keys.dedup();
    Ok((all, keys.len()))
}

/// What `get_bsa_file_sizes` says about `paths` in the archive, after writing it to a file.
fn sizes(bytes: &[u8], paths: &[&str]) -> Result<Vec<(String, usize)>, String> {
    let dir = TempDir::new("readers-overlap");
    write_file(dir.path(), "a.bsa", bytes);
    get_bsa_file_sizes(&dir.path().join("a.bsa"), paths)
        .map(|found| {
            let mut found: Vec<_> = found.into_iter().collect();
            found.sort();
            found
        })
        .map_err(|e| e.to_string())
}

fn distinct_paths(facts: &[Fact]) -> usize {
    facts
        .iter()
        .map(|f| f.0.trim_matches('\\'))
        .collect::<BTreeSet<_>>()
        .len()
}

fn entry(path: &str, data: &[u8], compress: bool) -> PackEntry {
    PackEntry {
        path: path.into(),
        data: data.to_vec(),
        compress,
    }
}

/// Archives from each writer, with the files (lower case, `\`) they must hold.
fn archives() -> Vec<(&'static str, Vec<u8>, Vec<&'static str>)> {
    let mut installer = InstallerBuilder::new();
    installer.add_file("Textures/Landscape/Lod/Tile.dds", vec![0xAB; 64]);
    installer.add_file("meshes\\landscape\\a.nif", b"mesh".to_vec());
    vec![
        (
            "nvdata-testkit sizes",
            SizeBuilder::new()
                .file("Meshes\\Fake\\Rock.NIF", 10)
                .file("textures/fake/Rock_d.dds", 20)
                .file("Top.txt", 3)
                .bytes(),
            vec![
                "meshes\\fake\\rock.nif",
                "textures\\fake\\rock_d.dds",
                "top.txt",
            ],
        ),
        (
            "lod_bsa plain",
            ContentBuilder::new()
                .file("Meshes\\Fake\\Rock.NIF", &[1, 2, 3])
                .file("textures/fake/Rock_d.dds", &[9; 20])
                .build(),
            vec!["meshes\\fake\\rock.nif", "textures\\fake\\rock_d.dds"],
        ),
        (
            "lod_bsa compressed",
            ContentBuilder::new()
                .compressed()
                .file("meshes/fake/rock.nif", &[7; 50])
                .file("textures/fake/rock_d.dds", &[9; 20])
                .build(),
            vec!["meshes\\fake\\rock.nif", "textures\\fake\\rock_d.dds"],
        ),
        (
            "lod_bsa with embedded names",
            ContentBuilder::new()
                .embed_names()
                .file("meshes/a.nif", &[1, 2, 3])
                .build(),
            vec!["meshes\\a.nif"],
        ),
        (
            "lod_writer",
            write(&[
                entry("Textures/Landscape/Lod/Tile.dds", &[0xAB; 64], true),
                entry("meshes\\landscape\\a.nif", b"mesh", false),
            ])
            .unwrap(),
            vec![
                "textures\\landscape\\lod\\tile.dds",
                "meshes\\landscape\\a.nif",
            ],
        ),
        (
            "installer BsaBuilder",
            installer.build_to_bytes().unwrap(),
            vec![
                "textures\\landscape\\lod\\tile.dds",
                "meshes\\landscape\\a.nif",
            ],
        ),
        (
            "sorter_index synthetic (tables only)",
            synthetic_bsa(
                104,
                &[("meshes", &["a.nif", "b.nif"]), ("Textures\\X", &["c.dds"])],
            ),
            vec!["meshes\\a.nif", "meshes\\b.nif", "textures\\x\\c.dds"],
        ),
    ]
}

/// The number of cases of the property below: 512, or `PROPTEST_CASES` when the environment sets it.
fn cases() -> u32 {
    std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(512)
}

fn sorted(mut facts: Vec<Fact>) -> Vec<Fact> {
    facts.sort();
    facts
}

#[test]
fn the_three_readers_of_a_directory_agree_on_every_archive_the_family_writes() {
    for (label, bytes, expected) in archives() {
        let a = directory(&bytes).unwrap_or_else(|e| panic!("{label}: nvdata {e}"));
        let b = lodwright(&bytes).unwrap_or_else(|e| panic!("{label}: lodwright {e}"));
        // Same files, same stored sizes, same compressed flags, same order.
        assert_eq!(a, b, "{label}: nvdata and lodwright");
        let mut names: Vec<_> = a.iter().map(|f| f.0.as_str()).collect();
        names.sort_unstable();
        let mut want = expected.clone();
        want.sort_unstable();
        assert_eq!(names, want, "{label}: the file list");
        // loot's index has one key per file, and two keys are the same exactly when the paths are.
        assert_eq!(
            sorter(&bytes).unwrap(),
            (a.len(), distinct_paths(&a)),
            "{label}: loot"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn they_agree_on_archives_written_for_any_set_of_files(
        files in proptest::collection::btree_map(
            "[a-z]{1,6}(/[a-z]{1,6}){0,2}/[a-z0-9]{1,8}\\.[a-z]{3}",
            (proptest::collection::vec(any::<u8>(), 0..40), any::<bool>()),
            1..8,
        ),
    ) {
        let entries: Vec<PackEntry> = files.iter().map(|(path, (data, compress))| entry(path, data, *compress)).collect();
        let bytes = write(&entries).unwrap();
        let a = directory(&bytes).unwrap();
        prop_assert_eq!(&a, &lodwright(&bytes).unwrap());
        // The bytes: what the one reader extracts is what was packed.
        let archive = Archive::open(&mut Cursor::new(&bytes)).unwrap();
        for (path, (data, _)) in &files {
            let entry = archive.find(path).unwrap();
            prop_assert_eq!(&archive.extract(&mut Cursor::new(&bytes), entry, 1 << 20).unwrap(), data);
        }
        prop_assert_eq!(a.len(), files.len());
        prop_assert_eq!(sorter(&bytes).unwrap(), (files.len(), files.len()));
        // The sizes: what was stored, and a compressed file knows it.
        for (path, size, compressed) in &a {
            let (data, wanted) = &files[&path.replace('\\', "/")];
            prop_assert_eq!(*compressed, *wanted);
            if !*compressed {
                prop_assert_eq!(*size as usize, data.len());
            }
        }
        // The installer's builder writes the same files, all compressed, and the readers still agree.
        let mut installer = InstallerBuilder::new();
        for (path, (data, _)) in &files {
            installer.add_file(path, data.clone());
        }
        let theirs = installer.build_to_bytes().unwrap();
        let names = |facts: &[Fact]| sorted(facts.to_vec()).into_iter().map(|f| f.0).collect::<Vec<_>>();
        prop_assert_eq!(directory(&theirs).unwrap(), lodwright(&theirs).unwrap());
        prop_assert_eq!(names(&directory(&theirs).unwrap()), names(&a));
    }
}

#[test]
fn the_size_query_of_the_installer_is_the_size_of_the_data_while_the_others_give_the_stored_size() {
    let plain = ContentBuilder::new()
        .file("meshes/fake/rock.nif", &[1, 2, 3])
        .file("textures/fake/rock_d.dds", &[9; 20])
        .build();
    // Not compressed, no embedded names: the stored size is the size of the data, so they agree.
    assert_eq!(
        sizes(
            &plain,
            &["meshes/fake/rock.nif", "textures/fake/rock_d.dds"]
        )
        .unwrap(),
        [
            ("meshes/fake/rock.nif".to_owned(), 3),
            ("textures/fake/rock_d.dds".to_owned(), 20)
        ]
    );
    assert_eq!(
        sorted(directory(&plain).unwrap()),
        [
            ("meshes\\fake\\rock.nif".into(), 3, false),
            ("textures\\fake\\rock_d.dds".into(), 20, false)
        ]
    );

    // Compressed: the others report what is stored (the data deflated, behind a 4-byte size); the installer's query
    // estimates the size when unpacked as three times the deflated data, "conservative" in its own words.
    let packed = ContentBuilder::new()
        .compressed()
        .file("meshes/fake/rock.nif", &[7; 50])
        .build();
    let stored = directory(&packed).unwrap()[0].1;
    assert_eq!(stored, 26);
    assert_eq!(
        sizes(&packed, &["meshes/fake/rock.nif"]).unwrap(),
        [("meshes/fake/rock.nif".to_owned(), (26 - 4) * 3)]
    );

    // Embedded names: the stored size counts the name that precedes the data, the installer's query does not.
    let embedded = ContentBuilder::new()
        .embed_names()
        .file("meshes/a.nif", &[1, 2, 3])
        .build();
    assert_eq!(directory(&embedded).unwrap()[0].1, 16);
    assert_eq!(
        sizes(&embedded, &["meshes/a.nif"]).unwrap(),
        [("meshes/a.nif".to_owned(), 3)]
    );
}

#[test]
fn archives_whose_name_hashes_are_zero_are_listed_by_every_reader_and_the_size_query_finds_their_files()
 {
    // The generators that write only tables (`SizeBuilder`, `synthetic_bsa`) leave every hash at zero. No reader of
    // this crate looks at the hashes; the size query used to read through `ba2`, which keys by them and found nothing
    // (changed 2026-12-15, `docs/features/archive-names.md`).
    for (label, bytes, expected) in archives()
        .into_iter()
        .filter(|a| a.0.starts_with("nvdata-testkit") || a.0.starts_with("sorter"))
    {
        assert_eq!(directory(&bytes).unwrap().len(), expected.len(), "{label}");
        let paths: Vec<String> = expected.iter().map(|p| p.replace('\\', "/")).collect();
        let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
        let found = sizes(&bytes, &refs).unwrap();
        let mut distinct: Vec<&str> = refs.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(found.len(), distinct.len(), "{label}");
    }
}

#[test]
fn only_the_loot_reader_and_the_size_query_take_versions_103_and_105() {
    let folders: &[(&str, &[&str])] = &[("meshes", &["a.nif"])];
    for version in [103, 105] {
        let bytes = synthetic_bsa(version, folders);
        assert_eq!(
            directory(&bytes),
            Err(BsaError::UnsupportedVersion(version))
        );
        assert!(matches!(lodwright(&bytes), Err(LodError::UnsupportedVersion(v)) if v == version));
        assert_eq!(sorter(&bytes).unwrap(), (1, 1));
        // the size query asks the shared reader for versions 103 to 105
        assert_eq!(sizes(&bytes, &["meshes/a.nif"]).unwrap().len(), 1);
    }
}

#[test]
fn a_file_in_the_root_of_the_installers_archive_sits_in_a_folder_called_dot() {
    // `lod_writer` refuses a path with no folder; the installer's builder files it under ".", and every reader
    // lists it with that folder. The installer's own query finds it by the name it was added with, and (since
    // 2026-12-15) by the name the readers list it under as well.
    assert!(matches!(
        write(&[entry("top.txt", b"x", false)]),
        Err(PackError::BadPath { .. })
    ));
    let mut installer = InstallerBuilder::new();
    installer.add_file("top.txt", b"top".to_vec());
    let bytes = installer.build_to_bytes().unwrap();
    assert_eq!(read_bytes(&bytes).unwrap().files[0].path, "./top.txt");
    assert_eq!(lodwright(&bytes).unwrap()[0].0, ".\\top.txt");
    assert_eq!(sorter(&bytes).unwrap(), (1, 1));
    assert_eq!(
        sizes(&bytes, &["top.txt"]).unwrap().len(),
        1,
        "queried as it was added"
    );
    assert_eq!(
        sizes(&bytes, &["./top.txt"]).unwrap().len(),
        1,
        "queried as the readers list it"
    );
}

#[test]
fn the_installer_stores_every_file_compressed_and_lod_writer_only_the_ones_asked_for() {
    let mut installer = InstallerBuilder::new();
    installer.add_file("a/one.txt", b"one".to_vec());
    installer.add_file("a/two.txt", vec![5; 200]);
    let theirs = directory(&installer.build_to_bytes().unwrap()).unwrap();
    assert!(theirs.iter().all(|f| f.2));
    let ours = directory(
        &write(&[
            entry("a/one.txt", b"one", false),
            entry("a/two.txt", &[5; 200], true),
        ])
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        sorted(ours).iter().map(|f| f.2).collect::<Vec<_>>(),
        [false, true]
    );
}

#[test]
fn two_spellings_of_one_path_are_two_entries_to_the_directory_readers_and_one_key_to_loot() {
    let bytes = synthetic_bsa(104, &[("Meshes", &["A.nif"]), ("meshes", &["a.nif"])]);
    assert_eq!(directory(&bytes).unwrap().len(), 2);
    assert_eq!(lodwright(&bytes).unwrap().len(), 2);
    assert_eq!(sorter(&bytes).unwrap(), (2, 1));
}

#[test]
fn slashes_at_the_ends_of_a_folder_name_are_trimmed_by_every_view() {
    let bytes = synthetic_bsa(104, &[("\\meshes\\", &["a.nif"])]);
    // one name rule (`lod_path::fold_into`): before 2026-12-15 `read_bytes` kept the slashes and `lod_reader` left a
    // doubled separator in the middle of the joined path.
    assert_eq!(directory(&bytes).unwrap()[0].0, "meshes\\a.nif");
    assert_eq!(lodwright(&bytes).unwrap()[0].0, "meshes\\a.nif");
    // loot trims them too, so this and a clean "meshes" folder are one file for it.
    let clean = synthetic_bsa(104, &[("meshes", &["a.nif"])]);
    let ids = PathIds::default();
    let (mut keys, mut budget) = (Vec::new(), 100);
    for bytes in [&bytes, &clean] {
        read_archive_from(
            Cursor::new(bytes.as_slice()),
            bytes.len() as u64,
            &ids,
            &mut keys,
            &mut budget,
        )
        .unwrap();
    }
    assert_eq!(keys[0], keys[1]);
}

#[test]
fn input_that_is_not_an_archive_is_an_error_for_all_four_with_their_own_errors() {
    let text = b"this is some text and not an archive, nowhere near thirty-six bytes of header";
    assert_eq!(directory(text), Err(BsaError::NotBsa));
    assert!(matches!(lodwright(text), Err(LodError::NotAnArchive)));
    assert!(
        matches!(sorter(text), Err(ArchiveError::Unsupported(_))),
        "loot takes it for a Fallout 4 archive"
    );
    assert!(sizes(text, &["a/b.txt"]).is_err());

    // Too short for a header: three variants for the same fact.
    assert!(matches!(directory(&[]), Err(BsaError::Corrupt(_))));
    assert!(matches!(lodwright(&[]), Err(LodError::Truncated { .. })));
    assert!(matches!(sorter(&[]), Err(ArchiveError::Malformed(_))));
    assert!(sizes(&[], &["a/b.txt"]).is_err());
}

#[test]
fn a_folder_record_that_points_elsewhere_is_refused_by_every_reader() {
    // The three readers are views of one parse, which reads the folder blocks one after another and refuses a record
    // that does not point at its block (the nvdata reader used to ignore it, lodwright's followed it, which listed
    // "textures" twice).
    let mut bytes = ContentBuilder::new()
        .file("meshes/a.nif", &[1])
        .file("textures/b.dds", &[2])
        .build();
    let second = u32::from_le_bytes(bytes[36 + 16 + 12..36 + 16 + 16].try_into().unwrap());
    bytes[36 + 12..36 + 16].copy_from_slice(&second.to_le_bytes());
    assert!(matches!(directory(&bytes), Err(BsaError::Corrupt(_))));
    assert!(matches!(sorter(&bytes), Err(ArchiveError::Malformed(_))));
    assert!(matches!(lodwright(&bytes), Err(LodError::Malformed(_))));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(cases()))]

    /// A good archive with up to three bytes of its first 140 overwritten, cut anywhere. The readers are views of one
    /// parse: they accept the same archives and count the same files, and none panics.
    #[test]
    fn damaged_archives_never_panic_and_the_readers_that_accept_one_count_the_same_files(
        which in 0usize..3,
        edits in proptest::collection::vec((0usize..140, any::<u8>()), 0..4),
        cut in 0usize..200,
    ) {
        let mut bytes = [
            ContentBuilder::new().compressed().file("meshes/fake/rock.nif", &[7; 50]).file("textures/fake/rock_d.dds", &[9; 20]).file("top/x.txt", b"x").build(),
            ContentBuilder::new().embed_names().file("meshes/a.nif", &[1, 2, 3]).file("meshes/b.nif", &[1]).build(),
            synthetic_bsa(104, &[("meshes", &["a.nif", "b.nif"]), ("Textures\\X", &["c.dds"])]),
        ][which].clone();
        for (at, value) in edits {
            let at = at % bytes.len();
            bytes[at] = value;
        }
        let keep = bytes.len().saturating_sub(cut % 40);
        bytes.truncate(keep);
        let (a, b, c) = (directory(&bytes), lodwright(&bytes), sorter(&bytes));
        prop_assert_eq!(a.is_ok(), b.is_ok());
        // Versions 103 and 105 are taken by the loot reader only; for them it need not agree.
        let loot_only = matches!(bytes.get(4..8), Some([103 | 105, 0, 0, 0]));
        prop_assume!(!loot_only);
        prop_assert_eq!(a.is_ok(), c.is_ok());
        if let (Ok(a), Ok(b), Ok(c)) = (&a, &b, &c) {
            // The names may differ in form (a separator at the end of a name is trimmed by one view and kept by
            // another); the files, their stored sizes and compression flags do not.
            let facts = |facts: &[Fact]| facts.iter().map(|f| (f.1, f.2)).collect::<Vec<_>>();
            prop_assert_eq!(facts(a), facts(b));
            prop_assert_eq!(a.len(), c.0);
        }
    }
}

/// Found by the property below: the header's total of the folder name lengths (bytes 24 to 28) set to a number the
/// archive does not have. The directory readers never used it; the loot reader found its name block that many bytes
/// off and listed one file instead of two.
#[test]
fn a_wrong_total_of_folder_names_in_the_header_changes_no_reader_s_file_count() {
    let good = ContentBuilder::new()
        .embed_names()
        .file("meshes/a.nif", &[1, 2, 3])
        .file("meshes/b.nif", &[1])
        .build();
    for total in [0_u8, 1, 19, 255] {
        let mut bytes = good.clone();
        bytes[24] = total;
        assert_eq!(directory(&bytes).unwrap().len(), 2, "total {total}");
        assert_eq!(lodwright(&bytes).unwrap().len(), 2, "total {total}");
        assert_eq!(sorter(&bytes).unwrap().0, 2, "total {total}");
    }
}

/// Lane finding (game-data lane, archives, classes `disagree.paths` and `bsa.path_reader.error`): the root file of an
/// archive whose only folder is stored with a zero length byte and no terminator, while the header counts one byte
/// of folder names. The three readers of this crate list the file under its whole name; `ba2`, under the
/// installer's size query, refuses the archive.
#[test]
fn an_unterminated_empty_folder_name_is_read_by_three_readers_and_taken_by_the_size_query_through_the_fallback()
 {
    let bytes = nvdata_testkit::lod_bsa::archive_with_an_unterminated_empty_folder_name("e.bin");
    assert_eq!(directory(&bytes).unwrap(), [("e.bin".to_owned(), 0, false)]);
    assert_eq!(lodwright(&bytes).unwrap(), [("e.bin".to_owned(), 0, false)]);
    assert_eq!(sorter(&bytes).unwrap(), (1, 1));
    // `ba2` refused it; the size query now reads it through the shared reader like the others.
    assert_eq!(
        sizes(&bytes, &["e.bin"]).unwrap(),
        [("e.bin".to_owned(), 0)]
    );
    assert_eq!(
        sizes(&bytes, &["other.bin"]).unwrap(),
        Vec::<(String, usize)>::new()
    );
}

#[test]
fn the_size_query_gives_the_first_error_when_the_fallback_refuses_too() {
    for bytes in [
        b"not an archive at all".to_vec(),
        Vec::new(),
        b"BSA\0".to_vec(),
    ] {
        let error = sizes(&bytes, &["a.bin"]).unwrap_err();
        assert!(
            error.contains("Failed to open BSA for size query"),
            "{error}"
        );
    }
}
