// SPDX-License-Identifier: GPL-3.0-only

//! What the kit promises: the buildings close, the door leads both ways, light comes only from what glows, and the worst
//! view of the plan costs no more than it may.

use std::collections::{BTreeMap, BTreeSet};

use super::{diner, kit, station};
use crate::form::{Point, count, cross, dot, plus};
use crate::kit::{Kind, MODULE, Map, Name, Piece, Space, State, Town, View, With, sine_and_cosine};
use crate::write::{Put, Turn, problems};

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

/// The triangles of these pieces in the town.
fn triangles<'a>(
    all: &BTreeMap<Name, Piece>,
    puts: impl Iterator<Item = &'a Put>,
) -> Vec<[Point; 3]> {
    let mut found = Vec::new();
    for put in puts {
        let Some(piece) = all.get(&put.piece) else {
            continue;
        };
        let turn = Turn::new(put.turn);
        for part in &piece.near {
            let at = |n: u32| {
                let n = usize::try_from(n).expect("a number of a point");
                plus(turn.of(part.at[n]), put.at, 1.0)
            };
            found.extend(part.triangles.iter().map(|three| three.map(at)));
        }
    }
    found
}

/// How far a ray goes until it meets a triangle from either side.
fn meets([a, b, c]: &[Point; 3], from: Point, way: Point) -> Option<f32> {
    let [one, other] = [plus(*b, *a, -1.0), plus(*c, *a, -1.0)];
    let across = cross(way, other);
    let size = dot(one, across);
    if size.abs() < 1e-9 {
        return None;
    }
    let to = plus(from, *a, -1.0);
    let u = dot(to, across) / size;
    let turned = cross(to, one);
    let v = dot(way, turned) / size;
    let far = dot(other, turned) / size;
    let slack = -1e-5;
    (u >= slack && v >= slack && u + v <= 1.0 - slack && far > 0.0).then_some(far)
}

/// The angles in degrees at which somebody in the middle sees out through a wall that begins less than so far away.
fn holes(triangles: &[[Point; 3]], from: Point, far: f32) -> Vec<usize> {
    let open = |step: &usize| {
        let [sine, cosine] = sine_and_cosine(count(*step).to_radians() / 2.0);
        let way = [cosine, 0.0, sine];
        !triangles
            .iter()
            .any(|three| meets(three, from, way).is_some_and(|at| at < far))
    };
    (0..720).filter(open).map(|step| step / 2).collect()
}

/// The middle of a building from the corner that this piece of it marks.
fn middle(town: &Town, piece: &str, size: [f32; 2]) -> Point {
    let put = town
        .puts()
        .iter()
        .find(|put| put.piece.piece == piece && put.space == Space::Open);
    let put = put.expect("the piece stands in the town");
    plus(
        Turn::new(put.turn).of([size[0] / 2.0, 0.0, size[1] / 2.0]),
        put.at,
        1.0,
    )
}

#[test]
fn the_kit_has_no_problem_of_its_own() {
    assert_eq!(problems(&[kit()], &With::plain()), Vec::<String>::new());
}

#[test]
fn alone_the_kit_puts_no_piece_of_another_kit() {
    for put in town().puts() {
        assert_eq!(put.piece.kit, "roadstop", "{:?}", put.piece);
    }
}

#[test]
fn the_walls_of_both_buildings_close_without_a_gap() {
    let (all, town) = (pieces(), town());
    let open = |start: &'static str| {
        let puts = town
            .puts()
            .iter()
            .filter(move |put| put.space == Space::Open);
        triangles(
            &all,
            puts.filter(move |put| put.piece.piece.starts_with(start)),
        )
    };
    let shell = open("diner_");
    let from = middle(
        &town,
        "diner_furniture",
        [diner::LONG * MODULE, diner::DEEP * MODULE],
    );
    for y in [0.2, 0.9, 1.29, 2.7] {
        let from = plus(from, [0.0, y, 0.0], 1.0);
        assert_eq!(
            holes(&shell, from, 9.0),
            Vec::<usize>::new(),
            "the diner, {y} m up"
        );
    }
    let shell = open("station_");
    let from = middle(
        &town,
        "station_office_4",
        [3.0 * station::WIDE, station::DEEP],
    );
    for y in [3.35, 3.6, 3.9] {
        let from = plus(from, [0.0, y, 0.0], 1.0);
        assert_eq!(
            holes(&shell, from, 9.0),
            Vec::<usize>::new(),
            "the station, {y} m up"
        );
    }
}

