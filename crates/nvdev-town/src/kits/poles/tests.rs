// SPDX-License-Identifier: GPL-3.0-only

use std::collections::{BTreeMap, BTreeSet};

use super::plan::{FRONT, Plan, corner, wide};
use super::shape::{Point, dot, less, long, plus, unit};
use super::wire::{self, SAG, Sort, Wire};
use super::{SEED, kit};
use crate::kit::{
    Holds, Kind, Lot, MODULE, Map, Name, Part, Piece, STOREY, State, Town, View, With, problems,
    turned,
};
use crate::write::{Put, Turn};

/// The kit in the town: its pieces by their names, and where they are.
struct Built {
    map: Map,
    pieces: BTreeMap<Name, Piece>,
    town: Town,
    plan: Plan,
}

fn built() -> Built {
    let map = Map::tamarisk();
    let mut town = Town::new(map.clone());
    kit().place(&map, &mut town);
    let pieces = kit().pieces(&With::plain());
    let pieces = pieces.into_iter().map(|piece| (piece.name.clone(), piece));
    Built {
        pieces: pieces.collect(),
        plan: Plan::new(&map, SEED),
        town,
        map,
    }
}

impl Built {
    fn piece(&self, put: &Put) -> &Piece {
        &self.pieces[&put.piece]
    }

    /// The places of the town that have a socket with a name that begins like this.
    fn sockets(&self, name: &str) -> Vec<Point> {
        let each = self.town.puts().iter();
        each.flat_map(|put| {
            let sockets = self.piece(put).sockets.iter();
            let sockets = sockets.filter(|socket| socket.name.starts_with(name));
            sockets.map(|socket| there(put, socket.at.at))
        })
        .collect()
    }
}

fn there(put: &Put, at: Point) -> Point {
    plus(put.at, Turn::new(put.turn).of(at))
}

/// Points along a wire.
fn along(wire: &Wire) -> impl Iterator<Item = Point> {
    (0..=40_u8).map(|n| wire.at(f32::from(n) / 40.0))
}

fn far(at: Point, others: &[Point]) -> f32 {
    let each = others.iter().map(|other| long(less(*other, at)));
    each.fold(f32::MAX, f32::min)
}

/// Whether a point is in the house of a lot: within its walls, or in its roof, whose eaves are 18 inches wide.
fn in_a_house(lot: &Lot, at: Point) -> bool {
    let Holds::House { plan, .. } = lot.holds else {
        return false;
    };
    let [x, y, z] = turned(less(at, lot.front.at), -lot.front.yaw);
    let half = wide(plan) * MODULE / 2.0;
    let long = if plan == 'B' { 10.0 } else { 8.0 } * MODULE;
    let storeys = if plan == 'C' { 2.0 } else { 1.0 };
    let eaves = 0.457 + storeys * STOREY;
    let slope = if plan == 'B' { 4.0 / 12.0 } else { 0.5 };
    let edge = half + 0.457 - x.abs();
    let roof = eaves + edge * slope;
    let in_walls = x.abs() < half && (FRONT..FRONT + long).contains(&z) && y < roof;
    let below = edge > 0.0 && (FRONT - 0.457..FRONT + long + 0.457).contains(&z);
    in_walls || below && (roof - 0.25..roof).contains(&y)
}

#[test]
fn the_kit_is_sound() {
    assert_eq!(problems(&[kit()], &With::plain()), Vec::<String>::new());
}

#[test]
fn every_wire_ends_at_an_insulator_or_at_a_pole() {
    let built = built();
    let mut holds = built.sockets("wire_");
    // A rope ends where the rope to the other side begins, and there the lamp hangs.
    holds.extend(built.sockets("hangs"));
    let poles: Vec<_> = built
        .town
        .puts()
        .iter()
        .filter(|put| put.piece.piece.starts_with("pole_") || put.piece.piece == "light_steel")
        .collect();
    assert!(built.plan.wires.len() > 60, "{}", built.plan.wires.len());
    for wire in &built.plan.wires {
        for end in wire.ends {
            let on_a_pole = poles.iter().any(|put| {
                let axis = there(put, [0.0, end[1] - put.at[1], 0.0]);
                long(less(axis, end)) < 0.16
            });
            assert!(
                on_a_pole || far(end, &holds) < 0.004,
                "{end:?} is {} from an insulator",
                far(end, &holds)
            );
        }
    }
}

