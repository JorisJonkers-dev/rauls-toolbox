// SPDX-License-Identifier: GPL-3.0-only

//! A backend that hashes what it is given in the place of drawing it. It is part of the tests of
//! this crate only, so no program can link it.
//!
//! The hash is the same on every machine:
//!
//! - The meshes come in the order of their ids. No hash map is walked, and nothing depends on where
//!   something lies in memory.
//! - Numbers with a fraction count in whole steps, as [`StateHash::rounded`] does it for two machines
//!   in one session, because the last bit of a turn or of a product can differ between two
//!   processors. The steps are next to their names below. A number that lies at the edge of a step
//!   can still come out differently, so a test keeps clear of the edges.
//! - A rotation counts as the two directions that it gives, ahead and up, because two sets of
//!   numbers give the same rotation.
//!
//! What changed is not part of the hash. The backend keeps the scene like one that uploads it, takes
//! in only what the frame lists as changed, and hashes what it has then. So a backend that was there
//! from the start and one that came later agree.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use bevy::math::Vec3;
use nvbase_digest::Sha256;
use nvsim_core::{Precision, StateHash};

use crate::frame::{CameraState, InstanceId, MeshState, SceneFrame};
use crate::{RenderBackend, RenderCaps};

/// The step of a place in metres, about a millimetre. Up to 4096 metres from the middle the last bit
/// of a number is worth a quarter of it at most.
const PLACE: f32 = 1.0 / 1024.0;
/// The step of the way between two ticks.
const FRACTION: f32 = 1.0 / 1024.0;
/// The step of a direction, whose length is 1.
const DIRECTION: f32 = 1.0 / 4096.0;
/// The step of an angle in radians.
const ANGLE: f32 = 1.0 / 4096.0;

/// The backend. [`DigestBackend::digests`] stays with the test when the engine takes the backend.
#[derive(Debug, Default)]
pub struct DigestBackend {
    scene: BTreeMap<InstanceId, [MeshState; 2]>,
    digests: Digests,
}

/// One hash for every frame that the backend got, the oldest first.
#[derive(Debug, Clone, Default)]
pub struct Digests(Arc<Mutex<Vec<Sha256>>>);

impl Digests {
    pub fn all(&self) -> Vec<Sha256> {
        self.0.lock().unwrap().clone()
    }

    pub fn last(&self) -> Sha256 {
        *self.all().last().expect("the backend got a frame")
    }
}

impl DigestBackend {
    pub fn digests(&self) -> Digests {
        self.digests.clone()
    }
}

impl RenderBackend for DigestBackend {
    fn capabilities(&self) -> RenderCaps {
        RenderCaps::default()
    }

    /// Panics when the frame leaves out something that changed: a backend that draws would show the
    /// old state from then on.
    fn submit(&mut self, frame: &SceneFrame) {
        let meshes = &frame.meshes;
        let states = |id| Some([meshes.previous(id)?.clone(), meshes.current(id)?.clone()]);
        for id in meshes.changed() {
            match states(id) {
                Some(new) => self.scene.insert(id, new),
                None => self.scene.remove(&id),
            };
        }
        let there: BTreeMap<_, _> = meshes.keys().map(|id| (id, states(id).unwrap())).collect();
        assert_eq!(
            self.scene, there,
            "the frame does not list all that changed"
        );
        let digest = digest(frame.fraction, &frame.camera, &self.scene);
        self.digests.0.lock().unwrap().push(digest);
    }
}

fn digest(
    fraction: f32,
    camera: &CameraState,
    meshes: &BTreeMap<InstanceId, [MeshState; 2]>,
) -> Sha256 {
    let mut hash = StateHash::new(Precision::Rounded);
    hash.rounded(fraction, FRACTION);
    vector(&mut hash, camera.place, PLACE);
    vector(&mut hash, camera.rotation * Vec3::NEG_Z, DIRECTION);
    vector(&mut hash, camera.rotation * Vec3::Y, DIRECTION);
    hash.rounded(camera.field_of_view, ANGLE);
    hash.len(meshes.len());
    for (id, states) in meshes {
        hash.put(&id.0);
        for state in states {
            hash.put(&*state.model);
            vector(&mut hash, state.place, PLACE);
        }
    }
    hash.finish()
}

