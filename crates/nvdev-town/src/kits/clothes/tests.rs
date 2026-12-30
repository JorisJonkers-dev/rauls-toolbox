// SPDX-License-Identifier: GPL-3.0-only

//! What holds for all clothes, and for some outfits on a body that moves. The bodies are the stand-ins of the people, so
//! the tests say the same on every machine; one runs on the model itself when somebody asks for it.

use std::collections::BTreeSet;

use super::cloth::{Panel, Stuff};
use super::math::{V, dot, less};
use super::outfits::Cut;
use super::*;
use crate::kit::{Covers, Part};
use crate::kits::people::cast::{Cast, Picture};
use crate::kits::people::folk::FOLK;
use crate::kits::people::maths::{Place, Quat};
use crate::kits::people::{bones, pose, source};

/// Every cut of every outfit, for both sexes: the pieces that the kit makes, found by their names alone, without
/// hanging cloth, which is what makes a test slow. What is sound in each piece is asked by the test of each part,
/// which the build writes.
fn cuts_of_all() -> Vec<Cut> {
    [false, true]
        .into_iter()
        .flat_map(|other| (0..OUTFITS.len()).map(move |number| cuts(number, other)))
        .flatten()
        .collect()
}

/// A record names a model for a man and one for a woman, and both are made.
#[test]
fn every_record_names_a_model_that_is_made() {
    let files: BTreeSet<String> = cuts_of_all()
        .iter()
        .map(|cut| Name::new("clothes", &cut.piece(), cut.state).file())
        .collect();
    for record in records::all() {
        for sub in record
            .subs
            .iter()
            .filter(|sub| [*b"MODL", *b"MOD3"].contains(&sub.sig))
        {
            let path = std::str::from_utf8(&sub.data)
                .unwrap()
                .trim_end_matches('\0');
            assert!(
                files.contains(&format!(r"meshes\{path}")),
                "nobody makes {path}"
            );
        }
    }
}

/// No two pieces are called the same, and no two have one editor id: also not two in different parts, which no single
/// test of a part would see.
#[test]
fn no_two_pieces_are_called_the_same() {
    let mut files = BTreeSet::new();
    let mut editor_ids = BTreeSet::new();
    for cut in cuts_of_all() {
        let name = Name::new("clothes", &cut.piece(), cut.state);
        assert!(files.insert(name.file()), "two of {}", name.file());
        let editor_id = name.editor_id();
        assert!(
            editor_ids.insert(editor_id.clone()),
            "two have the editor id {editor_id}"
        );
    }
}

#[test]
fn everybody_wears_what_fits_and_nobody_the_same() {
    let mut known = BTreeSet::new();
    for (who, outfit) in FOLK.iter().zip(OUTFITS) {
        assert_eq!(who.wears, outfit);
        let words: Vec<&str> = outfit
            .iter()
            .filter_map(|name| Cut::named(name))
            .map(|cut| cut.garment.word)
            .collect();
        assert_eq!(words.len(), outfit.len(), "{outfit:?}");
        assert!(known.insert(words), "{outfit:?} is there twice");
        let mut covers = Covers::NONE;
        let mut layer = 0;
        for name in outfit {
            let cut = Cut::named(name).unwrap();
            assert_eq!(
                (cut.female, WEIGHTS[cut.weight].1),
                (who.female, who.weight),
                "{name}"
            );
            assert!(
                !covers.meets(cut.garment.covers),
                "{}: two things in one place: {name}",
                who.name
            );
            assert!(
                cut.garment.layer >= layer,
                "{}: {name} goes below what is on already",
                who.name
            );
            covers = covers.and(cut.garment.covers);
            layer = cut.garment.layer;
        }
        // Everybody has something around the body, on the legs and on the feet.
        assert!(
            covers.meets(Covers::UPPER_BODY.and(Covers::MASK).and(Covers::OVER_1)),
            "{}",
            who.name
        );
        assert!(covers.has(Covers::OVER_3), "{} is without shoes", who.name);
    }
}