#[test]
fn a_wire_sags_by_its_length() {
    for wire in &built().plan.wires {
        let [a, b] = wire.ends;
        let [middle, line] = [wire.at(0.5)[1], f32::midpoint(a[1], b[1])];
        let part = (line - middle) / long(less(b, a));
        // The loops between two arms of one pole are longer than they have to be.
        let most = if long(less(b, a)) < 3.0 { 10.0 } else { 1.7 };
        assert!(wire.slack >= 0.6 && wire.slack <= most, "{wire:?}");
        assert!((part - SAG * wire.slack).abs() < 1e-3, "{wire:?}");
    }
}

#[test]
fn no_wire_is_low_over_a_street_or_goes_through_a_roof() {
    let built = built();
    // 18 feet between the kerbs, as the plan says.
    let least = 18.0 * 0.3048;
    let over_a_street = |[x, _, z]: Point| {
        built.map.streets().iter().any(|street| {
            let half = if street.county { 5.5 } else { 5.45 };
            let [[ax, az], [bx, bz]] = [street.line[0], street.line[1]];
            let aside = if (ax - bx).abs() < 0.1 {
                x - ax
            } else {
                z - az
            };
            let within = |at: f32, a: f32, b: f32| (a.min(b)..=a.max(b)).contains(&at);
            aside.abs() < half
                && if (ax - bx).abs() < 0.1 {
                    within(z, az, bz)
                } else {
                    within(x, ax, bx)
                }
        })
    };
    let mut over = 0;
    for wire in &built.plan.wires {
        for at in along(wire) {
            if over_a_street(at) {
                over += 1;
                assert!(at[1] >= least, "{at:?} of {wire:?}");
            }
            for lot in built.map.lots() {
                assert!(
                    !in_a_house(lot, at),
                    "{at:?} is in the house of lot {}",
                    lot.number
                );
            }
        }
    }
    assert!(over > 100, "{over}");
    // What hangs down and lies on the ground does not lie on a street.
    for put in built.town.puts() {
        let piece = built.piece(put);
        if piece.sways.is_some() && !matches!(piece.kind, Kind::Lamp(_)) {
            for at in piece.near.iter().flat_map(|part| &part.at) {
                let at = there(put, *at);
                assert!(
                    !over_a_street(at) || at[1] >= least - 0.1,
                    "{:?} at {at:?}",
                    put.piece
                );
            }
        }
    }
}

#[test]
fn every_house_that_stands_has_a_mast_at_its_corner() {
    let built = built();
    for lot in built.map.lots() {
        let Holds::House { plan, .. } = lot.holds else {
            continue;
        };
        let drop = format!("service_drop_{}", lot.number);
        let drops = built
            .town
            .puts()
            .iter()
            .filter(|put| put.piece.piece == drop);
        assert_eq!(drops.count(), 1, "lot {}", lot.number);
        let gone = lot.number == 12 || lot.number == 15;
        let mut masts = built.town.puts().iter().filter(|put| {
            let [x, _, z] = put.at;
            let inside = [x - lot.corner[0], z - lot.corner[1]];
            put.piece.piece == "service_mast"
                && (0..2).all(|n| (0.0..lot.size[n]).contains(&inside[n]))
        });
        let mast = masts.next();
        assert_eq!(mast.is_none(), gone, "lot {}", lot.number);
        assert!(mast.is_none_or(|put| {
            let nearer = corner(lot, plan, put.at);
            long(less(nearer, put.at)) < 1e-3
        }));
    }
}

