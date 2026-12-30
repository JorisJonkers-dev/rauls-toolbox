// SPDX-License-Identifier: GPL-3.0-only

//! What the kit promises: its pieces are right, the houses stand on the grid beside the streets, a wall costs what the plan
//! says, and the worst view of the city costs no more than it may.

use std::collections::BTreeMap;

use super::upper::{Style, upper};
use super::wall::{Cell, Hole, Masonry, Way};
use super::{kit, layout, street};
use crate::form::{count, dot, plus};
use crate::kit::{Kind, MODULE, Map, Name, Piece, Solid, State, Town, With, problems};
use crate::map::city::{AVENUE, HALF, WALK};

/// How far one sees the pieces themselves, and what is seen of them from farther on.
const NEAR: f32 = 60.0;

fn pieces() -> BTreeMap<Name, Piece> {
    let all = kit().pieces(&With::plain());
    all.into_iter()
        .map(|piece| (piece.name.clone(), piece))
        .collect()
}

fn town() -> Town {
    let map = Map::tamarisk();
    let mut town = Town::new(map.clone());
    kit().place(&map, &mut town);
    town
}

/// Places of the city from which one sees much: from, to, in modules from the middle of the avenue, and the height in metres.
const VIEWS: [(&str, [f32; 3], [f32; 3]); 6] = [
    (
        "the crossing in the west",
        [-23.0, 1.7, 0.0],
        [10.0, 9.0, -9.0],
    ),
    ("along the avenue", [-74.0, 1.7, 0.6], [0.0, 6.0, 0.0]),
    ("back along the avenue", [74.0, 1.7, -0.6], [0.0, 6.0, 0.0]),
    ("the square", [0.0, 1.7, 30.0], [0.0, 12.0, -10.0]),
    ("the edge of the hole", [0.0, 1.7, 44.0], [0.0, 14.0, 0.0]),
    ("the town", [0.0, 1.7, 150.0], [0.0, 14.0, 0.0]),
];

