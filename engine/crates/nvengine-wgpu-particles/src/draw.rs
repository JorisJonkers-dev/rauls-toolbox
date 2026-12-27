// SPDX-License-Identifier: GPL-3.0-only

//! The systems of particles that are in the scene, and what the graphics card gets of them in each frame.
//!
//! Only those in the picture are worked out. Of one that is out of sight a few particles are looked at now and then, because the
//! box around them says when it is seen again. As its particles are a function of its age, nothing is missed.

use std::collections::{BTreeMap, HashMap};

use bevy::asset::{AssetId, Assets, Handle, RenderAssetUsages};
use bevy::camera::Projection;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, ViewVisibility};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Local, Query, Res, ResMut, SystemParam};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::Image;
use bevy::light::NotShadowCaster;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshTag};
use bevy::pbr::MeshMaterial3d;
use bevy::render::storage::ShaderBuffer;
use bevy::tasks::{ComputeTaskPool, TaskPool};
use bevy::transform::components::Transform;
use nvengine_assets::AssetLoader;
use nvengine_render::place::{EmitterState, SourceId};
use nvengine_render::{CameraState, Scene};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer};

use crate::batch::{BYTES, Batch, Now};
use crate::file::{Cut, Effects, Kind};
use crate::material::{ParticleMaterial, squares};
use crate::settings::Density;

/// The systems of particles that are in the scene.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Drawn {
    emitters: BTreeMap<SourceId, Emitter>,
    /// Places in the list of groups that nobody has any more, and how long that list is.
    free: Vec<u32>,
    slots: u32,
    /// How many particles there were in the last frame.
    particles: usize,
}

impl Drawn {
    /// How many particles went to the graphics card in the last frame.
    #[must_use]
    pub const fn particles(&self) -> usize {
        self.particles
    }

    /// How many emitters wait for their file.
    #[must_use]
    pub fn waiting(&self) -> usize {
        let all = self.emitters.values();
        all.filter(|one| one.systems.is_none()).count()
    }
}

#[derive(Debug)]
struct Emitter {
    state: EmitterState,
    file: Handle<Effects>,
    /// Nothing while the file is on its way.
    systems: Option<Vec<System>>,
}

/// A system of particles, with the entity that shows it.
#[derive(Debug)]
struct System {
    batch: Batch,
    entity: Entity,
    /// Its place in the list of groups.
    slot: u32,
    /// How many squares its mesh has.
    squares: u16,
    /// The most particles that it can have.
    most: u32,
    material: Key,
    /// It was in the picture of the last frame, or nobody knows yet where it is.
    is_seen: bool,
}

impl System {
    /// Works out its particles, or its box alone when it is out of sight.
    fn go(&mut self, state: &EmitterState, share: f32, now: Now) {
        if self.is_seen {
            self.batch.go(state, share, now);
            return;
        }
        let before = self.batch.around;
        self.batch.go(state, share * FEW, now);
        let around = self.batch.around;
        let around = around.map(|[middle, half]| [middle, half * LARGER]);
        self.batch.around = around.or(before);
    }
}

/// The last one is its place among the systems of its file.
type Key = (Kind, Cut, Option<AssetId<Image>>, u8);

/// What all systems share.
#[derive(Resource, Debug)]
// state: presentation
pub struct Shared {
    particles: Buffer,
    groups: Buffer,
    meshes: HashMap<u16, Handle<Mesh>>,
    materials: HashMap<Key, Handle<ParticleMaterial>>,
}

/// A buffer of the graphics card.
#[derive(Debug)]
struct Buffer {
    handle: Handle<ShaderBuffer>,
    size: usize,
}

/// The least that the two buffers have: 1024 particles, and 64 systems.
const PARTICLES: usize = 1024 * BYTES;
const GROUPS: usize = 64 * 8;
/// The fewest and the most squares of a mesh.
const SQUARES: [u16; 2] = [16, 1 << 14];
/// So many particles are worked out in one go.
const TOGETHER: u32 = 512;
/// In so many frames a system out of sight is looked at once, with this part of its particles, and the box around them is made so
/// much larger for the others.
const NOW_AND_THEN: u32 = 256;
const FEW: f32 = 0.125;
const LARGER: f32 = 1.3;

