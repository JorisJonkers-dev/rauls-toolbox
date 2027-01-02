// SPDX-License-Identifier: GPL-3.0-only

//! From what the backend was given to the entities that Bevy draws.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::collections::{HashMap, VecDeque};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::Duration;

use bevy::app::{App, PostUpdate, Startup, Update};
use bevy::asset::{AssetEvent, AssetEventSystems, AssetId, Assets, Handle};
use bevy::camera::primitives::{Aabb, CUBE_MAP_FACES, CubeMapFace, Frustum, Sphere};
use bevy::camera::visibility::{
    NoAutoAabb, NoCpuCulling, NoFrustumCulling, Visibility, VisibilitySystems,
};
use bevy::camera::{Camera, Camera3d, ClearColorConfig, PerspectiveProjection, Projection};
use bevy::color::{Color, ColorToComponents, LinearRgba};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::message::MessageReader;
use bevy::ecs::query::{Has, With, Without};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut, SystemParam};
use bevy::light::{
    Cascades, DirectionalLight, NotShadowCaster, PointLight, SimulationLightSystems, SpotLight,
    spot_light_clip_from_view, spot_light_world_from_view,
};
use bevy::math::{Affine3A, Mat4, Quat, Vec3, Vec3A, proj};
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{Mesh, Mesh3d, VertexAttributeValues};
use bevy::pbr::MeshMaterial3d;
use bevy::render::RenderApp;
use bevy::render::batching::gpu_preprocessing::GpuPreprocessingSupport;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::Msaa;
use bevy::shape::ViewFrustum;
use bevy::transform::TransformSystems;
use bevy::transform::components::{GlobalTransform, Transform};
use nvengine_assets::material::Turns;
use nvengine_assets::{AssetLoader, Model, Part};
use nvengine_loop::Stage;
use nvengine_render::place::FogState;
use nvengine_render::{InstanceId, MeshState, StillToCome};
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer};
use nvengine_world::{Portion, Taking};
use wgpu::Backend;

use crate::backend::{Inbox, News, WgpuBackend};
use crate::surface::{FromOutside, MovesTexture, SurfaceMaterial};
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
    /// Where the eye of the player is in this frame, from the camera of the frame. Nothing before the first frame.
    eye: Option<Vec3>,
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
                moves: MovesTexture::of(part),
                faces: Faces::of(part),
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
    /// Its texture moves with the time of the game.
    moves: Option<MovesTexture>,
    /// It turns with the camera.
    faces: Option<Faces>,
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

/// A part that turns with the camera. [`face_the_eye`] keeps it turned towards the eye while a view
/// sees it, and what did not change is not written anew. On a card that culls by itself the
/// processor cannot know what is out of the picture, so those parts are turned all the same.
#[derive(Component, Debug, Clone)]
// state: presentation
struct Faces {
    /// About what it turns.
    turns: Turns,
    /// The place of what turns in the space of the model, before it turns.
    place: Affine3A,
}

impl Faces {
    /// The component for a part, when its file turns it with the camera in a way that is known. A way
    /// that is not known leaves the part as its file has it, and is counted as not drawn.
    fn of(part: &Part) -> Option<Self> {
        let facing = part.material.facing?;
        Some(Self {
            turns: facing.turns?,
            place: facing.place,
        })
    }

