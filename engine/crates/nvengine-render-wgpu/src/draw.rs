// SPDX-License-Identifier: GPL-3.0-only

//! From what the backend was given to the entities that Bevy draws.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

use bevy::app::{App, Startup, Update};
use bevy::asset::{AssetEvent, AssetId, Assets, Handle};
use bevy::camera::visibility::Visibility;
use bevy::camera::{Camera, Camera3d, ClearColorConfig, PerspectiveProjection, Projection};
use bevy::color::Color;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::message::MessageReader;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::light::{
    CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLight, GlobalAmbientLight,
};
use bevy::material::AlphaMode;
use bevy::math::{EulerRot, Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::render_resource::Face;
use bevy::render::view::Msaa;
use bevy::transform::components::Transform;
use nvengine_assets::{AlphaUse, AssetLoader, Model, Part};
use nvengine_loop::Stage;
use nvengine_render::{InstanceId, MeshState};

use crate::backend::{Inbox, WgpuBackend};

/// The sun in lux and the light of the sky in candela per square metre. They are a choice of this
/// engine and say nothing about the game. Together they show a white surface that faces the sun as
/// nearly white.
const SUN: f32 = 2000.0;
const SKY: f32 = 300.0;
/// What is seen where nothing is drawn.
const BACKGROUND: Color = Color::srgb(0.42, 0.55, 0.68);
/// The nearest and the farthest that is drawn, in metres. Nothing asks for less yet.
const NEAR: f32 = 0.1;
const FAR: f32 = 10_000.0;

/// The entities of the backend.
#[derive(Resource)]
// state: presentation
struct Drawn {
    inbox: Inbox,
    things: HashMap<InstanceId, Thing>,
    /// What the parts of each model are drawn with. Everything with one model shares it, so Bevy can
    /// draw many of them at once.
    models: HashMap<AssetId<Model>, Vec<DrawnPart>>,
}

type DrawnPart = (Handle<Mesh>, Handle<StandardMaterial>);

struct Thing {
    entity: Entity,
    model: Arc<str>,
}

/// The model of a thing. This keeps it loaded.
#[derive(Component)]
// state: presentation
struct Shows(Handle<Model>);

/// The parts of the thing are still to be made, because its model is on its way.
#[derive(Component)]
// state: presentation
struct Waits;

/// Where the thing stood after the last two ticks, and how it was turned and how large. Only a thing that moves or turns has
/// it.
#[derive(Component)]
// state: presentation
struct Moves([Transform; 2]);

/// The camera.
#[derive(Component)]
// state: presentation
pub struct Eye;

/// Adds the systems that keep the entities up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    app.insert_resource(Drawn {
        inbox: backend.inbox(),
        things: HashMap::new(),
        models: HashMap::new(),
    })
    .add_systems(
        Update,
        (take, dress, glide, look).chain().after(Stage::Present),
    );
}

/// Adds the camera and the lights.
pub fn add_view(app: &mut App) {
    app.insert_resource(plain_around())
        .add_systems(Startup, spawn_view);
}

fn spawn_view(mut commands: Commands<'_, '_>) {
    commands.spawn((
        Eye,
        Camera3d::default(),
        Camera {
            clear_color: ClearColorConfig::Custom(BACKGROUND),
            ..Camera::default()
        },
        // The colours go to the picture as they are.
        Tonemapping::None,
        DebandDither::Disabled,
        // To smooth edges is an addition, so it starts off.
        Msaa::Off,
    ));
    commands.spawn((plain_sun(), shadows()));
}

/// The sun of the plain sky, which is not seen itself. It shines over the shoulder of a camera that looks
/// north.
pub fn plain_sun() -> (DirectionalLight, Transform) {
    let down = Quat::from_euler(EulerRot::YXZ, -FRAC_PI_4 / 2.0, -FRAC_PI_4, 0.0);
    let light = DirectionalLight {
        illuminance: SUN,
        shadow_maps_enabled: false,
        ..DirectionalLight::default()
    };
    (light, Transform::from_rotation(down))
}

/// How the shadows of the one light are drawn, when it has any: with so much detail close to the camera, and
/// with less up to the farthest that has one.
fn shadows() -> CascadeShadowConfig {
    let shadows = CascadeShadowConfigBuilder {
        num_cascades: 3,
        minimum_distance: NEAR,
        first_cascade_far_bound: 15.0,
        maximum_distance: 150.0,
        overlap_proportion: 0.2,
    };
    shadows.build()
}