impl FromWorld for Shared {
    fn from_world(world: &mut World) -> Self {
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        let mut buffer = |size| Buffer {
            handle: buffers.add(ShaderBuffer::new(
                vec![0; size],
                RenderAssetUsages::RENDER_WORLD,
            )),
            size,
        };
        Self {
            particles: buffer(PARTICLES),
            groups: buffer(GROUPS),
            meshes: HashMap::new(),
            materials: HashMap::new(),
        }
    }
}

impl Shared {
    /// Writes both buffers. When one is another one now, every material gets it.
    fn write(
        &mut self,
        particles: Vec<u8>,
        groups: Vec<u8>,
        buffers: &mut Assets<ShaderBuffer>,
        materials: &mut Assets<ParticleMaterial>,
    ) {
        let are_others = [
            self.particles.write(particles, PARTICLES, buffers),
            self.groups.write(groups, GROUPS, buffers),
        ];
        if are_others.contains(&true) {
            for material in self.materials.values() {
                if let Some(mut material) = materials.get_mut(material) {
                    material.particles.clone_from(&self.particles.handle);
                    material.groups.clone_from(&self.groups.handle);
                }
            }
        }
    }
}

impl Buffer {
    /// Writes it. True when it is another one now, because its size did not fit.
    fn write(
        &mut self,
        mut bytes: Vec<u8>,
        least: usize,
        buffers: &mut Assets<ShaderBuffer>,
    ) -> bool {
        let size = size_for(bytes.len(), self.size, least);
        let is_other = size != self.size;
        self.size = size;
        // One of the same size is written where it is.
        bytes.resize(size, 0);
        let buffer = ShaderBuffer::new(bytes, RenderAssetUsages::RENDER_WORLD);
        if is_other {
            self.handle = buffers.add(buffer);
        } else {
            buffers
                .insert(&self.handle, buffer)
                .expect("the handle here keeps its place");
        }
        is_other
    }
}

/// How large something is of which so much is needed: a power of 2, and not below the last number. It stays what it was while
/// it is neither too small nor much too large.
fn size_for(needed: usize, before: usize, least: usize) -> usize {
    if before > 0 && needed <= before && (needed >= before / 4 || before == least) {
        return before;
    }
    needed.max(least).next_power_of_two()
}

/// Follows the emitters of the scene, and asks for the files of new ones.
pub fn follow(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    mut loader: AssetLoader<'_, Effects>,
    mut drawn: ResMut<'_, Drawn>,
    mut shared: ResMut<'_, Shared>,
) {
    let emitters = &scene.frame().place.emitters;
    let drawn = &mut *drawn;
    let mut has_gone = false;
    for id in emitters.changed() {
        let state = emitters.current(id);
        if let (Some(state), Some(known)) = (state, drawn.emitters.get_mut(&id))
            && (&state.model, state.seed, state.born)
                == (&known.state.model, known.state.seed, known.state.born)
        {
            for system in known.systems.iter_mut().flatten() {
                system.batch.follow(&known.state, state);
            }
            known.state.clone_from(state);
            continue;
        }
        if let Some(gone) = drawn.emitters.remove(&id) {
            has_gone = true;
            for system in gone.systems.into_iter().flatten() {
                commands.entity(system.entity).despawn();
                drawn.free.push(system.slot);
            }
        }
        if let Some(state) = state {
            let emitter = Emitter {
                file: loader.load(&state.model, ()),
                state: state.clone(),
                systems: None,
            };
            drawn.emitters.insert(id, emitter);
        }
    }
    if has_gone {
        let systems = drawn.emitters.values().flat_map(|one| &one.systems);
        let used: Vec<Key> = systems.flatten().map(|system| system.material).collect();
        shared.materials.retain(|key, _| used.contains(key));
    }
}

