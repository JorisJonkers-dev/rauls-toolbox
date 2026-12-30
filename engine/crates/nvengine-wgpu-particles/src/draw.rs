// SPDX-License-Identifier: GPL-3.0-only

//! The systems of particles that are in the scene, and what the graphics card gets of them in each frame.
//!
//! Only those in the picture are worked out. Where the particles of a system can be is known from its file, so whether it is seen
//! does not hang on what was seen before. As its particles are a function of its age, nothing is missed while it is out of sight.

use std::collections::{BTreeMap, HashMap};

use bevy::asset::{AssetId, Assets, Handle, RenderAssetUsages};
use bevy::camera::Projection;
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, ViewVisibility};
use bevy::ecs::change_detection::DetectChangesMut;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Query, Res, ResMut, SystemParam};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::Image;
use bevy::light::NotShadowCaster;
use bevy::math::Vec3;
use bevy::mesh::{Mesh, Mesh3d, MeshTag};
use bevy::pbr::MeshMaterial3d;
use bevy::render::storage::ShaderBuffer;
use bevy::tasks::{ComputeTaskPool, TaskPool};
use bevy::transform::components::Transform;
use nvengine_assets::AssetLoader;
use nvengine_render::place::{EmitterState, SourceId};
use nvengine_render::{CameraState, Scene};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer, WALLS};

use crate::batch::{BYTES, Batch, Now};
use crate::file::{Cut, Effect, Effects, Kind};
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

    /// Every system with what counts for it in this frame.
    ///
    /// That follows from the emitters that are there, the camera and the time, and in no way from who came first or what was seen
    /// before. So one place at one time has the same picture whenever its files arrive.
    fn in_frame(
        &mut self,
        sight: Sight,
        is_shown: impl Fn(Entity) -> bool,
        density: Density,
        now: Now,
    ) -> Vec<InFrame<'_>> {
        #[allow(
            clippy::cast_precision_loss,
            reason = "a file has at most 65,535 in each system"
        )]
        let count = |most: u32| most as f32;
        // How many particles all that are in the picture ask for.
        let mut asked = 0.0;
        let mut all = Vec::new();
        for Emitter { state, systems, .. } in self.emitters.values_mut() {
            let systems = systems.as_mut().map_or(&mut [][..], Vec::as_mut_slice);
            let most: f32 = systems.iter().map(|system| count(system.most)).sum();
            // The limit of a record is for all systems of the model together.
            let limit = state
                .limit
                .map_or(1.0, |limit| (count(limit) / most.max(1.0)).min(1.0));
            let share = state.share.clamp(0.0, 1.0) * limit * density.share;
            for system in systems {
                let around = system.batch.around(state, now.wind);
                let largest = system.batch.largest(state);
                // Who has no box can be everywhere. The only other camera is that of the water's mirror, and it is never nearer to
                // a thing than that of the scene.
                let is_seen = around.is_none_or(|around| {
                    (sight.has(around) || is_shown(system.entity))
                        && !sight.is_too_far(around, largest)
                });
                if is_seen {
                    asked += count(system.most) * share;
                }
                all.push(InFrame {
                    state,
                    system,
                    around,
                    is_seen,
                    share,
                });
            }
        }
        let fits = density.share_of(asked);
        for one in &mut all {
            one.share *= fits;
        }
        all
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
}

impl System {
    fn new(
        effect: &Effect,
        state: &EmitterState,
        entity: Entity,
        slot: u32,
        material: Key,
    ) -> Self {
        Self {
            batch: Batch::new(effect, state),
            entity,
            slot,
            squares: 0,
            most: effect.rule.most(),
            material,
        }
    }
}

