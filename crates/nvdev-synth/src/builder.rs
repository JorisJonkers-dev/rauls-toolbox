// SPDX-License-Identifier: GPL-3.0-only
//! Builds the model of a world from a [`Spec`]: the install with its plugins (a base master, add-on masters, mods
//! that move, disable, delete and add references, filler plugins), the terrain, the base objects and the assets they
//! need. Deterministic: the same spec gives the same model.

use std::collections::BTreeSet;

use lodwright_testkit::land::{Heights, SIDE};
use nvdata_testkit::rng::Rng;

use crate::model::{
    AbsId, ArchiveModel, Asset, BaseModel, CellModel, Edits, INITIALLY_DISABLED, Install,
    InteriorModel, Kind, LandTexture, PluginModel, RefModel, Shape, World, WorldModel,
};
use crate::noise::{WATER_LEVEL, height_at};
use crate::spec::{Game, Spec};

/// Visible When Distant.
pub const VISIBLE_WHEN_DISTANT: u32 = 0x8000;
/// High Priority LOD.
pub const HIGH_PRIORITY_LOD: u32 = 0x1_0000;
/// Has Tree LOD.
pub const HAS_TREE_LOD: u32 = 0x40;
/// World units per cell edge.
pub const CELL_UNITS: f32 = 4096.0;

const BASE_LOW: u32 = 0x100;
const LTEX_LOW: u32 = 0x80;
const WORLD_LOW: u32 = 0xB00;
const CELL_LOW: u32 = 0x1_0000;
const INTERIOR_LOW: u32 = 0x20_0000;
const REF_LOW: u32 = 0x80_0000;

struct Gen {
    rng: Rng,
}

impl Gen {
    fn unit(&mut self) -> f32 {
        self.rng.below(1 << 20) as f32 / (1 << 20) as f32
    }

    fn between(&mut self, lo: f32, hi: f32) -> f32 {
        let v = lo + self.unit() * (hi - lo);
        (v * 16.0).round() / 16.0
    }
}

fn plugin(name: &str, index: usize, master_flag: bool, masters: Vec<usize>) -> PluginModel {
    PluginModel {
        name: name.to_owned(),
        index,
        master_flag,
        masters,
        land_textures: Vec::new(),
        bases: Vec::new(),
        worlds: Vec::new(),
        interiors: Vec::new(),
        edits: Edits::default(),
    }
}

fn base_for(g: &mut Gen, index: usize, n: u32, kind: Kind) -> BaseModel {
    let (stem, shape, flags) = match kind {
        Kind::StaticLod => (
            "block",
            Shape {
                half: g.between(40.0, 120.0),
                height: g.between(80.0, 300.0),
            },
            VISIBLE_WHEN_DISTANT,
        ),
        Kind::Tree => (
            "tree",
            Shape {
                half: g.between(40.0, 80.0),
                height: g.between(300.0, 500.0),
            },
            HAS_TREE_LOD,
        ),
        Kind::Large => (
            "hall",
            Shape {
                half: g.between(300.0, 600.0),
                height: g.between(600.0, 1200.0),
            },
            VISIBLE_WHEN_DISTANT | HIGH_PRIORITY_LOD,
        ),
        Kind::Small => (
            "crate",
            Shape {
                half: g.between(10.0, 30.0),
                height: g.between(20.0, 60.0),
            },
            0,
        ),
        Kind::Plain => (
            "slab",
            Shape {
                half: g.between(40.0, 90.0),
                height: g.between(40.0, 90.0),
            },
            VISIBLE_WHEN_DISTANT,
        ),
    };
    let ext = if kind == Kind::Tree { "spt" } else { "nif" };
    let h = shape.half as i16;
    BaseModel {
        id: AbsId {
            plugin: index,
            low: BASE_LOW + n,
        },
        kind,
        editor_id: format!("Synth{stem}{index}x{n}"),
        model: format!("synth\\{stem}{index}x{n}.{ext}"),
        flags,
        bounds: [-h, -h, 0, h, h, shape.height as i16],
    }
}