#[test]
fn a_wall_without_its_corner_has_a_gap() {
    let (all, town) = (pieces(), town());
    let puts = town
        .puts()
        .iter()
        .filter(|put| put.space == Space::Open && put.piece.piece != "diner_round");
    let shell = triangles(
        &all,
        puts.filter(|put| put.piece.piece.starts_with("diner_")),
    );
    let from = middle(
        &town,
        "diner_furniture",
        [diner::LONG * MODULE, diner::DEEP * MODULE],
    );
    assert_ne!(
        holes(&shell, plus(from, [0.0, 0.9, 0.0], 1.0), 9.0),
        [] as [usize; 0]
    );
}

#[test]
fn the_pieces_of_the_buildings_stand_on_the_grid() {
    let town = town();
    let on_the_grid = |start: &str, corner: &str| {
        let shell = |put: &&Put| put.space == Space::Open && put.piece.piece.starts_with(start);
        let first = town
            .puts()
            .iter()
            .find(|put| put.piece.piece == corner && put.space == Space::Open);
        let first = first.expect("the first piece");
        let back = Turn::new(first.turn.map(|turn| -turn));
        for put in town.puts().iter().filter(shell) {
            let at = back.of(plus(put.at, first.at, -1.0));
            for n in [0, 2] {
                let modules = at[n] / MODULE;
                assert!(
                    (modules - modules.round()).abs() < 1e-3,
                    "{:?} at {at:?}",
                    put.piece
                );
            }
        }
    };
    for start in ["diner_band", "diner_back", "diner_round", "diner_roof"] {
        on_the_grid(start, "diner_furniture");
    }
    // The canopy stands by itself, with its middle before that of the office.
    for start in ["station_office", "station_bay_4", "station_end"] {
        on_the_grid(start, "station_office_4");
    }
}

#[test]
fn the_door_of_the_diner_leads_into_its_room_and_back() {
    let town = town();
    let doors: Vec<&Put> = town
        .puts()
        .iter()
        .filter(|put| put.leads_to.is_some())
        .collect();
    assert_eq!(doors.len(), 2);
    let spaces: BTreeSet<bool> = doors.iter().map(|put| put.space == Space::Open).collect();
    assert_eq!(spaces.len(), 2, "one is in the open and one in the room");
    let all = pieces();
    for door in doors {
        assert!(
            matches!(all[&door.piece].kind, Kind::Door),
            "{:?}",
            door.piece
        );
    }
}

#[test]
fn what_glows_is_a_lamp_that_burns_and_what_is_dark_is_none() {
    for (name, piece) in pieces() {
        let burns = matches!(&piece.kind, Kind::Lamp(lamp) if lamp.burns);
        let glows = piece.near.iter().any(|part| part.surface.glows);
        assert_eq!(glows, burns, "{name:?}");
        assert!(
            burns || !piece.far.iter().any(|part| part.surface.glows),
            "{name:?} from afar"
        );
    }
}

#[test]
fn a_tube_is_dark_when_its_piece_is_broken() {
    use crate::kit::State::{Broken, Kept, Ruined, Worn};
    let all = pieces();
    for sign in [
        "sign_roof",
        "sign_canopy",
        "sign_pylon_diner",
        "sign_pylon_station",
        "diner_tube_5",
    ] {
        let burns = |state| matches!(&all[&Name::new("roadstop", sign, state)].kind, Kind::Lamp(lamp) if lamp.burns);
        assert_eq!(
            [Kept, Worn, Broken, Ruined].map(burns),
            [true, true, false, false],
            "{sign}"
        );
    }
}