/// A system in a frame.
struct InFrame<'a> {
    state: &'a EmitterState,
    system: &'a mut System,
    /// The middle and half of the size of the box in which its particles are.
    around: Option<[Vec3; 2]>,
    /// It is in the picture. Only then its particles are worked out.
    is_seen: bool,
    /// How many of its particles there are, from 0 to 1.
    share: f32,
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
/// Half of the size of the box around a system of which nobody knows where its particles are, in metres.
const UNKNOWN: f32 = 100.0;
/// So many particles are worked out in one go.
const TOGETHER: u32 = 512;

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
                    walls: WALLS,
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
            System::new(effect, state, entity.id(), slot, key)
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
    // What the camera of the scene sees is known now, and what others see, such as that of a mirror, was found out in the last frame.
    let is_shown = |entity| entities.get(entity).is_ok_and(|one| one.0.get());
    let slots = drawn.slots as usize;
    let mut all = drawn.in_frame(sight, is_shown, density, now);
    work_out(&mut all, now);

    let mut groups = vec![[0_u32; 2]; slots];
    let mut bytes = Vec::with_capacity(shared.particles.size);
    for one in all {
        let InFrame { state, system, .. } = one;
        let [middle, half] = one.around.unwrap_or([state.place, Vec3::splat(UNKNOWN)]);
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
        let count = if one.is_seen {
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

/// Works out all that are seen, on every core.
fn work_out(all: &mut [InFrame<'_>], now: Now) {
    let mut due: Vec<_> = all.iter_mut().filter(|one| one.is_seen).collect();
    // Few of them are done sooner than somebody else hears of them.
    let (mut heap, mut size) = (Vec::new(), 0);
    ComputeTaskPool::get_or_init(TaskPool::default).scope(|scope| {
        while let Some(one) = due.pop() {
            size += one.system.most;
            heap.push(one);
            if size >= TOGETHER || due.is_empty() {
                let heap = std::mem::take(&mut heap);
                size = 0;
                scope.spawn(async move {
                    for one in heap {
                        one.system.batch.go(one.state, one.share, now);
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
    /// The directions out of the picture: to the right, to the left, up, down, and back past the camera.
    out: [Vec3; 5],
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
        let [(right, back), (above, behind)] = [up * ratio, up]
            .map(|half| half.atan().sin_cos())
            .map(|(sin, cos)| (cos, sin));
        let out = [
            Vec3::new(right, 0.0, back),
            Vec3::new(-right, 0.0, back),
            Vec3::new(0.0, above, behind),
            Vec3::new(0.0, -above, behind),
            Vec3::Z,
        ];
        Self {
            from: camera.place,
            out: out.map(|out| camera.rotation * out),
            pixel: up / LINES,
        }
    }

    /// Whether particles that reach so many metres from their middle are smaller than a pixel wherever they are in a box.
    fn is_too_far(self, [middle, half]: [Vec3; 2], largest: f32) -> bool {
        let ahead = -self.out[4].dot(middle - self.from);
        let nearest = ahead - half.length() - 1.0;
        largest < nearest * self.pixel
    }

    /// Whether something of a box can be in the picture. It has a metre more to each side, because a particle can be a
    /// little outside of the box of its system.
    fn has(self, [middle, half]: [Vec3; 2]) -> bool {
        let to = middle - self.from;
        let is_out = |out: &Vec3| out.dot(to) > out.abs().dot(half) + 1.0;
        !self.out.iter().any(is_out)
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Quat;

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
        let seen = [(15.0, 0.0), (15.0, 11.5), (15.0, -13.0), (2.0, 0.0)];
        let seen = seen.map(|(x, z)| has(x, z));
        assert_eq!(seen, [true, true, false, false]);
        // A large one reaches into the picture from everywhere.
        assert!(sight.has([Vec3::new(-10.0, 0.0, 0.0), Vec3::splat(20.0)]));
    }

    /// Three heaps of a few flakes, of which the picture has only a part. Their files come one after the other, in every order. After
    /// that all is as if they had been there from the beginning.
    #[test]
    fn who_comes_first_changes_nothing() {
        const LATER: usize = 40;
        let file = crate::effects::file(&[(crate::effects::dust([400.0; 3], 3.0), 0.0)]);
        let Effects(effects) = Effects::without_textures(&file);
        let form = nvdata_resolve::FormId::from_parts(0, 1).unwrap();
        let sight = Sight::of(&CameraState::default(), None);
        // Fewer than they ask for, so each has its share.
        let density = Density {
            share: 1.0,
            most: effects[0].rule.most(),
        };
        let come = |order: [u16; 3]| {
            let mut drawn = Drawn::default();
            let mut seen = Vec::new();
            for frame in 0..=4 * LATER {
                if frame % LATER == 0
                    && let Some(number) = order.get(frame / LATER)
                {
                    let state = EmitterState {
                        model: "meshes\\made\\dust.nif".into(),
                        place: Vec3::new(f32::from(*number) * 4.5 - 4.5, 0.0, -6.0),
                        rotation: Quat::IDENTITY,
                        size: 1.0,
                        seed: (*number).into(),
                        born: std::time::Duration::ZERO,
                        limit: None,
                        share: 1.0,
                    };
                    let key = (effects[0].kind, effects[0].cut, None, 0);
                    let slot = drawn.slots;
                    drawn.slots += 1;
                    let system = System::new(&effects[0], &state, Entity::PLACEHOLDER, slot, key);
                    let emitter = Emitter {
                        state,
                        file: Handle::default(),
                        systems: Some(vec![system]),
                    };
                    let number = *number;
                    drawn.emitters.insert(SourceId { form, number }, emitter);
                }
                #[allow(clippy::cast_precision_loss, reason = "there are few of them")]
                let now = Now {
                    seconds: frame as f64 / 60.0,
                    camera: Vec3::ZERO,
                    wind: None,
                };
                let mut all = drawn.in_frame(sight, |_| false, density, now);
                work_out(&mut all, now);
                let all = all.into_iter().map(|one| {
                    let bytes = one.system.batch.bytes.clone();
                    (one.is_seen, one.share.to_bits(), bytes)
                });
                if frame >= 2 * LATER {
                    seen.push(all.collect::<Vec<_>>());
                }
            }
            seen
        };
        let expected = come([0, 1, 2]);
        let last = expected.last().unwrap();
        assert!(last.iter().all(|(is_seen, share, bytes)| {
            *is_seen && f32::from_bits(*share) < 0.5 && !bytes.is_empty()
        }));
        for order in [[0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            assert!(come(order) == expected, "{order:?}");
        }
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