/// The file stem of a base's model, lower case.
#[must_use]
pub fn model_stem(base: &BaseModel) -> String {
    let name = base.model.rsplit('\\').next().unwrap_or(&base.model);
    name.rsplit_once('.')
        .map_or(name, |(s, _)| s)
        .to_ascii_lowercase()
}

fn new_ref(
    g: &mut Gen,
    owner: usize,
    n: u32,
    base: &BaseModel,
    cell: (i32, i32),
    seed: u64,
) -> RefModel {
    let x = cell.0 as f32 * CELL_UNITS + g.between(64.0, CELL_UNITS - 64.0);
    let y = cell.1 as f32 * CELL_UNITS + g.between(64.0, CELL_UNITS - 64.0);
    let gx = (x / 128.0) as i64;
    let gy = (y / 128.0) as i64;
    let z = height_at(seed, gx, gy);
    let scaled = g.rng.below(5) == 0;
    let disabled = g.rng.below(20) == 0;
    let rotated = g.rng.below(2) == 0;
    RefModel {
        id: AbsId {
            plugin: owner,
            low: REF_LOW + n,
        },
        base: base.id,
        pos: [x, y, z],
        rot: [0.0, 0.0, if rotated { g.between(0.0, 6.25) } else { 0.0 }],
        scale: if scaled { g.between(0.5, 2.0) } else { 1.0 },
        flags: if disabled { INITIALLY_DISABLED } else { 0 },
    }
}

fn land_textures() -> Vec<LandTexture> {
    ["sand", "grass", "rock", "snow"]
        .iter()
        .enumerate()
        .map(|(i, name)| LandTexture {
            ltex: AbsId {
                plugin: 0,
                low: LTEX_LOW + u32::try_from(i).unwrap_or(0),
            },
            set: AbsId {
                plugin: 0,
                low: LTEX_LOW + 0x10 + u32::try_from(i).unwrap_or(0),
            },
            editor_id: format!("Synth{name}"),
            diffuse: format!("landscape\\synth\\{name}.dds"),
        })
        .collect()
}

fn cell_model(seed: u64, texs: &[LandTexture], index: u32, x: i32, y: i32) -> CellModel {
    let heights = Heights::from_fn(|i, j| {
        height_at(
            seed,
            i64::from(x) * (SIDE as i64 - 1) + i as i64,
            i64::from(y) * (SIDE as i64 - 1) + j as i64,
        )
    });
    let mean = heights.0.iter().sum::<f32>() / heights.0.len() as f32;
    let water = heights.0.iter().any(|h| *h < WATER_LEVEL);
    let pick = if mean < WATER_LEVEL {
        0
    } else if mean < 200.0 {
        1
    } else if mean < 700.0 {
        2
    } else {
        3
    };
    let t = |k: usize| texs[k % 4].ltex;
    CellModel {
        id: AbsId {
            plugin: 0,
            low: CELL_LOW + index,
        },
        x,
        y,
        heights: Some(heights),
        water,
        textures: Some(([t(pick), t(pick), t(pick + 1), t(pick)], t(pick + 1))),
        refs: Vec::new(),
    }
}

