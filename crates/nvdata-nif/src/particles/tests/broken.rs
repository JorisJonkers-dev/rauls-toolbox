// SPDX-License-Identifier: GPL-3.0-only
//! Particles that are damaged, go in a circle, or claim more than there is.

use super::*;
use crate::model::ModelError;

/// The blocks that only a system of particles has.
fn of_particles(file: &NifBuilder) -> Vec<u32> {
    let kinds = file.kinds().into_iter();
    let kinds = kinds.filter(|kind| kind.contains("PSys") || kind.starts_with("BS"));
    let kinds = kinds.filter(|kind| !kind.starts_with("BSShader"));
    let mut all: Vec<_> = kinds.flat_map(|kind| file.of_kind(&kind)).collect();
    all.sort_unstable();
    all
}

/// The block of the first modifier or controller of a type.
fn first(file: &NifBuilder, kind: &str) -> u32 {
    file.of_kind(kind)[0]
}

/// Puts a word at a place of a block that is counted from its end.
fn put(file: &mut NifBuilder, block: u32, from_end: usize, word: u32) {
    let bytes = file.block(block);
    let at = bytes.len() - from_end;
    bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
}

#[test]
fn a_block_that_is_cut_short_is_named_and_costs_only_its_own_fields() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    for stream in [34, 33] {
        let made = particle::model(stream, 0).file;
        let whole = read(&made);
        for block in of_particles(&made) {
            for length in [0, 1, 7, 40] {
                let mut made = made.clone();
                let bytes = made.block(block);
                if length >= bytes.len() {
                    continue;
                }
                bytes.truncate(bytes.len() - 1 - length);
                let read = read(&made);
                let told = left_out(&read);
                assert!(told.contains(&(block, Why::Damaged)), "{block} {length}");
                // A list of systems that is lost takes them with it.
                if !made.of_kind("BSMasterParticleSystem").contains(&block) {
                    let lost = whole.systems.len() - read.systems.len();
                    assert!(lost <= 1, "{block} {length}");
                }
            }
        }
    }
}

#[test]
fn a_block_with_more_than_its_fields_is_named_and_is_there() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let made = particle::model(34, 0).file;
    let whole = read(&made);
    for block in of_particles(&made) {
        let mut made = made.clone();
        made.block(block).push(0);
        let read = read(&made);
        assert_eq!(left_out(&read), [(block, Why::Damaged)]);
        assert_eq!(read.systems, whole.systems, "{block}");
        assert_eq!(read.objects, whole.objects, "{block}");
    }
}

#[test]
fn a_number_that_is_none_is_named_and_never_given() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let made = particle::model(34, 0).file;
    let mut tried = 0;
    for block in of_particles(&made) {
        let own = made.clone().block(block).clone();
        for at in 0..own.len().saturating_sub(3) {
            let word = [own[at], own[at + 1], own[at + 2], own[at + 3]];
            let number = f32::from_le_bytes(word);
            // The testkit gives a half to every number of a field.
            let is_half = (number.fract() - 0.5).abs() < 1e-3;
            if !(0.5..2000.0).contains(&number) || !is_half {
                continue;
            }
            for wrong in [f32::NAN, f32::INFINITY] {
                let mut made = made.clone();
                made.block(block)[at..at + 4].copy_from_slice(&wrong.to_le_bytes());
                let read = read(&made);
                assert!(
                    left_out(&read).contains(&(block, Why::Damaged)),
                    "{block} {at}"
                );
                let read = format!("{read:?}");
                assert!(!read.contains("NaN") && !read.contains("inf"));
                tried += 1;
            }
        }
    }
    assert!(tried > 200, "{tried}");
}

