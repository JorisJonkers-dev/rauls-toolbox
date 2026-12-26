// SPDX-License-Identifier: GPL-3.0-only
//! A run with `limits.memory_cap_mib` stays below it, measured, and writes the bytes of a run without a limit; a run that
//! cannot is refused before it writes anything, with a number that is enough.
//!
//! The peak of the resident size comes from the kernel (`VmHWM`), so this runs where that exists (Linux), and it is the
//! only test in this file: another one in the same process would move the peak.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use lodwright_api::{CancelToken, Error, GenerateOutcome, GenerateRequest, NoProgress, generate};
use lodwright_contract::{Request, WARNINGS_FILE, sha256_digest};
use lodwright_testkit::dds::{Pixels, build_file};
use lodwright_testkit::land::{Heights, encode_btxt};
use lodwright_testkit::plugin::{Group, PluginBuilder, Record};
use lodwright_testkit::world::{
    SyntheticWorld, ltex_record, record_group, txst_record, world_group,
};
use lodwright_testkit::{covers, ids};
use nvdata_nif::{TerrainBlock, terrain_block};

const VISIBLE_FROM_AFAR: u32 = 0x8000;
const TREE_LOD: u32 = 0x40;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lodwright-cap-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn put(data: &Path, path: &str, bytes: &[u8]) {
    let file = path.split('/').fold(data.to_path_buf(), |p, s| p.join(s));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
}

/// A far model of one square with a diffuse and a normal texture.
fn model(texture: &str, normal: &str) -> Vec<u8> {
    terrain_block(&TerrainBlock {
        origin: (0.0, 0.0),
        size: 100.0,
        vertices: &[
            [0.0; 3],
            [100.0, 0.0, 0.0],
            [100.0, 100.0, 0.0],
            [0.0, 100.0, 0.0],
        ],
        indices: &[0, 1, 2, 0, 2, 3],
        textures: [texture, normal],
        water: None,
    })
    .unwrap()
    .write()
    .unwrap()
}

/// What a made-up world is large in.
#[derive(Clone, Copy)]
struct Shape {
    cells: i32,
    land_textures: u32,
    land_size: u32,
    objects: u32,
    object_size: u32,
    trees: u32,
}

impl Shape {
    const SMALL: Self = Self {
        cells: 4,
        land_textures: 1,
        land_size: 64,
        objects: 0,
        object_size: 8,
        trees: 0,
    };
}

/// A texture of one colour, the `n`th.
fn solid(size: u32, n: u32) -> Vec<u8> {
    let colour = u16::try_from(n * 97 % 60_000 + 1).unwrap();
    build_file(size, size, 1, &Pixels::Bc1Solid { colour })
}

fn stat(id: u32, path: &str, flags: u32) -> Record {
    let mut stat = Record::new(*b"STAT", id)
        .with_subrecord(*b"MODL", format!("{path}\0").into_bytes())
        .with_subrecord(*b"OBND", vec![0, 0, 0, 0, 0, 0, 100, 0, 100, 0, 100, 0]);
    stat.flags = flags;
    stat
}

