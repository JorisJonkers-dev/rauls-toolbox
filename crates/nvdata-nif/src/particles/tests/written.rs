// SPDX-License-Identifier: GPL-3.0-only
//! Particles that are written and read back.

use super::*;
use crate::motion::Switch;
use crate::surface::{Changes, SurfaceMotion, Timing};

/// The same particles out of a file of their own.
fn again(particles: &Particles) -> Particles {
    let bytes = particles.to_file().unwrap().write().unwrap();
    Particles::read(&bytes).unwrap()
}

/// All that a file can say, in one model.
fn made() -> Particles {
    read(&particle::model(34, 0).file)
}

fn refused(change: impl FnOnce(&mut Particles)) {
    let mut particles = made();
    change(&mut particles);
    assert!(particles.to_file().is_err());
}

#[test]
fn every_kind_of_block_is_written_and_read_back_the_same() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    for turn in 0..2 {
        let read = read(&particle::model(34, turn).file);
        assert_eq!(again(&read), read);
    }
    // One of an older file becomes one of the newest, with every field that it had.
    let mut old = read(&particle::model(33, 0).file);
    for system in &old.systems {
        assert_eq!(system.modifiers.len(), system.listed);
    }
    old.left_out.clear();
    assert_eq!(again(&old), old);
}

#[test]
fn every_type_of_block_is_in_the_file_again() {
    let made = particle::model(34, 0).file;
    let written = read(&made).to_file().unwrap();
    let types: Vec<_> = written.header.block_types.iter().collect();
    for kind in made.kinds() {
        assert!(types.contains(&&kind.clone().into_bytes()), "{kind}");
    }
}

#[test]
fn what_shows_an_object_and_what_turns_with_the_camera_come_back() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES]);
    let mut particles = made();
    let shown = |on| SurfaceMotion {
        changes: Changes::Shown,
        timing: Timing::default(),
        movement: Some(Movement::Switch(Switch {
            rest: Some(on),
            keys: vec![(0.0, on), (1.0, !on)],
        })),
        pictures: Vec::new(),
    };
    for (number, object) in particles.objects.iter_mut().enumerate() {
        object.hidden = number % 2 == 0;
        object.shown = vec![shown(object.hidden), shown(!object.hidden)];
    }
    particles.objects[0].kind = ObjectKind::Node(Some(BillboardKind::Node(1)));
    particles.objects[PLACE].kind = ObjectKind::Node(Some(BillboardKind::Value(3)));
    particles.objects[PLACE].addon = Some(7);
    assert_eq!(again(&particles), particles);
    // One that rests has its number all the same.
    particles.objects[PLACE].kind = ObjectKind::Node(None);
    assert_eq!(again(&particles), particles);
}

#[test]
fn a_system_without_anything_comes_back() {
    let particles = Particles {
        objects: vec![Object {
            in_model: true,
            kind: ObjectKind::System,
            ..Object::default()
        }],
        systems: vec![System {
            object: 0,
            kind: SystemKind::Strips,
            surface: crate::surface::Surface::default(),
            textures: Vec::new(),
            data: None,
            in_world: false,
            modifiers: Vec::new(),
            listed: 0,
            controllers: Vec::new(),
        }],
        only_listed: Vec::new(),
        left_out: Vec::new(),
    };
    assert_eq!(again(&particles), particles);
}

#[test]
fn a_modifier_that_only_another_one_names_and_a_system_that_only_a_list_names_come_back() {
    let mut particles = made();
    // The last system hangs from the node with the list, behind the model of the splinter.
    let modifier = Modifier {
        name: "Made up".to_owned(),
        order: 7,
        active: false,
        kind: ModifierKind::SolidUpdate {
            models: vec![7],
            modifier: None,
        },
    };
    let smoke = &mut particles.systems[0];
    smoke.modifiers.push(modifier);
    let last = smoke.listed;
    for one in &mut smoke.modifiers[..last] {
        if let ModifierKind::SolidUpdate { modifier, .. } = &mut one.kind {
            *modifier = Some(last);
        }
    }
    // A node between the last child and a system that is only in the list.
    let other = Object {
        name: "Between".to_owned(),
        parent: Some(0),
        in_model: true,
        ..Object::default()
    };
    let trail = particles.objects[6].clone();
    particles.objects[6] = other;
    particles.objects.insert(7, trail);
    particles.only_listed = vec![7];
    for object in &mut particles.objects[8..] {
        object.parent = object.parent.map(|parent| parent + 1);
    }
    let written = {
        let ObjectKind::Master { systems, .. } = &mut particles.objects[3].kind else {
            panic!("no list of systems");
        };
        systems[2] = 7;
        particles.systems[2].object = 7;
        moved(&mut particles, 7);
        again(&particles)
    };
    assert_eq!(written, particles);
}

/// Every number of the model of a splinter is one more.
fn moved(particles: &mut Particles, from: usize) {
    for system in &mut particles.systems {
        if let Some(Data {
            kind: DataKind::Meshes { model, .. },
            ..
        }) = &mut system.data
        {
            *model = Some(from + 1);
        }
        for modifier in &mut system.modifiers {
            if let ModifierKind::MeshUpdate { models } | ModifierKind::SolidUpdate { models, .. } =
                &mut modifier.kind
            {
                models.fill(from + 1);
            }
        }
    }
}

#[test]
fn what_names_something_that_is_not_there_is_not_written() {
    refused(|one| one.objects[PLACE].parent = Some(100));
    refused(|one| one.objects[PLACE].parent = Some(PLACE));
    refused(|one| one.objects[PLACE].in_model = false);
    // A node that comes behind what is not below the one above it.
    refused(|one| one.objects[8].parent = Some(3));
    refused(|one| one.systems[0].object = 5);
    refused(|one| {
        one.systems.pop();
    });
    refused(|one| one.systems.push(one.systems[0].clone()));
    refused(|one| one.systems[1].listed = 2);
    // A node of values without its number, without its flag, and a number of something else.
    refused(|one| one.objects[PLACE].kind = ObjectKind::Node(Some(BillboardKind::Value(3))));
    for kind in [BillboardKind::Value(2), BillboardKind::Node(1)] {
        refused(|one| {
            one.objects[PLACE].kind = ObjectKind::Node(Some(kind));
            one.objects[PLACE].addon = Some(7);
        });
    }
    refused(|one| one.objects[SHAPE].addon = Some(7));
    for number in [100, PLACE] {
        refused(|one| {
            let ObjectKind::Master { systems, .. } = &mut one.objects[3].kind else {
                return;
            };
            systems.push(number);
        });
    }
    refused(|one| one.objects[SHAPE].transform.scale = 2.0);
    refused(|one| {
        one.systems[0].data.as_mut().unwrap().frames = vec![[0.0; 4]; 256];
    });
    // A modifier that makes no new particles, and one that is not there.
    for spawner in [0, 1000] {
        refused(|one| {
            let mut kinds = one.systems[0].modifiers.iter_mut();
            let age = kinds.find_map(|one| match &mut one.kind {
                ModifierKind::AgeAndDeath { spawner, .. } => Some(spawner),
                _ => None,
            });
            *age.unwrap() = Some(spawner);
        });
    }
    // Something that shows a thing hangs from the thing, and nothing else does.
    let motion = |changes| SurfaceMotion {
        changes,
        timing: Timing::default(),
        movement: None,
        pictures: Vec::new(),
    };
    refused(|one| one.objects[PLACE].shown = vec![motion(Changes::Alpha)]);
    refused(|one| one.systems[0].surface.motions = vec![motion(Changes::Shown)]);
}
