// SPDX-License-Identifier: GPL-3.0-only

//! A backend that hashes what it is given in the place of drawing it.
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
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use bevy::math::{Mat3, Vec3};
use nvbase_digest::Sha256;
use nvengine_render::{
    AirState, CellId, GroundPoint, GroundState, InstanceId, LayerState, LightState, MeshState,
    MilkyWayState, MoonState, RenderBackend, RenderCaps, SceneFrame, SkyState, StarState,
    StarlightState, SunState, Tracked,
};
use nvsim_core::{Precision, StateHash};

/// The step of a place in metres, about a millimetre. Up to 4096 metres from the middle the last bit
/// of a number is worth a quarter of it at most.
const PLACE: f32 = 1.0 / 1024.0;
/// The step of the way between two ticks.
const FRACTION: f32 = 1.0 / 1024.0;
/// The step of a direction, whose length is 1.
const DIRECTION: f32 = 1.0 / 4096.0;
/// The step of an angle in radians.
const ANGLE: f32 = 1.0 / 4096.0;
/// The step of half the width of the sun and of the moon, in radians. They are about 1/215.
const WIDTH: f32 = 1.0 / 262_144.0;
/// The step of a colour, of which 1 is the white of the screen, of a magnitude, and of what else says how
/// bright something is.
const LIGHT: f32 = 1.0 / 4096.0;

/// A backend that draws nothing and hashes every frame. [`DigestBackend::digests`] stays with the test when the engine takes the backend.
#[derive(Debug, Default)]
pub struct DigestBackend {
    scene: BTreeMap<InstanceId, [MeshState; 2]>,
    ground: BTreeMap<CellId, [Arc<GroundState>; 2]>,
    digests: Digests,
}

/// One hash for every frame that the backend got, the oldest first.
#[derive(Debug, Clone, Default)]
pub struct Digests(Arc<Mutex<Vec<Sha256>>>);

impl Digests {
    /// Every hash so far.
    ///
    /// # Panics
    ///
    /// Panics when the backend panicked before.
    #[must_use]
    pub fn all(&self) -> Vec<Sha256> {
        self.0.lock().unwrap().clone()
    }

    /// The hash of the last frame.
    ///
    /// # Panics
    ///
    /// Panics when there was no frame yet.
    #[must_use]
    pub fn last(&self) -> Sha256 {
        *self.all().last().expect("the backend got a frame")
    }
}

impl DigestBackend {
    /// The hashes of the frames that it got and will get.
    #[must_use]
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
        take_in(&mut self.scene, &frame.meshes);
        take_in(&mut self.ground, &frame.ground);
        let digest = digest(frame, &self.scene, &self.ground);
        self.digests.0.lock().unwrap().push(digest);
    }
}

/// Takes in what the frame lists as changed.
fn take_in<K: Ord + Copy + Debug, V: Clone + PartialEq + Debug>(
    kept: &mut BTreeMap<K, [V; 2]>,
    tracked: &Tracked<K, V>,
) {
    let states = |id| Some([tracked.previous(id)?.clone(), tracked.current(id)?.clone()]);
    for id in tracked.changed() {
        match states(id) {
            Some(new) => kept.insert(id, new),
            None => kept.remove(&id),
        };
    }
    let there: BTreeMap<_, _> = tracked.keys().map(|id| (id, states(id).unwrap())).collect();
    assert_eq!(*kept, there, "the frame does not list all that changed");
}

fn digest(
    frame: &SceneFrame,
    meshes: &BTreeMap<InstanceId, [MeshState; 2]>,
    ground: &BTreeMap<CellId, [Arc<GroundState>; 2]>,
) -> Sha256 {
    let camera = &frame.camera;
    let mut hash = StateHash::new(Precision::Rounded);
    hash.rounded(frame.fraction, FRACTION);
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
    // A scene without ground adds nothing, and nor does the plain sky.
    if !ground.is_empty() {
        hash.len(ground.len());
        for (id, [_, state]) in ground {
            hash.put(&id.0);
            add_ground(&mut hash, state);
        }
    }
    if let Some(sky) = &frame.sky {
        add_sky(&mut hash, sky);
    }
    hash.finish()
}