/// The light that the plain sky gives from all sides.
pub fn plain_around() -> GlobalAmbientLight {
    GlobalAmbientLight {
        brightness: SKY,
        ..GlobalAmbientLight::default()
    }
}

/// Where a thing stands, how it is turned and how large it is. Its parts hang from it, so Bevy works out with the turned and
/// grown box of each whether it is in the picture.
fn stands(state: &MeshState) -> Transform {
    Transform {
        translation: state.place,
        rotation: state.rotation,
        scale: Vec3::splat(state.size),
    }
}

/// Makes, moves and removes the things that a frame names, and touches no other.
fn take(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    mut loader: AssetLoader<'_, Model>,
) {
    let (changes, off) = drawn
        .inbox
        .with(|news| (std::mem::take(&mut news.changes), news.off));
    if off {
        for (_, thing) in drawn.things.drain() {
            commands.entity(thing.entity).despawn();
        }
        return;
    }
    for (id, states) in changes {
        let known = drawn.things.remove(&id);
        let Some([previous, current]) = states else {
            if let Some(thing) = known {
                commands.entity(thing.entity).despawn();
            }
            continue;
        };
        let thing = match known {
            Some(thing) if thing.model == current.model => thing,
            other => {
                if let Some(thing) = other {
                    commands.entity(thing.entity).despawn();
                }
                let shows = Shows(loader.load(&current.model, ()));
                let entity = commands.spawn((shows, Waits, Visibility::default())).id();
                let model = Arc::clone(&current.model);
                Thing { entity, model }
            }
        };
        let mut entity = commands.entity(thing.entity);
        let [previous, current] = [&previous, &current].map(stands);
        entity.insert(current);
        if previous == current {
            entity.remove::<Moves>();
        } else {
            entity.insert(Moves([previous, current]));
        }
        drawn.things.insert(id, thing);
    }
}

/// Gives a thing its parts when its model is there.
fn dress(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    waiting: Query<'_, '_, (Entity, &Shows), With<Waits>>,
    models: Res<'_, Assets<Model>>,
    mut materials: ResMut<'_, Assets<StandardMaterial>>,
    mut events: MessageReader<'_, '_, AssetEvent<Model>>,
) {
    for event in events.read() {
        if let AssetEvent::Removed { id } = event {
            drawn.models.remove(id);
        }
    }
    for (entity, Shows(handle)) in &waiting {
        let Some(model) = models.get(handle) else {
            continue;
        };
        let parts = drawn.models.entry(handle.id()).or_insert_with(|| {
            let part = |part: &Part| (part.mesh.clone(), materials.add(material(part)));
            model.parts.iter().map(part).collect()
        });
        commands
            .entity(entity)
            .remove::<Waits>()
            .with_children(|thing| {
                for (mesh, material) in parts {
                    thing.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
                }
            });
    }
}

/// The plain material. It has no gloss, because what a file says about gloss is not read.
pub fn material(part: &Part) -> StandardMaterial {
    let look = part.look;
    StandardMaterial {
        base_color_texture: part.colour.clone(),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        unlit: look.unlit,
        double_sided: look.double_sided,
        cull_mode: (!look.double_sided).then_some(Face::Back),
        alpha_mode: match look.alpha {
            AlphaUse::Opaque => AlphaMode::Opaque,
            AlphaUse::Cut(below) => AlphaMode::Mask(below),
            AlphaUse::Blend => AlphaMode::Blend,
        },
        ..StandardMaterial::default()
    }
}

/// Puts what moves between its last two places, and what turns between its last two turns, the short way round.
fn glide(drawn: Res<'_, Drawn>, mut moving: Query<'_, '_, (&Moves, &mut Transform)>) {
    let fraction = drawn.inbox.with(|news| news.fraction);
    for (Moves([previous, current]), mut transform) in &mut moving {
        *transform = Transform {
            translation: previous.translation.lerp(current.translation, fraction),
            rotation: previous.rotation.slerp(current.rotation, fraction),
            scale: previous.scale.lerp(current.scale, fraction),
        };
    }
}