#[test]
fn a_number_without_a_meaning_is_kept_and_named() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    for (kind, from_end) in [
        ("NiPSysMeshEmitter", 20),
        ("NiPSysMeshEmitter", 16),
        ("NiPSysBombModifier", 8),
        ("NiPSysBombModifier", 4),
        ("NiPSysGravityModifier", 13),
    ] {
        let mut made = particle::model(34, 0).file;
        let block = first(&made, kind);
        put(&mut made, block, from_end, 77);
        let read = read(&made);
        assert_eq!(left_out(&read), [(block, Why::Damaged)]);
        assert!(format!("{read:?}").contains(": 77"));
    }
}

#[test]
fn a_count_without_its_bytes_takes_nothing() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let made = particle::model(34, 0).file;
    // Where a count is, from the end of its block, with what stands behind it.
    for (kind, from_end) in [
        ("NiParticleSystem", 4 + 4 * particle_modifiers()),
        ("NiPSysMeshUpdateModifier", 8),
        ("BSPSysHavokUpdateModifier", 12),
        ("NiPSysMeshEmitter", 28),
        ("BSPSysScaleModifier", 16),
        ("NiMeshPSysData", 16),
        ("BSMasterParticleSystem", 16),
        ("NiColorData", 8 + 2 * 20),
    ] {
        for count in [u32::MAX, 0x7fff_ffff, 0x1000_0000, 1000] {
            let mut made = made.clone();
            let block = first(&made, kind);
            put(&mut made, block, from_end, count);
            let read = read(&made);
            assert!(
                left_out(&read).contains(&(block, Why::Damaged)),
                "{kind} {count}"
            );
        }
    }
}

fn particle_modifiers() -> usize {
    particle::model(34, 0).modifiers.len()
}

#[test]
fn more_particles_than_there_are_bytes_for_are_named() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    // Only an older file has something for each particle.
    let made = particle::model(33, 0).file;
    for (at, data) in ["NiPSysData", "NiMeshPSysData", "BSStripPSysData"]
        .iter()
        .enumerate()
    {
        let mut made = made.clone();
        let block = first(&made, data);
        made.block(block)[4..6].fill(0xff);
        let read = read(&made);
        assert_eq!(left_out(&read), [(block, Why::Damaged)]);
        let data = read.systems[at].data.as_ref().unwrap();
        assert_eq!(data.most, u16::MAX);
        assert_eq!(data.frames, [[0.0; 4]; 0]);
    }
    // A newer one has nothing but the number, so there is nothing to miss.
    let mut made = particle::model(34, 0).file;
    let block = first(&made, "NiPSysData");
    made.block(block)[4..6].fill(0xff);
    let read = read(&made);
    assert_eq!(read.left_out, []);
    assert_eq!(read.systems[0].data.as_ref().unwrap().most, u16::MAX);
}

#[test]
fn a_ring_of_modifiers_ends() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut made = particle::model(34, 0).file;
    // A modifier that only names itself.
    let solid = first(&made, "BSPSysHavokUpdateModifier");
    put(&mut made, solid, 4, solid);
    let itself = read(&made);
    assert_eq!(itself.left_out, []);
    let modifiers = &itself.systems[0].modifiers;
    let at = |kind| modifiers.iter().position(|one| one.kind.block() == kind);
    let own = at("BSPSysHavokUpdateModifier");
    assert!(modifiers.iter().any(
        |one| matches!(&one.kind, ModifierKind::SolidUpdate { modifier, .. } if *modifier == own)
    ));

    // Two that are in no list and name each other.
    let mut made = particle::model(34, 0).file;
    let bytes = made.block(solid).clone();
    let second = made.add("BSPSysHavokUpdateModifier", Bytes(bytes.clone()));
    let third = made.add("BSPSysHavokUpdateModifier", Bytes(bytes));
    put(&mut made, solid, 4, second);
    put(&mut made, second, 4, third);
    put(&mut made, third, 4, second);
    let read = read(&made);
    assert_eq!(read.left_out, []);
    let smoke = &read.systems[0];
    assert_eq!(smoke.modifiers.len(), smoke.listed + 2);
    let named = |at: usize| match &smoke.modifiers[at].kind {
        ModifierKind::SolidUpdate { modifier, .. } => modifier.unwrap(),
        other => panic!("{other:?}"),
    };
    assert_eq!(named(own.unwrap()), smoke.listed);
    assert_eq!(named(smoke.listed), smoke.listed + 1);
    assert_eq!(named(smoke.listed + 1), smoke.listed);
}

