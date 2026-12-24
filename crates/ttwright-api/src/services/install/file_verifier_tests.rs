// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use ttwright_core::models::{InstallConfig, Location};
use ttwright_testkit::{TempDir, write};

fn location(kind: i32, value: &str) -> Location {
    Location {
        name: None,
        loc_type: kind,
        value: Some(value.to_owned()),
        create_folder: None,
        archive_type: None,
        archive_flags: None,
        files_flags: None,
        archive_compressed: None,
        extra: serde_json::Map::new(),
    }
}

/// Location 0 is the folder of the game, 1 the destination, 2 an archive in the destination.
fn resolver(dir: &TempDir) -> LocationResolver {
    let destination = dir.join("out").display().to_string();
    LocationResolver::new(
        vec![
            location(0, &dir.join("game").display().to_string()),
            location(0, "%DESTINATION%"),
            location(2, "%DESTINATION%/Out.bsa"),
        ],
        InstallConfig {
            destination_path: destination,
            ..InstallConfig::default()
        },
    )
}

fn check(kind: i32, inverted: bool, file: Option<&str>) -> Check {
    Check {
        check_type: kind,
        inverted,
        loc: 0,
        file: file.map(str::to_owned),
        checksums: None,
        free_size: None,
        custom_message: None,
        extra: serde_json::Map::new(),
    }
}

/// How one check ends: passed, failed and skipped, with the messages.
fn outcome(resolver: &LocationResolver, check: Check) -> ((usize, usize, usize), Vec<String>) {
    let result = FileVerifier::new(resolver).run_checks(&[check]).unwrap();
    assert_eq!(result.is_success(), result.failed == 0);
    assert_eq!(result.errors.len(), result.failed);
    (
        (result.passed, result.failed, result.skipped),
        result.errors,
    )
}

const PASS: (usize, usize, usize) = (1, 0, 0);
const FAIL: (usize, usize, usize) = (0, 1, 0);
const SKIP: (usize, usize, usize) = (0, 0, 1);

#[test]
fn a_file_must_be_there_or_must_not_be() {
    let dir = TempDir::new("check-exists");
    write(&dir.join("game/Data/There.esm"), b"synthetic");
    let r = resolver(&dir);
    let there = r"Data\There.esm";
    assert_eq!(outcome(&r, check(0, false, Some(there))).0, PASS);
    assert_eq!(outcome(&r, check(0, true, Some(there))).0, FAIL);
    assert_eq!(outcome(&r, check(0, false, Some("Data/none.esm"))).0, FAIL);
    assert_eq!(outcome(&r, check(0, true, Some("Data/none.esm"))).0, PASS);
    // A check without a file, or with one outside its folder, cannot pass, also not an inverted one.
    for file in [None, Some("../secret"), Some("")] {
        assert_eq!(outcome(&r, check(0, false, file)).0, FAIL);
        assert_eq!(outcome(&r, check(0, true, file)).0, FAIL);
    }
}

#[test]
fn a_file_whose_name_differs_in_case_only_is_the_file_of_the_check() {
    let dir = TempDir::new("check-case");
    write(&dir.join("game/data/there.esm"), b"synthetic");
    let r = resolver(&dir);
    let mut asked = check(0, false, Some(r"Data\There.ESM"));
    assert_eq!(outcome(&r, asked.clone()).0, PASS);
    asked.checksums = Some(compute_sha1(b"synthetic"));
    assert_eq!(outcome(&r, asked).0, PASS);
    assert_eq!(outcome(&r, check(0, true, Some(r"Data\There.ESM"))).0, FAIL);
}

#[test]
fn a_message_of_the_package_leads_the_reason() {
    let dir = TempDir::new("check-message");
    write(&dir.join("game/a"), b"synthetic");
    let r = resolver(&dir);
    let mut asked = check(0, false, Some("none"));
    asked.custom_message = Some("Verify your game".to_owned());
    let (_, errors) = outcome(&r, asked.clone());
    assert!(
        errors[0].starts_with("Verify your game: File not found: "),
        "{errors:?}"
    );
    asked.checksums = Some("00000000".to_owned());
    let (_, errors) = outcome(&r, asked.clone());
    assert!(
        errors[0].starts_with("Verify your game: Cannot read file "),
        "{errors:?}"
    );
    asked.file = Some("a".to_owned());
    let (_, errors) = outcome(&r, asked);
    assert!(
        errors[0].starts_with("Verify your game: Checksum mismatch "),
        "{errors:?}"
    );
}

#[test]
fn a_checksum_is_told_by_its_length_and_one_match_of_the_list_is_enough() {
    let dir = TempDir::new("check-sum");
    // The input and the values are the published examples of the three functions.
    write(&dir.join("game/a"), b"123456789");
    let crc32 = "CBF43926";
    let md5 = "25f9e794323b453885f5181f1b624d0b";
    let sha1 = "f7c3bc1d808e04732adf679965ccc34ca7ae3441";
    let r = resolver(&dir);
    let other = "0".repeat(40);
    for (sums, right) in [
        (crc32.to_owned(), true),
        (md5.to_owned(), true),
        (sha1.to_owned(), true),
        (format!("{other}\r\n {md5} \r\n"), true),
        (format!("{other},{crc32}"), true),
        (other.clone(), false),
        ("00000000,not a checksum".to_owned(), false),
        (" , ".to_owned(), false),
    ] {
        let mut asked = check(0, false, Some("a"));
        asked.checksums = Some(sums.clone());
        assert_eq!(
            outcome(&r, asked.clone()).0,
            if right { PASS } else { FAIL },
            "{sums}"
        );
        asked.inverted = true;
        assert_eq!(
            outcome(&r, asked).0,
            if right { FAIL } else { PASS },
            "{sums}"
        );
    }
    let mut asked = check(0, false, Some("a"));
    asked.checksums = Some(format!("{other},{md5}x"));
    let (_, errors) = outcome(&r, asked);
    assert!(
        errors[0].contains(sha1),
        "the message says what the file is: {errors:?}"
    );
}

