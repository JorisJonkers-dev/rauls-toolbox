// SPDX-License-Identifier: GPL-3.0-only

//! What the kit promises: its pieces are sound, light comes only from what glows, one can walk through the coach, and a view
//! costs no more than it may.

use std::collections::BTreeMap;

use super::{coach, kit};
use crate::form::{Point, count, dot, plus};
use crate::kit::{Frame, Kind, Map, Name, Piece, Solid, Space, State, Surface, Town, View, With};
use crate::write::{Put, problems};

fn pieces() -> BTreeMap<Name, Piece> {
    let all = kit().pieces(&With::plain()).into_iter();
    all.map(|piece| (piece.name.clone(), piece)).collect()
}

fn town() -> Town {
    let map = Map::tamarisk();
    let mut town = Town::new(map.clone());
    kit().place(&map, &mut town);
    town
}

#[test]
fn the_kit_has_no_problem_of_its_own() {
    assert_eq!(problems(&[kit()], &With::plain()), Vec::<String>::new());
}

#[test]
fn alone_the_kit_puts_no_piece_of_another_kit() {
    for put in town().puts() {
        assert_eq!(put.piece.kit, "retro", "{:?}", put.piece);
    }
}

#[test]
fn what_glows_is_a_lamp_that_burns_and_what_is_dark_is_none() {
    for (name, piece) in pieces() {
        let burns = matches!(&piece.kind, Kind::Lamp(lamp) if lamp.burns);
        let glows = piece.near.iter().any(|part| part.surface.glows);
        assert_eq!(glows, burns, "{name:?}");
    }
}

/// How far a point is from the nearest box of a piece, and 0 in one.
fn room(piece: &Piece, at: Point) -> f32 {
    let far = |solid: &Solid| {
        let Solid::Box { centre, half, .. } = solid else {
            return f32::MAX;
        };
        let out = [0, 1, 2].map(|n| ((at[n] - centre[n]).abs() - half[n]).max(0.0));
        dot(out, out).sqrt()
    };
    piece.solid.iter().map(far).fold(f32::MAX, f32::min)
}

#[test]
fn one_can_walk_through_the_coach_from_its_door_to_the_last_bench() {
    let all = pieces();
    let coach = &all[&Name::new("retro", "coach_9", State::Worn)];
    // The places of the feet, and with them those of the body up to the head.
    let way = [
        [1.8, 0.0, -4.12],
        [1.08, 0.34, -4.12],
        [0.78, 0.645, -4.12],
        [0.5, coach::FLOOR, -4.12],
        [0.02, coach::FLOOR, -4.1],
        [0.0, coach::FLOOR, -3.3],
        [0.0, coach::FLOOR, 0.0],
        [0.0, coach::FLOOR, 3.9],
    ];
    for foot in way {
        // What is lower is a step, and one goes over it.
        for up in [0.55, 0.9, 1.45] {
            let at = plus(foot, [0.0, up, 0.0], 1.0);
            let free = room(coach, at);
            assert!(free >= 0.26, "{at:?}: {free}");
        }
        let below = room(coach, plus(foot, [0.0, 0.02, 0.0], 1.0));
        assert!(foot[1] == 0.0 || below < 0.03, "nothing carries {foot:?}");
    }
}

#[test]
fn the_buses_are_no_longer_and_no_wider_than_the_law_allowed() {
    for (name, piece) in pieces() {
        if !matches!(name.piece.as_str(), "coach_9" | "bus_8") {
            continue;
        }
        let points = || piece.near.iter().flat_map(|part| &part.at);
        let reach = |n: usize| points().map(|at| at[n].abs()).fold(0.0, f32::max);
        // 96 inches and 35 feet, and what a mirror, a door that hangs open or a bumper adds.
        let door = points().filter(|at| at[2] > -3.0 && at[2] < 0.0);
        let wide = door.map(|at| at[0].abs()).fold(0.0, f32::max);
        assert!((1.2..1.42).contains(&wide), "{name:?}: {wide}");
        assert!((4.9..5.75).contains(&reach(2)), "{name:?}: {}", reach(2));
        assert!(reach(1) < 3.81, "{name:?}");
    }
}

/// What is drawn from this view: triangles, things and surfaces.
fn cost(view: &View, all: &BTreeMap<Name, Piece>, town: &Town) -> [usize; 3] {
    let looks = plus(view.looks_at, view.eye, -1.0);
    let long = dot(looks, looks).sqrt();
    let [mut cost, mut drawn] = [0_usize; 2];
    let mut surfaces: Vec<_> = Vec::new();
    let open = |put: &&Put| put.space == Space::Open;
    for put in town.puts().iter().filter(open) {
        let Some(piece) = all.get(&put.piece) else {
            continue;
        };
        let to = plus(put.at, view.eye, -1.0);
        let far = dot(to, to).sqrt();
        if dot(to, looks) / long < 0.68 * far - 8.0 {
            continue;
        }
        let near = far < 60.0 || piece.far.is_empty();
        for part in if near { &piece.near } else { &piece.far } {
            cost += part.triangles.len();
            drawn += 1;
            if !surfaces.contains(&part.surface) {
                surfaces.push(part.surface);
            }
        }
    }
    [cost, drawn, surfaces.len()]
}

