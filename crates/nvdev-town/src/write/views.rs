// SPDX-License-Identifier: GPL-3.0-only

//! The file of the views beside the plugin. No game has one: it is ours, and the example `town_walk` of `nvengine-app` reads
//! it. Its heights count from 0 and not from the ground.

use serde_json::{Map as Object, Value, json};

use super::records::{BEGIN_DAY, Made, PLAYER, WORLD, person, room, weather};
use super::town::Town;
use super::weather::{ALL, word};
use crate::kit::{Does, Kind, Person};

/// A length with three digits after the point, so that the file is short and the same everywhere.
fn length(metres: f32) -> f64 {
    (f64::from(metres) * 1000.0).round() / 1000.0
}

fn place(at: [f32; 3]) -> Value {
    json!(at.map(length))
}

/// The text of the file, and the names of the views that are not in it, because nobody has built their room yet.
pub(super) fn file(town: &Town, pieces: &[Made], files: &[String]) -> (String, Vec<&'static str>) {
    let map = town.map();
    let on_ground = |[x, y, z]: [f32; 3]| [x, y + map.height(x, z), z];
    let mut views = Vec::new();
    let mut missing = Vec::new();
    for view in map.views() {
        let space = match view.room {
            None => json!({ "world": WORLD }),
            Some(name) => {
                let mut rooms = town.rooms().iter().zip(0_u32..);
                let found = rooms.find(|(room, _)| **room == name && town.has_room(name));
                let Some((_, number)) = found else {
                    missing.push(view.name);
                    continue;
                };
                json!({ "room": room(number) })
            }
        };
        let [eye, looks_at] = [view.eye, view.looks_at].map(|at| match view.room {
            None => place(on_ground(at)),
            Some(_) => place(at),
        });
        views.push(json!({
            "name": view.name,
            "shows": view.shows,
            "eye": eye,
            "looks_at": looks_at,
            "hour": length(view.hour),
            "weather": word(view.weather),
            "space": space,
        }));
    }
    let weathers: Object<_, _> = ALL
        .into_iter()
        .map(|one| (word(one).to_owned(), json!(weather(one))))
        .collect();
    let first = &map.views()[0];
    let [x, _, z] = first.eye;
    let people = town.people().iter().zip(0_u32..);
    let people = people.filter_map(|((who, ..), number)| files_of(who, number, pieces, files));
    let all = json!({
        "version": 1,
        "name": "Tamarisk Junction",
        "plugins": ["Town.esm"],
        "archives": ["Town.bsa"],
        "begins": {
            "person": PLAYER,
            "space": { "world": WORLD },
            "at": place(on_ground([x, 0.0, z])),
            "looks_at": place(on_ground(first.looks_at)),
            "day": BEGIN_DAY,
        },
        "weathers": weathers,
        "views": views,
        "people": people.collect::<Vec<_>>(),
    });
    let text = serde_json::to_string_pretty(&all).expect("it is made of text and numbers");
    (text + "\n", missing)
}

/// The files of a person: the skeleton and the animations that the kit `people` brought, what it brought as one file or else
/// the body, the head, the hair and the eyes, and then the clothes. None before there is a skeleton.
///
/// A person with files of its own has them in a folder with its name, where they are called as in the games.
fn files_of(who: &Person, number: u32, pieces: &[Made], files: &[String]) -> Option<Value> {
    let own = who.name.to_ascii_lowercase().replace(' ', "_");
    let brought = |name: &str| {
        let path = format!(r"meshes\town\people\{name}");
        files.contains(&path).then_some(path)
    };
    let mine = |name: &str| brought(&format!(r"{own}\{name}"));
    let skeleton = mine("skeleton.nif").or_else(|| brought("skeleton.nif"))?;
    let does = match who.does {
        Does::Stands => "stands.kf",
        Does::Sits => "sits.kf",
        Does::Leans => "leans.kf",
        Does::Walks { .. } => "walks.kf",
        Does::Works => "works.kf",
    };
    // What somebody does all day is how that person stands.
    let stands = mine(r"locomotion\mtidle.kf").or_else(|| brought(does));
    let mut animations = Object::new();
    for (name, path) in [
        ("stands", stands.or_else(|| brought("stands.kf"))),
        (
            "walks",
            mine(r"locomotion\mtforward.kf").or_else(|| brought("walks.kf")),
        ),
        (
            "runs",
            mine(r"locomotion\mtfastforward.kf").or_else(|| brought("runs.kf")),
        ),
    ] {
        if let Some(path) = path {
            animations.insert(name.to_owned(), json!(path));
        }
    }
    let file = |found: &dyn Fn(&crate::kit::Piece) -> bool| {
        let mut all = pieces.iter().map(|(_, piece)| piece);
        all.find(|piece| found(piece))
            .map(|piece| piece.name.file())
    };
    let of = |head: bool| {
        let is = |piece: &crate::kit::Piece| match piece.kind {
            Kind::Head { female } => head && female == who.female,
            Kind::Body { female } => !head && female == who.female,
            _ => false,
        };
        let this = |piece: &crate::kit::Piece| is(piece) && piece.name.piece.ends_with(&own);
        file(&this).or_else(|| file(&is))
    };
    let named = |name: &&str| {
        let end = format!(r"\{name}.nif");
        file(&|piece| piece.name.piece == **name || piece.name.file().ends_with(&end))
    };
    let models = match mine("looks.nif") {
        Some(looks) => vec![Some(looks)],
        None => vec![of(false), of(true), named(&who.hair), named(&who.eyes)],
    };
    let models = models.into_iter().chain(who.wears.iter().map(named));
    Some(json!({
        "who": person(number),
        "skeleton": skeleton,
        "head": "Head",
        "animations": animations,
        "models": models.flatten().collect::<Vec<_>>(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Face;

    #[test]
    fn a_person_has_its_own_files_or_else_those_of_everybody() {
        let who = Person {
            name: "Ada Trial",
            race: "none",
            female: true,
            age: 40.0,
            weight: 0.5,
            face: Face::default(),
            hair: "hair",
            hair_colour: [90, 70, 50],
            eyes: "eyes",
            wears: Vec::new(),
            does: Does::Sits,
        };
        let path = |name: &str| format!(r"meshes\town\people\{name}");
        let of = |names: &[&str]| {
            let files: Vec<_> = names.iter().map(|name| path(name)).collect();
            files_of(&who, 3, &[], &files)
        };
        assert_eq!(of(&["stands.kf"]), None);
        let everybody = of(&["skeleton.nif", "stands.kf", "sits.kf"]).unwrap();
        assert_eq!(everybody["skeleton"], path("skeleton.nif"));
        assert_eq!(
            everybody["animations"],
            json!({ "stands": path("sits.kf") })
        );
        let own = of(&[
            "skeleton.nif",
            r"ada_trial\skeleton.nif",
            r"ada_trial\looks.nif",
            r"ada_trial\locomotion\mtidle.kf",
            r"ada_trial\locomotion\mtforward.kf",
        ]);
        let own = own.unwrap();
        assert_eq!(own["skeleton"], path(r"ada_trial\skeleton.nif"));
        assert_eq!(own["models"], json!([path(r"ada_trial\looks.nif")]));
        let animations = json!({
            "stands": path(r"ada_trial\locomotion\mtidle.kf"),
            "walks": path(r"ada_trial\locomotion\mtforward.kf"),
        });
        assert_eq!(own["animations"], animations);
        assert_eq!(own["head"], "Head");
    }
}
