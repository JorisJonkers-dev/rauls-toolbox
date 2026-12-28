// SPDX-License-Identifier: GPL-3.0-only

//! A backend that hashes what it is given in the place of drawing it.
//!
//! The hash is the same on every machine:
//!
//! - The meshes come in the order of their ids. No hash map is walked, and nothing depends on where
//!   something lies in memory.
//! - Numbers with a fraction count in whole steps, as [`StateHash::rounded`] does it for two machines
//!   in one session, because the last bit of a turn or of a product can differ between two
//!   processors. The steps are next to their names in [`nvengine_render::digest`]. A number that lies at the edge of a step
//!   can still come out differently, so a test keeps clear of the edges.
//! - A rotation counts as the two directions that it gives, ahead and up, because two sets of
//!   numbers give the same rotation.
//! - A mesh, and what a place consists of beside that, says itself what it is made of, in [`nvengine_render`].
//! - A shape counts once, by its points, and after that by its number. So it does not matter whether two figures share it.
//!
//! What changed is not part of the hash. The backend keeps the scene like one that uploads it, takes
//! in only what the frame lists as changed, and hashes what it has then. So a backend that was there
//! from the start and one that came later agree.

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use bevy::math::{Mat3, Quat, Vec3};
use nvbase_digest::Sha256;
use nvengine_render::digest::{ANGLE, DIRECTION, Digest, Digester, LIGHT, PLACE, WIDTH};
use nvengine_render::{
    AirState, CellId, FaceNumbers, FigureState, GroundPoint, GroundState, InstanceId,
    LandDirections, LandTexture, LayerState, LightState, MeshState, MilkyWayState, ModelChanges,
    MoonState, PartsOf, PlaceFrame, PlainPart, RenderBackend, RenderCaps, SceneFrame, Shape,
    SkinState, SkyState, StarState, StarlightState, SunState, Tracked,
};
use nvsim_core::{Precision, StateHash};

/// The step of the way between two ticks.
const FRACTION: f32 = 1.0 / 1024.0;

/// A backend that draws nothing and hashes every frame. [`DigestBackend::digests`] stays with the test when the engine takes the backend.
#[derive(Debug, Default)]
pub struct DigestBackend {
    scene: BTreeMap<InstanceId, [MeshState; 2]>,
    figures: BTreeMap<InstanceId, [FigureState; 2]>,
    ground: BTreeMap<CellId, [Arc<GroundState>; 2]>,
    place: PlaceFrame,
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
        take_in(&mut self.figures, &frame.figures);
        take_in(&mut self.ground, &frame.ground);
        self.place.take_in(&frame.place);
        assert_eq!(self.place, frame.place, "{NOT_LISTED}");
        let digest = self.digest(frame);
        self.digests.0.lock().unwrap().push(digest);
    }
}

const NOT_LISTED: &str = "the frame does not list all that changed";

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
    assert_eq!(*kept, there, "{NOT_LISTED}");
}

impl DigestBackend {
    fn digest(&self, frame: &SceneFrame) -> Sha256 {
        let camera = &frame.camera;
        let mut hash = StateHash::new(Precision::Rounded);
        hash.rounded(frame.fraction, FRACTION);
        stands(&mut hash, camera.place, camera.rotation);
        hash.rounded(camera.field_of_view, ANGLE);
        hash.len(self.scene.len());
        for (id, states) in &self.scene {
            hash.put(&id.0);
            for state in states {
                state.digest(0.0, &mut Pieces(&mut hash));
            }
        }
        // A scene without ground adds nothing, and nor does the plain sky or a scene without anybody.
        if !self.ground.is_empty() {
            hash.len(self.ground.len());
            for (id, [_, state]) in &self.ground {
                hash.put(&id.0);
                add_ground(&mut hash, state);
            }
        }
        if let Some(sky) = &frame.sky {
            add_sky(&mut hash, sky);
        }
        if !self.figures.is_empty() {
            hash.put("figures");
            hash.len(self.figures.len());
            let mut shapes = Vec::new();
            for (id, [_, state]) in &self.figures {
                hash.put(&id.0);
                add_figure(&mut hash, state, &mut shapes);
            }
        }
        self.place.digest(0.0, &mut Pieces(&mut hash));
        hash.finish()
    }
}