fn add_ground(hash: &mut StateHash, ground: &GroundState) {
    let GroundState { points, quarters } = ground;
    hash.len(points.len());
    for point in points {
        let GroundPoint {
            place,
            normal,
            colour,
        } = *point;
        vector(hash, place, PLACE);
        vector(hash, normal, DIRECTION);
        for part in colour {
            hash.put(&part);
        }
    }
    for quarter in quarters {
        hash.put(quarter.base.as_deref().unwrap_or(""));
        hash.len(quarter.layers.len());
        for LayerState { texture, opacity } in &quarter.layers {
            hash.put(texture.as_deref().unwrap_or(""));
            hash.put(&**opacity);
        }
    }
}

fn add_sky(hash: &mut StateHash, sky: &SkyState) {
    // Without `..`, so that nobody adds something to the sky and forgets it here.
    let SkyState {
        air,
        sun,
        moon,
        stars,
        from_stars,
        planets,
        starlight,
        milky_way,
        light,
    } = sky;
    let AirState {
        overhead,
        horizon,
        glow,
        above_glow,
        glow_strength,
        halo,
    } = *air;
    for colour in [overhead, horizon, glow, above_glow, halo, sun.colour] {
        vector(hash, colour, LIGHT);
    }
    hash.rounded(glow_strength, LIGHT);
    vector(hash, sun.direction, DIRECTION);
    hash.rounded(sun.radius, WIDTH);
    let MoonState {
        direction,
        radius,
        to_sun,
        from_map,
        lit,
        dark,
        glow,
        map,
    } = *moon;
    vector(hash, direction, DIRECTION);
    hash.rounded(radius, WIDTH);
    vector(hash, to_sun, DIRECTION);
    turned(hash, &from_map);
    vector(hash, lit, LIGHT);
    vector(hash, dark, LIGHT);
    vector(hash, glow, LIGHT);
    hash.put(map);
    turned(hash, from_stars);
    hash.len(stars.len());
    for star in stars.iter().chain(planets) {
        let StarState {
            direction,
            magnitude,
            colour,
        } = *star;
        vector(hash, direction, DIRECTION);
        hash.rounded(magnitude, LIGHT);
        vector(hash, colour, LIGHT);
    }
    let StarlightState {
        faintest,
        contrast,
        strength,
        growth,
    } = *starlight;
    for number in [faintest, contrast, strength, growth] {
        hash.rounded(number, LIGHT);
    }
    let MilkyWayState {
        from_map,
        light: band,
        map,
    } = *milky_way;
    turned(hash, &from_map);
    vector(hash, band, LIGHT);
    hash.put(map);
    let LightState {
        from,
        direct,
        around,
    } = *light;
    vector(hash, from, DIRECTION);
    vector(hash, direct, LIGHT);
    vector(hash, around, LIGHT);
}

fn turned(hash: &mut StateHash, turn: &Mat3) {
    for direction in [turn.x_axis, turn.y_axis, turn.z_axis] {
        vector(hash, direction, DIRECTION);
    }
}

fn vector(hash: &mut StateHash, vector: Vec3, step: f32) {
    for number in vector.to_array() {
        hash.rounded(number, step);
    }
}