/// Nobody draws the skin below a shirt with long sleeves, trousers and boots, so it cannot come through them. What is left is
/// the neck with what one sees in an open collar, and the wrists.
#[test]
fn what_clothes_hide_is_not_there() {
    let cast = people::cast();
    let who = &FOLK[0];
    let all = cast.whole(who);
    let mut seen = BTreeSet::new();
    for drawn in all
        .iter()
        .filter(|drawn| matches!(drawn.picture, Picture::Body { .. }))
    {
        let skin = drawn.part.skin.as_ref().expect("a body has bones");
        let used: BTreeSet<u32> = drawn.part.triangles.iter().flatten().copied().collect();
        seen.extend(
            used.iter()
                .map(|point| skin.weights[*point as usize])
                .map(|weights| {
                    let most = weights
                        .into_iter()
                        .reduce(|a, b| if b.1 > a.1 { b } else { a });
                    usize::from(most.expect("four bones").0)
                }),
        );
    }
    assert!(!seen.is_empty(), "the neck is there");
    let [left, right] = bones::ARMS;
    let bare = [
        bones::CHEST,
        bones::NECK,
        bones::HEAD,
        left,
        left + 2,
        left + 3,
        right,
        right + 2,
        right + 3,
    ];
    assert!(seen.iter().all(|bone| bare.contains(bone)), "{seen:?}");
}

/// How somebody stands, by the ways of all bones.
type Stance = [Place; bones::BONES];

fn moved(part: &Part, places: &Stance) -> Part {
    let mut part = part.clone();
    let weights = part
        .skin
        .clone()
        .expect("everything on a body has bones")
        .weights;
    for (n, weights) in weights.iter().enumerate() {
        part.at[n] = bones::moved(places, weights, part.at[n]);
        part.normals[n] = bones::turned(places, weights, part.normals[n]);
    }
    part
}

/// The points of a part that are not at its edge.
fn within(part: &Part) -> Vec<usize> {
    let mut lines = std::collections::BTreeMap::<[u32; 2], u32>::new();
    for [a, b, c] in &part.triangles {
        for [a, b] in [[a, b], [b, c], [c, a]] {
            *lines.entry([*a.min(b), *a.max(b)]).or_default() += 1;
        }
    }
    let edge: BTreeSet<u32> = lines
        .iter()
        .filter(|(_, times)| **times == 1)
        .flat_map(|(line, _)| *line)
        .collect();
    (0..part.at.len())
        .filter(|n| !edge.contains(&u32::try_from(*n).unwrap()))
        .collect()
}

/// How far a point is above the nearest spot of the cloth that is not its edge. Nothing: there is no cloth near it.
fn above(cloth: &[(&Part, Vec<usize>)], at: V) -> Option<f32> {
    let mut near = (0.025_f32 * 0.025, None);
    for (part, points) in cloth {
        for n in points {
            let way = less(at, part.at[*n]);
            let far = dot(way, way);
            if far < near.0 {
                near = (far, Some(dot(way, part.normals[*n])));
            }
        }
    }
    near.1
}

/// How many points of what is below come through the cloth when somebody moves, of how many that lie below it.
fn through(below: &[Part], cloth: &[Part], stances: &[Stance]) -> [usize; 2] {
    let rest = |parts: &[Part]| -> Vec<Vec<usize>> { parts.iter().map(within).collect() };
    let inner = rest(cloth);
    let with = |parts: &[Part], at: V| {
        let all: Vec<(&Part, Vec<usize>)> = parts.iter().zip(inner.clone()).collect();
        above(&all, at)
    };
    let mut count = [0; 2];
    for part in below {
        let hidden: Vec<usize> = (0..part.at.len())
            .filter(|n| with(cloth, part.at[*n]).is_some_and(|far| far < 0.0))
            .collect();
        for stance in stances {
            let part = moved(part, stance);
            let cloth: Vec<Part> = cloth.iter().map(|part| moved(part, stance)).collect();
            let all: Vec<(&Part, Vec<usize>)> = cloth.iter().zip(inner.clone()).collect();
            let out = hidden
                .iter()
                .filter(|n| above(&all, part.at[**n]).is_some_and(|far| far > 0.003));
            count = [count[0] + out.count(), count[1] + hidden.len()];
        }
    }
    count
}

/// How many triangles somebody may have, with hair and clothes.
const MOST: usize = 25_000;