#[test]
fn a_ring_of_colliders_or_of_controllers_is_named_and_ends() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut made = particle::model(34, 0).file;
    let plane = first(&made, "NiPSysPlanarCollider");
    let ball = first(&made, "NiPSysSphericalCollider");
    // Behind the link to the next one are the one to an object and the radius.
    put(&mut made, ball, 12, plane);
    let read_back = read(&made);
    assert_eq!(left_out(&read_back), [(ball, Why::Damaged)]);
    let mut kinds = read_back.systems[0].modifiers.iter().map(|one| &one.kind);
    assert!(
        kinds.any(
            |kind| matches!(kind, ModifierKind::Colliders { colliders } if colliders.len() == 2)
        )
    );

    let mut made = particle::model(34, 0).file;
    let last = NUMBER_CONTROLLERS[17].0;
    let last = first(&made, last);
    let start = first(&made, "NiPSysResetOnLoopCtlr");
    made.block(last)[..4].copy_from_slice(&start.to_le_bytes());
    let read = read(&made);
    assert_eq!(left_out(&read), [(last, Why::Damaged)]);
    assert_eq!(read.systems[0].controllers.len(), 23);
}

#[test]
fn a_link_to_the_wrong_thing_is_named_and_not_given() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let nobody = 60_000;
    let made = particle::model(34, 0).file;
    let system = first(&made, "NiParticleSystem");
    let place = made.of_kind("NiNode")[1];
    for (kind, from_end, wrong) in [
        // A system is a thing of the model, but a list of keys is not.
        (
            "BSPSysArrayEmitter",
            4,
            &[nobody, first(&made, "NiColorData")][..],
        ),
        ("NiPSysAgeDeathModifier", 4, &[nobody, system, place]),
        ("BSPSysHavokUpdateModifier", 4, &[nobody, system]),
        ("NiPSysMeshUpdateModifier", 4, &[nobody]),
        ("NiPSysMeshEmitter", 24, &[nobody]),
        ("BSPSysMultiTargetEmitterCtlr", 4, &[nobody, place]),
        ("BSMasterParticleSystem", 4, &[nobody, place]),
    ] {
        for wrong in wrong {
            let mut made = made.clone();
            let block = first(&made, kind);
            put(&mut made, block, from_end, *wrong);
            let read = read(&made);
            assert!(
                left_out(&read).contains(&(block, Why::Damaged)),
                "{kind} {wrong}"
            );
        }
    }
}

#[test]
fn a_type_that_is_not_known_is_named_and_the_rest_stays() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut made = particle::model(34, 0).file;
    let modifier = made.add("NiPSysPartSpawnModifier", Bytes::default());
    let controller = made.add("NiPSysMadeUpCtlr", Bytes(vec![0xff; 40]));
    let system = first(&made, "NiMeshParticleSystem");
    let whole = read(&made);
    put(&mut made, system, 4, modifier);
    // The controller of an object is behind its name and an empty list.
    made.block(system)[8..12].copy_from_slice(&controller.to_le_bytes());
    let bytes = made.block(controller);
    bytes[4..26].fill(0);
    let read = read(&made);
    assert_eq!(
        left_out(&read),
        [(controller, Why::Movement), (modifier, Why::Unknown)]
    );
    assert_eq!(read.systems[1].modifiers, []);
    assert_eq!(read.systems[0], whole.systems[0]);
}

