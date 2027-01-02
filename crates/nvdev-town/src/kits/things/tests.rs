// SPDX-License-Identifier: GPL-3.0-only

//! What the kit promises: nothing floats or stands in a wall, a film ends without an edge, and the worst view of the plan costs
//! no more than it may.

use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::{FRAC_PI_2, PI};

use super::kit;
use super::place::{FRONT, around_a_house, house, is_loose, turned_by};
use crate::kit::{
    Frame, Holds, Kind, Lot, MODULE, Map, Name, Piece, Space, State, Town, With, turned,
};
use crate::kits::houses::plans::porch_of;
use crate::tools::{Point, dot, plus, real};
use crate::write::{Put, Turn};

fn pieces() -> BTreeMap<Name, Piece> {
    kit()
        .pieces(&With::plain())
        .into_iter()
        .map(|piece| (piece.name.clone(), piece))
        .collect()
}

fn town() -> Town {
    let map = Map::tamarisk();
    let mut town = Town::new(map.clone());
    kit().place(&map, &mut town);
    town
}

fn in_the_open(town: &Town) -> impl Iterator<Item = &Put> {
    town.puts().iter().filter(|put| put.space == Space::Open)
}

fn triangles(piece: &[crate::kit::Part]) -> usize {
    piece.iter().map(|part| part.triangles.len()).sum()
}

#[test]
fn a_piece_costs_what_the_plan_gives_it() {
    for (name, piece) in pieces() {
        let [near, far] = [&piece.near, &piece.far].map(|parts| triangles(parts));
        let most = match name.piece.as_str() {
            // Doors, bonnets and lamps that are open show what is behind them.
            car if car.starts_with("car_") => [16_000, 230],
            tree if tree.starts_with("tree_") => [3_400, 500],
            heap if heap.starts_with("heap_") => [4_400, 0],
            // There are hundreds of them.
            plant if plant.starts_with("weed_") || plant.starts_with("grass_") => [300, 0],
            fence if fence.starts_with("fence_") => [1_000, 0],
            _ => [3_400, 0],
        };
        assert!(
            near <= most[0] && far <= most[1],
            "{name:?}: {near} near and {far} far"
        );
        assert_eq!(far > 0, most[1] > 0, "{name:?} from afar");
    }
}

/// Every thing in the open touches the ground: its lowest point is at it or a little below it.
#[test]
fn nothing_floats_above_the_ground() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    for put in in_the_open(&town) {
        if put.piece.piece.starts_with("wash_") || put.piece.piece == "swing_seat" {
            continue;
        }
        let turn = Turn::new(put.turn);
        let above = |at: &Point| {
            let at = plus(put.at, turn.of(*at), 1.0);
            at[1] - map.height(at[0], at[2])
        };
        let lowest = all[&put.piece]
            .near
            .iter()
            .flat_map(|part| &part.at)
            .map(above)
            .fold(f32::MAX, f32::min);
        assert!(
            (-0.6..0.03).contains(&lowest),
            "{:?} at {:?}: {lowest} m",
            put.piece,
            put.at
        );
    }
}

/// The edge of a film is where only one of its triangles is. It is drawn as good as not at all there, or lies at a wall.
#[test]
fn a_film_fades_out_before_it_ends() {
    let mut films = 0;
    for (name, piece) in pieces() {
        for part in piece
            .near
            .iter()
            .filter(|part| part.tint.iter().any(|tint| tint[3] < u8::MAX))
        {
            films += 1;
            let place = |n: u32| {
                part.at[usize::try_from(n).expect("a number of a point")].map(f32::to_bits)
            };
            let solid = |n: u32| part.tint[usize::try_from(n).expect("a number of a point")][3];
            let mut edges: BTreeMap<_, (usize, u8, f32)> = BTreeMap::new();
            for three in &part.triangles {
                for n in 0..3 {
                    let ends = [three[n], three[(n + 1) % 3]];
                    let mut key = ends.map(place);
                    key.sort_unstable();
                    let far = ends.map(|n| part.at[usize::try_from(n).expect("a number")][2]);
                    let edge = edges.entry(key).or_insert((0, 0, far[0].max(far[1])));
                    edge.0 += 1;
                    edge.1 = edge.1.max(ends.map(solid)[0]).max(solid(ends[1]));
                }
            }
            for (times, most, back) in edges.values() {
                let at_a_wall = name.piece == "drift_2" && *back > -0.02;
                assert!(
                    *times > 1 || *most <= 20 || at_a_wall,
                    "{name:?} ends with {most} of 255"
                );
            }
        }
    }
    assert!(films > 8, "{films} films");
}

