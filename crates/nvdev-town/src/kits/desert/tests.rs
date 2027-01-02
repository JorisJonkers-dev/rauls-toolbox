// SPDX-License-Identifier: GPL-3.0-only

//! What the kit promises: nothing floats, nothing stands on a road or in a lot, each kind stands where it would, and the worst
//! view of the plan costs no more than it may.

use std::collections::{BTreeMap, BTreeSet};

use super::kit;
use super::shape::{Point, cross, dot, less, plus, unit};
use crate::kit::{Kind, Map, Name, Part, Piece, State, Town, With, sine_and_cosine};
use crate::write::{Put, Turn};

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

fn triangles(parts: &[Part]) -> usize {
    parts.iter().map(|part| part.triangles.len()).sum()
}

/// Whether a thing is so wide that its middle does not say whether one sees it.
fn is_wide(put: &Put) -> bool {
    let name = put.piece.piece.as_str();
    name.starts_with("cliff_") || ["crests", "beyond"].contains(&name)
}

#[test]
fn a_piece_costs_what_the_plan_gives_it() {
    let mut wrong = Vec::new();
    for (name, piece) in pieces() {
        let [near, far] = [&piece.near, &piece.far].map(|parts| triangles(parts));
        println!(
            "{:16} {:7} {near:6} near {far:5} far",
            name.piece,
            name.state.word()
        );
        let most = match name.piece.as_str() {
            cliff if cliff.starts_with("cliff_") => [12_500, 1_200],
            "crests" => [24_000, 5_000],
            // It is always far away.
            "beyond" => [28_000, 28_000],
            heap if heap.starts_with("heap_") => [7_500, 900],
            // Hundreds of them grow by themselves.
            sown if sown.starts_with("sown_") => [220, 0],
            "joshua_3" => [7_000, 950],
            _ => [6_000, 900],
        };
        if near > most[0] || far > most[1] {
            wrong.push(format!("{name:?}: {near} near and {far} far"));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// A surface that is lit from behind is dark where the sun shines on it.
#[test]
fn a_surface_faces_where_its_light_comes_from() {
    let mut wrong = Vec::new();
    for (name, piece) in pieces() {
        for part in piece.near.iter().chain(&piece.far) {
            let faces = |three: &&[u32; 3]| {
                let [a, b, c] = three.map(|n| part.at[n as usize]);
                let normals = three.map(|n| part.normals[n as usize]);
                let normal = normals.into_iter().fold([0.0; 3], |a, b| plus(a, b, 1.0));
                // A spine takes its light from where it points, so its own side does not matter.
                let faces = cross(less(b, a), less(c, a));
                dot(unit(faces), unit(normal)) < -0.3
            };
            let turned = part.triangles.iter().filter(faces).count();
            if 50 * turned > part.triangles.len() {
                wrong.push(format!("{name:?}: {turned} of {}", part.triangles.len()));
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// The lowest point of a thing is on the ground or a little below it.
#[test]
fn nothing_floats_above_the_ground() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    let mut wrong = Vec::new();
    for put in town.puts() {
        let turn = Turn::new(put.turn);
        let above = |at: &Point| {
            let at = plus(put.at, turn.of(at.map(|n| n * put.scale)), 1.0);
            at[1] - map.height(at[0], at[2])
        };
        let points = all[&put.piece].near.iter().flat_map(|part| &part.at);
        let least = points.map(above).fold(f32::MAX, f32::min);
        if least > 0.02 {
            wrong.push(format!("{:?} at {:?}: {least}", put.piece, put.at));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// A wide thing on a slope that bends would have one side in the air.
#[test]
fn what_lies_around_a_stone_is_on_the_ground_too() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    let mut wrong = Vec::new();
    for put in town.puts() {
        let name = put.piece.piece.as_str();
        if !["boulder", "heap", "stones", "ledge", "log"]
            .iter()
            .any(|kind| name.starts_with(kind))
        {
            continue;
        }
        let turn = Turn::new(put.turn);
        // What is below the ground of the piece has to be below the ground of the town.
        let points = all[&put.piece].near.iter().flat_map(|part| &part.at);
        let above = points.filter(|at| at[1] < 0.0).map(|at| {
            let at = plus(put.at, turn.of(at.map(|n| n * put.scale)), 1.0);
            at[1] - map.height(at[0], at[2])
        });
        let most = above.fold(f32::MIN, f32::max);
        if most > 0.25 {
            wrong.push(format!("{:?} at {:?}: {most}", put.piece, put.at));
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// Only sand lies on a road, and only the desert has rocks and cactuses.
#[test]
fn nothing_stands_on_a_road_or_in_a_lot() {
    let (town, map) = (town(), Map::tamarisk());
    for put in town.puts() {
        let [x, _, z] = put.at;
        let from = map.from_town(x, z);
        let by_hand =
            ["drift", "tumbleweeds", "crests", "beyond"].contains(&put.piece.piece.as_str());
        assert!(
            from > 2.0 || by_hand,
            "{:?} at {:?}: {from}",
            put.piece,
            put.at
        );
    }
}

#[test]
fn a_plant_is_no_part_of_a_dune_and_the_banks_of_a_wash_are_the_greenest() {
    let (town, map) = (town(), Map::tamarisk());
    let mut banks = 0_u16;
    let mut flats = 0_u16;
    for put in town.puts() {
        let desert = map.desert(put.at[0], put.at[2]);
        if put.piece.piece.starts_with("creosote") {
            banks += u16::from((0.0..8.0).contains(&desert.wash));
            flats += u16::from(desert.wash > 8.0);
        }
        if put.piece.piece.starts_with("joshua") {
            assert!(desert.wash > 1.4 && desert.dunes < 0.21, "{:?}", put.at);
        }
    }
    // Of all the ground there about a tenth is a bank.
    assert!(banks > 60 && 2 * banks > flats, "{banks} and {flats}");
}

#[test]
fn the_same_seed_gives_the_same_desert() {
    let [one, other] = [town(), town()];
    let same = one.puts().iter().eq(other.puts());
    assert!(same);
    assert!(one.puts().len() > 800, "{}", one.puts().len());
}

/// What nobody finds in the desert should not be in its plugin. What is sown nobody puts anywhere.
#[test]
fn every_piece_is_in_the_desert() {
    let town = town();
    let there: BTreeSet<&Name> = town.puts().iter().map(|put| &put.piece).collect();
    for (name, piece) in pieces() {
        let sown = matches!(piece.kind, Kind::Plant(plant) if plant.sown);
        let many = town.puts().iter().filter(|put| put.piece == name).count();
        println!("{:16} {:7} {many}", name.piece, name.state.word());
        assert_eq!(there.contains(&name), !sown, "{name:?}");
    }
}

#[test]
fn every_plant_has_three_ages_and_one_that_died() {
    let all = pieces();
    for (plant, ..) in super::PLANTS {
        for (age, state) in [
            (1, State::Kept),
            (2, State::Kept),
            (3, State::Kept),
            (2, State::Ruined),
        ] {
            let name = Name::new("desert", &format!("{plant}_{age}"), state);
            assert!(all.contains_key(&name), "{name:?}");
        }
        let high = |age: u8| {
            let piece = &all[&Name::new("desert", &format!("{plant}_{age}"), State::Kept)];
            let points = piece.near.iter().flat_map(|part| &part.at);
            points.map(|at| at[1]).fold(0.0, f32::max)
        };
        assert!(high(1) < high(2) && high(2) < high(3), "{plant}");
    }
}

/// Up to 60 metres a piece is drawn whole, and beyond that its far model.
#[test]
fn the_views_cost_what_the_kit_may() {
    let (all, town, map) = (pieces(), town(), Map::tamarisk());
    let budget = kit().budget();
    let most = [budget.triangles, budget.drawn].map(|n| usize::try_from(n).expect("a number"));
    let mut wrong = Vec::new();
    for view in map.views().iter().filter(|view| view.room.is_none()) {
        let looks = plus(view.looks_at, view.eye, -1.0);
        let long = dot(looks, looks).sqrt();
        let [mut cost, mut drawn] = [0_usize; 2];
        let mut kinds = BTreeMap::<&str, [usize; 2]>::new();
        for put in town.puts() {
            let piece = &all[&put.piece];
            let to = plus(put.at, view.eye, -1.0);
            let far = dot(to, to).sqrt();
            // A wide lens sees half a right angle to each side.
            let is_seen = |to: Point| dot(to, looks) / long > 0.68 * dot(to, to).sqrt() - 3.0;
            let mut points = piece.far.iter().flat_map(|part| &part.at);
            let is_seen =
                is_seen(to) || is_wide(put) && points.any(|at| is_seen(plus(to, *at, 1.0)));
            if !is_seen {
                continue;
            }
            let parts = if far < 60.0 { &piece.near } else { &piece.far };
            cost += triangles(parts);
            drawn += parts.len();
            let kind = put.piece.piece.split('_').next().unwrap_or_default();
            let of_kind = kinds.entry(kind).or_default();
            *of_kind = [of_kind[0] + triangles(parts), of_kind[1] + parts.len()];
        }
        let says = format!("{}: {cost} triangles, {drawn} drawn", view.name);
        println!("{says}: {kinds:?}");
        if cost > most[0] || drawn > most[1] {
            wrong.push(says);
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// The stones grow on the ground at the foot of a cliff, denser than on the flat land and thinner with the distance
/// from the cliff. The kit says they lie on the gravel as well as on the scrub, and `write::ground` names them in the
/// `GNAM` of both textures. What the engine sows at a spot is the density of the record times how much of the ground
/// is seen as a texture that names it (the share of `grow` in `nvsim-scenery`), and only where the ground is not
/// steeper than the record allows, so this counts that share over the spots of a grid, by how far inside the edge of
/// the nearest table mountain a point is.
#[test]
#[expect(clippy::cast_precision_loss, reason = "a mean over spots is a ratio")]
fn stones_grow_at_the_foot_of_a_cliff_and_thin_with_the_distance() {
    let map = Map::tamarisk();
    // The kit's own word for where the stones grow.
    let all = pieces();
    let stones = all
        .values()
        .find(|piece| piece.name.piece == "sown_stones")
        .expect("the kit has the stones");
    match &stones.kind {
        Kind::Plant(plant) => assert!(plant.sown && plant.on_gravel, "{plant:?}"),
        other => panic!("the stones are a plant, not {other:?}"),
    }
    // How much of the ground is seen as the scrub or the gravel, the two textures that name the stones, stacked as
    // `LAYERS` in `write::ground` lays them, each over those before it.
    let seen = |ground: crate::map::Ground| {
        let mut share = 0.0_f32;
        for (covers, names) in [
            (ground.scrub, true),
            (ground.pavement, false),
            (ground.gravel, true),
            (ground.sand, false),
            (ground.mud, false),
        ] {
            share *= 1.0 - covers;
            if names {
                share += covers;
            }
        }
        share
    };
    // The record of a sown plant allows no ground steeper than 32 degrees (`sown` in `write::records`), so a spot on
    // a steeper slope grows nothing and is not counted. The tangent of that limit comes from the kit's own sine and
    // cosine, which have the same bits on every system.
    let [sine, cosine] = sine_and_cosine(32.0_f32.to_radians());
    let limit = sine / cosine;
    let gentle = |x: f32, z: f32| {
        let step = 1.0_f32;
        let over = |along: [f32; 2]| {
            (map.height(x + along[0] * step, z + along[1] * step)
                - map.height(x - along[0] * step, z - along[1] * step))
                / (2.0 * step)
        };
        let [dx, dz] = [over([1.0, 0.0]), over([0.0, 1.0])];
        (dx * dx + dz * dz).sqrt() <= limit
    };
    // The share summed over the gentle spots, by the band a point is in: at the foot of a cliff, further out, and on
    // the flat land far from every table.
    let mut bands = BTreeMap::<&str, (usize, f32)>::new();
    for east in -66..=66_i16 {
        for south in -96..=38_i16 {
            let [x, z] = [f32::from(east) * 6.0, f32::from(south) * 6.0];
            if !gentle(x, z) {
                continue;
            }
            let ground = map.ground(x, z);
            let inside = (0..Map::TABLES)
                .filter_map(|number| map.in_table(number, x, z))
                .fold(f32::MIN, f32::max);
            let band = if inside > -10.0 {
                continue; // the wall of the cliff itself
            } else if inside > -45.0 {
                "foot"
            } else if inside > -70.0 {
                "mid"
            } else if inside > -110.0 {
                "far"
            } else if map.from_town(x, z) > 30.0 && ground.sand < 0.2 && ground.gravel < 0.2 {
                "flat"
            } else {
                continue;
            };
            let entry = bands.entry(band).or_default();
            entry.0 += 1;
            entry.1 += seen(ground);
        }
    }
    let mean = |band: &str| {
        let (spots, sum) = bands[band];
        sum / spots as f32
    };
    for band in ["foot", "mid", "far", "flat"] {
        assert!(bands[band].0 > 500, "{band}: {} spots", bands[band].0);
    }
    let (foot, mid, far, flat) = (mean("foot"), mean("mid"), mean("far"), mean("flat"));
    // Denser at the foot of a cliff than on the flat land, and thinner with the distance from the cliff.
    assert!(foot > flat, "foot {foot:.3} against flat {flat:.3}");
    assert!(
        foot > mid && mid > far,
        "foot {foot:.3}, mid {mid:.3}, far {far:.3}"
    );
}
