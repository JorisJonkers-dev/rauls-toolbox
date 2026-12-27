// SPDX-License-Identifier: GPL-3.0-only

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_2, PI};

use super::plans::{House, houses};
use super::timber::{cross, dot, less};
use super::*;

/// The most triangles that a piece may have.
const MOST: usize = 2_000;
/// Where the front, the right side, the back and the left side of a house look.
const SIDES: [f32; 4] = [0.0, -FRAC_PI_2, PI, FRAC_PI_2];

fn all() -> Vec<House> {
    houses(&Map::tamarisk())
}

#[test]
fn the_kit_has_no_problems() {
    let found = crate::write::problems(&[kit()], &With::plain());
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn every_lot_with_a_house_has_one() {
    let lots: Vec<u8> = all().iter().map(|house| house.lot).collect();
    assert_eq!(lots, [1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
}

#[test]
fn every_piece_stays_in_its_budget_and_faces_out() {
    let mut wrong = Vec::new();
    for piece in kit().pieces(&With::plain()) {
        let file = piece.name.file();
        if piece.triangles() > MOST {
            wrong.push(format!("{file}: {} triangles", piece.triangles()));
        }
        for part in &piece.near {
            let away = part.triangles.iter().filter(|three| {
                let [a, b, c] = three.map(|n| part.at[n as usize]);
                let faces = cross(less(b, a), less(c, a));
                three
                    .iter()
                    .all(|n| dot(faces, part.normals[*n as usize]) < -1e-7)
            });
            let away = away.count();
            if away > 0 {
                wrong.push(format!(
                    "{file}: {away} of {:?} look away",
                    part.surface.kind
                ));
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// How far the walls of a side reach: the spans of the pieces along it.
fn spans(house: &House, side: usize, storey: u8) -> Vec<[f32; 2]> {
    let [width, depth] = house.size.map(|n| f32::from(n) * MODULE);
    let high = FLOOR + STOREY * f32::from(storey);
    let walls = house.parts.iter().filter_map(|(spec, at)| {
        let modules = match spec.what {
            What::Wall(modules) => modules,
            What::Window(_) => 2,
            What::Doorway => 1,
            _ => return None,
        };
        let here = (at.yaw - SIDES[side]).abs() < 1e-3 && (at.at[1] - high).abs() < 1e-3;
        let [x, _, z] = at.at;
        let (along, off) = match side {
            0 => (x, z),
            1 => (z, x - width),
            2 => (width - x, z - depth),
            _ => (depth - z, x),
        };
        assert!(!here || off.abs() < 1e-3, "a wall stands beside its line");
        here.then_some([along, along + f32::from(modules) * MODULE])
    });
    let mut walls: Vec<_> = walls.collect();
    walls.sort_by(|a, b| a[0].total_cmp(&b[0]));
    walls
}

#[test]
fn no_wall_has_a_gap() {
    for house in all().iter().filter(|house| house.lot != 12) {
        for storey in 0..house.storeys {
            for side in 0..4 {
                let name = format!("lot {}, side {side}", house.lot);
                let long = f32::from(house.size[side % 2]) * MODULE;
                let mut end = 0.0;
                for [from, to] in spans(house, side, storey) {
                    assert!((from - end).abs() < 1e-3, "{name}: {end} to {from}");
                    end = to;
                }
                assert!((end - long).abs() < 1e-3, "{name} ends at {end}");
            }
        }
    }
}

#[test]
fn walls_and_roofs_are_on_the_grid_of_their_house() {
    for house in all() {
        for (spec, at) in &house.parts {
            let on_grid = matches!(
                spec.what,
                What::Wall(_)
                    | What::Window(_)
                    | What::Doorway
                    | What::Roof(_)
                    | What::Gable(_)
                    | What::Foundation { .. }
            );
            for n in [at.at[0], at.at[2]] {
                let modules = n / MODULE;
                let fits = (modules - modules.round()).abs() < 1e-3;
                assert!(!on_grid || fits, "lot {}: {spec:?}", house.lot);
            }
        }
    }
}

#[test]
fn a_door_hangs_in_its_doorway() {
    for house in all() {
        let is_leaf = |what| matches!(what, What::Leaf { .. });
        for (_, leaf) in house.parts.iter().filter(|(spec, _)| is_leaf(spec.what)) {
            let fits = house.parts.iter().any(|(spec, at)| {
                let place = spec.make(1).socket("door").map(|door| at.on(door).at);
                spec.what == What::Doorway
                    && place.is_some_and(|at| (0..3).all(|n| (at[n] - leaf.at[n]).abs() < 1e-3))
            });
            assert!(fits, "lot {}", house.lot);
        }
    }
}

#[test]
fn nothing_that_stands_on_the_ground_floats() {
    for piece in kit().pieces(&With::plain()) {
        let word = &piece.name.piece;
        let stands = [
            "foundation",
            "steps",
            "chimney",
            "porch_2",
            "porch_1",
            "fallen",
            "downpipe",
        ];
        if stands.iter().any(|start| word.starts_with(start)) {
            let points = piece.near.iter().flat_map(|part| &part.at);
            let low = points.map(|at| at[1]).fold(f32::MAX, f32::min);
            assert!(low < 0.051, "{word} begins at {low}");
        }
    }
}

#[test]
fn the_same_piece_is_seldom_beside_itself() {
    let mut beside = 0;
    let mut pairs = 0;
    for house in all() {
        for (side, yaw) in SIDES.into_iter().enumerate() {
            let mut rows: BTreeMap<i32, Vec<(f32, &Spec)>> = BTreeMap::new();
            for (spec, at) in &house.parts {
                let wall = matches!(spec.what, What::Wall(_) | What::Window(_) | What::Roof(_));
                if wall && (at.yaw - yaw).abs() < 1e-3 {
                    let along = at.at[if side % 2 == 0 { 0 } else { 2 }];
                    #[allow(clippy::cast_possible_truncation, reason = "in millimetres")]
                    let high = (at.at[1] * 1000.0) as i32;
                    rows.entry(high).or_default().push((along, spec));
                }
            }
            for row in rows.values_mut() {
                row.sort_by(|a, b| a.0.total_cmp(&b.0));
                pairs += row.len() - 1;
                let same = row.windows(2).filter(|pair| pair[0].1 == pair[1].1);
                beside += same.count();
            }
        }
    }
    assert!(beside * 10 < pairs, "{beside} of {pairs}");
}