/// What is in a yard is not in its house. Of lot 12 only a footing is left, in which somebody sorts what he found.
#[test]
fn nothing_stands_in_a_house() {
    let (map, town) = (Map::tamarisk(), town());
    for lot in map.lots() {
        let Holds::House { plan, .. } = lot.holds else {
            continue;
        };
        if lot.number == 12 {
            continue;
        }
        let [half, back] = house(plan);
        for put in in_the_open(&town) {
            let way = plus(put.at, lot.front.at, -1.0);
            let [x, _, z] = turned(way, -lot.front.yaw);
            let inside = x.abs() < half - 0.3 && z > super::place::FRONT + 0.3 && z < back - 0.3;
            assert!(
                !inside,
                "{:?} in the house of lot {}: {x} to the right and {z} to the back",
                put.piece, lot.number
            );
        }
    }
}

/// What nobody finds in the town should not be in its plugin.
#[test]
fn every_piece_is_in_the_town() {
    let town = town();
    let there: BTreeSet<&str> = town
        .puts()
        .iter()
        .map(|put| put.piece.piece.as_str())
        .collect();
    let made: BTreeSet<String> = pieces().into_keys().map(|name| name.piece).collect();
    // No furniture without the rooms of the houses, which another kit makes.
    let rooms = [
        "frame_picture",
        "kettle",
        "lamp_floor",
        "plate",
        "rug",
        "stool",
        "armchair",
        "chair",
        "pot",
        "radio",
        "shards",
        "books",
        "cup",
    ];
    let missing: Vec<&String> = made
        .iter()
        .filter(|name| !there.contains(name.as_str()) && !rooms.contains(&name.as_str()))
        .collect();
    assert_eq!(missing, Vec::<&String>::new());
}

