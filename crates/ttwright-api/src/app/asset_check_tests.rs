// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use std::collections::{BTreeMap, BTreeSet};

/// Folders and a package held as names: location 0 is a folder of game files, 1 a source archive, 2 the
/// destination folder, 3 an archive written, 9 nothing.
#[derive(Default)]
struct Fake {
    files: BTreeSet<(i32, String)>,
    unknown: BTreeSet<(i32, String)>,
    package: BTreeSet<String>,
    places: BTreeMap<i32, Place>,
}

impl Fake {
    fn new() -> Self {
        let mut fake = Self::default();
        fake.places.insert(0, Place::Folder);
        fake.places.insert(1, Place::SourceArchive);
        fake.places.insert(2, Place::Folder);
        fake.places.insert(3, Place::TargetArchive);
        fake
    }

    fn with_file(mut self, location: i32, path: &str) -> Self {
        self.files.insert((location, path.to_lowercase()));
        self
    }

    fn with_package(mut self, path: &str) -> Self {
        self.package.insert(path.to_lowercase());
        self
    }
}

impl SourceFacts for Fake {
    fn place(&self, location: i32) -> Place {
        self.places
            .get(&location)
            .copied()
            .unwrap_or(Place::Unknown)
    }

    fn exists(&self, location: i32, path: &str) -> Option<bool> {
        let key = (location, path.replace('\\', "/").to_lowercase());
        if self.unknown.contains(&key) {
            return None;
        }
        Some(self.files.contains(&key))
    }

    fn package_has(&self, path: &str) -> bool {
        self.package.contains(&path.to_lowercase())
    }
}

fn asset(index: usize, op: i32, from: (i32, &str), to: (i32, &str)) -> Asset {
    Asset {
        index,
        tags: 0,
        op_type: op,
        params: String::new(),
        status: 0,
        source_loc: from.0,
        target_loc: to.0,
        source_path: from.1.to_owned(),
        target_path: Some(to.1.to_owned()),
    }
}

fn kinds(problems: &[AssetProblem]) -> Vec<(usize, AssetProblemKind)> {
    problems.iter().map(|p| (p.index, p.kind.clone())).collect()
}

#[test]
fn a_whole_manifest_has_no_problem() {
    let facts = Fake::new()
        .with_file(0, "a.txt")
        .with_package("new.txt")
        .with_package("p.bin.xd3")
        .with_file(0, "p.bin")
        .with_file(1, "inside.nif");
    let assets = vec![
        asset(0, 0, (0, "a.txt"), (2, "a.txt")),
        asset(1, 1, (2, "new.txt"), (2, "new.txt")),
        asset(2, 2, (0, "p.bin"), (2, "p.bin")),
        asset(3, 0, (1, "inside.nif"), (3, "meshes\\inside.nif")),
    ];
    assert_eq!(check_assets(&assets, &facts), vec![]);
    assert_eq!(check_assets::<Asset>(&[], &facts), vec![]);
    assert_eq!(failure(&[]), None);
}

#[test]
fn a_source_file_that_is_not_there_is_missing() {
    let facts = Fake::new();
    let assets = vec![asset(4, 0, (0, "textures\\Absent.dds"), (2, "x.dds"))];
    assert_eq!(
        kinds(&check_assets(&assets, &facts)),
        vec![(
            4,
            AssetProblemKind::MissingSource {
                location: 0,
                path: "textures\\Absent.dds".into()
            }
        )]
    );
}

#[test]
fn a_source_that_cannot_be_told_is_left_to_the_work() {
    let mut facts = Fake::new();
    facts.unknown.insert((0, "later.txt".into()));
    let assets = vec![asset(0, 0, (0, "later.txt"), (2, "x"))];
    assert_eq!(check_assets(&assets, &facts), vec![]);
}