/// Dresses some of the twelve, lets them stand, walk and run, and counts what comes through.
fn moves_with_its_body(cast: &Cast, bodies: &dyn Bodies, numbers: &[usize], most: [f32; 2]) {
    for number in numbers {
        let who = &FOLK[*number];
        let joints = &cast.model(who).human.joints;
        let as_it = |(pose, hip): (bones::Pose, V)| bones::places(joints, &pose, hip);
        let stances: Vec<Stance> = [
            who.way.at(joints, 0.1, 1.0),
            pose::WALK.at(0.1, 0.0),
            pose::RUN.at(0.3, 0.0),
        ]
        .iter()
        .map(|stance| as_it(stance.pose(joints)))
        .chain([as_it(([Quat::NONE; bones::BONES], [0.0; 3]))])
        .collect();
        let skin = cast
            .whole(who)
            .into_iter()
            .filter(|drawn| matches!(drawn.picture, Picture::Body { .. } | Picture::Hands { .. }));
        let skin: Vec<Part> = skin.map(|drawn| drawn.part).collect();
        let clothes = outfits_of(bodies, &[*number]);
        let all = cast
            .whole(who)
            .iter()
            .map(|drawn| drawn.part.triangles.len())
            .chain(clothes.iter().map(Piece::triangles))
            .sum::<usize>();
        assert!(all <= MOST, "{} has {all} triangles", who.name);
        for (place, piece) in clothes.iter().enumerate() {
            let name = &piece.name.piece;
            let [out, of] = through(&skin, &piece.near, &stances);
            println!("{}: {name}: {out} of {of} points of the skin", who.name);
            #[allow(clippy::cast_precision_loss, reason = "a few thousand points")]
            let share = |[out, of]: [usize; 2]| out as f32 / of.max(1) as f32;
            assert!(
                share([out, of]) <= most[0],
                "{name}: {out} of {of} points of the skin come through"
            );
            for other in &clothes[..place] {
                let [out, of] = through(&other.near, &piece.near, &stances);
                println!("  over {}: {out} of {of}", other.name.piece);
                assert!(
                    share([out, of]) <= most[1],
                    "{name}: {out} of {of} points of {} come through",
                    other.name.piece
                );
            }
        }
    }
}

#[test]
fn clothes_go_with_a_body_that_walks_and_runs() {
    let cast = people::cast();
    moves_with_its_body(cast, people::kit().bodies().unwrap(), &[3, 5], [0.08, 0.04]);
}

/// The rows of the cloth of trousers hang below the fork one by one, and a leg panel begins on the cut cloth where its
/// own upper panel ends: the row of the fork lies in both, and its two heights have to agree.
#[test]
fn the_legs_of_trousers_hang_below_their_fork() {
    let bodies = people::kit().bodies().unwrap();
    let form = Form::new(bodies.body(false, 0.5));
    let legs = legs::Legs::new(
        &form,
        &legs::Cut {
            rise: 0.262,
            seat: 0.075,
            girths: [0.605, 0.445, 0.385],
            end: 0.050,
            long: 1.0,
            stuff: Stuff {
                shear: 0.4,
                bend: 0.1,
                weight: 0.0008,
            },
            folds: 0.005,
            seed: 5,
            gap: 0.005,
        },
        160,
    );
    for panel in &legs.cloth.panels {
        let high = |panel: &Panel, row: usize| panel.flat[row * panel.wide][1];
        for row in 0..panel.high - 1 {
            assert!(
                high(panel, row + 1) > high(panel, row),
                "row {} of a panel lies on the one above it",
                row + 1
            );
        }
    }
    for side in &legs.sides {
        for (upper, leg) in side.upper.iter().zip(&side.leg) {
            let [upper, leg] = [&legs.cloth.panels[*upper], &legs.cloth.panels[*leg]];
            let last = upper.high - 1;
            let seam: BTreeMap<u32, f32> = (0..upper.wide)
                .map(|column| {
                    let at = last * upper.wide + column;
                    (upper.ids[at], upper.flat[at][1])
                })
                .collect();
            for column in 0..leg.wide {
                let at = column;
                let shared = seam.get(&leg.ids[at]);
                if let Some(high) = shared {
                    assert_eq!(
                        leg.flat[at][1], *high,
                        "the leg panel does not begin where its upper panel ends"
                    );
                }
            }
        }
    }
}

#[test]
#[ignore = "needs the model of MakeHuman, which `nvdev-town fetch` brings; no test reaches the net"]
fn clothes_go_with_the_model_itself() {
    let cast = Cast::new(source::read(&source::folder()).expect("somebody has fetched the model"));
    let all: Vec<usize> = (0..FOLK.len()).collect();
    moves_with_its_body(&cast, &people::Of(&cast), &all, [0.03, 0.03]);
}