    /// Where the part stands in this frame, turned towards the eye. The front of what turns is its
    /// positive Z axis when it turns in all directions, and its negative Y axis when it turns about
    /// one, in the axes of the file, where Z is up; in the axes here that is +Y and +Z (claim C46 of
    /// `specs/nif/surfaces.md`, a `[hypothesis]`). It turns about its own origin. One that turns about
    /// an axis turns only as far round that axis as the eye asks: about the axis that is up of the
    /// world (claims C44 and C45), or about its own Z axis, which is +Y here before the thing is
    /// turned. When the way to the eye lies along the axis, there is no turn to give.
    fn turn(&self, stands: &Transform, seen: Vec3) -> Option<GlobalTransform> {
        let (_, rotation, origin) = self.place.to_scale_rotation_translation();
        let origin = stands.transform_point(origin);
        let rotation = stands.rotation * rotation;
        let front = match self.turns {
            Turns::AllWays => Vec3::Y,
            Turns::AboutUp | Turns::AboutItsZ => Vec3::Z,
        };
        let front = rotation * front;
        let to_eye = seen - origin;
        let to_eye = to_eye.try_normalize()?;
        let turned = match self.turns {
            // In all directions: the shortest way that takes the front to the eye.
            Turns::AllWays => Quat::from_rotation_arc(front.normalize(), to_eye),
            Turns::AboutUp | Turns::AboutItsZ => {
                let axis = match self.turns {
                    Turns::AboutUp => Vec3::Y,
                    Turns::AboutItsZ => rotation * Vec3::Y,
                    Turns::AllWays => unreachable!("the ways were matched above"),
                };
                let axis = axis.normalize();
                // Only the part of the way round the axis counts.
                let flat = |way: Vec3| (way - axis * way.dot(axis)).try_normalize();
                let (Some(front), Some(to_eye)) = (flat(front), flat(to_eye)) else {
                    return None;
                };
                let angle = axis.dot(front.cross(to_eye)).atan2(front.dot(to_eye));
                Quat::from_axis_angle(axis, angle)
            }
        };
        // About the origin of what turns: out to it, turn, and back.
        let turns = Transform {
            translation: origin - turned * origin,
            rotation: turned,
            scale: Vec3::ONE,
        };
        Some(GlobalTransform::from(turns.mul_transform(*stands)))
    }
}

/// A box that covers a part that turns in every turn about the origin of what turns: a cube about
/// that origin, as wide as the farthest corner of the part lies from it. Whether the part is seen is
/// checked before the turn of the frame is worked out, and with this box what was checked still
/// covers the part after it, so one that comes into sight is in its first picture. Bevy works out a
/// tight box of its own for a mesh, which a turn can leave; this one is put on instead.
fn box_for_turning(mesh: &Mesh, faces: &Faces) -> Option<Aabb> {
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return None;
    };
    if positions.is_empty() {
        return None;
    }
    let origin = faces.place.translation;
    let mut farthest = 0.0_f32;
    for position in positions {
        let corner = Vec3A::from_array(*position);
        farthest = farthest.max((corner - origin).length());
    }
    let half = Vec3::splat(farthest);
    let centre = Vec3::from(origin);
    Some(Aabb::from_min_max(centre - half, centre + half))
}

/// What sees a part, asked before Bevy has checked it. Bevy checks what a camera sees only after
/// the events of the assets are sent ([`AssetEventSystems`]), and what a light sees after that
/// again, so a system that must write a buffer before those events are sent cannot wait for
/// `ViewVisibility`: it asks here, by the box of the part itself.
///
/// The asking is the same as Bevy's, only wider, so that a part is never left out that is drawn:
/// every camera that is on (the second one of the water among them), and every light that throws a
/// shadow, whose frustum the box crosses. What Bevy leaves out besides (layers, ranges, a hidden
/// parent, a light that is itself out of sight) only makes this ask too often, which costs a write
/// and draws nothing wrong.
#[derive(SystemParam)]
pub(crate) struct Views<'w, 's> {
    cameras: Query<'w, 's, (&'static Camera, &'static Frustum)>,
    suns: Query<'w, 's, (&'static DirectionalLight, &'static Cascades)>,
    // A light is never a part, so these read the place of a light without conflicting with the
    // write to the place of a part in `face_the_eye`.
    lamps: Query<'w, 's, (&'static PointLight, &'static GlobalTransform), Without<PartOf>>,
    spots: Query<'w, 's, (&'static SpotLight, &'static GlobalTransform), Without<PartOf>>,
}

/// The frusta that the lights throw their shadows through in this frame.
pub(crate) struct ShadowFrusta {
    /// The sun's, as Bevy builds them from the cascades of this frame.
    suns: Vec<Frustum>,
    /// Each lamp's reach and the frusta it throws its light through.
    lamps: Vec<(Sphere, Vec<Frustum>)>,
}

