// SPDX-License-Identifier: GPL-3.0-only

//! From what the backend was given to the entities that Bevy draws.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, Startup, Update};
use bevy::asset::{AssetEvent, AssetId, Assets, Handle};
use bevy::camera::visibility::{NoCpuCulling, Visibility};
use bevy::camera::{Camera, Camera3d, ClearColorConfig, PerspectiveProjection, Projection};
use bevy::color::{Color, ColorToComponents, LinearRgba};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::message::MessageReader;
use bevy::ecs::query::{Has, With};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut};
use bevy::light::NotShadowCaster;
use bevy::math::Vec3;
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::MeshMaterial3d;
use bevy::render::RenderApp;
use bevy::render::batching::gpu_preprocessing::GpuPreprocessingSupport;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::Msaa;
use bevy::transform::components::{GlobalTransform, Transform};
use nvengine_assets::{AssetLoader, Model};
use nvengine_loop::Stage;
use nvengine_render::place::FogState;
use nvengine_render::{InstanceId, MeshState, StillToCome};
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer};
use nvengine_world::{Portion, Taking};
use wgpu::Backend;

use crate::backend::{Inbox, News, WgpuBackend};
use crate::surface::{FromOutside, SurfaceMaterial};
use crate::{light, surface};

/// What is seen where nothing is drawn, under a plain sky.
pub const BACKGROUND: Color = Color::srgb(0.42, 0.55, 0.68);
/// The nearest and the farthest that is drawn, in metres. Nothing asks for less yet.
pub const NEAR: f32 = 0.1;
pub const FAR: f32 = 10_000.0;
/// What a new part costs in the rest of its first frame, until it is drawn and throws its shadows. It is measured on a Ryzen 7
/// 5800X3D.
pub const LATER: Duration = Duration::from_micros(15);
/// What a new material costs in the rest of its first frame, in the same way.
const MATERIAL: Duration = Duration::from_micros(25);

/// The entities of the backend.
#[derive(Resource)]
// state: presentation
struct Drawn {
    inbox: Inbox,
    things: HashMap<InstanceId, Thing>,
    coming: Coming,
    going: Going,
    /// What the parts of each model are drawn with. Everything with one model shares it, so Bevy can
    /// draw many of them at once.
    models: HashMap<AssetId<Model>, DrawnModel>,
    /// The things that stand elsewhere since this frame.
    placed: Vec<Entity>,
    /// The graphics card finds out by itself what is in the picture, so the processor does not look at each part for that.
    card_looks: bool,
    /// The light that the place gives to a thing whose model asks for it.
    glows: HashMap<InstanceId, Vec3>,
}

/// The things that are new and have no entity yet.
#[derive(Default)]
struct Coming {
    states: HashMap<InstanceId, [MeshState; 2]>,
    /// The first that came is the next one. One that went meanwhile is still in here.
    order: VecDeque<InstanceId>,
}

impl Coming {
    fn next(&mut self) -> Option<(InstanceId, [MeshState; 2])> {
        loop {
            let id = self.order.pop_front()?;
            if let Some(states) = self.states.remove(&id) {
                return Some((id, states));
            }
        }
    }
}

/// So many things are taken away in one frame. Whoever loads a game leaves thousands behind, and to take all of them away at once
/// is a frame of its own.
const GO_IN_A_FRAME: usize = 500;

/// The things that are no longer in the world and still have an entity. The first that left is the next one.
#[derive(Default)]
struct Going {
    order: VecDeque<Entity>,
    /// So many of the first ones are hidden.
    hidden: usize,
}

impl Going {
    /// Those whose turn it is in this frame.
    fn next(&mut self) -> impl Iterator<Item = Entity> + '_ {
        let count = self.order.len().min(GO_IN_A_FRAME);
        self.hidden = self.hidden.saturating_sub(count);
        self.order.drain(..count)
    }

    /// Those that have to wait and are still seen. The next frame hides them no more.
    fn still_seen(&mut self) -> impl Iterator<Item = Entity> + '_ {
        let hidden = std::mem::replace(&mut self.hidden, self.order.len());
        self.order.range(hidden..).copied()
    }
}