/// A square of rough land with its textures: the records of the sets, of the land textures, and the world.
fn land(data: &Path, shape: Shape) -> (Vec<Record>, Vec<Record>, SyntheticWorld) {
    let (mut sets, mut textures) = (Vec::new(), Vec::new());
    for n in 0..shape.land_textures {
        let (file, normal) = (format!("land/g{n}.dds"), format!("land/g{n}_n.dds"));
        put(
            data,
            &format!("textures/{file}"),
            &solid(shape.land_size, n),
        );
        put(
            data,
            &format!("textures/{normal}"),
            &solid(shape.land_size, n + 100),
        );
        let (file, normal) = (file.replace('/', "\\"), normal.replace('/', "\\"));
        sets.push(txst_record(
            0x500 + n,
            &format!("Set{n}"),
            Some(&file),
            Some(&normal),
        ));
        textures.push(ltex_record(
            0x600 + n,
            &format!("Ground{n}"),
            None,
            Some(0x500 + n),
        ));
    }
    let edge = f32::from(i16::try_from(shape.cells).unwrap()) * 4096.0;
    let mut world = SyntheticWorld::new(0xB00, "Basin")
        .named()
        .land_data(0.0, 0.0)
        .bounds([0.0, 0.0], [edge, edge]);
    for n in 0..shape.cells * shape.cells {
        let base = 0x600 + u32::try_from(n).unwrap() % shape.land_textures;
        let layers = (0..4)
            .map(|q| (*b"BTXT", encode_btxt(base, q, -1)))
            .collect();
        let height = f32::from(u16::try_from(n * 7 % 11).unwrap()) * 64.0;
        let rough = move |i: usize, j: usize| {
            let bump = u16::try_from((i * 7919 + j * 104_729 + (i * j) % 31) % 23).unwrap();
            let inside = !i.is_multiple_of(32) && !j.is_multiple_of(32);
            height + if inside { f32::from(bump) * 8.0 } else { 0.0 }
        };
        let (x, y) = (n / shape.cells, n % shape.cells);
        world = world.cell_with_subrecords(x, y, Heights::from_fn(rough), layers);
    }
    (sets, textures, world)
}

fn data_folder(shape: Shape) -> PathBuf {
    let data = temp("data");
    let (sets, textures, world) = land(&data, shape);
    let mut stats = Vec::new();
    let mut places = Group::new(1, 0xB00_u32.to_le_bytes());
    for n in 0..shape.objects + shape.trees {
        let base = 0x1000 + n;
        if n < shape.objects {
            let (file, normal) = (format!("house/w{n}.dds"), format!("house/w{n}_n.dds"));
            put(
                &data,
                &format!("textures/{file}"),
                &solid(shape.object_size, n + 200),
            );
            put(
                &data,
                &format!("textures/{normal}"),
                &solid(shape.object_size, n + 300),
            );
            let far = model(&format!("textures/{file}"), &format!("textures/{normal}"));
            put(&data, &format!("meshes/house/h{n}_lod.nif"), &far);
            stats.push(stat(base, &format!("house\\h{n}.nif"), VISIBLE_FROM_AFAR));
        } else {
            let file = format!("textures/terrain/lodgen/basin.esm/pine{n}_{base:08X}.dds");
            put(&data, &file, &solid(256, n + 400));
            stats.push(stat(base, &format!("trees\\pine{n}.nif"), TREE_LOD));
        }
        for k in 0..20 {
            let at = f32::from(u16::try_from((n * 20 + k) * 611 % 16_000).unwrap());
            let mut place = Vec::new();
            for v in [at, at, 0.0, 0.0, 0.0, 0.0] {
                place.extend_from_slice(&v.to_le_bytes());
            }
            let place = Record::new(*b"REFR", 0x10_000 + n * 100 + k)
                .with_subrecord(*b"NAME", base.to_le_bytes().to_vec())
                .with_subrecord(*b"DATA", place);
            places = places.with(place);
        }
    }
    let plugin = PluginBuilder::new()
        .group(record_group(*b"TXST", sets))
        .group(record_group(*b"LTEX", textures))
        .group(record_group(*b"STAT", stats))
        .group(world_group(&world, false))
        .group(places)
        .build();
    put(&data, "Basin.esm", &plugin);
    data
}

fn request(data: &Path, out: &Path, cap: Option<u64>) -> Request {
    let mut request = Request::new(
        data.to_str().unwrap(),
        &["Basin.esm"],
        out.to_str().unwrap(),
    );
    request.limits.threads = Some(8);
    request.limits.memory_cap_mib = cap;
    // the search for unseen land is a part of what a run holds
    request.terrain.drop_unseen = Some(512.0);
    request
}