impl Views<'_, '_> {
    /// The frusta that the lights throw their shadows through, as Bevy builds them. Bevy itself
    /// builds them only after it has checked what the cameras see, which is too late for a system
    /// that runs before the events of the assets are sent, so they are worked out here from what is
    /// already there: the cascades of the sun (Bevy builds those early enough), and the place and
    /// the numbers of each lamp, by the same rule as `update_point_light_frusta` and
    /// `update_spot_light_frusta` of Bevy.
    pub(crate) fn shadow_frusta(&self) -> ShadowFrusta {
        let mut suns = Vec::new();
        for (sun, cascades) in &self.suns {
            if !sun.shadow_maps_enabled {
                continue;
            }
            for cascades in cascades.cascades.values() {
                suns.extend(cascades.iter().map(|cascade| {
                    Frustum(ViewFrustum::from_clip_from_world(&cascade.clip_from_world))
                }));
            }
        }
        let mut lamps = Vec::new();
        for (lamp, place) in &self.lamps {
            if !lamp.shadow_maps_enabled {
                continue;
            }
            // Six sides about the lamp, each as far as its light reaches, as Bevy builds them.
            let clip_from_view =
                proj::perspective_infinite_reverse(FRAC_PI_2, 1.0, lamp.shadow_map_near_z);
            let translation = Transform::from_translation(place.translation());
            let backward = place.back();
            let frusta = CUBE_MAP_FACES
                .iter()
                .map(|CubeMapFace { target, up }| {
                    let rotation = Transform::IDENTITY.looking_at(*target, *up);
                    let world_from_view = translation * rotation;
                    let clip_from_world =
                        clip_from_view * world_from_view.compute_affine().inverse();
                    Frustum(ViewFrustum::from_clip_from_world_custom_far(
                        &clip_from_world,
                        &place.translation(),
                        &backward,
                        lamp.range,
                    ))
                })
                .collect();
            lamps.push((
                Sphere {
                    center: Vec3A::from(place.translation()),
                    radius: lamp.range,
                },
                frusta,
            ));
        }
        for (spot, place) in &self.spots {
            if !spot.shadow_maps_enabled {
                continue;
            }
            let world_from_view = spot_light_world_from_view(place);
            let clip_from_view =
                spot_light_clip_from_view(spot.outer_angle, spot.shadow_map_near_z);
            let clip_from_world = clip_from_view * Mat4::from(world_from_view.inverse());
            let frustum = Frustum(ViewFrustum::from_clip_from_world_custom_far(
                &clip_from_world,
                &place.translation(),
                &place.back(),
                spot.range,
            ));
            lamps.push((
                Sphere {
                    center: Vec3A::from(place.translation()),
                    radius: spot.range,
                },
                vec![frustum],
            ));
        }
        ShadowFrusta { suns, lamps }
    }