#[test]
fn a_modifier_that_is_listed_twice_is_there_once() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut made = particle::model(34, 0).file;
    let system = first(&made, "NiParticleSystem");
    let bytes = made.block(system);
    let from = bytes.len() - 4;
    let last: [u8; 4] = bytes[from..].try_into().unwrap();
    bytes[from - 4..from].copy_from_slice(&last);
    let read = read(&made);
    assert_eq!(left_out(&read), [(system, Why::Damaged)]);
    assert_eq!(read.systems[0].listed, particle_modifiers() - 1);
}

#[test]
fn a_model_that_is_in_the_tree_twice_is_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut made = particle::model(34, 0).file;
    let top = made.of_kind("NiNode")[0];
    let place = made.of_kind("NiNode")[1];
    // Behind the last child is the number of effects.
    put(&mut made, top, 8, place);
    let error = Particles::read(&made.build()).unwrap_err();
    assert!(
        matches!(error, ModelError::Block { block, .. } if block == usize::try_from(place).unwrap())
    );
    // The same in the model of a particle costs only that model.
    let mut made = particle::model(34, 0).file;
    let splinter = made.of_kind("NiNode")[2];
    put(&mut made, splinter, 8, splinter);
    let read = read(&made);
    assert_eq!(left_out(&read), [(splinter, Why::Damaged)]);
    assert_eq!(read.systems.len(), 3);
}

#[test]
fn many_systems_that_share_one_large_block_are_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut file = NifBuilder::default();
    let mut scales = Bytes::default();
    let large = 1 << 18;
    scales.link(None).word(3000).link(None).byte(1).word(large);
    scales.0.resize(scales.0.len() + (large as usize) * 4, 0);
    let mut children = Vec::new();
    let node = |children: &[u32]| {
        let mut node = Bytes::default();
        node.link(None).links(&[]).link(None).word(0x0e);
        node.numbers(&[
            0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0,
        ]);
        node.links(&[]).link(None).links(children);
        node
    };
    file.add("NiNode", Bytes::default());
    let shared = file.add("BSPSysScaleModifier", scales);
    let mut system = node(&[]);
    // It has no list of children, and no data, no skin and no material.
    system.0.truncate(system.0.len() - 4);
    system.link(None).link(None).word(0).link(None).byte(0);
    system.byte(1).links(&[shared]);
    for _ in 0..80 {
        children.push(file.add("NiParticleSystem", system.clone()));
    }
    let mut top = node(&children);
    top.links(&[]);
    *file.block(0) = top.0;
    let error = Particles::read(&file.build()).unwrap_err();
    assert!(matches!(error, ModelError::Block { block, .. } if block == shared as usize));
    // A few of them are no trouble.
    let mut top = node(&children[..8]);
    top.links(&[]);
    *file.block(0) = top.0;
    let read = read(&file);
    assert_eq!((read.systems.len(), read.left_out.len()), (8, 0));
}

#[test]
fn a_file_with_changed_words_is_read_and_written_back_the_same_or_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let sound = particle::model(34, 0).file.build();
    let mut rng = nvdata_testkit::rng::Rng::new(590);
    let places = u32::try_from(sound.len() - 4).unwrap();
    let mut read = 0;
    for _ in 0..4000 {
        let mut bytes = sound.clone();
        for _ in 0..=rng.below(3) {
            let at = usize::try_from(rng.below(places)).unwrap();
            let word = match rng.below(4) {
                0 => u32::MAX,
                1 => 0x7fc0_0000,
                2 => 0x7f7f_ffff,
                // The number of a block, of a text, or of something in a short list.
                _ => rng.below(140),
            };
            bytes[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
        let Ok(particles) = Particles::read(&bytes) else {
            continue;
        };
        let file = particles.to_file().unwrap();
        let again = Particles::of(&file).unwrap();
        // A number that is none is never like another.
        assert_eq!(again.objects, particles.objects);
        assert_eq!(again.systems, particles.systems);
        read += 1;
    }
    assert!(read > 1000, "{read}");
}