/// Puts the pieces of a place into the hash.
struct Pieces<'a>(&'a mut StateHash);

impl Digester for Pieces<'_> {
    fn number(&mut self, number: f32, step: f32) {
        assert!(step > 0.0, "a number has no step");
        self.0.rounded(number, step);
    }

    fn whole(&mut self, number: u64) {
        self.0.put(&number);
    }

    fn text(&mut self, text: &str) {
        self.0.put(text);
    }
}

/// Adds a figure. `shapes` has those that were added before it.
fn add_figure<'a>(hash: &mut StateHash, figure: &'a FigureState, shapes: &mut Vec<&'a Arc<Shape>>) {
    let FigureState {
        place,
        rotation,
        plain,
        skin,
    } = figure;
    stands(hash, *place, *rotation);
    hash.len(plain.len());
    for part in plain.iter() {
        let PlainPart {
            shape,
            place,
            rotation,
        } = part;
        stands(hash, *place, *rotation);
        let same = |known: &&Arc<Shape>| Arc::ptr_eq(known, shape) || *known == shape;
        let known = shapes.iter().position(same);
        hash.len(known.unwrap_or(shapes.len()));
        if known.is_none() {
            shapes.push(shape);
            add_shape(hash, shape);
        }
    }
    hash.put(&skin.is_some());
    if let Some(skin) = skin {
        let SkinState {
            skeleton,
            models,
            bones,
        } = skin;
        hash.put(&**skeleton);
        hash.len(models.len());
        for model in models.iter() {
            hash.put(&*model.path);
            // A model as its file says adds nothing more.
            if let Some(changes) = &model.changes {
                add_changes(hash, changes);
            }
        }
        hash.len(bones.len());
        for bone in bones.iter() {
            vector(hash, bone.translation.into(), PLACE);
            let turn = bone.matrix3;
            for axis in [turn.x_axis, turn.y_axis, turn.z_axis] {
                vector(hash, axis.into(), DIRECTION);
            }
        }
    }
}

fn add_changes(hash: &mut StateHash, changes: &ModelChanges) {
    fn parts(hash: &mut StateHash, parts: &PartsOf) {
        match parts {
            PartsOf::All => hash.put(&0_u8),
            PartsOf::Named(name) => {
                hash.put(&1_u8);
                hash.put(&**name);
            }
            PartsOf::Skin => hash.put(&2_u8),
        }
    }
    fn numbers(hash: &mut StateHash, numbers: &FaceNumbers) {
        let FaceNumbers {
            file,
            both_sides,
            one_side,
        } = numbers;
        hash.put(&**file);
        for numbers in [both_sides, one_side] {
            hash.len(numbers.len());
            for number in numbers {
                hash.put(&number.to_bits());
            }
        }
    }
    let ModelChanges {
        textures,
        without,
        tint,
        shape,
        shade,
        on_head,
    } = changes;
    hash.len(textures.len());
    for (of, path) in textures {
        parts(hash, of);
        hash.put(&**path);
    }
    for text in [without, on_head] {
        hash.put(text.as_deref().unwrap_or_default());
    }
    hash.put(&tint.is_some());
    for part in tint.unwrap_or_default() {
        hash.put(&part);
    }
    hash.put(&shape.is_some());
    if let Some(shape) = shape {
        numbers(hash, shape);
    }
    hash.put(&shade.is_some());
    if let Some((of, shade)) = shade {
        parts(hash, of);
        numbers(hash, shade);
    }
}