/// What a model is drawn with.
#[derive(Default)]
struct DrawnModel {
    /// One for each part that is seen.
    parts: Vec<DrawnPart>,
    /// So many parts of the model were looked at. The rest comes in the next frames, and nothing has this model before.
    looked_at: usize,
}

impl DrawnModel {
    /// Makes what as many parts need as the portion of this frame allows, at least one, and says whether that was the last.
    fn goes_on(
        &mut self,
        model: &Model,
        materials: &mut Assets<SurfaceMaterial>,
        values: &ViewBuffer,
        portion: &Taking,
    ) -> bool {
        for part in model.parts.iter().skip(self.looked_at) {
            self.looked_at += 1;
            if !surface::is_seen(part) {
                continue;
            }
            let material = surface::of_part(part, values);
            self.parts.push(DrawnPart {
                mesh: part.mesh.clone(),
                is_mixed: surface::is_mixed(&material),
                material: materials.add(material),
                throws_a_shadow: surface::throws_a_shadow(part),
                from_outside: FromOutside::of(part),
            });
            portion.costs(MATERIAL);
            if portion.is_over() {
                break;
            }
        }
        self.looked_at >= model.parts.len()
    }
}

/// What a part of a model is drawn with.
struct DrawnPart {
    mesh: Handle<Mesh>,
    material: Handle<SurfaceMaterial>,
    throws_a_shadow: bool,
    /// It is mixed with what is behind it, so it is drawn after everything else, the farthest first.
    is_mixed: bool,
    from_outside: Option<FromOutside>,
}

struct Thing {
    entity: Entity,
    model: Arc<str>,
}

/// The thing to which a part belongs. The part goes with it.
///
/// It is not the parent of the part. Bevy looks through everything that has a parent or a `Transform` in each frame, several
/// times, to find what moved. A town has tens of thousands of parts and nearly none ever moves. So a part has its place in the
/// world and nothing else, and who moves the thing writes it.
#[derive(Component)]
#[relationship(relationship_target = Parts)]
// state: presentation
struct PartOf(Entity);

/// The parts of a thing.
#[derive(Component)]
#[relationship_target(relationship = PartOf, linked_spawn)]
// state: presentation
struct Parts(Vec<Entity>);

/// Where a thing stands in this frame.
#[derive(Component)]
// state: presentation
struct Stands(Transform);

/// The model of a thing. This keeps it loaded.
#[derive(Component)]
// state: presentation
struct Shows(Handle<Model>, InstanceId);

/// The parts of the thing are still to be made, because its model is on its way.
#[derive(Component)]
// state: presentation
struct Waits;

/// Where the thing stood after the last two ticks, and how it was turned and how large. Only a thing that moves or turns has
/// it.
#[derive(Component)]
// state: presentation
struct Moves([Transform; 2]);

/// Adds the systems that keep the entities up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    app.insert_resource(Drawn {
        inbox: backend.inbox(),
        things: HashMap::new(),
        coming: Coming::default(),
        going: Going::default(),
        models: HashMap::new(),
        placed: Vec::new(),
        card_looks: false,
        glows: HashMap::new(),
    })
    .init_resource::<Portion>()
    .init_resource::<StillToCome>()
    .add_systems(
        Update,
        (take, shine, dress, glide, look)
            .chain()
            .after(Stage::Present),
    );
}

/// Lets the graphics card find out what is in the picture, when it can. That is known when Bevy knows the card.
///
/// Not with Direct3D 12: the driver that Windows has for a machine without a graphics card then leaves things out of the picture,
/// other ones each time. Nobody has tried yet whether a real card does it right there, so the processor looks with that one too.
pub fn ask_the_card(app: &mut App) {
    let Some(drawing) = app.get_sub_app(RenderApp) else {
        return;
    };
    let support = drawing.world().get_resource::<GpuPreprocessingSupport>();
    let can = support.is_some_and(GpuPreprocessingSupport::is_culling_supported);
    let card = drawing.world().get_resource::<RenderAdapterInfo>();
    let is_direct3d = card.is_some_and(|card| card.backend == Backend::Dx12);
    if can && !is_direct3d {
        app.world_mut().resource_mut::<Drawn>().card_looks = true;
    }
}

