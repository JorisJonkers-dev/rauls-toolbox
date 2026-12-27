// SPDX-License-Identifier: GPL-3.0-only
//! Particles that are made up, from the tables of the testkit.

mod broken;
mod play;
mod written;

use nvdata_testkit::nif::{Bytes, NifBuilder};
use nvdata_testkit::particle::{self, Expected, NUMBER_CONTROLLERS, PLACE, SHAPE, SYSTEMS};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::model::{Model, Why};
use crate::motion::{Channel, Curve, Key, Movement};

/// The streams at which the fields of a block change.
const STREAMS: [u32; 5] = [34, 33, 26, 14, 11];

fn read(file: &NifBuilder) -> Particles {
    Particles::read(&file.build()).unwrap()
}

/// What was left out, without the names of the types.
fn left_out(particles: &Particles) -> Vec<(u32, Why)> {
    let all = particles.left_out.iter();
    all.map(|one| (u32::try_from(one.block).unwrap(), one.why))
        .collect()
}

/// Whether each number is one more than the one before it.
fn one_by_one(numbers: &[f32]) -> bool {
    let mut two = numbers.windows(2);
    two.all(|two| (two[1] - two[0] - 1.0).abs() < 1e-3)
}

fn holds(what: &str, expected: &Expected) {
    for field in &expected.fields {
        assert!(
            what.contains(field),
            "{}: no {field} in {what}",
            expected.kind
        );
    }
}

#[test]
fn every_modifier_is_read_with_the_fields_of_its_type() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    for stream in STREAMS {
        for turn in 0..2 {
            let made = particle::model(stream, turn);
            let read = read(&made.file);
            // Every block was used to its last byte.
            assert_eq!(read.left_out, [], "stream {stream}");
            let smoke = &read.systems[0];
            assert_eq!(smoke.listed, made.modifiers.len());
            assert_eq!(smoke.modifiers.len(), smoke.listed);
            for (modifier, expected) in smoke.modifiers.iter().zip(&made.modifiers) {
                assert_eq!(modifier.kind.block(), expected.kind);
                holds(&format!("{modifier:?}"), expected);
            }
        }
    }
}

#[test]
fn fields_that_older_files_do_not_have_are_as_usual() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let read = read(&particle::model(11, 0).file);
    let kinds = read.systems[0].modifiers.iter().map(|one| &one.kind);
    for kind in kinds {
        match kind {
            ModifierKind::Gravity { in_world, .. } => assert!(!in_world),
            ModifierKind::GrowAndFade { scale, .. } => assert_eq!(*scale, 1.0),
            _ => {}
        }
    }
}

#[test]
fn a_modifier_names_others_by_their_number() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let made = particle::model(34, 0);
    let read = read(&made.file);
    let modifiers = &read.systems[0].modifiers;
    let at = |kind| modifiers.iter().position(|one| one.kind.block() == kind);
    let spawner = at("NiPSysSpawnModifier");
    let mut found = 0;
    for modifier in modifiers {
        match &modifier.kind {
            ModifierKind::AgeAndDeath { spawner: own, .. } => assert_eq!(*own, spawner),
            ModifierKind::SolidUpdate { modifier, .. } => assert_eq!(*modifier, Some(0)),
            ModifierKind::Colliders { colliders } => {
                assert_eq!(colliders.len(), made.colliders.len());
                for (collider, expected) in colliders.iter().zip(&made.colliders) {
                    assert_eq!(collider.spawner, spawner);
                    assert_eq!(collider.shape.block(), expected.kind);
                    holds(&format!("{collider:?}"), expected);
                }
            }
            ModifierKind::Colour { curve } => {
                let key = |time, value| Key { time, value };
                let keys = vec![key(0.0, [1.0, 0.5, 0.25, 1.0]), key(1.0, [0.0; 4])];
                assert_eq!(*curve, Some(Curve::Linear(keys)));
            }
            _ => continue,
        }
        found += 1;
    }
    assert_eq!(found, 4);
}