fn vector(hash: &mut StateHash, vector: Vec3, step: f32) {
    for number in vector.to_array() {
        hash.rounded(number, step);
    }
}

mod tests {
    use bevy::math::Quat;
    use nvdata_resolve::FormId;

    use super::*;

    fn id(local: u32) -> FormId {
        FormId::from_parts(0, local).unwrap()
    }

    fn mesh(x: f32) -> MeshState {
        MeshState {
            model: "meshes\\made\\up.nif".into(),
            place: Vec3::new(x, 2.0, -3.25),
        }
    }

    fn scene() -> SceneFrame {
        let mut frame = SceneFrame {
            fraction: 0.25,
            camera: CameraState {
                place: Vec3::new(0.0, 1.7, 4.0),
                rotation: Quat::from_xyzw(0.0, 0.6, 0.0, 0.8),
                field_of_view: 1.2,
            },
            ..SceneFrame::default()
        };
        frame.meshes.set(InstanceId(id(2)), mesh(1.0), mesh(1.5));
        frame.meshes.set(InstanceId(id(1)), mesh(-8.0), mesh(-8.0));
        frame
    }

    fn of(frame: &SceneFrame) -> Sha256 {
        let mut backend = DigestBackend::default();
        backend.submit(frame);
        backend.digests().last()
    }

    /// The same number on every system. When what is hashed changes, so does the number: look at the
    /// change, and then write the new one down.
    #[test]
    fn a_scene_has_the_same_digest_on_every_machine() {
        let expected = "8d217737326b5e3abc9949f427ee35d92a44a1d014c1cb21253d424bc4f22ef8";
        assert_eq!(of(&scene()).to_hex(), expected);
    }

    #[test]
    fn every_part_of_the_scene_counts() {
        let changes: [fn(&mut SceneFrame); 9] = [
            |frame| frame.fraction = 0.5,
            |frame| frame.camera.place.y = 1.8,
            |frame| frame.camera.rotation = Quat::IDENTITY,
            // Only the direction that is up is another one.
            |frame| {
                frame.camera.rotation *= Quat::from_xyzw(0.0, 0.0, 0.6, 0.8);
            },
            |frame| frame.camera.field_of_view = 1.3,
            |frame| frame.meshes.remove(InstanceId(id(1))),
            |frame| frame.meshes.set(InstanceId(id(3)), mesh(0.0), mesh(0.0)),
            |frame| frame.meshes.set(InstanceId(id(2)), mesh(1.25), mesh(1.5)),
            |frame| {
                let other = MeshState {
                    model: "meshes\\made\\other.nif".into(),
                    ..mesh(-8.0)
                };
                frame.meshes.set(InstanceId(id(1)), other.clone(), other);
            },
        ];
        let mut seen = vec![of(&scene())];
        for change in changes {
            let mut frame = scene();
            change(&mut frame);
            let digest = of(&frame);
            assert!(!seen.contains(&digest), "{frame:?}");
            seen.push(digest);
        }
    }

    #[test]
    fn a_difference_in_the_last_bit_and_the_other_sign_of_a_rotation_do_not_count() {
        let next = |number: f32| f32::from_bits(number.to_bits() + 1);
        let mut near = scene();
        near.fraction = next(near.fraction);
        near.camera.place.y = next(near.camera.place.y);
        near.camera.field_of_view = next(near.camera.field_of_view);
        near.camera.rotation = -near.camera.rotation;
        near.camera.rotation.y = next(near.camera.rotation.y);
        near.meshes
            .set(InstanceId(id(1)), mesh(-8.0), mesh(next(-8.0)));
        assert_ne!(near, scene());
        assert_eq!(of(&near), of(&scene()));
    }

    #[test]
    #[should_panic(expected = "the frame does not list all that changed")]
    fn a_change_that_the_frame_does_not_list_is_found() {
        let mut frame = scene();
        let mut backend = DigestBackend::default();
        backend.submit(&frame);
        frame.meshes.set(InstanceId(id(2)), mesh(1.5), mesh(1.5));
        frame.meshes.begin();
        backend.submit(&frame);
    }
}