/// Gives each emitter whose file is there now an entity for every system of it.
pub fn equip(
    mut commands: Commands<'_, '_>,
    files: Res<'_, Assets<Effects>>,
    values: Res<'_, ViewBuffer>,
    mut drawn: ResMut<'_, Drawn>,
    mut shared: ResMut<'_, Shared>,
    mut materials: ResMut<'_, Assets<ParticleMaterial>>,
) {
    let drawn = &mut *drawn;
    for emitter in drawn.emitters.values_mut() {
        if emitter.systems.is_some() {
            continue;
        }
        let Some(Effects(effects)) = files.get(&emitter.file) else {
            continue;
        };
        let state = &emitter.state;
        let numbered = (0_u16..).zip(effects);
        let systems = numbered.map(|(order, effect)| {
            let order = u8::try_from(order).unwrap_or(u8::MAX);
            let texture = effect.texture.as_ref();
            let key = (effect.kind, effect.cut, texture.map(Handle::id), order);
            let Shared {
                particles,
                groups,
                materials: known,
                ..
            } = &mut *shared;
            let material = known.entry(key).or_insert_with(|| {
                materials.add(ParticleMaterial {
                    view: values.0.clone(),
                    particles: particles.handle.clone(),
                    groups: groups.handle.clone(),
                    texture: texture.cloned(),
                    cut: effect.cut.alpha(),
                    kind: effect.kind,
                    order,
                })
            });
            let slot = drawn.free.pop().unwrap_or_else(|| {
                drawn.slots += 1;
                drawn.slots - 1
            });
            let entity = commands.spawn((
                MeshMaterial3d(material.clone()),
                MeshTag::new(slot),
                Transform::from_translation(state.place),
                Aabb::default(),
                NoAutoAabb,
                NotShadowCaster,
            ));
            System {
                batch: Batch::new(&effect.rule, state, effect.kind.is_sorted()),
                entity: entity.id(),
                slot,
                squares: 0,
                most: effect.rule.most(),
                material: key,
                is_seen: true,
            }
        });
        emitter.systems = Some(systems.collect());
    }
}

/// What the graphics card has of particles.
#[derive(SystemParam)]
pub struct Stores<'w, 's> {
    commands: Commands<'w, 's>,
    shared: ResMut<'w, Shared>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<ParticleMaterial>>,
}

type Shown = (
    &'static ViewVisibility,
    &'static mut Transform,
    &'static mut Aabb,
    Option<&'static mut Mesh3d>,
);