/// A made-up sky. Every number is far from the edge of its step.
#[must_use]
pub fn made_up_sky() -> SkyState {
    let star = |x: f32, magnitude| StarState {
        direction: Vec3::new(x, 0.8, 0.0),
        magnitude,
        colour: Vec3::new(1.0, 0.75, 0.5),
    };
    SkyState {
        air: AirState {
            overhead: Vec3::new(0.125, 0.25, 0.5),
            horizon: Vec3::splat(0.5),
            glow: Vec3::new(1.0, 0.5, 0.25),
            above_glow: Vec3::new(0.75, 0.75, 0.5),
            glow_strength: 0.75,
            halo: Vec3::splat(0.25),
        },
        sun: SunState {
            direction: Vec3::new(0.6, 0.8, 0.0),
            radius: 0.0047,
            colour: Vec3::splat(20.0),
        },
        moon: MoonState {
            direction: Vec3::new(0.0, 0.8, 0.6),
            radius: 0.0045,
            to_sun: Vec3::X,
            from_map: Mat3::IDENTITY,
            lit: Vec3::ONE,
            dark: Vec3::splat(0.125),
            glow: Vec3::splat(0.0625),
            map: b"a map",
        },
        stars: [star(0.6, 1.5), star(-0.6, 4.25)].into(),
        from_stars: Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X),
        planets: [0.5, 0.25, 0.0, -0.25, -0.5].map(|x| star(x, -2.0)),
        starlight: StarlightState {
            faintest: 6.5,
            contrast: 0.5,
            strength: 0.125,
            growth: 0.25,
        },
        milky_way: MilkyWayState {
            from_map: Mat3::from_cols(Vec3::Z, Vec3::X, Vec3::Y),
            light: Vec3::splat(0.25),
            map: b"a band",
        },
        light: LightState {
            from: Vec3::new(0.6, 0.8, 0.0),
            direct: Vec3::splat(2000.0),
            around: Vec3::splat(300.0),
        },
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Quat;
    use nvdata_resolve::FormId;
    use nvengine_render::CameraState;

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
        // The plain sky adds nothing to it, and the real one is a part of the scene.
        let mut real = scene();
        real.sky = Some(Arc::new(made_up_sky()));
        assert_eq!(
            of(&real).to_hex(),
            "aa02a85e818905a119b361e0efd92622b8d213bdb309b1eaae9b09eef3049eba"
        );
    }

    #[test]
    fn every_part_of_the_sky_counts() {
        // One for each number, colour and picture in it. A star and a planet have the same parts.
        let changes: [fn(&mut SkyState); 35] = [
            |sky| sky.air.overhead.z = 0.625,
            |sky| sky.air.horizon.z = 0.625,
            |sky| sky.air.glow.z = 0.625,
            |sky| sky.air.above_glow.z = 0.625,
            |sky| sky.air.glow_strength = 0.375,
            |sky| sky.air.halo.z = 0.625,
            |sky| sky.sun.direction = Vec3::Y,
            |sky| sky.sun.radius = 0.03125,
            |sky| sky.sun.colour.y = 0.625,
            |sky| sky.moon.direction = Vec3::Y,
            |sky| sky.moon.radius = 0.03125,
            |sky| sky.moon.to_sun = Vec3::Y,
            |sky| sky.moon.from_map = Mat3::from_cols(Vec3::Y, Vec3::Z, Vec3::X),
            |sky| sky.moon.lit.y = 0.625,
            |sky| sky.moon.dark.y = 0.625,
            |sky| sky.moon.glow.y = 0.625,
            |sky| sky.moon.map = b"another",
            |sky| sky.stars = [sky.stars[0]].into(),
            |sky| Arc::make_mut(&mut sky.stars)[1].direction = Vec3::Y,
            |sky| Arc::make_mut(&mut sky.stars)[1].magnitude = 5.0,
            |sky| Arc::make_mut(&mut sky.stars)[1].colour.y = 0.625,
            |sky| sky.from_stars = Mat3::IDENTITY,
            |sky| sky.planets[4].direction = Vec3::Y,
            |sky| sky.planets[4].magnitude = -1.0,
            |sky| sky.planets[4].colour.y = 0.625,
            |sky| sky.starlight.faintest = 6.0,
            |sky| sky.starlight.contrast = 0.625,
            |sky| sky.starlight.strength = 0.625,
            |sky| sky.starlight.growth = 0.625,
            |sky| sky.milky_way.from_map = Mat3::IDENTITY,
            |sky| sky.milky_way.light.x = 0.625,
            |sky| sky.milky_way.map = b"no band",
            |sky| sky.light.from = Vec3::Y,
            |sky| sky.light.direct.z = 1000.0,
            |sky| sky.light.around.z = 200.0,
        ];
        let real = |sky| SceneFrame {
            sky: Some(Arc::new(sky)),
            ..scene()
        };
        let mut seen = vec![of(&scene()), of(&real(made_up_sky()))];
        for (number, change) in changes.into_iter().enumerate() {
            let mut other = made_up_sky();
            change(&mut other);
            let digest = of(&real(other));
            assert!(!seen.contains(&digest), "change {number}");
            seen.push(digest);
        }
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