/// Adds the camera.
pub fn add_view(app: &mut App) {
    app.add_systems(Startup, spawn_view);
}

fn spawn_view(mut commands: Commands<'_, '_>) {
    commands.spawn((
        SceneCamera,
        Camera3d::default(),
        light::boxes(),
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
}

/// Where a thing stands, how it is turned and how large it is. Its parts have the same place, so whether each is in the picture
/// is worked out with its turned and grown box.
fn stands(state: &MeshState) -> Transform {
    Transform {
        translation: state.place,
        rotation: state.rotation,
        scale: Vec3::splat(state.size),
    }
}

/// Moves and removes the things that a frame names, and touches no other. Of those that are new it makes as many as the portion
/// of this frame allows. What left is not seen any more, also when it is taken away later.
fn take(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    mut loader: AssetLoader<'_, Model>,
    portion: Res<'_, Portion>,
    things: Query<'_, '_, (Option<&Parts>, Has<Waits>)>,
    mut parts: Query<'_, '_, &mut Visibility, With<PartOf>>,
) {
    let (changes, off) = drawn
        .inbox
        .with(|news| (std::mem::take(&mut news.changes), news.off));
    if off {
        let Drawn { things, going, .. } = &mut *drawn;
        let there = things.drain().map(|(_, thing)| thing.entity);
        for entity in there.chain(std::mem::take(going).order) {
            commands.entity(entity).despawn();
        }
        drawn.coming = Coming::default();
        drawn.glows.clear();
        return;
    }
    let mut places = |drawn: &mut Drawn, id: InstanceId, states: [MeshState; 2]| {
        let known = drawn.things.remove(&id);
        let [previous, current] = states;
        let thing = match known {
            Some(thing) if thing.model == current.model => thing,
            other => {
                if let Some(thing) = other {
                    commands.entity(thing.entity).despawn();
                }
                let shows = Shows(loader.load(&current.model, ()), id);
                let entity = commands.spawn((shows, Waits)).id();
                let model = Arc::clone(&current.model);
                Thing { entity, model }
            }
        };
        let mut entity = commands.entity(thing.entity);
        let [previous, current] = [&previous, &current].map(stands);
        entity.insert(Stands(current));
        if previous == current {
            entity.remove::<Moves>();
        } else {
            entity.insert(Moves([previous, current]));
        }
        drawn.placed.push(thing.entity);
        drawn.things.insert(id, thing);
    };
    for (id, states) in changes {
        match states {
            Some(states) if drawn.things.contains_key(&id) => places(&mut drawn, id, states),
            Some(states) => {
                if drawn.coming.states.insert(id, states).is_none() {
                    drawn.coming.order.push_back(id);
                }
            }
            None => {
                drawn.coming.states.remove(&id);
                let gone = drawn.things.remove(&id);
                drawn.going.order.extend(gone.map(|thing| thing.entity));
            }
        }
    }
    let portion = portion.begins();
    while let Some((id, states)) = drawn.coming.next() {
        places(&mut drawn, id, states);
        if portion.is_over() {
            break;
        }
    }
    for entity in drawn.going.next() {
        commands.entity(entity).despawn();
    }
    for entity in drawn.going.still_seen() {
        let Ok((all, waits)) = things.get(entity) else {
            continue;
        };
        for part in all.map_or(&[][..], |Parts(all)| all) {
            if let Ok(mut visibility) = parts.get_mut(*part) {
                *visibility = Visibility::Hidden;
            }
        }
        if waits {
            // Or it would get its parts when its model comes.
            commands.entity(entity).remove::<Waits>();
        }
    }
}

/// Gives a thing its parts when its model is there, as many things as the portion of this frame allows. A thing gets all of its
/// parts at once.
#[expect(
    clippy::too_many_arguments,
    reason = "a system takes one parameter for each thing it reads or writes"
)]
fn dress(
    mut commands: Commands<'_, '_>,
    mut drawn: ResMut<'_, Drawn>,
    waiting: Query<'_, '_, (Entity, &Shows, &Stands), With<Waits>>,
    models: Res<'_, Assets<Model>>,
    mut materials: ResMut<'_, Assets<SurfaceMaterial>>,
    values: Res<'_, ViewBuffer>,
    mut events: MessageReader<'_, '_, AssetEvent<Model>>,
    portion: Res<'_, Portion>,
    mut still_to_come: ResMut<'_, StillToCome>,
) {
    for event in events.read() {
        if let AssetEvent::Removed { id } = event {
            drawn.models.remove(id);
        }
    }
    let Drawn {
        models: known,
        card_looks,
        coming,
        glows,
        ..
    } = &mut *drawn;
    let mut left = coming.states.len() + waiting.iter().len();
    let portion = portion.begins();
    for (entity, Shows(handle, id), Stands(place)) in &waiting {
        let Some(model) = models.get(handle) else {
            continue;
        };
        let known = known.entry(handle.id()).or_default();
        if !known.goes_on(model, &mut materials, &values, &portion) {
            break;
        }
        commands.entity(entity).remove::<Waits>();
        for part in &known.parts {
            let looks = (
                Mesh3d(part.mesh.clone()),
                MeshMaterial3d(part.material.clone()),
            );
            let place = GlobalTransform::from(*place);
            let mut drawn = commands.spawn((PartOf(entity), looks, place, Visibility::default()));
            // Bevy gives one to everything with a mesh.
            drawn.remove::<Transform>();
            if let Some(one) = part.from_outside {
                drawn.insert(one.in_light(glows.get(id).copied()));
            }
            if !part.throws_a_shadow {
                drawn.insert(NotShadowCaster);
            }
            // What is mixed is put in order anew for every frame, part for part, so only what is in the picture is.
            if *card_looks && !part.is_mixed {
                drawn.insert(NoCpuCulling);
            }
        }
        left -= 1;
        portion.costs(LATER * u32::try_from(known.parts.len()).unwrap_or(u32::MAX));
        if portion.is_over() {
            break;
        }
    }
    if still_to_come.things != left {
        still_to_come.things = left;
    }
}