/// What is drawn from this view: triangles, things, and surfaces. A piece within 60 metres is drawn with every part, and one
/// further away as its far model.
fn cost(view: &View, all: &BTreeMap<Name, Piece>, town: &Town) -> [usize; 3] {
    let looks = plus(view.looks_at, view.eye, -1.0);
    let long = dot(looks, looks).sqrt();
    let [mut cost, mut drawn] = [0_usize; 2];
    let mut surfaces: Vec<_> = Vec::new();
    for put in town.puts().iter().filter(|put| put.space == Space::Open) {
        let Some(piece) = all.get(&put.piece) else {
            continue;
        };
        let to = plus(put.at, view.eye, -1.0);
        let far = dot(to, to).sqrt();
        // A wide lens sees half a right angle to each side; the largest pieces reach 8 metres from their place.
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
        // A picture of 1024 by 1024 with its bumps takes 2 MiB, with its smaller copies 2.7.
        let memory = count(surfaces) * 2.7;
        let says = format!(
            "{}: {cost} triangles, {drawn} drawn, {surfaces} surfaces, {memory:.0} MiB",
            view.name
        );
        // The plan gives it 200 things to draw. Before the diner there are up to a fifth more: every module of its walls has
        // sand, dirt and rust as films of their own.
        let most = [budget.triangles, budget.drawn + budget.drawn / 5]
            .map(|n| usize::try_from(n).expect("a number"));
        assert!(cost <= most[0] && drawn <= most[1], "{says}");
        assert!(
            memory <= count(usize::try_from(budget.texture_mib).expect("a number")),
            "{says}"
        );
        println!("{says}");
    }
}

#[test]
fn each_door_of_a_bay_hangs_at_the_left_edge_of_its_gate() {
    let town = town();
    // The bay with the pit carries the worn door, the other one the broken door.
    for (name, state) in [
        ("station_bay_4_pit", State::Worn),
        ("station_bay_4", State::Broken),
    ] {
        let mut found = Vec::new();
        for piece in [name, "station_bay_door"] {
            let put = town
                .puts()
                .iter()
                .find(|put| {
                    put.piece.kit == "roadstop"
                        && put.piece.piece == piece
                        && put.piece.state == state
                        && put.space == Space::Open
                })
                .unwrap_or_else(|| panic!("{piece} stands in the town"));
            found.push(put);
        }
        let [bay, door] = [&found[0], &found[1]];
        // The gate of a bay begins 0.914 m from its left edge; the door hangs in it, a hand above the floor.
        let edge = Turn::new(bay.turn).of([0.914, 0.12, 0.12]);
        let at = plus(door.at, bay.at, -1.0);
        let wrong = [0, 1, 2].map(|n| (at[n] - edge[n]).abs());
        assert!(
            wrong.iter().all(|far| *far < 1e-3),
            "the {state:?} door of {name} hangs at {at:?} and not at {edge:?}"
        );
    }
}

#[test]
#[allow(clippy::float_cmp, reason = "the partners of one depth are the same two points of the ring")]
fn the_oil_stains_of_a_bay_have_ragged_edges() {
    let all = pieces();
    let bay = &all[&Name::new("roadstop", "station_bay_4", State::Worn)];
    // The stains lie a hair above the floor, and nothing else that high is deep inside the bay.
    let mut stains: Vec<[f32; 2]> = bay
        .near
        .iter()
        .flat_map(|part| &part.at)
        .filter(|at| (at[1] - 0.124).abs() < 1e-3 && at[2] > 0.9)
        .map(|at| [at[0], at[2]])
        .collect();
    stains.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    stains.dedup();
    assert_eq!(stains.len(), 70);
    stains.sort_by(|a, b| a[1].total_cmp(&b[1]));
    // Every edge point of a stain has a partner at the same depth: a perfect ellipse puts both at equal ends
    // of the same middle, and the ragged edge that the cloud asks for does not.
    let mut sums = Vec::new();
    let mut n = 0;
    while n < stains.len() {
        let end = n + stains[n..].iter().take_while(|at| at[1] == stains[n][1]).count();
        if end - n == 2 {
            sums.push(stains[n][0] + stains[n + 1][0]);
        }
        n = end;
    }
    sums.sort_by(f32::total_cmp);
    let mut middles = Vec::new();
    for &sum in &sums {
        if middles.last().is_none_or(|far: &f32| (sum - far).abs() > 1e-3) {
            middles.push(sum);
        }
    }
    assert!(
        middles.len() > 10,
        "{} middles of {} pairs of edge points: {middles:?}",
        middles.len(),
        sums.len()
    );
}