#[test]
fn the_objects_are_the_tree_of_the_model_and_the_models_of_particles() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let read = read(&particle::model(34, 0).file);
    let objects = read.objects.iter();
    let objects: Vec<_> = objects
        .map(|one| (one.name.as_str(), one.parent, one.in_model))
        .collect();
    assert_eq!(
        objects,
        [
            ("Top", None, true),
            ("Place", Some(0), true),
            ("Ground", Some(0), true),
            ("Systems", Some(0), true),
            ("Smoke", Some(3), true),
            ("Splinters", Some(3), true),
            ("Trail", Some(3), true),
            ("Splinter", None, false),
            ("Splinter shape", Some(7), false),
        ]
    );
    assert_eq!(objects[PLACE].0, "Place");
    // Particles leave the one and look like the other, so both are here with their triangles.
    for shape in [SHAPE, 8] {
        let ObjectKind::Shape(Some(part)) = &read.objects[shape].kind else {
            panic!("no shape");
        };
        assert_eq!(part.triangles, [[0, 1, 2]]);
        assert_eq!(part.transform, read.objects[shape].transform);
    }
    let ObjectKind::Master { most, systems } = &read.objects[3].kind else {
        panic!("no list of systems");
    };
    assert_eq!(systems[..], [4, 5, 6]);
    assert!(*most > 20);
    let numbers = read.systems.iter().map(|one| one.object);
    assert!(numbers.eq([4, 5, 6]));
}

#[test]
fn a_system_has_its_data_and_its_surface() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    for stream in STREAMS {
        for turn in 0..2 {
            let read = read(&particle::model(stream, turn).file);
            let kinds = read.systems.iter().map(|one| one.kind.block());
            assert!(kinds.eq(SYSTEMS.map(|(_, kind)| kind)));
            for system in &read.systems {
                assert_eq!(system.textures, ["textures\\made\\smoke.dds"]);
                let mixture = system.surface.alpha.unwrap();
                assert_eq!(mixture.flags, 0x10ed);
                let data = system.data.as_ref().unwrap();
                assert!(data.most > 40 && data.active > 0);
                // Two yes and no in a row are never the same.
                assert_ne!(data.radii, data.sizes == data.radii && data.turns);
                assert_ne!(data.sizes, data.turns);
                assert_ne!(data.turns, data.angles);
                assert_ne!(data.angles, data.axes);
                assert_ne!(data.axes, data.pictures);
                let [first, second] = data.frames[..] else {
                    panic!("not two pictures");
                };
                let all = [data.centre.to_vec(), vec![data.reach]].concat();
                assert!(one_by_one(&all));
                let all = [first, second].concat();
                assert!(one_by_one(&all));
            }
            let of = |at: usize| &read.systems[at].data.as_ref().unwrap().kind;
            assert_eq!(*of(0), DataKind::Plain);
            let DataKind::Meshes {
                pool,
                fills,
                generations,
                model,
            } = of(1)
            else {
                panic!("no models");
            };
            assert_eq!(generations[..], [pool + 1, pool + 2]);
            assert_eq!(*fills, (pool + 3 + u32::from(turn)).is_multiple_of(2));
            assert_eq!(*model, Some(7));
            let DataKind::Strips {
                points,
                start_cap,
                end_cap,
                ..
            } = of(2)
            else {
                panic!("no strips");
            };
            assert_eq!(*start_cap, f32::from(*points) + 1.5);
            assert_eq!(*end_cap, f32::from(*points) + 2.5);
        }
    }
}