/// Builds the world.
///
/// # Panics
/// Never for a [`Spec`] (sizes are chosen so ids fit their fields).
#[must_use]
pub fn build(spec: Spec) -> World {
    let params = spec.size.params();
    let mut g = Gen {
        rng: Rng::new(spec.seed ^ 0x5EED_0000_0000_0001),
    };
    let game = spec.game;
    let addons = game.addon_names();
    let texs = land_textures();

    // --- the base master
    let mut base = plugin(game.master_name(), 0, true, vec![]);
    base.land_textures = texs.clone();
    let counts = [
        (Kind::StaticLod, 6),
        (Kind::Tree, 3),
        (Kind::Large, 3),
        (Kind::Small, 4),
        (Kind::Plain, 2),
    ];
    let mut n = 0;
    for (kind, count) in counts {
        for _ in 0..count {
            base.bases.push(base_for(&mut g, 0, n, kind));
            n += 1;
        }
    }
    let origin = (-params.cells_w / 2, -params.cells_h / 2);
    let mut cells = Vec::new();
    let mut ref_n = 0;
    for j in 0..params.cells_h {
        for i in 0..params.cells_w {
            let index = u32::try_from(cells.len()).expect("few cells");
            let (x, y) = (origin.0 + i, origin.1 + j);
            let mut cell = cell_model(spec.seed, &texs, index, x, y);
            let count = g.rng.below(params.refs_per_cell * 2 + 1);
            for _ in 0..count {
                let b =
                    &base.bases[g.rng.below(u32::try_from(base.bases.len()).unwrap_or(1)) as usize];
                cell.refs
                    .push(new_ref(&mut g, 0, ref_n, b, (x, y), spec.seed));
                ref_n += 1;
            }
            cells.push(cell);
        }
    }
    base.worlds.push(WorldModel {
        id: AbsId {
            plugin: 0,
            low: WORLD_LOW,
        },
        name: game.world_name().to_owned(),
        defines: true,
        heights: (128.0, WATER_LEVEL),
        cells,
    });
    for k in 0..params.interiors {
        let mut refs = Vec::new();
        for _ in 0..3 {
            let b = base.bases[g.rng.below(u32::try_from(base.bases.len()).unwrap_or(1)) as usize]
                .clone();
            refs.push(new_ref(&mut g, 0, ref_n, &b, (0, 0), spec.seed));
            ref_n += 1;
        }
        base.interiors.push(InteriorModel {
            id: AbsId {
                plugin: 0,
                low: INTERIOR_LOW + k,
            },
            name: format!("SynthRoom{k}"),
            refs,
        });
    }

    let mut plugins = vec![base];

    // --- add-on masters: more bases, references in existing cells
    for (k, name) in addons.iter().enumerate() {
        let index = k + 1;
        let mut p = plugin(name, index, true, vec![0]);
        for (m, kind) in [Kind::StaticLod, Kind::Large, Kind::Tree]
            .into_iter()
            .enumerate()
        {
            p.bases
                .push(base_for(&mut g, index, u32::try_from(m).unwrap_or(0), kind));
        }
        let world = plugins[0].worlds[0].clone();
        let mut cells_with = Vec::new();
        let mut n = 0;
        for _ in 0..(params.cells_w.max(2) as usize) {
            let c =
                &world.cells[g.rng.below(u32::try_from(world.cells.len()).unwrap_or(1)) as usize];
            let b = p.bases[g.rng.below(3) as usize].clone();
            let r = new_ref(&mut g, index, n, &b, (c.x, c.y), spec.seed);
            n += 1;
            cells_with.push(CellModel {
                id: c.id,
                x: c.x,
                y: c.y,
                heights: None,
                water: false,
                textures: None,
                refs: vec![r],
            });
        }
        p.worlds.push(WorldModel {
            id: world.id,
            name: world.name,
            defines: false,
            heights: world.heights,
            cells: cells_with,
        });
        plugins.push(p);
    }

    // --- mods
    let master_indices = vec![0, 1, 2];
    let mut touched: BTreeSet<AbsId> = BTreeSet::new();
    let base_world = plugins[0].worlds[0].clone();
    for m in 0..params.mods {
        let index = plugins.len();
        let mut p = plugin(
            &format!("SynthMod{m:03}.esp"),
            index,
            false,
            master_indices.clone(),
        );
        let mut edits = Edits::default();
        let mut by_cell: Vec<CellModel> = Vec::new();
        let cell_for = |by_cell: &mut Vec<CellModel>, c: &CellModel| -> usize {
            if let Some(i) = by_cell.iter().position(|e| e.id == c.id) {
                return i;
            }
            by_cell.push(CellModel {
                id: c.id,
                x: c.x,
                y: c.y,
                heights: None,
                water: false,
                textures: None,
                refs: Vec::new(),
            });
            by_cell.len() - 1
        };
        for action in 0..4 {
            for _ in 0..8 {
                let c = &base_world.cells[g
                    .rng
                    .below(u32::try_from(base_world.cells.len()).unwrap_or(1))
                    as usize];
                let Some(r) = c.refs.iter().find(|r| !touched.contains(&r.id)) else {
                    continue;
                };
                touched.insert(r.id);
                let slot = cell_for(&mut by_cell, c);
                let mut edited = r.clone();
                match action {
                    0 => {
                        let local = edited.pos[0].rem_euclid(CELL_UNITS);
                        edited.pos[0] += if local > CELL_UNITS / 2.0 {
                            -96.0
                        } else {
                            96.0
                        };
                        edits.moved.push((r.id, edited.pos));
                    }
                    1 => {
                        edited.flags |= INITIALLY_DISABLED;
                        edits.disabled.push(r.id);
                    }
                    2 => {
                        edited.flags |= crate::model::DELETED;
                        edits.deleted.push(r.id);
                    }
                    _ => {
                        let b = plugins[0].bases[g.rng.below(6) as usize].clone();
                        let added = new_ref(
                            &mut g,
                            index,
                            5000 + u32::try_from(edits.added.len()).unwrap_or(0),
                            &b,
                            (c.x, c.y),
                            spec.seed,
                        );
                        edits.added.push(added.id);
                        by_cell[slot].refs.push(added);
                        break;
                    }
                }
                by_cell[slot].refs.push(edited);
                break;
            }
        }
        // one base loses its far flag
        let victim = plugins[0].bases[usize::try_from(m).unwrap_or(0) % 6].clone();
        let mut changed = victim;
        changed.flags &= !VISIBLE_WHEN_DISTANT;
        edits.bases_changed.push(changed.id);
        p.bases.push(changed);
        p.worlds.push(WorldModel {
            id: base_world.id,
            name: base_world.name.clone(),
            defines: false,
            heights: base_world.heights,
            cells: by_cell,
        });
        p.edits = edits;
        plugins.push(p);
    }
    for f in 0..params.filler_plugins {
        let index = plugins.len();
        let mut p = plugin(&format!("SynthFill{f:03}.esp"), index, false, vec![0]);
        p.bases.push(base_for(&mut g, index, 0, Kind::Small));
        plugins.push(p);
    }

    let mut install = Install {
        game,
        exe_version: game.exe_version(),
        ini: ini_files(game),
        plugins,
        archives: Vec::new(),
        loose: Vec::new(),
    };
    assets(&mut install, spec, params.filler_bytes);
    World { spec, install }
}

