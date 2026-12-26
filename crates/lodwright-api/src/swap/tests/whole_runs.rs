// SPDX-License-Identifier: GPL-3.0-only
//! Whole runs on a disk that die while they replace the output folder, and the run after them.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lodwright_contract::{LevelRequest, MANIFEST_FILE, Request};
use lodwright_testkit::land::Heights;
use lodwright_testkit::world::{SyntheticWorld, world_plugin};
use lodwright_testkit::{covers, ids};
use nvbase_files::{FileSystem, OsFs};

use super::{Death, Dies, flushed_in_time};
use crate::generate::generate_on;
use crate::{CancelToken, GenerateOutcome, GenerateRequest, NoProgress};

/// A new folder with a data folder in it that has one small world.
fn world(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lodwright-swap-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("data")).unwrap();
    let world = SyntheticWorld::new(0xB00, "Island").cell(0, 0, Heights::flat(16.0));
    std::fs::write(
        root.join("data").join("Island.esm"),
        world_plugin(&[], &world, false),
    )
    .unwrap();
    root
}

/// A run into the folder `lod` of `root`. The two that `fine` gives write different meshes.
fn job(root: &Path, out: &str, fine: bool) -> GenerateRequest {
    let (data, out) = (root.join("data"), root.join(out));
    let mut request = Request::new(
        data.to_str().unwrap(),
        &["Island.esm"],
        out.to_str().unwrap(),
    );
    request.objects.enabled = false;
    request.trees.enabled = false;
    request.terrain.land_textures = false;
    request.limits.threads = Some(1);
    request.terrain.levels = vec![LevelRequest {
        level: 4,
        quality: 10.0,
        max_vertices: 2000,
        diffuse_size: 16,
        normal_size: 16,
        specular_alpha: false,
        skirts: fine,
    }];
    GenerateRequest::new(request)
}

fn run(fs: &dyn FileSystem, job: &GenerateRequest) -> Option<String> {
    match generate_on(fs, job, None, &mut NoProgress, &CancelToken::new()) {
        Ok(GenerateOutcome::Done { result }) => Some(result.code),
        _ => None,
    }
}

/// Every file below `dir` with its content, by its path with forward slashes.
fn below(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(next) = dirs.pop() {
        for entry in std::fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                let rel = path.strip_prefix(dir).unwrap();
                let parts = rel.iter().map(|part| part.to_str().unwrap());
                let name = parts.collect::<Vec<_>>().join("/");
                files.insert(name, std::fs::read(&path).unwrap());
            }
        }
    }
    files
}

#[test]
fn a_run_that_dies_while_it_replaces_the_lod_is_ended_by_the_next_one() {
    covers(&[ids::generate::staging::SWAP_MARKER]);
    let root = world("dies");
    let mut want = Vec::new();
    for fine in [false, true] {
        let job = job(&root, "plain", fine);
        assert_eq!(run(&OsFs, &job).as_deref(), Some("generated"));
        want.push(below(&root.join("plain")));
    }
    assert_ne!(want[0], want[1]);
    let out = root.join("lod");
    run(&OsFs, &job(&root, "lod", false)).unwrap();
    std::fs::write(out.join("notes.txt"), b"mine").unwrap();
    let steps = [
        ("flush folder", "lod.lodwright-staging"),
        ("rename", "lod.lodwright-swap"),
        ("rename", "lod.lodwright-old"),
        ("rename", "lod"),
        ("remove", "checkpoint.json"),
        ("remove", MANIFEST_FILE),
        ("remove folder", "lod.lodwright-old"),
    ];
    for (at, (kind, name)) in steps.into_iter().enumerate() {
        // each run asks for the other of the two, so that the old and the new LOD differ
        let fine = at % 2 == 0;
        let job = job(&root, "lod", fine);
        let dies = Dies::new(&OsFs, Death::After(kind, name.to_owned()));
        let _ = run(&dies, &job);
        assert!(dies.dead.get(), "no step `{kind} {name}`: {:?}", dies.done);
        // what runs next is a program that knows nothing of the other
        let code = run(&OsFs, &job);
        // before the marker the next run goes on with the work, after it that is only put in place
        let ended = at > 0;
        let expected = if ended { "up_to_date" } else { "generated" };
        assert_eq!(code.as_deref(), Some(expected), "{kind} {name}");
        let mut now = below(&out);
        assert_eq!(now.remove("notes.txt").as_deref(), Some(&b"mine"[..]));
        // the manifest has the digest of the request, and that has the name of the output folder
        now.remove(MANIFEST_FILE).unwrap();
        let mut good = want[usize::from(fine)].clone();
        good.remove(MANIFEST_FILE).unwrap();
        assert!(now == good, "{kind} {name}: {:?}", now.keys());
        let mut beside: Vec<_> = std::fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        beside.sort();
        assert_eq!(beside, ["data", "lod", "plain"], "{kind} {name}");
    }
}

#[test]
fn a_run_flushes_what_it_wrote_before_it_replaces_the_lod() {
    covers(&[ids::generate::staging::FSYNC_BEFORE_SWAP]);
    let root = world("flush");
    for fine in [false, true] {
        let all = Dies::new(&OsFs, Death::Steps(usize::MAX));
        let done = run(&all, &job(&root, "lod", fine));
        assert_eq!(done.as_deref(), Some("generated"));
        // on the first run the folder was not there yet, so its path still has the links of the temporary folder
        let real = std::fs::canonicalize(&root).unwrap();
        let resolved = |(kind, path): &(&'static str, PathBuf)| {
            let path = path
                .strip_prefix(&root)
                .map_or_else(|_| path.clone(), |rel| real.join(rel));
            (*kind, path)
        };
        let steps: Vec<_> = all.done.borrow().iter().map(resolved).collect();
        let out = real.join("lod");
        flushed_in_time(&steps, &out, &OsFs, "a whole run");
    }
}