/// Works out the particles of this frame, and hands them over.
pub fn draw(
    scene: Res<'_, Scene>,
    settings: Res<'_, Settings>,
    mut drawn: ResMut<'_, Drawn>,
    mut entities: Query<'_, '_, Shown>,
    cameras: Query<'_, '_, &Projection, With<SceneCamera>>,
    stores: Stores<'_, '_>,
    mut frames: Local<'_, u32>,
) {
    let Stores {
        mut commands,
        mut shared,
        mut buffers,
        mut meshes,
        mut materials,
    } = stores;
    let frame = scene.frame();
    let density = Density::chosen(&settings);
    *frames = frames.wrapping_add(1);
    let now = Now {
        seconds: frame.place.time.as_secs_f64(),
        camera: frame.camera.place,
        wind: frame.place.wind,
    };
    let drawn = &mut *drawn;
    if drawn.emitters.is_empty() {
        drawn.particles = 0;
        return;
    }
    let sight = Sight::of(&frame.camera, cameras.iter().next());
    // Who is in the picture, and how many particles they all ask for.
    let mut asked = 0.0;
    let mut all = Vec::new();
    for Emitter { state, systems, .. } in drawn.emitters.values_mut() {
        let systems = systems.as_mut().map_or(&mut [][..], Vec::as_mut_slice);
        #[allow(
            clippy::cast_precision_loss,
            reason = "a file has at most 65,535 in each system"
        )]
        let count = |most: u32| most as f32;
        let most: f32 = systems.iter().map(|system| count(system.most)).sum();
        // The limit of a record is for all systems of the model together.
        let limit = state
            .limit
            .map_or(1.0, |limit| (count(limit) / most.max(1.0)).min(1.0));
        let share = state.share.clamp(0.0, 1.0) * limit * density.share;
        for system in systems {
            // Nobody knows yet where a new one is. What the camera of the scene sees is known now, and what others see, such
            // as that of a mirror, was found out in the last frame.
            let is_new = system.squares == 0;
            let around = system.batch.around;
            let is_before_a_camera = around.is_some_and(|around| sight.has(around))
                || entities.get(system.entity).is_ok_and(|one| one.0.get());
            let largest = system.batch.largest(state);
            // The only other camera is that of the water's mirror, and it is never nearer to a thing than that of the scene.
            let is_too_far = around.is_some_and(|around| sight.is_too_far(around, largest));
            system.is_seen = is_new || (is_before_a_camera && !is_too_far);
            if system.is_seen {
                asked += count(system.most) * share;
            }
            all.push((&*state, system, share));
        }
    }
    let fits = density.share_of(asked);
    let due = all.iter_mut().filter(|(_, system, _)| {
        system.is_seen || (*frames).wrapping_add(system.slot) % NOW_AND_THEN == 0
    });
    work_out(due.collect(), fits, now);

    let mut groups = vec![[0_u32; 2]; drawn.slots as usize];
    let mut bytes = Vec::with_capacity(shared.particles.size);
    for (state, system, _) in all {
        let [middle, half] = system
            .batch
            .around
            .unwrap_or([state.place, Vec3::splat(0.1)]);
        // All systems of a model are sorted by its place and then by their order in the file, so that the smoke of a fire is not
        // before the flames in one frame and behind them in the next. What is seen of them says the box alone.
        let around = Aabb {
            center: (middle - state.place).into(),
            half_extents: half.into(),
        };
        if let Ok((_, mut transform, mut aabb, mesh)) = entities.get_mut(system.entity) {
            aabb.set_if_neq(around);
            if transform.translation != state.place {
                transform.translation = state.place;
                // The renderer sorts it by its new place only when it is told that something else changed.
                if let Some(mut mesh) = mesh {
                    mesh.set_changed();
                }
            }
        }
        let count = if system.is_seen {
            system.batch.count().min(SQUARES[1].into())
        } else {
            0
        };
        let first = bytes.len() / BYTES;
        bytes.extend_from_slice(&system.batch.bytes[..count * BYTES]);
        groups[system.slot as usize] =
            [first, count].map(|number| u32::try_from(number).unwrap_or(u32::MAX));
        let wanted = size_for(count, system.squares.into(), SQUARES[0].into());
        let wanted = u16::try_from(wanted).unwrap_or(SQUARES[1]);
        if wanted != system.squares {
            system.squares = wanted;
            let mesh = shared.meshes.entry(wanted);
            let mesh = mesh.or_insert_with(|| meshes.add(squares(wanted)));
            commands.entity(system.entity).insert(Mesh3d(mesh.clone()));
        }
    }
    drawn.particles = bytes.len() / BYTES;
    let groups = groups.as_flattened().iter();
    let groups = groups.flat_map(|number| number.to_le_bytes()).collect();
    shared.write(bytes, groups, &mut buffers, &mut materials);
}

/// Works out all of these on every core, each with its share of the particles times what fits.
fn work_out(mut due: Vec<&mut (&EmitterState, &mut System, f32)>, fits: f32, now: Now) {
    // Few of them are done sooner than somebody else hears of them.
    let (mut heap, mut size) = (Vec::new(), 0);
    ComputeTaskPool::get_or_init(TaskPool::default).scope(|scope| {
        while let Some(one) = due.pop() {
            size += one.1.most;
            heap.push(one);
            if size >= TOGETHER || due.is_empty() {
                let heap = std::mem::take(&mut heap);
                size = 0;
                scope.spawn(async move {
                    for (state, system, share) in heap {
                        system.go(state, *share * fits, now);
                    }
                });
            }
        }
    });
}

/// What the camera of the scene has before it.
#[derive(Debug, Clone, Copy)]
struct Sight {
    from: Vec3,
    /// Turns the world so that the camera looks along -z.
    turn: Quat,
    /// The sine and the cosine of half of the picture, across and up.
    halves: [(f32, f32); 2],
    /// How large half of a pixel is a metre away.
    pixel: f32,
}