#[test]
fn a_lamp_burns_where_glass_glows_and_nowhere_else() {
    let built = built();
    let mut lamps = 0;
    for piece in built.pieces.values() {
        let glows = |part: &&Part| part.surface.glows;
        let glowing: Vec<_> = piece.near.iter().filter(glows).collect();
        let Kind::Lamp(lamp) = piece.kind else {
            assert!(glowing.is_empty(), "{:?} glows and is no lamp", piece.name);
            continue;
        };
        lamps += 1;
        assert_eq!(lamp.burns, !glowing.is_empty(), "{:?}", piece.name);
        assert_eq!(lamp.burns, piece.far.iter().any(|part| part.surface.glows));
        // From afar it has the colours that it has from near.
        let colours = |parts: &[Part]| -> BTreeSet<[u8; 4]> {
            let glowing = parts.iter().filter(|part| part.surface.glows);
            glowing.flat_map(|part| part.tint.iter().copied()).collect()
        };
        assert_eq!(
            colours(&piece.near),
            colours(&piece.far),
            "{:?}",
            piece.name
        );
        assert!(lamp.burns || !lamp.flickers);
        // The light comes from within the glass.
        for axis in 0..3 {
            let all = glowing.iter().flat_map(|part| &part.at).map(|at| at[axis]);
            let [low, high] = [all.clone().fold(0.0, f32::min), all.fold(0.0, f32::max)];
            assert!(!lamp.burns || (low < 0.0 && high > 0.0), "{:?}", piece.name);
        }
    }
    assert_eq!(lamps, 5 * 3 * 4);
}

#[test]
fn a_part_of_the_lamps_burns_a_part_flickers_and_a_third_is_dead() {
    let built = built();
    let mut all = built
        .town
        .puts()
        .iter()
        .filter_map(|put| match built.piece(put).kind {
            Kind::Lamp(lamp) => Some((put, lamp)),
            _ => None,
        });
    let (mut lit, mut flickers, mut dead) = (0, 0, 0);
    for (put, lamp) in all.by_ref() {
        match (lamp.burns, lamp.flickers) {
            (true, false) => lit += 1,
            (true, true) => flickers += 1,
            (false, _) => dead += 1,
        }
        // The light of one that burns is seen on the ground below it.
        let [x, y, z] = put.at;
        assert!(
            !lamp.burns || y - built.map.height(x, z) < lamp.radius * 0.6,
            "{:?}",
            put.piece
        );
    }
    let count = lit + flickers + dead;
    assert!(count >= 14, "{count}");
    assert!(
        dead * 4 >= count && dead * 2 <= count,
        "{dead} of {count} are dead"
    );
    assert!(lit * 4 >= count, "{lit} of {count} burn");
    assert!(flickers >= 2, "{flickers} flicker");
}

#[test]
fn other_kits_find_the_lamps_that_they_hang_up() {
    let built = built();
    for piece in [
        "lamp_porch_lit",
        "lamp_porch_dead",
        "lamp_canopy_lit",
        "lamp_canopy_dead",
        "lamp_canopy_flickers",
    ] {
        for state in State::ALL {
            let piece = &built.pieces[&Name::new("poles", piece, state)];
            let hangs = piece.socket("hangs").expect("it hangs from something");
            assert!(hangs.at[1] > 0.1);
        }
    }
}

#[test]
fn no_two_poles_lean_alike() {
    let built = built();
    let poles = built
        .town
        .puts()
        .iter()
        .filter(|put| put.piece.piece.starts_with("pole_"));
    let ways: Vec<Point> = poles
        .map(|put| Turn::new(put.turn).of([0.0, 1.0, 0.0]))
        .collect();
    assert!(ways.len() >= 16);
    let mut more = 0;
    for (n, way) in ways.iter().enumerate() {
        // The sine of 4 degrees.
        more += usize::from(way[0] * way[0] + way[2] * way[2] > 0.0698 * 0.0698);
        for other in &ways[..n] {
            assert!(long(less(*way, *other)) > 0.002, "{way:?} twice");
        }
    }
    assert_eq!(more, 1, "one pole leans more than 4 degrees");
}