#[test]
fn every_controller_says_what_it_changes() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let read = read(&particle::model(34, 0).file);
    let controllers = &read.systems[0].controllers;
    let kinds: Vec<_> = controllers.iter().map(|one| one.drives.block()).collect();
    let mut expected = vec![
        "NiPSysUpdateCtlr",
        "NiPSysResetOnLoopCtlr",
        "NiPSysEmitterCtlr",
        "BSPSysMultiTargetEmitterCtlr",
        "NiPSysModifierActiveCtlr",
    ];
    expected.extend(NUMBER_CONTROLLERS.map(|(kind, _)| kind));
    assert_eq!(kinds, expected);
    let mut last = 0.0;
    let mut goes_up = |movement: &Option<Movement>| {
        let Some(Movement::Number(Channel {
            curve: Some(Curve::Linear(keys)),
            ..
        })) = movement
        else {
            panic!("no numbers: {movement:?}");
        };
        // Each has keys of its own.
        assert_ne!(keys[1].value[0], last);
        last = keys[1].value[0];
    };
    let on = |movement: &Option<Movement>| matches!(movement, Some(Movement::Switch(one)) if one.rest == Some(true));
    let named = |name: &str| read.systems[0].named(name).unwrap().kind.block();
    for controller in controllers {
        assert_eq!(controller.timing.stop, Some(2.0));
        match &controller.drives {
            Drives::Update | Drives::Reset => {}
            Drives::Births {
                modifier,
                rate,
                runs,
                targets,
            } => {
                assert_eq!(named(modifier), "NiPSysBoxEmitter");
                goes_up(rate);
                assert!(on(runs));
                if let Some(targets) = targets {
                    assert_eq!(targets.master, Some(3));
                    assert!(targets.most > 0);
                }
            }
            Drives::Active { modifier, movement } => {
                assert_eq!(named(modifier), "NiPSysBoxEmitter");
                assert!(on(movement));
            }
            Drives::Number {
                modifier,
                number,
                movement,
            } => {
                assert_eq!(named(modifier), "NiPSysBoxEmitter");
                goes_up(movement);
                let mut all = NUMBER_CONTROLLERS.iter();
                let expected = all.find(|(kind, _)| *kind == controller.drives.block());
                assert_eq!(format!("{number:?}"), expected.unwrap().1);
            }
        }
    }
    let others = read.systems[1..].iter();
    assert!(
        others
            .flat_map(|one| &one.controllers)
            .all(|one| one.drives == Drives::Update)
    );
}

#[test]
fn a_system_that_only_a_list_names_hangs_from_the_node_with_the_list() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let mut made = particle::model(34, 0).file;
    let [master] = made.of_kind("BSMasterParticleSystem")[..] else {
        panic!("no list of systems");
    };
    let trail = made.of_kind(SYSTEMS[2].1)[0];
    let before = read(&made);
    // The last child is no longer one.
    let bytes = made.block(master);
    let child = bytes.len() - (4 + 2 + 4 + 3 * 4) - 4;
    assert_eq!(bytes[child..child + 4], trail.to_le_bytes());
    bytes[child..child + 4].fill(0xff);
    let mut read = read(&made);
    assert_eq!(read.left_out, []);
    assert_eq!(read.only_listed, [6]);
    let again = read.to_file().unwrap().write().unwrap();
    assert_eq!(Particles::read(&again).unwrap(), read);
    let last = &read.objects[6];
    assert_eq!((last.name.as_str(), last.parent), ("Trail", Some(3)));
    read.only_listed.clear();
    assert_eq!(read, before);
}

#[test]
fn a_file_without_particles_has_none() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let mut file = NifBuilder::default();
    let mut node = Bytes::default();
    node.link(None).links(&[]).link(None).word(0x0e);
    node.numbers(&[
        0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0,
    ]);
    node.links(&[]).link(None).links(&[]).links(&[]);
    file.add("NiNode", node);
    let read = read(&file);
    assert_eq!((read.objects.len(), read.systems.len()), (1, 0));
    assert_eq!(read.left_out, []);
}

#[test]
fn the_reader_of_what_stands_still_names_the_systems_as_before() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let file = particle::model(34, 0).file;
    let model = Model::read(&file.build()).unwrap();
    // The shape in the model is a part of it, and the one of a particle is not.
    assert_eq!(model.parts.len(), 1);
    let left_out = model
        .left_out
        .iter()
        .map(|one| (one.kind.as_str(), one.why));
    assert!(left_out.eq([("BSMasterParticleSystem", Why::Unknown)]));
}