/// Gives the parts of a thing the light that comes from its place now.
fn shine(
    mut drawn: ResMut<'_, Drawn>,
    things: Query<'_, '_, &Parts>,
    mut lit: Query<'_, '_, &mut FromOutside>,
) {
    let news = drawn.inbox.with(|news| std::mem::take(&mut news.glows));
    for (id, light) in news {
        match light {
            Some(light) => drawn.glows.insert(id, light),
            None => drawn.glows.remove(&id),
        };
        let thing = drawn.things.get(&id);
        let parts = thing.and_then(|thing| things.get(thing.entity).ok());
        for part in parts.into_iter().flat_map(|parts| &parts.0) {
            if let Ok(mut one) = lit.get_mut(*part) {
                *one = one.in_light(light);
            }
        }
    }
}

/// Puts what moves between its last two places, and what turns between its last two turns, the short way round. Then the parts
/// of everything that stands elsewhere than in the last frame go there.
fn glide(
    mut drawn: ResMut<'_, Drawn>,
    moving: Query<'_, '_, Entity, With<Moves>>,
    mut things: Query<'_, '_, (&mut Stands, Option<&Moves>, Option<&Parts>)>,
    mut parts: Query<'_, '_, &mut GlobalTransform, With<PartOf>>,
) {
    let fraction = drawn.inbox.with(|news| news.fraction);
    let mut placed = std::mem::take(&mut drawn.placed);
    // What moves goes on in every frame, whether or not a tick just moved it.
    placed.retain(|thing| !moving.contains(*thing));
    placed.extend(&moving);
    for thing in placed.drain(..) {
        let Ok((mut stands, moves, all)) = things.get_mut(thing) else {
            continue;
        };
        if let Some(Moves([previous, current])) = moves {
            stands.0 = Transform {
                translation: previous.translation.lerp(current.translation, fraction),
                rotation: previous.rotation.slerp(current.rotation, fraction),
                scale: previous.scale.lerp(current.scale, fraction),
            };
        }
        // One whose model is on its way has no parts yet.
        let Some(Parts(all)) = all else { continue };
        let place = GlobalTransform::from(stands.0);
        for part in all {
            if let Ok(mut now) = parts.get_mut(*part) {
                *now = place;
            }
        }
    }
    drawn.placed = placed;
}