#[test]
fn a_pole_that_fell_lies_on_the_ground() {
    for piece in kit().pieces(&With::plain()) {
        let broken = matches!(piece.name.state, State::Broken | State::Ruined);
        if !piece.name.piece.starts_with("pole_") || !broken {
            continue;
        }
        // The wood that is far from the stump: its lowest point.
        let away = piece.near[0]
            .at
            .iter()
            .filter(|at| at[0].abs() + at[2].abs() > 4.0);
        let lowest = away.map(|at| at[1]).fold(f32::MAX, f32::min);
        assert!(
            (-0.25..0.02).contains(&lowest),
            "{:?} at {lowest}",
            piece.name
        );
    }
}

/// The triangles and the objects that a view draws.
fn cost(built: &Built, view: &View) -> [usize; 2] {
    let ahead = unit(less(view.looks_at, view.eye));
    let mut sum = [0, 0];
    for put in built.town.puts() {
        let piece = built.piece(put);
        let to = less(put.at, view.eye);
        let away = long(to);
        // A wide lens sees half a right angle to each side; a wire reaches up to 40 metres from its middle.
        let wires = ["wire", "service_drop"]
            .iter()
            .any(|wire| put.piece.piece.starts_with(wire));
        let reach = if wires { 40.0 } else { 12.0 };
        if dot(to, ahead) < 0.68 * away - reach {
            continue;
        }
        // Far is beyond 60 metres.
        let parts = if away < 60.0 { &piece.near } else { &piece.far };
        sum[0] += parts.iter().map(|part| part.triangles.len()).sum::<usize>();
        // Parts with one surface are drawn at once.
        let first = |n: &usize| {
            parts[..*n]
                .iter()
                .all(|part| part.surface != parts[*n].surface)
        };
        sum[1] += (0..parts.len()).filter(first).count();
    }
    sum
}

#[test]
fn the_kit_costs_what_the_plan_gives_it() {
    let built = built();
    let budget = kit().budget();
    let mut worst = [0, 0];
    let costs = built
        .map
        .views()
        .iter()
        .map(|view| (view.name, cost(&built, view)));
    for (name, [triangles, drawn]) in costs {
        eprintln!("{name} {triangles} {drawn}");
        worst = [worst[0].max(triangles), worst[1].max(drawn)];
    }
    let most = [budget.triangles, budget.drawn].map(|n| n as usize);
    assert!(
        worst[0] <= most[0] && worst[1] <= most[1],
        "{worst:?} of {most:?}"
    );
    for piece in built
        .pieces
        .values()
        .filter(|piece| piece.name.piece.starts_with("pole_"))
    {
        let far = piece
            .far
            .iter()
            .map(|part| part.triangles.len())
            .sum::<usize>();
        // Four sides with their ends, and twice that when it broke.
        let most = if piece.name.state >= State::Broken {
            24
        } else {
            12
        };
        assert!(far <= most, "{:?}: {far}", piece.name);
    }
}

#[test]
fn the_pictures_of_the_kit_fit_into_its_memory() {
    let built = built();
    let mut orders = Vec::new();
    let used = built
        .town
        .puts()
        .iter()
        .flat_map(|put| &built.piece(put).near);
    for surface in used.map(|part| part.surface) {
        if !orders.contains(&surface) {
            orders.push(surface);
        }
    }
    // Two files of 1024 by 1024, a byte for each point, and a third more for the smaller sizes.
    let kib = orders.len() * 2 * 1024 * 4 / 3;
    assert!(
        kib <= kit().budget().texture_mib as usize * 1024,
        "{kib} KiB for {} surfaces",
        orders.len()
    );
}

#[test]
fn the_pair_of_a_twisted_wire_goes_around_it_whichever_way_it_runs() {
    // A service drop from a pole to a house runs along (1, 0, 1), on which no offset of fixed world axes is
    // across the wire.
    let (piece, _) = wire::piece(
        Name::new("poles", "service_drop_1", State::Worn),
        &[Wire::new([[0.0, 5.0, 0.0], [10.0, 5.0, 10.0]], Sort::Twisted, 1.0)],
    );
    let spread = piece
        .near
        .iter()
        .flat_map(|part| &part.at)
        .map(|at| (at[0] - at[2]).abs())
        .fold(0.0_f32, f32::max);
    assert!(
        spread > 0.025,
        "the second wire leaves the first by {spread} m at most"
    );
}