/// The finest picture has so many lines. What is smaller than a pixel of it is not drawn: in the games drips and sparks stand
/// hundreds of metres away, and would take their part of the most particles from the fire before the player.
const LINES: f32 = 2160.0;

impl Sight {
    fn of(camera: &CameraState, projection: Option<&Projection>) -> Self {
        let ratio = match projection {
            Some(Projection::Perspective(view)) => view.aspect_ratio,
            _ => 1.0,
        };
        let up = (camera.field_of_view / 2.0).tan();
        Self {
            from: camera.place,
            turn: camera.rotation.inverse(),
            halves: [up * ratio, up].map(|half| half.atan().sin_cos()),
            pixel: up / LINES,
        }
    }

    /// Whether particles that reach so many metres from their middle are smaller than a pixel wherever they are in a box.
    fn is_too_far(self, [middle, half]: [Vec3; 2], largest: f32) -> bool {
        let ahead = -(self.turn * (middle - self.from)).z;
        let nearest = ahead - half.length() - 1.0;
        largest < nearest * self.pixel
    }

    /// Whether something of a box can be in the picture. It has a metre more to each side, because the particles went on since
    /// the box was made.
    fn has(self, [middle, half]: [Vec3; 2]) -> bool {
        let reach = half.length() + 1.0;
        let at = self.turn * (middle - self.from);
        [at.x, at.y]
            .iter()
            .zip(self.halves)
            .all(|(aside, (sin, cos))| aside.abs() * cos + at.z * sin <= reach)
            && at.z <= reach
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_is_seen_when_a_part_of_it_can_be_in_the_picture() {
        let camera = CameraState {
            place: Vec3::new(5.0, 0.0, 0.0),
            // To the east.
            rotation: Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
            field_of_view: std::f32::consts::FRAC_PI_2,
        };
        let sight = Sight::of(&camera, None);
        let has = |x, z| sight.has([Vec3::new(x, 0.0, z), Vec3::X * 0.5]);
        // Before it, beside it on the edge of the picture, and too far aside, and behind it.
        let seen = [(15.0, 0.0), (15.0, 12.0), (15.0, -13.0), (2.0, 0.0)];
        let seen = seen.map(|(x, z)| has(x, z));
        assert_eq!(seen, [true, true, false, false]);
        // A large one reaches into the picture from everywhere.
        assert!(sight.has([Vec3::new(-10.0, 0.0, 0.0), Vec3::splat(20.0)]));
    }

    #[test]
    fn a_drip_far_away_is_left_out_and_smoke_is_not() {
        let camera = CameraState {
            field_of_view: std::f32::consts::FRAC_PI_2,
            ..CameraState::default()
        };
        let sight = Sight::of(&camera, None);
        // Half of a pixel is as large as 1 in 2160 of the way.
        let is_too_far =
            |away, largest| sight.is_too_far([Vec3::NEG_Z * away, Vec3::ZERO], largest);
        let drip = [20.0, 43.0, 46.0, 300.0].map(|away| is_too_far(away, 0.02));
        assert_eq!(drip, [false, false, true, true]);
        assert!(!is_too_far(300.0, 2.0));
        // The nearest end of a large box counts, and who stands in it sees everything.
        assert!(!sight.is_too_far([Vec3::NEG_Z * 300.0, Vec3::Z * 280.0], 0.02));
        assert!(!sight.is_too_far([Vec3::ZERO, Vec3::splat(50.0)], 0.0));
    }

    #[test]
    fn a_mesh_and_a_buffer_are_changed_only_when_they_do_not_fit() {
        let after = [
            (0, 0),
            (5, 16),
            (17, 16),
            (40, 64),
            (20, 64),
            (15, 64),
            (9000, 32),
        ];
        let after = after.map(|(needed, before)| size_for(needed, before, 16));
        assert_eq!(after, [16, 16, 32, 64, 64, 16, 16_384]);
    }
}