#[test]
fn free_space_is_asked_of_the_storage_of_a_folder_that_is_not_there_yet() {
    let dir = TempDir::new("check-space");
    let r = resolver(&dir);
    let mut asked = check(1, false, None);
    asked.loc = 1;
    asked.free_size = Some(1);
    assert!(!dir.join("out").exists());
    assert_eq!(outcome(&r, asked.clone()).0, PASS);
    // 2^44 MB are 2^64 bytes: the product must not start again at zero.
    for huge in [1_i64 << 44, i64::MAX] {
        asked.free_size = Some(huge);
        let (counts, errors) = outcome(&r, asked.clone());
        assert_eq!(counts, FAIL, "{huge}");
        assert!(
            errors[0].starts_with("Insufficient space at "),
            "{errors:?}"
        );
    }
    asked.custom_message = Some("Make room".to_owned());
    assert!(outcome(&r, asked.clone()).1[0].starts_with("Make room ("));
    for none in [None, Some(0), Some(-1)] {
        asked.free_size = none;
        assert_eq!(outcome(&r, asked.clone()).0, SKIP);
    }
    asked.free_size = Some(1);
    asked.loc = 9;
    assert_eq!(outcome(&r, asked).0, FAIL);
}

#[test]
fn a_folder_that_windows_protects_does_not_pass_the_path_check() {
    let dir = TempDir::new("check-path");
    let r = resolver(&dir);
    assert_eq!(outcome(&r, check(2, false, None)).0, PASS);
    assert_eq!(outcome(&r, check(2, true, None)).0, FAIL);
    let protected = LocationResolver::new(
        vec![location(0, "/x/Program Files (x86)/Steam")],
        InstallConfig::default(),
    );
    let mut asked = check(2, false, None);
    let (counts, errors) = outcome(&protected, asked.clone());
    assert_eq!(counts, FAIL);
    assert!(errors[0].contains("Program Files"), "{errors:?}");
    asked.custom_message = Some("Move the game".to_owned());
    assert_eq!(outcome(&protected, asked.clone()).1, ["Move the game"]);
    asked.loc = 9;
    assert_eq!(outcome(&protected, asked).0, FAIL);
}

#[test]
fn every_check_is_run_and_counted_also_after_one_that_failed() {
    let dir = TempDir::new("check-all");
    write(&dir.join("game/a"), b"synthetic");
    let r = resolver(&dir);
    let verifier = FileVerifier::new(&r);
    let result = verifier
        .run_checks(&[
            check(0, false, Some("none")),
            check(0, false, Some("a")),
            check(9, false, None),
        ])
        .unwrap();
    assert_eq!((result.passed, result.failed, result.skipped), (1, 1, 1));
    assert!(verifier.run_checks(&[]).unwrap().is_success());
}

#[test]
fn a_resumed_install_passes_the_files_it_wrote_itself_and_no_others() {
    let dir = TempDir::new("check-own");
    let r = resolver(&dir);
    let out = dir.join("out");
    for file in ["Meshes/A.nif", "Meshes/B.nif", "Out.bsa"] {
        write(&out.join(file), b"synthetic");
    }
    let asset = |index, target_loc, path: &str| Asset {
        index,
        tags: 0,
        op_type: 0,
        params: String::new(),
        status: 0,
        source_loc: 0,
        target_loc,
        source_path: path.to_owned(),
        target_path: None,
    };
    let assets = [
        asset(0, 1, r"meshes\a.nif"),
        asset(1, 1, r"meshes\b.nif"),
        asset(2, 2, r"in\archive.txt"),
        // Outside the destination, so it is redirected, and so is the file it wrote.
        asset(3, 0, "outside.txt"),
    ];
    let journal = Journal::in_memory();
    journal.record_asset(0);
    journal.record_asset(3);
    let absent = |file: &str| Check {
        loc: 1,
        ..check(0, true, Some(file))
    };
    let own = files_written_by_journal(&r, &assets, &journal, &out);
    let redirected = out
        .join(ttwright_contract::REDIRECT_DIR)
        .join("location/outside.txt");
    assert!(own.contains(&path_key(&redirected)), "{own:?}");
    assert_eq!(own.len(), 2);
    let checks = ["Meshes/A.nif", "Meshes/B.nif", "Out.bsa"].map(absent);
    let result = FileVerifier::new(&r)
        .with_own_files(own)
        .run_checks(&checks)
        .unwrap();
    assert_eq!((result.passed, result.failed), (1, 2));
    let foreign: Vec<PathBuf> = result
        .inverted_failures
        .into_iter()
        .map(|f| f.path)
        .collect();
    assert_eq!(foreign, [out.join("Meshes/B.nif"), out.join("Out.bsa")]);
    // An archive counts once it is written whole, whatever is done of its files.
    journal.record_archive(2);
    let own = files_written_by_journal(&r, &assets, &journal, &out);
    let result = FileVerifier::new(&r)
        .with_own_files(own)
        .run_checks(&checks)
        .unwrap();
    assert_eq!((result.passed, result.failed), (2, 1));
}