#[test]
fn a_source_that_another_asset_makes_is_not_missing_whatever_the_order() {
    let facts = Fake::new().with_package("new.txt");
    let reader_first = vec![
        asset(0, 0, (2, "New.txt"), (2, "early.txt")),
        asset(1, 1, (2, "new.txt"), (2, "new.txt")),
    ];
    assert_eq!(check_assets(&reader_first, &facts), vec![]);
    let reader_last = vec![reader_first[1].clone(), reader_first[0].clone()];
    assert_eq!(check_assets(&reader_last, &facts), vec![]);
}

#[test]
fn an_asset_that_only_makes_its_own_source_does_not_count_as_making_it() {
    // a patch in place of a file nobody else makes and that is not there
    let facts = Fake::new().with_package("f.xd3");
    let assets = vec![asset(0, 2, (2, "f"), (2, "f"))];
    assert_eq!(
        kinds(&check_assets(&assets, &facts)),
        vec![(
            0,
            AssetProblemKind::MissingSource {
                location: 2,
                path: "f".into()
            }
        )]
    );
}

#[test]
fn a_target_path_that_climbs_out_is_a_bad_path_and_so_is_an_absolute_or_empty_one() {
    let facts = Fake::new().with_file(0, "a").with_package("p");
    for (target, fault) in [
        ("..\\..\\escaped.txt", PathFault::Traversal),
        ("a/../../b", PathFault::Traversal),
        ("/etc/passwd", PathFault::Absolute),
        ("./", PathFault::Empty),
    ] {
        let assets = vec![asset(2, 0, (0, "a"), (2, target))];
        assert_eq!(
            kinds(&check_assets(&assets, &facts)),
            vec![(
                2,
                AssetProblemKind::BadPath {
                    role: PathRole::Target,
                    path: target.into(),
                    fault
                }
            )],
            "{target}"
        );
    }
    // a new file with a climbing target (the synthetic world's variant)
    let assets = vec![asset(0, 1, (2, "p"), (2, "..\\..\\escaped.txt"))];
    assert_eq!(check_assets(&assets, &facts).len(), 1);
}

#[test]
fn a_target_path_into_an_archive_is_not_a_folder_path() {
    let facts = Fake::new().with_file(0, "a");
    let assets = vec![asset(0, 0, (0, "a"), (3, "../x"))];
    assert_eq!(check_assets(&assets, &facts), vec![]);
}

#[test]
fn a_source_path_that_climbs_out_is_a_bad_path_and_not_a_missing_file() {
    let facts = Fake::new();
    let assets = vec![asset(0, 0, (0, "..\\secret"), (2, "x"))];
    assert_eq!(
        kinds(&check_assets(&assets, &facts)),
        vec![(
            0,
            AssetProblemKind::BadPath {
                role: PathRole::Source,
                path: "..\\secret".into(),
                fault: PathFault::Traversal
            }
        )]
    );
}

#[test]
fn an_operation_that_is_not_known_is_named_and_not_looked_into_further() {
    let facts = Fake::new();
    let assets = vec![asset(7, 3, (0, "missing"), (2, "../x"))];
    let problems = check_assets(&assets, &facts);
    assert_eq!(
        kinds(&problems),
        vec![(7, AssetProblemKind::UnknownOperation { op: 3 })]
    );
    assert_eq!(problems[0].code(), ErrorCode::UnsupportedFeature);
    assert_eq!(problems[0].feature().as_deref(), Some("asset_op:3"));
}

#[test]
fn the_package_must_hold_the_file_of_a_new_asset_and_the_patch_of_a_patch() {
    let facts = Fake::new().with_file(0, "base");
    let assets = vec![
        asset(0, 1, (2, "gone.txt"), (2, "gone.txt")),
        asset(1, 2, (0, "base"), (2, "patched")),
    ];
    assert_eq!(
        kinds(&check_assets(&assets, &facts)),
        vec![
            (
                0,
                AssetProblemKind::MissingPackageFile {
                    path: "gone.txt".into()
                }
            ),
            (
                1,
                AssetProblemKind::MissingPackageFile {
                    path: "patched.xd3".into()
                }
            ),
        ]
    );
}