/// Puts the camera where the frame is seen from. It sees as far as the place goes, and what is behind everything is its fog.
fn look(
    drawn: Res<'_, Drawn>,
    mut eyes: Query<'_, '_, (&mut Transform, &mut Projection, &mut Camera), With<SceneCamera>>,
) {
    let news = |news: &mut News| (news.camera.take(), news.view.fog, news.view.is_a_room);
    let (Some(camera), fog, in_a_room) = drawn.inbox.with(news) else {
        return;
    };
    let behind = match fog {
        Some(FogState { colour, .. }) => LinearRgba::from_vec3(colour).into(),
        None if in_a_room => Color::BLACK,
        None => BACKGROUND,
    };
    for (mut transform, mut projection, mut eye) in &mut eyes {
        *transform = Transform::from_translation(camera.place).with_rotation(camera.rotation);
        *projection = Projection::Perspective(PerspectiveProjection {
            fov: camera.field_of_view,
            near: NEAR,
            far: fog.and_then(|fog| fog.end).map_or(FAR, |end| end.min(FAR)),
            ..PerspectiveProjection::default()
        });
        eye.clear_color = ClearColorConfig::Custom(behind);
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::AssetApp;
    use bevy::ecs::change_detection::{DetectChanges, Tick};
    use bevy::ecs::system::SystemState;
    use bevy::ecs::world::Ref;
    use bevy::math::Quat;
    use nvdata_resolve::FormId;
    use nvengine_assets::{AssetPlugins, Loads};
    use nvengine_render::{RenderBackend, SceneFrame};

    use super::*;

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
                .init_asset::<SurfaceMaterial>()
                .insert_resource(ViewBuffer(Handle::default()));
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

        /// Everything that is drawn: where it stands, and how many parts it has. Every part stands where the thing does.
        fn things(&mut self) -> Vec<(f32, usize)> {
            let world = self.app.world_mut();
            let mut things = world.query::<(&Shows, &Stands, Option<&Parts>)>();
            let things = things.iter(world);
            let mut things: Vec<_> = things
                .map(|(_, Stands(place), parts)| {
                    let parts = parts.map_or(&[][..], |Parts(parts)| parts);
                    for part in parts {
                        let part = world.get::<GlobalTransform>(*part).unwrap();
                        assert_eq!(*part, GlobalTransform::from(*place));
                    }
                    (place.translation.x, parts.len())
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
            let mut places = world.query::<Ref<'_, GlobalTransform>>();
            let places = places.iter(world);
            let new = |place: &Ref<'_, GlobalTransform>| {
                place.last_changed().is_newer_than(self.began, now)
            };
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
    fn a_few_things_go_at_once_and_thousands_in_parts() {
        let all = |count| (0..count).map(|_| Entity::PLACEHOLDER);
        let mut going = Going::default();
        let mut frame = |new: usize| {
            going.order.extend(all(new));
            [going.next().count(), going.still_seen().count()]
        };
        assert_eq!(frame(3), [3, 0]);
        assert_eq!(
            frame(2 * GO_IN_A_FRAME + 1),
            [GO_IN_A_FRAME, GO_IN_A_FRAME + 1]
        );
        // Only those that left now are still seen.
        assert_eq!(frame(5), [GO_IN_A_FRAME, 5]);
        assert_eq!([frame(0), frame(0)], [[6, 0], [0, 0]]);
    }

    #[test]
    fn nobody_sees_what_left_though_thousands_go_in_parts() {
        let count = 2 * u32::try_from(GO_IN_A_FRAME).unwrap() + 1;
        let seen = |drawing: &mut Drawing| {
            let world = drawing.app.world_mut();
            let mut parts = world.query_filtered::<&Visibility, With<PartOf>>();
            parts
                .iter(world)
                .filter(|one| **one != Visibility::Hidden)
                .count()
        };
        // They leave before their model comes, or after that.
        for is_loaded in [false, true] {
            let mut drawing = Drawing::new();
            drawing.frame(0.0, |_| {});
            let empty = drawing.entities();
            drawing.frame(0.0, |frame| {
                for one in 1..=count {
                    frame.meshes.set(id(one), at(1.0), at(1.0));
                }
            });
            if is_loaded {
                drawing.load();
                assert_eq!(seen(&mut drawing), count as usize);
            }
            drawing.frame(0.0, |frame| {
                for one in 1..=count {
                    frame.meshes.remove(id(one));
                }
            });
            assert!(drawing.entities() > empty, "they went at once");
            assert_eq!(seen(&mut drawing), 0);
            for _ in 0..3 {
                drawing.frame(0.0, |_| {});
                assert_eq!(seen(&mut drawing), 0);
            }
            assert_eq!(drawing.entities(), empty);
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
        let materials = drawing.app.world().resource::<Assets<SurfaceMaterial>>();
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
            let mut things = world.query_filtered::<&Stands, With<Shows>>();
            things.single(world).unwrap().0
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
        let materials = drawing.app.world().resource::<Assets<SurfaceMaterial>>();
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
    fn many_things_come_in_over_many_frames_and_what_moves_or_goes_does_so_at_once() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |frame| frame.meshes.set(id(1), at(1.0), at(1.0)));
        drawing.load();
        // The limit is so small that every step takes one thing in a frame.
        drawing
            .app
            .insert_resource(Portion::of(Some(Duration::ZERO)));
        let left = |drawing: &Drawing| drawing.app.world().resource::<StillToCome>().things;
        // Those of the first frame come before those of the second one, whatever their numbers are.
        drawing.frame(0.0, |frame| {
            (20..24).for_each(|local| frame.meshes.set(id(local), at(5.0), at(5.0)));
        });
        assert_eq!(drawing.things(), [(1.0, 1), (5.0, 1)]);
        assert_eq!(left(&drawing), 3);
        drawing.frame(0.0, |frame| {
            (10..14).for_each(|local| frame.meshes.set(id(local), at(9.0), at(9.0)));
            frame.meshes.remove(id(21));
            frame.meshes.set(id(22), at(7.0), at(7.0));
            frame.meshes.set(id(1), at(2.0), at(2.0));
        });
        assert_eq!(drawing.things(), [(2.0, 1), (5.0, 1), (7.0, 1)]);
        assert_eq!(left(&drawing), 5);
        drawing.frame(0.0, |_| {});
        assert_eq!(drawing.things().last(), Some(&(7.0, 1)));
        drawing.frame(0.0, |frame| frame.meshes.remove(id(1)));
        assert_eq!(drawing.things(), [(5.0, 1), (5.0, 1), (7.0, 1), (9.0, 1)]);
        for left_now in [2, 1, 0, 0] {
            drawing.frame(0.0, |_| {});
            assert_eq!(left(&drawing), left_now);
        }
        assert_eq!(drawing.things().len(), 7);
        assert!(drawing.things().iter().all(|(_, parts)| *parts == 1));
    }

    #[test]
    fn a_model_of_many_parts_takes_many_frames_and_is_seen_as_a_whole() {
        let mut drawing = Drawing::new();
        drawing.frame(0.0, |frame| frame.meshes.set(id(1), at(1.0), at(1.0)));
        drawing.load();
        let world = drawing.app.world_mut();
        let known = world.resource::<Assets<Model>>().iter().next().unwrap().1;
        let mut model = Model::default();
        model.parts = vec![known.parts[0].clone(); 3];
        let mut loader = SystemState::<AssetLoader<'_, Model>>::new(world);
        let made = "meshes\\made\\of-three.nif";
        let _model = loader.get_mut(world).unwrap().put(made, (), model);
        let state = MeshState {
            model: made.into(),
            ..at(2.0)
        };
        // The limit is so small that a frame makes what one part needs.
        world.insert_resource(Portion::of(Some(Duration::ZERO)));
        drawing.frame(0.0, |frame| frame.meshes.set(id(2), state.clone(), state));
        for parts in [0, 0, 3, 3] {
            assert_eq!(drawing.things(), [(1.0, 1), (2.0, parts)]);
            drawing.frame(0.0, |_| {});
        }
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