    /// Whether any view sees a part with this box at this place. A part that the processor is told
    /// not to cull is asked as seen, because the card culls it and the processor cannot know; one
    /// without a box is asked as seen, as Bevy leaves it in; one in a skin is asked as seen, because
    /// its box is worked out from its bones only after the events of the assets are sent.
    pub(crate) fn sees(
        &self,
        shadow: &ShadowFrusta,
        place: &GlobalTransform,
        bounds: Option<&Aabb>,
        no_cpu_culling: bool,
        no_frustum_culling: bool,
        skinned: bool,
    ) -> bool {
        if no_cpu_culling || no_frustum_culling || skinned {
            return true;
        }
        let Some(bounds) = bounds else {
            return true;
        };
        let world_from_local = place.affine();
        // A camera tests the near side and not the far one, as Bevy does.
        for (camera, frustum) in &self.cameras {
            if camera.is_active && frustum.intersects_obb(bounds, &world_from_local, true, false) {
                return true;
            }
        }
        // A shadow caster before the near side still throws, so the sun tests the far side and not
        // the near one; a lamp tests both, as Bevy does, behind the reach of its light.
        for frustum in &shadow.suns {
            if frustum.intersects_obb(bounds, &world_from_local, false, true) {
                return true;
            }
        }
        for (reach, frusta) in &shadow.lamps {
            if !reach.intersects_obb(bounds, &world_from_local) {
                continue;
            }
            if frusta
                .iter()
                .any(|frustum| frustum.intersects_obb(bounds, &world_from_local, true, true))
            {
                return true;
            }
        }
        false
    }
}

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
        eye: None,
        glows: HashMap::new(),
    })
    .init_resource::<Portion>()
    .init_resource::<StillToCome>()
    .add_systems(
        Update,
        (take, shine, dress, glide, look)
            .chain()
            .after(Stage::Present),
    )
    .add_systems(
        PostUpdate,
        face_the_eye
            .after(TransformSystems::Propagate)
            .after(VisibilitySystems::UpdateFrusta)
            .after(SimulationLightSystems::UpdateDirectionalLightCascades)
            .before(AssetEventSystems),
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
    meshes: Res<'_, Assets<Mesh>>,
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
            if let Some(moves) = &part.moves {
                drawn.insert(moves.clone());
            }
            if let Some(faces) = &part.faces {
                drawn.insert(faces.clone());
                if let Some(mesh) = meshes.get(&part.mesh)
                    && let Some(bounds) = box_for_turning(mesh, faces)
                {
                    drawn.insert((bounds, NoAutoAabb));
                }
            }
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
/// Where the eye of the player is, is kept for [`face_the_eye`], so that it turns towards the camera of the player and not
/// towards one of the others that may look at the same place.
fn look(
    mut drawn: ResMut<'_, Drawn>,
    mut eyes: Query<'_, '_, (&mut Transform, &mut Projection, &mut Camera), With<SceneCamera>>,
) {
    let news = |news: &mut News| (news.camera.take(), news.view.fog, news.view.is_a_room);
    let (camera, fog, in_a_room) = drawn.inbox.with(news);
    drawn.eye = camera.map(|camera| camera.place);
    let Some(camera) = camera else {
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

/// Turns the parts that turn with the camera towards the eye of the player, about the origin of what
/// turns. The turn is worked out in the world, so a thing that is itself turned or grown is covered.
/// It runs before the events of the assets are sent and asks [`Views`] by the box of the part, so a
/// part that no camera and no light that throws a shadow sees costs nothing, and one that comes into
/// sight is turned in the very frame in which it is first drawn. What a second camera or a shadow
/// sees is turned too, because the asking counts every camera that is on and every light that throws
/// a shadow; the turn itself is towards the eye of the player alone, so a second camera sees the part
/// as the player sees it, while a mirror gives each camera its own picture, worked out from that
/// camera's eye in `surface.wesl`. The box of a part that turns ([`box_for_turning`]) covers it in
/// every turn about its origin, so what was asked still covers the part after the turn: one that
/// comes into sight is in its first picture, and one that goes out of it may be drawn one frame
/// longer, which the card clips. What did not change is not written anew.
#[allow(
    clippy::type_complexity,
    reason = "a system asks one query for its parts, and what each part is asked with is named where it is used"
)]
fn face_the_eye(
    drawn: Res<'_, Drawn>,
    views: Views,
    things: Query<'_, '_, &Stands>,
    mut parts: Query<
        '_,
        '_,
        (
            &mut GlobalTransform,
            &PartOf,
            &Faces,
            Option<&Aabb>,
            Has<NoCpuCulling>,
            Has<NoFrustumCulling>,
            Has<SkinnedMesh>,
        ),
    >,
) {
    let Some(eye) = drawn.eye else {
        return;
    };
    let shadow = views.shadow_frusta();
    for (mut place, PartOf(thing), faces, bounds, no_cpu_culling, no_frustum_culling, skinned) in
        &mut parts
    {
        if !views.sees(
            &shadow,
            &place,
            bounds,
            no_cpu_culling,
            no_frustum_culling,
            skinned,
        ) {
            continue;
        }
        let Ok(Stands(stands)) = things.get(*thing) else {
            continue;
        };
        let Some(turned) = faces.turn(stands, eye) else {
            continue;
        };
        if *place != turned {
            *place = turned;
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::{AssetApp, RenderAssetUsages};
    use bevy::camera::CameraProjectionPlugin;
    use bevy::camera::primitives::{Aabb, Frustum};
    use bevy::camera::visibility::VisibilityPlugin;
    use bevy::ecs::change_detection::{DetectChanges, Tick};
    use bevy::ecs::system::SystemState;
    use bevy::ecs::world::Ref;
    use bevy::light::cascade::Cascade;
    use bevy::math::{Mat4, Quat, Vec3A};
    use bevy::mesh::PrimitiveTopology;
    use bevy::transform::TransformPlugin;
    use nvdata_resolve::FormId;
    use nvengine_assets::{AssetPlugins, Loads};
    use nvengine_render::{CameraState, RenderBackend, SceneFrame};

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

    /// An app in which Bevy works out what is seen, on the processor: no card is asked to look, so
    /// the frusta of the cameras cull what is behind them.
    fn seeing(cameras: usize) -> (App, WgpuBackend) {
        let mut app = App::new();
        let backend = WgpuBackend::default();
        app.add_plugins(AssetPlugins)
            .add_plugins(TransformPlugin)
            .add_plugins(VisibilityPlugin)
            .add_plugins(CameraProjectionPlugin)
            .init_asset::<SurfaceMaterial>()
            .insert_resource(ViewBuffer(Handle::default()));
        add(&mut app, &backend);
        for _ in 0..cameras {
            app.world_mut().spawn((
                SceneCamera,
                Camera::default(),
                Projection::Perspective(PerspectiveProjection::default()),
                Frustum::default(),
                Transform::default(),
            ));
        }
        (app, backend)
    }

    /// One frame seen from `eye`, looking along -Z.
    fn look_from(app: &mut App, backend: &mut WgpuBackend, eye: Vec3) {
        let frame = SceneFrame {
            camera: CameraState {
                place: eye,
                rotation: Quat::IDENTITY,
                field_of_view: 1.0,
            },
            ..SceneFrame::default()
        };
        backend.submit(&frame);
        app.update();
    }

    /// A part that turns in all directions, at `at`, below a thing that stands at the origin.
    fn turning_part(app: &mut App, thing: Entity, at: Vec3) -> Entity {
        app.world_mut()
            .spawn((
                PartOf(thing),
                Faces {
                    turns: Turns::AllWays,
                    place: Affine3A::IDENTITY,
                },
                GlobalTransform::from(Transform::from_translation(at)),
                Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
                Visibility::default(),
            ))
            .id()
    }

    /// How many parts that turn had their place written since `since`.
    fn turned_since(app: &mut App, since: Tick) -> usize {
        let world = app.world_mut();
        let now = world.change_tick();
        let mut parts = world.query_filtered::<Ref<'_, GlobalTransform>, With<Faces>>();
        parts
            .iter(world)
            .filter(|place| place.last_changed().is_newer_than(since, now))
            .count()
    }

    /// The front of a part, which turning points at the eye: its positive Y.
    fn front_of(app: &App, part: Entity) -> Vec3 {
        let place = app.world().get::<GlobalTransform>(part).unwrap();
        place
            .affine()
            .transform_vector3a(Vec3A::Y)
            .normalize()
            .into()
    }

    #[test]
    fn what_no_view_sees_is_not_turned_and_what_comes_into_sight_is_right_at_once() {
        let (mut app, mut backend) = seeing(1);
        let thing = app.world_mut().spawn(Stands(Transform::default())).id();
        let in_front = turning_part(&mut app, thing, Vec3::ZERO);
        #[allow(
            clippy::cast_precision_loss,
            reason = "two hundred parts stand a hundredth apart"
        )]
        let behind: Vec<_> = (0..200)
            .map(|one| turning_part(&mut app, thing, Vec3::new(one as f32 * 0.01, 0.0, 30.0)))
            .collect();
        // Seen from (0, 0, 10) along -Z, the one in front is in the picture and the rest are behind
        // the camera. Two frames, so that the first turn is done.
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 10.0));
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 10.0));
        assert!(
            front_of(&app, in_front).abs_diff_eq(Vec3::Z, 1e-5),
            "the one in front"
        );
        for part in &behind {
            assert!(
                front_of(&app, *part).abs_diff_eq(Vec3::Y, 1e-5),
                "one behind the camera was turned"
            );
        }
        // The camera moves: only the part in the picture is turned anew.
        let since = app.world_mut().increment_change_tick();
        look_from(&mut app, &mut backend, Vec3::new(1.0, 0.0, 10.0));
        assert_eq!(
            turned_since(&mut app, since),
            1,
            "those behind were written"
        );
        // The camera turns round to the two hundred: in the very frame in which they come into
        // sight, every one of them is turned towards it, and not a frame later.
        let since = app.world_mut().increment_change_tick();
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 60.0));
        assert_eq!(turned_since(&mut app, since), 201, "not all came at once");
        for part in behind.iter().chain([&in_front]) {
            let at = app.world().get::<GlobalTransform>(*part).unwrap();
            let eye = Vec3::new(0.0, 0.0, 60.0) - at.translation();
            assert!(
                front_of(&app, *part).abs_diff_eq(eye.normalize(), 1e-4),
                "one that came into sight is not turned towards the eye"
            );
        }
    }

    #[test]
    fn two_cameras_see_the_same_turn_towards_the_eye_of_the_player() {
        let (mut app, mut backend) = seeing(2);
        let thing = app.world_mut().spawn(Stands(Transform::default())).id();
        let part = turning_part(&mut app, thing, Vec3::ZERO);
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 10.0));
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 10.0));
        assert!(
            front_of(&app, part).abs_diff_eq(Vec3::Z, 1e-5),
            "with two cameras nothing turned: {front:?}",
            front = front_of(&app, part)
        );
    }

    #[test]
    fn what_only_a_shadow_sees_is_turned_and_what_neither_sees_is_left_alone() {
        let (mut app, mut backend) = seeing(1);
        // A sun that throws its shadow through a box about the origin: ten metres either way in x
        // and y, and up to thirty metres in z. Bevy reads the planes of a frustum out of the rows
        // of the matrix that maps the world into clip space (bevy_shape view_frustum.rs:92), and
        // this matrix maps the world into that box.
        let clip_from_world = Mat4::from_scale(Vec3::new(0.1, 0.1, -0.05))
            * Mat4::from_translation(Vec3::new(0.0, 0.0, -30.0));
        let world = app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let camera = cameras.single(world).unwrap();
        let mut cascades = Cascades::default();
        cascades.cascades.insert(
            camera,
            vec![Cascade {
                clip_from_world,
                ..Cascade::default()
            }],
        );
        world.spawn((
            DirectionalLight {
                shadow_maps_enabled: true,
                ..DirectionalLight::default()
            },
            cascades,
        ));
        let thing = world.spawn(Stands(Transform::default())).id();
        let in_picture = turning_part(&mut app, thing, Vec3::ZERO);
        // Behind the camera, but inside the box of the sun: only its shadow is seen.
        let in_shadow = turning_part(&mut app, thing, Vec3::new(0.0, 0.0, 20.0));
        // Behind the camera and beyond the box of the sun: neither sees it.
        let unseen = turning_part(&mut app, thing, Vec3::new(0.0, 0.0, 50.0));
        // Two frames, so that the first turn is done.
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 10.0));
        look_from(&mut app, &mut backend, Vec3::new(0.0, 0.0, 10.0));
        // All that is seen turns its front, which is +Y, to the eye, which stands at +Z of the
        // origin that what turns turns about.
        for part in [in_picture, in_shadow] {
            assert!(
                front_of(&app, part).abs_diff_eq(Vec3::Z, 1e-5),
                "a part that is seen was not turned: {front:?}",
                front = front_of(&app, part)
            );
        }
        assert!(
            front_of(&app, unseen).abs_diff_eq(Vec3::Y, 1e-5),
            "a part that neither a camera nor a shadow sees was turned"
        );
        // The eye moves: only what is seen is written anew, and what no view sees costs nothing.
        let since = app.world_mut().increment_change_tick();
        look_from(&mut app, &mut backend, Vec3::new(1.0, 0.0, 10.0));
        assert_eq!(
            turned_since(&mut app, since),
            2,
            "what is not seen was written, or what is seen was not"
        );
    }

    #[test]
    fn the_box_of_a_part_that_turns_covers_it_in_every_turn() {
        // A part that hangs below the origin of what turns, out of its middle: a metre wide, two
        // metres down.
        let positions = [
            [-0.5, -2.5, -0.5],
            [0.5, -2.5, -0.5],
            [0.5, -1.5, -0.5],
            [-0.5, -1.5, -0.5],
            [-0.5, -2.5, 0.5],
            [0.5, -2.5, 0.5],
            [0.5, -1.5, 0.5],
            [-0.5, -1.5, 0.5],
        ];
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions.to_vec());
        let faces = Faces {
            turns: Turns::AllWays,
            place: Affine3A::IDENTITY,
        };
        let bounds = box_for_turning(&mesh, &faces).unwrap();
        // The box is a cube about the origin of what turns, and not a tight one about the part.
        assert_eq!(bounds.center, Vec3A::ZERO);
        let farthest = 6.75_f32.sqrt();
        assert!(
            bounds
                .half_extents
                .abs_diff_eq(Vec3A::splat(farthest), 1e-5),
            "{bounds:?}"
        );
        // Every corner under every turn about the origin is still in the box, so what was checked
        // before the turn still covers the part after it.
        let inside = |point: Vec3A| {
            (point - bounds.center)
                .abs()
                .cmple(bounds.half_extents + Vec3A::splat(1e-5))
                .all()
        };
        #[allow(clippy::cast_precision_loss, reason = "36 turns of ten degrees each")]
        for step in 0..36 {
            let angle = step as f32 * 10.0_f32.to_radians();
            let turn = Quat::from_rotation_y(angle) * Quat::from_rotation_x(angle * 0.5);
            for position in positions {
                let turned = turn * Vec3A::from_array(position);
                assert!(
                    inside(turned),
                    "{position:?} turned by {angle} leaves the box: {turned:?}"
                );
            }
        }
    }
}
