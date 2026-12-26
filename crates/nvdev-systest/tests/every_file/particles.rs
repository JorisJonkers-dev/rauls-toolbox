// SPDX-License-Identifier: GPL-3.0-only
//! Counts the systems of particles of a model by their kinds, and what the guesses in `specs/nif/particles.md` rest on.
//! The request is `specs/observations/particle-files.md`.

use std::f32::consts::TAU;

use nvdata_nif::model::ModelPart;
use nvdata_nif::particles::{Emitter, ModifierKind, Object, ObjectKind, Particles, System};
use nvdata_nif::surface::{Changes, Surface};

use super::readers::Parts;

/// Counts one more.
fn add(all: &mut Parts, what: &'static str, which: &'static str) {
    *all.entry((what, which)).or_insert(0) += 1;
}

/// Counts what the particles of a file have. A row counts every one of its things.
pub fn count(particles: &Particles, all: &mut Parts) {
    for system in &particles.systems {
        add(all, "a system of particles", system.kind.block());
        for modifier in &system.modifiers {
            add(all, "a modifier of particles", modifier.kind.block());
            if let ModifierKind::Emitter(emitter) = &modifier.kind {
                add(all, "the angles of an emitter (C31)", angles(emitter));
            }
        }
        for controller in &system.controllers {
            let kind = controller.drives.block();
            add(all, "a controller of particles", kind);
        }
        add(all, "the order of the modifiers (C11)", order(system));
        let frames = system.data.as_ref().map_or(&[][..], |data| &data.frames);
        add(all, "the pictures of a system (C8)", pictures(frames));
    }
    for object in particles.objects.iter().filter(|one| one.hidden) {
        add(all, "something that is hidden (C40)", hidden(object));
    }
    let lists = particles.objects.iter().filter_map(|one| match &one.kind {
        ObjectKind::Master { systems, .. } => Some(systems),
        _ => None,
    });
    for number in lists.flatten() {
        let which = if particles.only_listed.contains(number) {
            "only the list names it"
        } else {
            "it is a child too"
        };
        add(all, "a system in a list of systems (C7)", which);
    }
}

/// Counts the rows of pictures of all that is drawn.
pub fn rows<'a>(
    parts: impl Iterator<Item = &'a ModelPart>,
    particles: &'a Particles,
    all: &mut Parts,
) {
    let of_parts = parts.filter_map(|part| part.surface.as_ref());
    let of_systems = particles.systems.iter().map(|system| &system.surface);
    for motion in of_parts
        .chain(of_systems)
        .flat_map(|one: &Surface| &one.motions)
    {
        let which = match motion.changes {
            Changes::Picture { slot: 0 } => "of the first texture",
            Changes::Picture { .. } => "of another texture",
            _ => continue,
        };
        add(all, "a row of pictures (C42)", which);
    }
}

fn hidden(object: &Object) -> &'static str {
    if object.shown.is_empty() {
        "nothing shows it"
    } else {
        "a controller can show it"
    }
}

/// Whether both angles stay within one turn, if they are in radians.
fn angles(emitter: &Emitter) -> &'static str {
    let all = [
        emitter.declination.abs() + emitter.declination_variation.abs(),
        emitter.planar_angle.abs() + emitter.planar_angle_variation.abs(),
    ];
    if all.iter().all(|angle| *angle <= TAU + 0.01) {
        "within one turn"
    } else {
        "beyond one turn"
    }
}

fn order(system: &System) -> &'static str {
    let listed = &system.modifiers[..system.listed];
    if listed.is_sorted_by_key(|one| one.order) {
        "from the lowest to the highest"
    } else {
        "another one"
    }
}

/// Where the pictures lie in the texture, by which two of their four numbers never go beyond its end together.
fn pictures(frames: &[[f32; 4]]) -> &'static str {
    if frames.len() < 2 {
        return "one or none";
    }
    let inside = |one: f32| (-0.01..=1.01).contains(&one);
    if !frames.as_flattened().iter().copied().all(inside) {
        return "several, not all of them numbers from 0 to 1";
    }
    let fits = |a: usize, b: usize| frames.iter().all(|frame| inside(frame[a] + frame[b]));
    match (fits(0, 1) && fits(2, 3), fits(0, 2) && fits(1, 3)) {
        (true, true) => "several, either way",
        (true, false) => "several, each place beside its size",
        (false, true) => "several, both places before both sizes",
        (false, false) => "several, neither way",
    }
}

#[test]
fn the_pictures_of_a_system_say_which_two_numbers_are_a_place_and_a_size() {
    // Four pictures of a quarter each: the last begins at a half.
    let beside = [
        [0.0, 0.5, 0.0, 0.5],
        [0.5, 0.5, 0.5, 0.5],
        [0.9, 0.1, 0.0, 1.0],
    ];
    let before = beside.map(|[x, width, y, height]| [x, y, width, height]);
    let of = |frames: &[[f32; 4]]| pictures(frames);
    assert_eq!(of(&beside), "several, each place beside its size");
    assert_eq!(of(&before), "several, both places before both sizes");
    assert_eq!(of(&[[0.5; 4]; 2]), "several, either way");
    assert_eq!(of(&[[0.9; 4]; 2]), "several, neither way");
    assert_eq!(of(&[[0.5; 4]]), "one or none");
    let outside = "several, not all of them numbers from 0 to 1";
    assert_eq!(of(&[[0.0; 4], [0.0, 0.0, 2.0, 0.0]]), outside);
}