fn ini_files(game: Game) -> Vec<(String, String)> {
    let archives = game.archive_names().join(", ");
    vec![
        (
            "Fallout.ini".to_owned(),
            format!(
                "[General]\nSLocalSavePath=Games\\{}\n[Archive]\nSArchiveList={archives}\nbInvalidateOlderFiles=1\n",
                game.folder_name()
            ),
        ),
        (
            "FalloutPrefs.ini".to_owned(),
            "[Display]\niSize W=1280\niSize H=720\nbFullScreen=0\n".to_owned(),
        ),
    ]
}

fn assets(install: &mut Install, spec: Spec, filler: usize) {
    let mut meshes = ArchiveModel {
        name: install.game.archive_names()[0].to_owned(),
        files: Vec::new(),
    };
    let mut textures = ArchiveModel {
        name: install.game.archive_names()[1].to_owned(),
        files: Vec::new(),
    };
    let mut sounds = ArchiveModel {
        name: install.game.archive_names()[2].to_owned(),
        files: Vec::new(),
    };
    let mut loose = Vec::new();
    let mut seed = spec.seed;
    let mut next_seed = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        seed
    };
    let mut formats = [1u8, 3, 2, 5].into_iter().cycle();
    for p in &install.plugins {
        for b in &p.bases {
            let stem = model_stem(b);
            let bounds = b.bounds;
            let shape = Shape {
                half: f32::from(bounds[3]),
                height: f32::from(bounds[5]),
            };
            let tex = format!("textures\\synth\\{stem}.dds");
            let tex_file = Asset::Texture {
                bc: formats.next().unwrap_or(1),
                size: 32,
                seed: next_seed(),
            };
            if b.kind == Kind::Tree {
                let plugin = p.name.to_ascii_lowercase();
                loose.push((
                    format!(
                        "textures/terrain/lodgen/{plugin}/{stem}_{:08X}.dds",
                        b.id.low
                    ),
                    Asset::Texture {
                        bc: 3,
                        size: 64,
                        seed: next_seed(),
                    },
                ));
                loose.push((
                    format!(
                        "textures/terrain/lodgen/{plugin}/{stem}_{:08X}.txt",
                        b.id.low
                    ),
                    Asset::Text("[LOD]\nwidth=128\nheight=256\n".to_owned()),
                ));
                textures.files.push((tex.replace('\\', "/"), tex_file));
                continue;
            }
            meshes.files.push((
                format!("meshes/synth/{stem}.nif"),
                Asset::Mesh {
                    shape,
                    texture: tex.clone(),
                },
            ));
            textures.files.push((tex.replace('\\', "/"), tex_file));
            if matches!(b.kind, Kind::StaticLod | Kind::Large) {
                loose.push((
                    format!("meshes/synth/{stem}_lod.nif"),
                    Asset::Mesh {
                        shape: Shape {
                            half: shape.half,
                            height: shape.height,
                        },
                        texture: tex,
                    },
                ));
            }
        }
        for t in &p.land_textures {
            loose.push((
                format!("textures/{}", t.diffuse.replace('\\', "/")),
                Asset::Texture {
                    bc: 1,
                    size: 64,
                    seed: next_seed(),
                },
            ));
        }
    }
    loose.push((
        "sound/synth/loose.wav".to_owned(),
        Asset::Sound { samples: 4410 },
    ));
    for k in 0..3u32 {
        sounds.files.push((
            format!("sound/synth/stub{k}.wav"),
            Asset::Sound {
                samples: 200 + k * 50,
            },
        ));
    }
    if filler > 0 {
        sounds.files.push((
            "sound/synth/bulk.bin".to_owned(),
            Asset::Filler {
                bytes: filler,
                seed: spec.seed,
            },
        ));
    }
    install.archives = vec![meshes, textures, sounds];
    install.loose = loose;
}