/// Up to 60 metres a piece is drawn whole, and beyond that its far model.
#[test]
fn the_views_cost_what_the_kit_may_and_are_full_of_small_things() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    let budget = kit().budget();
    let most = [budget.triangles, budget.drawn].map(|n| usize::try_from(n).expect("a number"));
    let mut wrong = Vec::new();
    for view in map.views().iter().filter(|view| view.room.is_none()) {
        let looks = plus(view.looks_at, view.eye, -1.0);
        let long = dot(looks, looks).sqrt();
        let [mut cost, mut drawn, mut small] = [0_usize; 3];
        let mut surfaces = Vec::new();
        for put in in_the_open(&town) {
            let piece = &all[&put.piece];
            let to = plus(put.at, view.eye, -1.0);
            let far = dot(to, to).sqrt();
            // A wide lens sees half a right angle to each side; a car reaches 3 metres from its middle.
            if dot(to, looks) / long < 0.68 * far - 3.0 {
                continue;
            }
            small += usize::from(piece.far.is_empty() && far < 40.0);
            let parts = if far < 60.0 { &piece.near } else { &piece.far };
            cost += triangles(parts);
            for part in parts {
                drawn += 1;
                if !surfaces.contains(&part.surface) {
                    surfaces.push(part.surface);
                }
            }
        }
        let says = format!(
            "{}: {cost} triangles, {drawn} drawn, {small} small things near, {} surfaces",
            view.name,
            surfaces.len()
        );
        println!("{says}");
        // The other views show the county road, the crossing at night or the desert.
        let among_the_yards = ["alder-north", "house-front", "ruins-dust", "back-yard"];
        let full = small >= 150 || !among_the_yards.contains(&view.name);
        // A picture of 1024 by 1024 with its bumps takes 2 MiB, with its smaller copies 2.7.
        let memory = real(surfaces.len()) * 2.7;
        let light = memory <= f32::from(u16::try_from(budget.texture_mib).expect("a number"));
        if cost > most[0] || drawn > most[1] || !full || !light {
            wrong.push(says);
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// What one sees twice from one place does not lie there in the same way. What stands in a row does.
#[test]
fn no_two_alike_lie_beside_each_other() {
    let town = town();
    let loose = |put: &&Put| is_loose(&put.piece.piece);
    let all: Vec<&Put> = in_the_open(&town).filter(loose).collect();
    let mut alike = Vec::new();
    for (n, one) in all.iter().enumerate() {
        for other in &all[n + 1..] {
            let to = plus(one.at, other.at, -1.0);
            let same = one.piece == other.piece
                && turned_by(one.turn[1], other.turn[1]) < 0.01
                && (one.scale - other.scale).abs() < 0.01;
            if same && dot(to, to) < 100.0 {
                alike.push(format!(
                    "{:?} at {:?} and {:?}",
                    one.piece, one.at, other.at
                ));
            }
        }
    }
    assert_eq!(alike, Vec::<String>::new());
}

#[test]
fn what_moves_when_one_touches_it_has_a_body_and_what_the_wind_moves_has_none() {
    for (name, piece) in pieces() {
        if matches!(
            piece.kind,
            Kind::Pushed | Kind::Taken | Kind::Seat | Kind::Holds
        ) {
            assert!(!piece.solid.is_empty(), "{name:?}");
        }
        assert!(piece.sways.is_none() || piece.solid.is_empty(), "{name:?}");
    }
}

#[test]
fn a_car_has_every_state_but_the_first() {
    let all = pieces();
    for body in ["car_sedan", "car_pickup", "car_van", "car_finned"] {
        let has = |state| all.contains_key(&Name::new("things", body, state));
        assert_eq!(
            [State::Kept, State::Worn, State::Broken, State::Ruined].map(has),
            [false, true, true, true],
            "{body}"
        );
    }
}

/// Sand lies against the outer edge of what the wind comes to, the porch included. The wind is from the west, so it
/// comes to the side wall of a house that looks north or south, to the back wall of one that looks east, and to the
/// front of one that looks west: against the outer edge of the porch where it stands before the front wall, and
/// against the wall where it does not.
#[test]
fn sand_lies_against_the_outer_edge_of_what_the_wind_comes_to() {
    let map = Map::tamarisk();
    let plan = 'A';
    let [half, back] = house(plan);
    let (porch_from, porch_to, porch_deep) = porch_of(plan);
    let porch = [
        -half + f32::from(porch_from) * MODULE,
        -half + f32::from(porch_to) * MODULE,
    ];
    // A house that looks to each of the four directions.
    for (yaw, word) in [
        (0.0, "north"),
        (FRAC_PI_2, "west"),
        (PI, "south"),
        (-FRAC_PI_2, "east"),
    ] {
        let mut town = Town::new(map.clone());
        let on = Frame::at(0.0, 0.0, 0.0).yaw(yaw);
        let lot = Lot {
            number: 17,
            holds: Holds::House { plan, open: false },
            corner: [0.0, 0.0],
            size: [0.0, 0.0],
            front: on,
            state: State::Broken,
        };
        around_a_house(&map, &mut town, on, &lot, plan);
        let mut drifts = 0;
        let mut at_the_porch = 0;
        for put in town
            .puts()
            .iter()
            .filter(|put| put.piece.piece == "drift_2")
        {
            drifts += 1;
            // Where it lies in the frame of the lot.
            let [x, _, z] = turned([put.at[0], put.at[1], put.at[2]], -yaw);
            let close = |one: f32, other: f32| (one - other).abs() < 1e-4;
            let before_the_porch = x > porch[0] && x < porch[1];
            let on_the_edge = match word {
                "north" => close(x, -half) && z > FRONT && z < back,
                "south" => close(x, half) && z > FRONT && z < back,
                "east" => close(z, back) && x > -half && x < half,
                _ => {
                    // The front: the outer edge of the porch where it stands, the wall where it does not.
                    let edge = if before_the_porch {
                        FRONT - porch_deep
                    } else {
                        FRONT
                    };
                    at_the_porch += i32::from(before_the_porch);
                    close(z, edge) && x > -half && x < half
                }
            };
            assert!(on_the_edge, "{word}: a drift at {x:.3}, {z:.3}");
        }
        assert!(drifts > 0, "{word}: no drift against the house");
        // Plan A has a porch over part of its front only, so one drift lies against it and one against the wall.
        if word == "west" {
            assert_eq!(
                [drifts, at_the_porch],
                [2, 1],
                "{word}: drifts and those at the porch"
            );
        }
    }
}