#[test]
fn the_kit_has_no_problem_of_its_own() {
    // The benches, the trees and two lamps are those of other kits.
    let mut found = problems(&[kit()], &With::plain());
    found.retain(|line| line.contains(r"\city\") || !line.ends_with("nobody makes it"));
    assert_eq!(found, Vec::<String>::new());
}

#[test]
fn every_house_leaves_the_streets_free() {
    for thing in layout::city().things {
        let [x, z] = [thing.at.at[0] / MODULE, (thing.at.at[2] - AVENUE) / MODULE];
        let house = [
            "brick", "hotel", "flat", "office", "shaft", "shop", "portal", "rear", "deck",
        ];
        if thing.room.is_none()
            && thing.name.kit == "city"
            && house.iter().any(|what| thing.name.piece.starts_with(what))
        {
            let wall = HALF + WALK - 1e-3;
            assert!(z.abs() >= wall, "{:?} at {x}, {z}", thing.name);
            assert!(
                (x.abs() - 23.0).abs() >= wall,
                "{:?} at {x}, {z}",
                thing.name
            );
            assert!(
                (x - x.round()).abs() < 1e-3 && (z - z.round()).abs() < 1e-3,
                "{:?} at {x}, {z}",
                thing.name
            );
        }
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

#[test]
fn a_window_that_lost_a_part_of_its_wall_is_no_window() {
    let hole = Hole {
        u: [4, 10],
        y: [3, 9],
    };
    let mut wall = Masonry::new(Way::Straight, [36, 12]);
    assert!(wall.open(&hole));
    assert_eq!(wall.get(4, 3), Cell::Open);
    let mut wall = Masonry::new(Way::Straight, [36, 12]);
    wall.set(9, 8, Cell::Gone);
    assert!(!wall.open(&hole));
    assert_eq!([wall.get(4, 3), wall.get(9, 8)], [Cell::Wall, Cell::Gone]);
}

#[test]
fn a_wall_goes_round_a_corner_and_ends_where_the_next_one_begins() {
    let way = Way::Round(3.0);
    let near = |[x, y, z]: [f32; 3], to: [f32; 3]| {
        assert!(
            (x - to[0]).abs() + (y - to[1]).abs() + (z - to[2]).abs() < 1e-4,
            "{x} {y} {z}"
        );
    };
    near(way.at([0.0, 1.0], 0.0), [0.0, 1.0, 3.0]);
    near(way.at([way.long(0.0), 1.0], 0.0), [3.0, 1.0, 0.0]);
    near(way.at([0.0, 1.0], 0.5), [0.5, 1.0, 3.0]);
    near(way.out(way.long(0.0)), [0.0, 0.0, -1.0]);
}

#[test]
fn an_upper_wall_costs_little_from_afar() {
    for style in [
        Style::Brick,
        Style::Hotel,
        Style::Flat,
        Style::Office,
        Style::Shaft,
    ] {
        let wall = upper(
            Name::new("city", "wall", State::Worn),
            style,
            4,
            Way::Straight,
            None,
            7,
        );
        let near = wall.triangles();
        let far: usize = wall.far.iter().map(|part| part.triangles.len()).sum();
        println!(
            "{style:?}: {near} near, {far} far, for each floor {}",
            near / 4
        );
        assert!(near < 1_400 * 4, "{style:?} has {near}");
        assert!(far <= 40, "{style:?} has {far} from afar");
    }
}

#[test]
fn no_view_costs_more_than_the_city_may() {
    let (all, town) = (pieces(), town());
    let budget = kit().budget();
    let reach = |piece: &Piece| {
        let points = piece.near.iter().flat_map(|part| &part.at);
        points.map(|at| dot(*at, *at).sqrt()).fold(0.0, f32::max)
    };
    let wide: BTreeMap<&Name, f32> = all
        .iter()
        .map(|(name, piece)| (name, reach(piece)))
        .collect();
    let mut dear = Vec::new();
    for (name, eye, to) in VIEWS {
        let place = |[x, y, z]: [f32; 3]| [x * MODULE, y, AVENUE + z * MODULE];
        let [eye, to] = [place(eye), place(to)];
        let looks = plus(to, eye, -1.0);
        let long = dot(looks, looks).sqrt();
        let [mut triangles, mut drawn, mut films] = [0_usize; 3];
        let mut surfaces = Vec::new();
        for put in town.puts() {
            let Some(piece) = all.get(&put.piece) else {
                continue;
            };
            // A block is wide: it is near when a part of it is.
            let wide = wide[&put.piece];
            let way = plus(put.at, eye, -1.0);
            let far = dot(way, way).sqrt();
            // A lens of a right angle sees half of one to each side.
            if dot(way, looks) / long < 0.68 * far - wide {
                continue;
            }
            let near = far - wide < NEAR || piece.far.is_empty();
            for part in if near { &piece.near } else { &piece.far } {
                triangles += part.triangles.len();
                drawn += 1;
                films += usize::from(part.tint.iter().any(|tint| tint[3] < u8::MAX));
                if !surfaces.contains(&part.surface) {
                    surfaces.push(part.surface);
                }
            }
        }
        let memory = count(surfaces.len()) * 2.7;
        let says = format!(
            "{name}: {triangles} triangles, {drawn} drawn, {films} of them films, {} surfaces, {memory:.0} MiB",
            surfaces.len()
        );
        println!("{says}");
        let most = [budget.triangles, budget.drawn].map(|n| usize::try_from(n).expect("a number"));
        if triangles > most[0]
            || drawn > most[1]
            || memory > count(usize::try_from(budget.texture_mib).expect("a number"))
        {
            dear.push(says);
        }
    }
    assert_eq!(dear, Vec::<String>::new());
}

/// What the blocks cost, the dearest first, for whoever looks for something to save: `--no-capture`.
#[test]
fn every_block_is_one_model_with_few_materials() {
    let all = pieces();
    let mut blocks: Vec<_> = all
        .values()
        .filter(|piece| piece.name.piece.starts_with("block_"))
        .collect();
    blocks.sort_by_key(|piece| usize::MAX - piece.triangles());
    let mut many = Vec::new();
    for piece in &blocks {
        let far: usize = piece.far.iter().map(|part| part.triangles.len()).sum();
        println!(
            "{}: {} triangles, {} parts, {} solids, {far} from afar",
            piece.name.piece,
            piece.triangles(),
            piece.near.len(),
            piece.solid.len()
        );
        let mut parts: Vec<_> = piece.near.iter().collect();
        parts.sort_by_key(|part| usize::MAX - part.triangles.len());
        for part in parts.iter().take(6) {
            println!("    {:?} {}", part.surface.kind, part.triangles.len());
        }
        // The cars in a street have paint, glass, leather and rubber of their own.
        let most = if piece.name.piece.starts_with("block_street") {
            32
        } else {
            24
        };
        if piece.near.len() > most {
            many.push((&piece.name.piece, piece.near.len()));
        }
    }
    assert_eq!(many, []);
    println!(
        "all blocks: {} triangles",
        blocks.iter().map(|piece| piece.triangles()).sum::<usize>()
    );
    let things = layout::city().things;
    let mut most: BTreeMap<&Name, usize> = BTreeMap::new();
    for thing in things.iter().filter(|thing| thing.block.is_some()) {
        *most.entry(&thing.name).or_default() += 1;
    }
    assert!(
        blocks.len() < 40 && most.len() > 100,
        "{} blocks of {} pieces",
        blocks.len(),
        most.len()
    );
}

#[test]
fn the_wheels_of_the_bus_stand_on_the_road_in_every_state() {
    // A wheel is 0.62 m to its middle, and the flattest of tyres takes it no more than a hand lower.
    for (state, flat) in State::ALL.into_iter().zip([0.0, 0.03, 0.10, 0.16]) {
        let bus = street::bus(Name::new("city", "bus", state));
        let low = bus
            .near
            .iter()
            .flat_map(|part| &part.at)
            .map(|at| at[1])
            .fold(f32::INFINITY, f32::min);
        assert!(
            low > -flat - 0.05,
            "the {state:?} bus sinks {low} m into the road"
        );
    }
}

#[test]
fn the_glass_of_the_booth_stops_who_walks_into_it() {
    // The panes stand 0.53 m from the middle on three of its four sides.
    for state in State::ALL {
        let booth = street::booth(Name::new("city", "booth", state));
        let Solid::Box { half, .. } = &booth.solid[0] else {
            panic!("the booth is a box");
        };
        assert!(
            half[0] > 0.53 && half[2] > 0.53,
            "the {state:?} booth is solid only as far as {half:?}"
        );
    }
}