#[cfg(test)]
mod tests {
    use super::build;
    use crate::spec::{Game, Size, Spec};

    #[test]
    fn the_same_spec_builds_the_same_model_and_another_seed_another() {
        let a = build(Spec::new(Game::NewVegas, Size::Tiny, 1));
        assert_eq!(a, build(Spec::new(Game::NewVegas, Size::Tiny, 1)));
        assert_ne!(a, build(Spec::new(Game::NewVegas, Size::Tiny, 2)));
    }

    #[test]
    fn the_size_classes_give_the_cells_they_name() {
        for (size, cells) in [(Size::Tiny, 9), (Size::Small, 64), (Size::Medium, 576)] {
            let w = build(Spec::new(Game::Fallout3, size, 3));
            assert_eq!(w.main_cells(), cells);
        }
    }

    #[test]
    fn plugins_are_in_load_order_with_masters_before_them() {
        let w = build(Spec::new(Game::NewVegas, Size::Small, 4));
        for (i, p) in w.install.plugins.iter().enumerate() {
            assert_eq!(p.index, i);
            assert!(p.masters.iter().all(|m| *m < i));
        }
        assert_eq!(w.install.plugins[0].name, "FalloutNV.esm");
        assert_eq!(w.install.plugins.len(), 1 + 2 + 3);
    }
}