/// Runs the job; the highest peak of its steps in MiB with what came out.
fn run(request: Request) -> Result<u64, Error> {
    let job = GenerateRequest::new(request);
    match generate(&job, &mut NoProgress, &CancelToken::new())? {
        GenerateOutcome::Done { result } => {
            assert_eq!(result.code, "generated", "{result:?}");
            let peaks = result.steps.iter().filter_map(|s| s.peak_memory_mib);
            Ok(peaks.max().unwrap_or(0))
        }
        GenerateOutcome::Cancelled => panic!("nobody cancelled"),
    }
}

/// The files of `dir` with their digests, but for the warnings: a run with fewer threads says so there.
fn files(dir: &Path, of: &Path, into: &mut BTreeMap<PathBuf, String>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, of, into);
        } else if entry.file_name() != WARNINGS_FILE {
            let digest = sha256_digest(&std::fs::read(&path).unwrap());
            into.insert(path.strip_prefix(of).unwrap().to_path_buf(), digest);
        }
    }
}

/// Moves the output away and gives its files.
fn take(out: &Path) -> BTreeMap<PathBuf, String> {
    let mut all = BTreeMap::new();
    files(out, out, &mut all);
    std::fs::remove_dir_all(out).unwrap();
    all
}

#[test]
fn a_run_with_a_limit_stays_below_it_and_writes_the_same_bytes_or_is_refused_at_its_start() {
    covers(&[ids::generate::memory::MEMORY_CAP_OPTION]);
    // the most is held for the land textures in the first world, for the atlases in the second
    let shapes = [
        Shape {
            land_textures: 6,
            land_size: 2048,
            ..Shape::SMALL
        },
        Shape {
            objects: 4,
            object_size: 1024,
            trees: 30,
            ..Shape::SMALL
        },
    ];
    for (n, shape) in shapes.into_iter().enumerate() {
        let data = data_folder(shape);
        let folder = temp("out");
        let out = folder.join("lod");
        // a limit that is far too small is refused, first for the plugins alone and then for the whole run
        let (mut cap, mut refusals) = (1, 0);
        let peak = loop {
            match run(request(&data, &out, Some(cap))) {
                Ok(peak) => break peak,
                Err(refused) => {
                    assert_eq!(refused.code, "memory_limit", "{refused}");
                    let left = std::fs::read_dir(&folder).unwrap().flatten();
                    let left: Vec<_> = left.map(|e| e.file_name()).collect();
                    assert!(
                        left.iter().all(|f| f == "lod.lodwright-lock"),
                        "world {n}: a refused run left {left:?}"
                    );
                    refusals += 1;
                    let enough = refused.memory.unwrap().enough_mib;
                    let words: Vec<&str> = refused.summary.split(' ').collect();
                    let least: u64 = words.into_iter().find_map(|w| w.parse().ok()).unwrap();
                    assert!(least > cap && refusals < 5, "world {n}: {refused}");
                    assert_eq!(
                        enough.is_none(),
                        refused.summary.contains("more than"),
                        "world {n}: {refused}"
                    );
                    cap = enough.unwrap_or(least);
                    if enough.is_some() {
                        // the number of a run that was counted to its end is enough
                        break run(request(&data, &out, Some(cap))).unwrap();
                    }
                }
            }
        };
        assert!(
            refusals >= 2,
            "world {n}: only {refusals} refusals, so nothing was counted"
        );
        assert!(
            peak <= cap,
            "world {n}: a peak of {peak} MiB under a limit of {cap}"
        );
        let held = take(&out);
        let free = run(request(&data, &out, None)).unwrap();
        assert_eq!(held, take(&out), "world {n}");
        // only where the system tells the peak: without the limit the threads together pass it
        if n == 0 && free > 0 {
            assert!(
                free > cap,
                "world {n}: {free} MiB without a limit of {cap} MiB"
            );
        }
        println!("world {n}: a peak of {peak} MiB under {cap} MiB, {free} MiB without a limit");
        for dir in [data, folder] {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