#[test]
fn a_location_that_the_manifest_does_not_have_is_named_for_source_and_target() {
    let facts = Fake::new();
    let assets = vec![
        asset(0, 0, (9, "a"), (2, "a")),
        asset(1, 0, (0, "a"), (9, "a")),
    ];
    let found = kinds(&check_assets(&assets, &facts));
    assert!(found.contains(&(0, AssetProblemKind::UnknownLocation { location: 9 })));
    assert!(found.contains(&(1, AssetProblemKind::UnknownLocation { location: 9 })));
}

#[test]
fn a_source_archive_that_does_not_hold_the_file_is_missing_and_one_that_cannot_be_told_is_not() {
    let facts = Fake::new().with_file(1, "meshes/a.nif");
    let assets = vec![
        asset(0, 0, (1, "meshes\\A.nif"), (2, "a.nif")),
        asset(1, 0, (1, "meshes\\b.nif"), (2, "b.nif")),
    ];
    assert_eq!(
        kinds(&check_assets(&assets, &facts)),
        vec![(
            1,
            AssetProblemKind::MissingSource {
                location: 1,
                path: "meshes\\b.nif".into()
            }
        )]
    );
}

#[test]
fn the_problems_of_every_asset_are_all_reported_with_their_manifest_index() {
    let facts = Fake::new().with_file(0, "ok");
    let assets = vec![
        asset(10, 0, (0, "ok"), (2, "ok")),
        asset(11, 0, (0, "no"), (2, "no")),
        asset(12, 0, (0, "ok"), (2, "../up")),
    ];
    let indices: Vec<usize> = check_assets(&assets, &facts)
        .iter()
        .map(|p| p.index)
        .collect();
    assert_eq!(indices, vec![11, 12]);
}

#[test]
fn the_failure_leads_with_an_unknown_operation_and_lists_ten_problems_then_counts() {
    let facts = Fake::new();
    let mut assets: Vec<Asset> = (0..13)
        .map(|n| asset(n, 0, (0, &format!("absent{n}")), (2, "x")))
        .collect();
    assets.push(asset(13, 3, (0, "a"), (2, "b")));
    let problems = check_assets(&assets, &facts);
    let (code, feature, message) = failure(&problems).unwrap();
    assert_eq!(code, ErrorCode::UnsupportedFeature);
    assert_eq!(feature.as_deref(), Some("asset_op:3"));
    assert!(message.contains("nothing was written"), "{message}");
    assert!(message.contains("asset #9:"), "{message}");
    assert!(!message.contains("asset #10:"), "{message}");
    assert!(message.ends_with("and 4 more"), "{message}");

    let (code, feature, _) = failure(&problems[..1]).unwrap();
    assert_eq!((code, feature), (ErrorCode::AssetFailed, None));
}

#[test]
fn every_problem_reads_as_a_sentence_that_names_the_asset() {
    let all = [
        AssetProblemKind::UnknownOperation { op: 3 },
        AssetProblemKind::BadPath {
            role: PathRole::Source,
            path: "p".into(),
            fault: PathFault::Empty,
        },
        AssetProblemKind::BadPath {
            role: PathRole::Target,
            path: "p".into(),
            fault: PathFault::Traversal,
        },
        AssetProblemKind::BadPath {
            role: PathRole::Target,
            path: "p".into(),
            fault: PathFault::Absolute,
        },
        AssetProblemKind::UnknownLocation { location: 5 },
        AssetProblemKind::MissingSource {
            location: 1,
            path: "p".into(),
        },
        AssetProblemKind::MissingPackageFile { path: "p".into() },
    ];
    let texts: Vec<String> = all
        .into_iter()
        .map(|kind| AssetProblem { index: 8, kind }.to_string())
        .collect();
    assert!(
        texts.iter().all(|t| t.starts_with("asset #8: ")),
        "{texts:?}"
    );
    let distinct: BTreeSet<&String> = texts.iter().collect();
    assert_eq!(distinct.len(), texts.len());
    assert!(texts[1].contains("source path") && texts[1].contains("is empty"));
    assert!(texts[2].contains("target path") && texts[2].contains("climbs out"));
    assert!(texts[3].contains("is not relative"));
}