/// Puts the camera where the frame is seen from.
fn look(
    drawn: Res<'_, Drawn>,
    mut eyes: Query<'_, '_, (&mut Transform, &mut Projection), With<Eye>>,
) {
    let Some(camera) = drawn.inbox.with(|news| news.camera.take()) else {
        return;
    };
    for (mut transform, mut projection) in &mut eyes {
        *transform = Transform::from_translation(camera.place).with_rotation(camera.rotation);
        *projection = Projection::Perspective(PerspectiveProjection {
            fov: camera.field_of_view,
            near: NEAR,
            far: FAR,
            ..PerspectiveProjection::default()
        });
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::AssetApp;
    use bevy::ecs::change_detection::{DetectChanges, Tick};
    use bevy::ecs::hierarchy::Children;
    use bevy::ecs::world::Ref;
    use nvdata_resolve::FormId;
    use nvengine_assets::{AssetPlugins, Loads};
    use nvengine_render::{RenderBackend, SceneFrame};

    use super::*;

    #[test]
    fn shadows_go_as_far_as_the_readme_says() {
        let far = shadows().bounds.into_iter().map(f32::round);
        assert_eq!(far.collect::<Vec<_>>(), [15.0, 47.0, 150.0]);
    }

    /// The systems without a graphics card: what they make is read from the entities.
    struct Drawing {
        app: App,
        backend: WgpuBackend,
        frame: SceneFrame,
        /// When the last frame began.
        began: Tick,
    }

    impl Drawing {
        fn new() -> Self {
            let mut app = App::new();
            let backend = WgpuBackend::default();
            app.add_plugins(AssetPlugins)
                .init_asset::<StandardMaterial>();
            add(&mut app, &backend);
            let frame = SceneFrame::default();
            Self {
                app,
                backend,
                frame,
                began: Tick::new(0),
            }
        }

        /// One frame, in which `change` happens.
        fn frame(&mut self, fraction: f32, change: impl FnOnce(&mut SceneFrame)) {
            self.frame.meshes.begin();
            self.frame.fraction = fraction;
            change(&mut self.frame);
            self.backend.submit(&self.frame);
            self.began = self.app.world_mut().increment_change_tick();
            self.app.update();
        }

        /// Everything that is drawn: where it stands, and how many parts it has.
        fn things(&mut self) -> Vec<(f32, usize)> {
            let world = self.app.world_mut();
            let mut things = world.query::<(&Shows, &Transform, Option<&Children>)>();
            let things = things.iter(world);
            let mut things: Vec<_> = things
                .map(|(_, place, parts)| {
                    (place.translation.x, parts.map_or(0, |parts| parts.len()))
                })
                .collect();
            things.sort_by(|one, other| one.0.total_cmp(&other.0));
            things
        }

        /// Frames in which nothing happens, until every model is there. No file is, so each is the
        /// placeholder, which has one part.
        fn load(&mut self) {
            self.frame(0.0, |_| {});
            while self.app.world().resource::<Loads<Model>>().pending() > 0 {
                self.frame(0.0, |_| {});
            }
            self.frame(0.0, |_| {});
        }

        fn entities(&self) -> u32 {
            self.app.world().entities().count_spawned()
        }

        /// How many places were written in the last frame.
        fn written(&mut self) -> usize {
            let world = self.app.world_mut();
            let now = world.change_tick();
            let mut places = world.query::<Ref<'_, Transform>>();
            let places = places.iter(world);
            let new =
                |place: &Ref<'_, Transform>| place.last_changed().is_newer_than(self.began, now);
            places.filter(new).count()
        }
    }

    fn id(local: u32) -> InstanceId {
        InstanceId(FormId::from_parts(0, local).unwrap())
    }

    fn at(x: f32) -> MeshState {
        MeshState {
            model: "meshes\\made\\up.nif".into(),
            place: Vec3::X * x,
            rotation: Quat::IDENTITY,
            size: 1.0,
        }
    }

    #[test]
    fn a_thing_gets_its_parts_when_its_model_is_there() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |frame| {
            frame.meshes.set(id(1), at(1.0), at(1.0));
            frame.meshes.set(id(2), at(2.0), at(2.0));
        });
        let places: Vec<f32> = drawing.things().iter().map(|thing| thing.0).collect();
        assert_eq!(places, [1.0, 2.0]);
        drawing.load();
        assert_eq!(drawing.things(), [(1.0, 1), (2.0, 1)]);
        // Both are drawn with the same mesh and the same material.
        let materials = drawing.app.world().resource::<Assets<StandardMaterial>>();
        assert_eq!(materials.len(), 1);
    }

    #[test]
    fn what_moves_is_between_its_two_places_and_what_rests_is_left_alone() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |frame| {
            frame.meshes.set(id(1), at(1.0), at(1.0));
            frame.meshes.set(id(2), at(9.0), at(9.0));
        });
        drawing.load();
        let entities = drawing.entities();
        drawing.frame(0.25, |frame| frame.meshes.set(id(1), at(1.0), at(3.0)));
        assert_eq!(drawing.things(), [(1.5, 1), (9.0, 1)]);
        assert_eq!(drawing.written(), 1);
        // Without a tick only the way between the two goes on.
        drawing.frame(0.5, |_| {});
        assert_eq!(drawing.things(), [(2.0, 1), (9.0, 1)]);
        assert_eq!(drawing.written(), 1);
        drawing.frame(0.0, |frame| frame.meshes.set(id(1), at(3.0), at(3.0)));
        assert_eq!(drawing.things(), [(3.0, 1), (9.0, 1)]);
        drawing.frame(0.5, |_| {});
        assert_eq!(drawing.written(), 0);
        assert_eq!(drawing.entities(), entities);
    }

    #[test]
    fn what_turns_is_between_its_two_turns_and_keeps_its_size() {
        let mut drawing = Drawing::new();
        let turned = |degrees: f32| MeshState {
            rotation: Quat::from_rotation_y(degrees.to_radians()),
            size: 2.5,
            ..at(1.0)
        };
        let shown = |drawing: &mut Drawing| {
            let world = drawing.app.world_mut();
            let mut things = world.query_filtered::<&Transform, With<Shows>>();
            *things.single(world).unwrap()
        };
        let is = |shown: Transform, degrees: f32| {
            let MeshState { rotation, .. } = turned(degrees);
            assert!(shown.rotation.angle_between(rotation) < 1e-3, "{shown:?}");
            assert_eq!(
                (shown.translation, shown.scale),
                (Vec3::X, Vec3::splat(2.5))
            );
        };
        drawing.frame(0.5, |frame| {
            frame.meshes.set(id(1), turned(170.0), turned(170.0));
        });
        is(shown(&mut drawing), 170.0);
        // The short way round, over the half turn.
        drawing.frame(0.5, |frame| {
            frame.meshes.set(id(1), turned(170.0), turned(-170.0));
        });
        is(shown(&mut drawing), 180.0);
        drawing.frame(0.25, |_| {});
        is(shown(&mut drawing), 175.0);
        drawing.load();
        drawing.frame(0.5, |frame| {
            frame.meshes.set(id(1), turned(-170.0), turned(-170.0));
        });
        is(shown(&mut drawing), -170.0);
        drawing.frame(0.5, |_| {});
        assert_eq!(drawing.written(), 0);
    }

    #[test]
    fn what_is_gone_leaves_nothing_behind() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |_| {});
        let empty = drawing.entities();
        drawing.frame(0.0, |frame| {
            frame.meshes.set(id(1), at(1.0), at(1.0));
            frame.meshes.set(id(2), at(2.0), at(2.0));
        });
        drawing.load();
        drawing.frame(0.0, |frame| frame.meshes.remove(id(1)));
        assert_eq!(drawing.things(), [(2.0, 1)]);
        drawing.frame(0.0, |frame| frame.meshes.remove(id(2)));
        assert_eq!(drawing.entities(), empty);
        // Nobody holds the model any more, so what was made for it goes too.
        for _ in 0..3 {
            drawing.frame(0.0, |_| {});
        }
        let drawn = drawing.app.world().resource::<Drawn>();
        assert!(drawn.models.is_empty() && drawn.things.is_empty());
        let materials = drawing.app.world().resource::<Assets<StandardMaterial>>();
        assert_eq!(materials.len(), 0);
    }

    #[test]
    fn an_id_that_comes_back_with_another_model_is_another_thing() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |frame| frame.meshes.set(id(1), at(1.0), at(1.0)));
        drawing.load();
        let model = MeshState {
            model: "meshes\\made\\other.nif".into(),
            ..at(1.0)
        };
        drawing.frame(0.0, |frame| frame.meshes.set(id(1), model.clone(), model));
        assert_eq!(drawing.things(), [(1.0, 0)]);
        drawing.load();
        assert_eq!(drawing.things(), [(1.0, 1)]);
    }

    #[test]
    fn a_backend_that_is_switched_off_leaves_nothing_behind() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |frame| frame.meshes.set(id(1), at(1.0), at(1.0)));
        drawing.load();
        let Drawing {
            mut app, backend, ..
        } = drawing;
        drop(backend);
        app.update();
        let mut things = app.world_mut().query::<&Shows>();
        assert_eq!(things.iter(app.world()).count(), 0);
        assert!(app.world().resource::<Drawn>().things.is_empty());
    }
}
