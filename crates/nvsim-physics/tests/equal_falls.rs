// SPDX-License-Identifier: GPL-3.0-only

//! A body falls and comes to rest in the same way on every system, bit for bit.
//!
//! The merge queue runs it on Linux, macOS and Windows, on two kinds of processor. Without this every machine of a session would
//! see a dead body lie somewhere else.

use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_land::heights::decode_vhgt;
use nvdata_land::write::{Heights, encode_vhgt};
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Form, Material, SolidBody, SolidModel, SolidShape};
use nvdata_resolve::FormId;
use nvdata_testkit::rng::Rng;
use nvsim_physics::limp::{Begins, Fallen, Hit, Limbs, Stands, fall_on};
use nvsim_physics::{CellKey, Contents, Rules, Shapes, SolidsCache, Thing};
use nvsim_testkit::{UPRIGHT, id, limbs};

/// The hash of every place, turn, speed and spin of every part after every tick.
const FALLS: &str = "197919bae6d7170dcc728f8cdea7d5b22b78cbfc133b9d520b6dfe211609429c";
/// The same for the bodies at rest alone, whose numbers are in steps.
const RESTS: &str = "489c7cfdfd341a4ee8b862efe144d9b9a98abe5000bf2622e99eccea6bc542dc";

/// How many people fall.
const PEOPLE: usize = 24;

const SPACE: FormId = FormId::MAX;

fn number(rng: &mut Rng, most: f32) -> f32 {
    let step = u16::try_from(rng.below(2001)).unwrap();
    (f32::from(step) / 1000.0 - 1.0) * most
}

/// Things that stand askew on hills: boxes, hulls and meshes.
fn contents(rng: &mut Rng, corner: [f32; 2]) -> Contents {
    let height = |x: u16, y: u16| f32::from((x * 7 + y * 3) % 11 + (y * 5) % 7) * 8.0;
    let heights =
        Heights::from_fn(|x, y| height(u16::try_from(x).unwrap(), u16::try_from(y).unwrap()));
    let land = decode_vhgt(&encode_vhgt(&heights)).unwrap();
    let points: Vec<[f32; 3]> = (0..12)
        .map(|_| [(); 3].map(|()| number(rng, 40.0)))
        .collect();
    let forms = [
        Form::Hull { points, shell: 1.0 },
        Form::Mesh {
            points: vec![
                [-60.0, -60.0, 20.0],
                [60.0, -60.0, 0.0],
                [60.0, 60.0, 10.0],
                [-60.0, 60.0, 40.0],
            ],
            triangles: vec![[0, 1, 2], [0, 2, 3]],
            shell: 0.0,
        },
        Form::Capsule {
            ends: [[-40.0, 0.0, 10.0], [40.0, 0.0, 15.0]],
            radius: 12.0,
        },
    ];
    let shapes = forms.map(|form| {
        let shape = SolidShape {
            place: Transform::default(),
            material: Material::default(),
            filter: None,
            form,
        };
        let bodies = vec![SolidBody {
            shapes: vec![shape],
            ..SolidBody::default()
        }];
        let left_out = Vec::new();
        Arc::new(Shapes::of(&SolidModel { bodies, left_out }))
    });
    let thing = |local: u32| Thing {
        id: id(0, local),
        at: [
            corner[0] + 1024.0 + number(rng, 500.0),
            corner[1] + 1024.0 + number(rng, 500.0),
            60.0 + number(rng, 40.0),
        ],
        turn: [number(rng, 0.2), number(rng, 0.2), number(rng, 1.0), 1.0],
        size: 1.0,
        low: [-40.0, -20.0, -30.0],
        high: [40.0, 20.0, 30.0],
        // Every fourth one is a box.
        shapes: shapes.get(local as usize % 4).cloned(),
    };
    Contents {
        land: Some(Arc::new(land)),
        things: (1..80).map(thing).collect(),
    }
}

#[test]
fn a_fall_has_one_hash_on_every_system() {
    let mut rng = Rng::new(733);
    let limbs = Limbs::of(&limbs(&UPRIGHT), 1.0).unwrap();
    let [mut falls, mut rests] = [Vec::new(), Vec::new()];
    // Half of them in the middle of a world, half far out.
    for grid in [[0, 0], [30, -31]] {
        let corner = grid.map(|cell: i16| f32::from(cell) * 4096.0);
        let key = CellKey {
            space: SPACE,
            grid: Some(grid.map(i32::from)),
        };
        let contents = contents(&mut rng, corner);
        let cache = SolidsCache::new();
        for _ in 0..PEOPLE / 2 {
            let at = [
                corner[0] + 1024.0 + number(&mut rng, 400.0),
                corner[1] + 1024.0 + number(&mut rng, 400.0),
                180.0 + number(&mut rng, 60.0),
            ];
            let hit = Hit {
                push: [(); 3].map(|()| number(&mut rng, 12_000.0)),
                place: Some([at[0] + 5.0, at[1], at[2] + 80.0]),
            };
            let speed = [number(&mut rng, 350.0), number(&mut rng, 350.0), 0.0];
            let mut fallen = Fallen {
                begins: Some(Begins { speed, hit }),
                ..Fallen::default()
            };
            let stands = Stands::turned(at, number(&mut rng, 3.0));
            fallen.begin(&limbs, &stands);
            for tick in 0..600 {
                let cell = CellKey::at(SPACE, false, fallen.origin).unwrap();
                let solids = cache.around(cell, |cell| {
                    if cell == key {
                        contents.clone()
                    } else {
                        Contents::default()
                    }
                });
                if tick == 0 {
                    fallen.finds_room(&limbs, &stands, &solids);
                }
                fall_on(&mut fallen, &limbs, &Rules::default(), 1.0 / 60.0, &solids);
                add(&fallen, &mut falls);
                if fallen.rests {
                    break;
                }
            }
            assert!(fallen.rests, "{fallen:?}");
            add(&fallen, &mut rests);
        }
    }
    let hash = |bytes: &[u8]| Sha256::of(bytes).to_hex();
    assert_eq!([hash(&falls), hash(&rests)], [FALLS, RESTS]);
}

fn add(fallen: &Fallen, into: &mut Vec<u8>) {
    let numbers = fallen.parts.iter().flat_map(|part| {
        let places = part.at.into_iter().chain(part.turn);
        places.chain(part.speed).chain(part.spin)
    });
    for number in fallen.origin.into_iter().chain(numbers) {
        into.extend(number.to_bits().to_le_bytes());
    }
}