#[test]
fn no_view_costs_more_than_the_kit_may() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    let budget = kit().budget();
    for view in map.views().iter().filter(|view| view.room.is_none()) {
        let [cost, drawn, surfaces] = cost(view, &all, &town);
        let memory = count(surfaces) * 2.7;
        let says = format!(
            "{}: {cost} triangles, {drawn} drawn, {surfaces} surfaces, {memory:.0} MiB",
            view.name
        );
        let most = [budget.triangles, budget.drawn, budget.texture_mib]
            .map(|n| usize::try_from(n).expect("a number"));
        assert!(
            cost <= most[0] && drawn <= most[1] && memory <= count(most[2]),
            "{says}"
        );
        println!("{says}");
    }
}

/// What the pieces cost, for whoever looks for something to save: `--no-capture`.
#[test]
fn every_piece_has_few_materials() {
    let mut many = Vec::new();
    for (name, piece) in pieces() {
        let kinds = piece.near.iter().map(|part| {
            let Surface { kind, wear, .. } = part.surface;
            format!("{kind:?} {wear} {}", part.triangles.len())
        });
        let kinds: Vec<_> = kinds.collect();
        println!(
            "{} {:?}: {} {kinds:?}",
            name.piece,
            name.state,
            piece.triangles()
        );
        if kinds.len() > 11 {
            many.push((name, kinds.len()));
        }
    }
    assert_eq!(many, []);
}

#[test]
fn the_drift_lies_on_the_ground_and_ends_in_it() {
    let (all, map) = (pieces(), Map::tamarisk());
    let ([x, z], yaw) = super::place::FALLEN;
    let on = Frame::at(x, map.height(x, z), z).yaw(yaw);
    for state in State::ALL {
        let drift = &all[&Name::new("retro", "drift_9", state)];
        assert_eq!(drift.near.len(), 2, "a body and a film");
        for part in &drift.near {
            // An edge of a triangle that no other one shares is where the net ends or where a part of it was left out.
            let mut edges: BTreeMap<[[i32; 3]; 2], usize> = BTreeMap::new();
            let key = |at: Point| {
                #[allow(clippy::cast_possible_truncation, reason = "a drift has 14 metres")]
                at.map(|n| (n * 1000.0).round() as i32)
            };
            for three in &part.triangles {
                let at = three.map(|n| key(part.at[n as usize]));
                for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                    let mut edge = [at[a], at[b]];
                    edge.sort_unstable();
                    *edges.entry(edge).or_default() += 1;
                }
            }
            let ends: Vec<_> = edges.iter().filter(|(_, times)| **times == 1).collect();
            let film = part.tint.iter().any(|tint| tint[3] < u8::MAX);
            for (n, at) in part.at.iter().enumerate() {
                let there = on.on(Frame::at(at[0], at[1], at[2])).at;
                let above = there[1] - map.height(there[0], there[2]);
                let ends = ends.iter().any(|(edge, _)| edge.contains(&key(*at)));
                if film {
                    assert!(!ends || part.tint[n][3] < 8, "{state:?}: {at:?}");
                } else {
                    assert!(!ends || above < -0.04, "{state:?}: {at:?} {above}");
                }
                assert!((-0.26..1.2).contains(&above), "{state:?}: {at:?} {above}");
            }
        }
    }
}

#[test]
fn what_stands_in_a_street_stands_on_the_ground() {
    // What hangs on a wall, in a booth, in a car or below a roof counts from there.
    let hangs = [
        "_light",
        "coach_cells",
        "telephone",
        "poster_1",
        "neon_comet",
        "coach_seat",
    ];
    for (name, piece) in pieces() {
        // The drift knows the ground below it, and has a test of its own.
        if name.piece == "drift_9" || hangs.iter().any(|what| name.piece.contains(what)) {
            continue;
        }
        let points = piece.near.iter().flat_map(|part| &part.at);
        let low = points.map(|at| at[1]).fold(f32::MAX, f32::min);
        // A foot of concrete goes into the ground, and nothing floats by more than a centimetre.
        assert!((-0.35..=0.01).contains(&low), "{name:?}: {low}");
    }
}

#[test]
fn the_fallen_bus_lies_in_the_sand_and_not_above_it() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    let lies = |put: &&Put| put.piece.piece == "bus_8" && put.turn[2].abs() > 1.0;
    let bus = town.puts().iter().find(lies).expect("it lies there");
    let turned = crate::tools::turn(bus.turn[0], bus.turn[1], bus.turn[2]);
    let points = all[&bus.piece].near.iter().flat_map(|part| &part.at);
    let above = points.map(|at| {
        let [x, y, z] = plus(bus.at, turned.of(*at), 1.0);
        y - map.height(x, z)
    });
    let low = above.fold(f32::MAX, f32::min);
    assert!((-0.6..0.02).contains(&low), "{low}");
}
