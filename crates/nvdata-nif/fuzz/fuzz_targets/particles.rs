// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the particles of a model.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there; with bit 1 the file is an older one, whose data have something
//! for each particle. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::particles::{
    Collider, DataKind, Drives, EmitterShape, ModifierKind, ObjectKind, Particles, System,
};

// Two files of `nvdata-testkit`. The crate itself needs archives and a library for textures, which this workspace does
// without.
#[allow(dead_code, reason = "the tests of the reader use the rest")]
#[path = "../../../nvdata-testkit/src/nif/file.rs"]
mod nif;
#[allow(dead_code, reason = "the tests of the reader use the rest")]
#[path = "../../../nvdata-testkit/src/particle.rs"]
mod particle;

static SOUND: LazyLock<[Vec<u8>; 2]> =
    LazyLock::new(|| [34, 33].map(|stream| particle::model(stream, 0).file.build()));

/// The objects that a system names.
fn objects(system: &System) -> Vec<usize> {
    let mut all = vec![system.object];
    if let Some(data) = &system.data
        && let DataKind::Meshes { model, .. } = &data.kind
    {
        all.extend(model);
    }
    for modifier in &system.modifiers {
        match &modifier.kind {
            ModifierKind::Emitter(emitter) => match &emitter.shape {
                EmitterShape::Box { object, .. }
                | EmitterShape::Cylinder { object, .. }
                | EmitterShape::Ball { object, .. }
                | EmitterShape::Nodes { object } => all.extend(object),
                EmitterShape::Meshes { meshes, .. } => all.extend(meshes),
            },
            ModifierKind::Bomb { object, .. }
            | ModifierKind::Drag { object, .. }
            | ModifierKind::Gravity { object, .. }
            | ModifierKind::InheritSpeed { object, .. }
            | ModifierKind::Recycle { object, .. }
            | ModifierKind::Field { object, .. } => all.extend(object),
            ModifierKind::MeshUpdate { models } | ModifierKind::SolidUpdate { models, .. } => {
                all.extend(models);
            }
            ModifierKind::Colliders { colliders } => {
                all.extend(colliders.iter().filter_map(|one| one.object));
            }
            _ => {}
        }
    }
    for controller in &system.controllers {
        if let Drives::Births {
            targets: Some(targets),
            ..
        } = &controller.drives
        {
            all.extend(targets.master);
        }
    }
    all
}

/// The other modifiers that a modifier names.
fn modifiers(kind: &ModifierKind) -> Vec<usize> {
    let spawner = |one: &Collider| one.spawner;
    match kind {
        ModifierKind::AgeAndDeath { spawner, .. } => spawner.iter().copied().collect(),
        ModifierKind::SolidUpdate { modifier, .. } => modifier.iter().copied().collect(),
        ModifierKind::Colliders { colliders } => colliders.iter().filter_map(spawner).collect(),
        _ => Vec::new(),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = rest.to_vec();
    if pick % 2 == 0 {
        bytes.clone_from(&SOUND[usize::from(pick >> 1 & 1)]);
        for change in rest.chunks_exact(6) {
            let at = usize::from(u16::from_le_bytes([change[0], change[1]]));
            if let Some(word) = bytes.get_mut(at..at + 4) {
                word.copy_from_slice(&change[2..]);
            }
        }
    }
    let Ok(mut particles) = Particles::read(&bytes) else {
        return;
    };
    let there = particles.objects.len();
    for (number, object) in particles.objects.iter().enumerate() {
        assert!(object.parent.is_none_or(|parent| parent < number));
        if let ObjectKind::Master { systems, .. } = &object.kind {
            let mut systems = systems.iter();
            assert!(systems.all(|one| particles.objects[*one].kind == ObjectKind::System));
        }
    }
    for system in &particles.systems {
        assert!(objects(system).iter().all(|one| *one < there));
        assert!(particles.objects[system.object].kind == ObjectKind::System);
        assert!(system.listed <= system.modifiers.len());
        for controller in &system.controllers {
            if let Drives::Births {
                targets: Some(targets),
                ..
            } = &controller.drives
            {
                let master = targets.master.map(|one| &particles.objects[one].kind);
                assert!(master.is_none_or(|kind| matches!(kind, ObjectKind::Master { .. })));
            }
        }
        for modifier in &system.modifiers {
            let named = modifiers(&modifier.kind);
            assert!(named.iter().all(|one| *one < system.modifiers.len()));
        }
    }
    particles.left_out.clear();
    // Strips give more triangles than one list holds, and only an older file has two colours of a material. A number
    // that is none is never like another, so there is none.
    if let Ok(file) = particles.to_file()
        && let Ok(mut again) = Particles::of(&file)
    {
        again.left_out.clear();
        assert!(again == particles);
    }
});