fn add_shape(hash: &mut StateHash, shape: &Shape) {
    let Shape {
        points,
        normals,
        triangles,
    } = shape;
    for (vectors, step) in [(points, PLACE), (normals, DIRECTION)] {
        hash.len(vectors.len());
        for one in vectors {
            vector(hash, *one, step);
        }
    }
    hash.len(triangles.len());
    for corner in triangles.as_flattened() {
        hash.put(corner);
    }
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
        add_texture(hash, quarter.base.as_ref());
        hash.len(quarter.layers.len());
        for LayerState { texture, opacity } in &quarter.layers {
            add_texture(hash, texture.as_ref());
            hash.put(&**opacity);
        }
    }
}

/// The directions count only where there are some, so a ground without them has the hash that it had before they were read.
fn add_texture(hash: &mut StateHash, texture: Option<&LandTexture>) {
    hash.put(texture.map_or("", |texture| &*texture.colours));
    if let Some(LandDirections { file, gloss }) =
        texture.and_then(|files| files.directions.as_ref())
    {
        hash.put(&**file);
        hash.put(gloss);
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
        clear,
        spread,
        is_of_weather,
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
    hash.rounded(*clear, LIGHT);
    hash.rounded(*spread, LIGHT);
    hash.put(is_of_weather);
}

/// Where something stands and how it is turned.
fn stands(hash: &mut StateHash, place: Vec3, rotation: Quat) {
    vector(hash, place, PLACE);
    vector(hash, rotation * Vec3::NEG_Z, DIRECTION);
    vector(hash, rotation * Vec3::Y, DIRECTION);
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
        clear: 0.75,
        spread: 0.25,
        is_of_weather: false,
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Affine3A;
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
            rotation: Quat::from_xyzw(0.0, 0.6, 0.0, 0.8),
            size: 1.5,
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

    /// A triangle on a stick and two bones. Every number is far from the edge of its step.
    fn figure() -> FigureState {
        let shape = Shape {
            points: vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            normals: vec![Vec3::Z; 3],
            triangles: vec![[0, 1, 2]],
        };
        let part = PlainPart {
            shape: Arc::new(shape),
            place: Vec3::Y,
            rotation: Quat::IDENTITY,
        };
        let bones = [Vec3::ZERO, Vec3::Y].map(Affine3A::from_translation);
        FigureState {
            place: Vec3::new(3.0, 0.5, -2.0),
            rotation: Quat::from_xyzw(0.0, 0.6, 0.0, 0.8),
            plain: [part].into(),
            skin: Some(SkinState {
                skeleton: "meshes\\made\\bones.nif".into(),
                models: ["meshes\\made\\body.nif".into()].into(),
                bones: bones.into(),
            }),
        }
    }

    fn with(figures: &[FigureState]) -> SceneFrame {
        let mut frame = scene();
        for (number, figure) in (9..).zip(figures) {
            let id = InstanceId(id(number));
            frame.figures.set(id, figure.clone(), figure.clone());
        }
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
        let expected = "ce829d750ddfcc97b23b73e0d660493d974216f35d4a92d210ebe9392389cc70";
        assert_eq!(of(&scene()).to_hex(), expected);
        assert_eq!(
            of(&SceneFrame::default()).to_hex(),
            "0cde48cb29d1cd860f6b295f6733833069d6f593b533059ecd90cd270ee62e3f"
        );
        // The plain sky adds nothing to it, and the real one is a part of the scene.
        let mut real = scene();
        real.sky = Some(Arc::new(made_up_sky()));
        assert_eq!(
            of(&real).to_hex(),
            "dbd89b146414d58b8a906bc0c5257f59fa673d0b51940565351357ecf3eec81e"
        );
    }

    #[test]
    fn every_part_of_a_figure_counts() {
        fn shape(figure: &mut FigureState) -> &mut Shape {
            Arc::make_mut(&mut Arc::make_mut(&mut figure.plain)[0].shape)
        }
        fn skin(figure: &mut FigureState) -> &mut SkinState {
            figure.skin.as_mut().unwrap()
        }
        fn body(figure: &mut FigureState) -> &mut ModelChanges {
            let models = &mut skin(figure).models;
            let mut body = models[0].clone();
            body.changes = Some(Arc::new(changed()));
            *models = [body].into();
            Arc::get_mut(Arc::get_mut(models).unwrap()[0].changes.as_mut().unwrap()).unwrap()
        }
        fn changed() -> ModelChanges {
            let numbers = Arc::new(FaceNumbers {
                file: "meshes\\made\\body.egt".into(),
                both_sides: vec![1.0],
                one_side: Vec::new(),
            });
            ModelChanges {
                shade: Some((PartsOf::Skin, numbers)),
                ..ModelChanges::default()
            }
        }
        let changes: [fn(&mut FigureState); 21] = [
            |_| {},
            |figure| figure.place.y = 0.75,
            |figure| figure.rotation = Quat::IDENTITY,
            |figure| Arc::make_mut(&mut figure.plain)[0].place.x = 0.5,
            |figure| {
                Arc::make_mut(&mut figure.plain)[0].rotation = Quat::from_xyzw(0.6, 0.0, 0.0, 0.8);
            },
            |figure| figure.plain = [].into(),
            |figure| shape(figure).points[1].x = 0.5,
            |figure| shape(figure).normals[1] = Vec3::Y,
            |figure| shape(figure).triangles[0] = [0, 2, 1],
            |figure| figure.skin = None,
            |figure| skin(figure).skeleton = "meshes\\made\\other.nif".into(),
            |figure| skin(figure).models = [].into(),
            |figure| drop(body(figure).shade.take()),
            |figure| body(figure).tint = Some([1, 2, 3]),
            |figure| body(figure).without = Some("hat".into()),
            |figure| body(figure).on_head = Some("hat".into()),
            |figure| body(figure).shape = Some(Arc::default()),
            |figure| body(figure).shade.as_mut().unwrap().0 = PartsOf::All,
            |figure| body(figure).textures = vec![(PartsOf::All, "a".into())],
            |figure| Arc::make_mut(&mut skin(figure).bones)[1].translation.y = 0.5,
            |figure| Arc::make_mut(&mut skin(figure).bones)[1].matrix3.x_axis.x = 0.5,
        ];
        let mut seen = vec![of(&scene())];
        for (number, change) in changes.into_iter().enumerate() {
            let mut other = figure();
            change(&mut other);
            let digest = of(&with(&[other]));
            assert!(!seen.contains(&digest), "change {number}");
            seen.push(digest);
        }
        // Whether two people share a shape makes no difference.
        let (one, other) = (figure(), figure());
        assert!(!Arc::ptr_eq(&one.plain[0].shape, &other.plain[0].shape));
        assert_eq!(
            of(&with(&[one.clone(), other])),
            of(&with(&[one.clone(), one]))
        );
    }

    #[test]
    fn every_part_of_the_sky_counts() {
        // One for each number, colour and picture in it. A star and a planet have the same parts.
        let changes: [fn(&mut SkyState); 38] = [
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
            |sky| sky.clear = 0.5,
            |sky| sky.spread = 0.5,
            |sky| sky.is_of_weather = true,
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
        /// Another state for the second mesh, after both ticks.
        fn set(frame: &mut SceneFrame, change: fn(&mut MeshState)) {
            let mut other = mesh(-8.0);
            change(&mut other);
            frame.meshes.set(InstanceId(id(1)), other.clone(), other);
        }
        let changes: [fn(&mut SceneFrame); 12] = [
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
            |frame| set(frame, |mesh| mesh.rotation = Quat::IDENTITY),
            // Its front points where it did, and only its top is elsewhere.
            |frame| {
                set(frame, |mesh| {
                    mesh.rotation *= Quat::from_xyzw(0.0, 0.0, 0.6, 0.8);
                });
            },
            |frame| set(frame, |mesh| mesh.size = 1.75),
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
        let turned = MeshState {
            rotation: -mesh(-8.0).rotation,
            size: next(1.5),
            ..mesh(next(-8.0))
        };
        near.meshes.set(InstanceId(id(1)), mesh(-8.0), turned);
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
