// SPDX-License-Identifier: GPL-3.0-only

//! From the figures of a frame to what Bevy draws of them.
//!
//! A figure is one entity that stands where the frame says, with its parts below it. A skin has one more entity for each
//! bone that moves something of it, because Bevy finds the bones of a mesh as entities. They have no `Transform`, so
//! nothing but [`stand`] says where they are, and that is where they are in this frame and not in the one before.
//!
//! Until its skin can be drawn, somebody is the plain figure.

#![allow(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

use std::any::TypeId;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::mem::{Discriminant, discriminant};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Weak};

use bevy::app::{App, PostUpdate, Update};
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{
    NoAutoAabb, NoFrustumCulling, Visibility, VisibilitySystems, VisibleEntities,
};
use bevy::color::Color;
use bevy::diagnostic::FrameCount;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::hierarchy::ChildOf;
use bevy::ecs::query::{With, Without};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Commands, Query, Res, ResMut, SystemParam};
use bevy::ecs::world::World;
use bevy::image::Image;
use bevy::light::NotShadowCaster;
use bevy::math::Affine3A;
use bevy::mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes};
use bevy::mesh::{Indices, Mesh, Mesh3d, MeshVertexAttributeId, PrimitiveTopology};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::render_resource::PipelineCache;
use bevy::render::{Render, RenderApp, RenderSystems};
use bevy::tasks::{AsyncComputeTaskPool, Task, TaskPool, block_on};
use bevy::transform::components::{GlobalTransform, Transform};
use nvengine_assets::{AlphaUse, Matcher, Part, Place, Skeleton, SkinnedModel};
use nvengine_loop::Stage;
use nvengine_render::{
    FaceNumbers, FigureState, InstanceId, ModelChanges, PlainPart, Shape, SkinModel, SkinState,
    StillToCome,
};
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer};
use nvengine_world::Portion;

use crate::backend::{Inbox, WgpuBackend};
use crate::draw::LATER;
use crate::surface::{self, FromOutside, MovesTexture, Own, SurfaceKey, SurfaceMaterial};

use self::own::{Face, Faces, Files, Loaders, Work};

/// The colour of a plain figure. It is a choice of this engine.
const PLAIN: Color = Color::srgb(0.68, 0.62, 0.54);

/// The bodies of so many people are taken away in one frame, as long as nobody new comes. Everybody has some dozens of entities, for
/// the parts and the bones, and a game that ends leaves a crowd behind.
const GO_IN_A_FRAME: usize = 4;

/// Everybody who is drawn.
#[derive(Resource)]
// state: presentation
struct Crowd {
    inbox: Inbox,
    figures: HashMap<InstanceId, Figure>,
    /// The bodies of those who are gone. Nobody sees them, and the people themselves are not in the world any more. The first who left
    /// is the next one.
    going: VecDeque<Figure>,
    /// By where the shape is in memory. What is kept here holds the shape, so no other one can be there.
    shapes: Shared<usize, DrawnShape>,
    fits: Shared<FitKey, Fitted>,
    /// By where the numbers of the face are in memory. They stay here too.
    shades: Shared<usize, DrawnShade>,
    /// What was drawn already. The first of its kind waits for its shaders and is not seen until they are there.
    ready: HashSet<Kind>,
}

/// Things that go with the last one who uses them.
struct Shared<K, V>(HashMap<K, Weak<V>>);

impl<K: Eq + Hash, V> Shared<K, V> {
    fn get(&mut self, key: K, make: impl FnOnce() -> V) -> Arc<V> {
        let known = self.0.get(&key).and_then(Weak::upgrade);
        known.unwrap_or_else(|| {
            let new = Arc::new(make());
            self.0.insert(key, Arc::downgrade(&new));
            new
        })
    }

    /// Forgets what nobody uses any more.
    fn tidy(&mut self) {
        self.0.retain(|_, one| one.strong_count() > 0);
    }
}

/// A shape of plain figures with what it is drawn with.
struct DrawnShape {
    /// It stays, so that its place in memory is no other one's.
    _shape: Arc<Shape>,
    mesh: Handle<Mesh>,
    material: Handle<SurfaceMaterial>,
}

/// The paths of a skeleton and a model, and where in memory it says what is changed in it.
#[derive(PartialEq, Eq, Hash)]
struct FitKey {
    skeleton: Arc<str>,
    model: Arc<str>,
    changes: Option<usize>,
}

/// What the numbers of a face do to the colours of a skin.
struct DrawnShade {
    _numbers: Arc<FaceNumbers>,
    /// Nothing, when they do nothing.
    picture: Option<Handle<Image>>,
}

/// A model on a skeleton, for everybody who has both.
struct Fitted {
    /// These keep the files loaded, and the changes where they are.
    _files: (Handle<Skeleton>, Handle<SkinnedModel>),
    _changes: Option<Arc<ModelChanges>>,
    _shade: Option<Arc<DrawnShade>>,
    parts: Vec<FittedPart>,
    /// Where the bones of the skeleton are at rest.
    rest: Vec<Affine3A>,
}

struct FittedPart {
    mesh: Handle<Mesh>,
    material: Handle<SurfaceMaterial>,
    binds: Handle<SkinnedMeshInverseBindposes>,
    /// The numbers of its bones in the skeleton.
    bones: Vec<u16>,
    throws_a_shadow: bool,
    /// Nothing says a light for somebody, so what asks for one gets its own.
    from_outside: Option<FromOutside>,
    /// Its texture moves with the time of the game.
    moves: Option<MovesTexture>,
    kind: Kind,
}

/// What Bevy makes the shaders of a part from. There are only a few.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each is something that a shader is made for"
)]
struct Kind {
    corners: Vec<MeshVertexAttributeId>,
    textured: bool,
    unlit: bool,
    double_sided: bool,
    alpha: Discriminant<AlphaUse>,
    surface: SurfaceKey,
    /// The colour of a face is on it.
    shaded: bool,
}

impl Kind {
    fn of(part: &Part, own: &Own, mesh: Option<&Mesh>) -> Self {
        let corners = mesh.into_iter().flat_map(Mesh::attributes);
        Self {
            corners: corners.map(|(attribute, _)| attribute.id).collect(),
            textured: part.colour.is_some() || own.colour.is_some(),
            shaded: own.shade.is_some(),
            unlit: part.look.unlit,
            double_sided: part.look.double_sided,
            alpha: discriminant(&part.look.alpha),
            surface: SurfaceKey::of(part),
        }
    }
}

/// Somebody who is drawn.
struct Figure {
    entity: Entity,
    state: FigureState,
    /// The state is another one than in the last frame. [`boxes::put`] is the last who has to do something about that.
    changed: bool,
    /// The parts of the plain figure, as long as it is seen.
    plain: Vec<(Entity, Arc<DrawnShape>, PlainPart)>,
    worn: Option<Worn>,
    coming: Option<Coming>,
}

/// A skin that is drawn.
struct Worn {
    skeleton: Arc<str>,
    models: Arc<[SkinModel]>,
    /// Each model with the entities of its parts.
    fits: Vec<(Arc<Fitted>, Vec<Entity>)>,
    /// The bones that move something, by their numbers in the skeleton.
    bones: BTreeMap<u16, Entity>,
    /// The first picture that it was in.
    seen: Option<u32>,
}

/// The files of a skin that are being loaded.
struct Coming {
    skeleton: (Arc<str>, Handle<Skeleton>),
    models: Arc<[SkinModel]>,
    files: Vec<Files>,
    /// What is worked out for this person alone, one for each model, as soon as the files are there.
    faces: Option<Task<Vec<Face>>>,
}

/// A bone of somebody.
#[derive(Component)]
// state: presentation
struct Bone;

/// The number of the last picture for which no shader was missing. The part of Bevy that draws writes it, and it can be behind
/// by some pictures when it draws in another thread.
#[derive(Resource, Clone, Default)]
// state: presentation
struct LastWhole(Arc<AtomicU32>);

/// Adds the systems that keep the figures up to date with this backend.
pub fn add(app: &mut App, backend: &WgpuBackend) {
    let whole = LastWhole::default();
    if let Some(drawing) = app.get_sub_app_mut(RenderApp) {
        drawing
            .insert_resource(whole.clone())
            .add_systems(Render, look_at_shaders.in_set(RenderSystems::Cleanup));
    }
    app.insert_resource(whole)
        .init_resource::<Portion>()
        .init_resource::<StillToCome>()
        .insert_resource(Crowd {
            inbox: backend.inbox(),
            figures: HashMap::new(),
            going: VecDeque::new(),
            shapes: Shared(HashMap::new()),
            fits: Shared(HashMap::new()),
            shades: Shared(HashMap::new()),
            ready: HashSet::new(),
        })
        .add_systems(
            Update,
            (was_seen, take, dress, stand).chain().after(Stage::Present),
        )
        // The places of the parts are known only then.
        .add_systems(
            PostUpdate,
            boxes::put.in_set(VisibilitySystems::CalculateBounds),
        );
}

fn look_at_shaders(
    cache: Res<'_, PipelineCache>,
    picture: Res<'_, FrameCount>,
    whole: Res<'_, LastWhole>,
) {
    if cache.waiting_pipelines().next().is_none() {
        whole.0.store(picture.0, Ordering::Relaxed);
    }
}

/// Notes which kinds of parts were in a picture for which no shader was missing. Every shader that a skin asked for in its
/// first picture is there then, and it asks for those of all its parts, because none is left out of that one.
fn was_seen(
    mut crowd: ResMut<'_, Crowd>,
    whole: Res<'_, LastWhole>,
    // Bevy counts on at the end of a frame, and then it draws. So this is the number of the last picture.
    picture: Res<'_, FrameCount>,
    eyes: Query<'_, '_, &VisibleEntities, With<SceneCamera>>,
) {
    let whole = whole.0.load(Ordering::Relaxed);
    let Crowd { figures, ready, .. } = &mut *crowd;
    let both = figures
        .values_mut()
        .filter(|figure| !figure.plain.is_empty());
    for worn in both.filter_map(|figure| figure.worn.as_mut()) {
        let mut meshes = eyes
            .iter()
            .flat_map(|seen| seen.get(TypeId::of::<Mesh3d>()));
        if worn.seen.is_none() && meshes.any(|seen| worn.parts().any(|part| part == *seen)) {
            worn.seen = Some(picture.0);
        }
        if worn.seen.is_some_and(|first| first <= whole) {
            let parts = worn.fits.iter().flat_map(|(fitted, _)| &fitted.parts);
            ready.extend(parts.map(|part| part.kind.clone()));
        }
    }
}

/// Whether somebody has a skin and is still the plain figure too.
pub fn is_both(world: &World) -> bool {
    let mut figures = world.resource::<Crowd>().figures.values();
    figures.any(|figure| figure.worn.is_some() && !figure.plain.is_empty())
}

impl Fitted {
    fn is_ready(&self, ready: &HashSet<Kind>) -> bool {
        self.parts.iter().all(|part| ready.contains(&part.kind))
    }
}

/// Takes in who came, who is another one than before, and who is gone. Who is gone is not seen from this frame on, also when the
/// body goes later. All of them have gone before somebody new comes, so nothing of a game is there in the next one.
fn take(mut commands: Commands<'_, '_>, mut crowd: ResMut<'_, Crowd>, mut loaders: Loaders<'_>) {
    let (changes, off) = crowd
        .inbox
        .with(|news| (std::mem::take(&mut news.figures), news.off));
    let crowd = &mut *crowd;
    if off {
        let there = crowd.figures.drain().map(|(_, figure)| figure);
        for figure in there.chain(crowd.going.drain(..)) {
            figure.leave(&mut commands);
        }
    }
    if changes.is_empty() && crowd.going.is_empty() && !off {
        return;
    }
    let is_new =
        |(id, state): (&InstanceId, &Option<_>)| state.is_some() && !crowd.figures.contains_key(id);
    let somebody_comes = changes.iter().any(is_new);
    for (id, state) in changes.into_iter().filter(|_| !off) {
        let known = crowd.figures.remove(&id);
        let Some(state) = state else {
            if let Some(figure) = known {
                commands.entity(figure.entity).insert(Visibility::Hidden);
                crowd.going.push_back(figure);
            }
            continue;
        };
        let mut figure = if let Some(known) = known {
            Figure { state, ..known }
        } else {
            let entity = commands.spawn((Transform::default(), Visibility::default()));
            Figure {
                entity: entity.id(),
                state,
                changed: true,
                plain: Vec::new(),
                worn: None,
                coming: None,
            }
        };
        figure.changed = true;
        if let Some(skin) = figure.asks(&mut commands) {
            let models = skin.models.iter();
            figure.coming = Some(Coming {
                files: models.map(|model| loaders.files(model)).collect(),
                skeleton: (Arc::clone(&skin.skeleton), loaders.skeleton(&skin.skeleton)),
                models: skin.models,
                faces: None,
            });
        }
        crowd.figures.insert(id, figure);
    }
    let going = crowd.going.len();
    let count = if somebody_comes {
        going
    } else {
        going.min(GO_IN_A_FRAME)
    };
    for figure in crowd.going.drain(..count) {
        figure.leave(&mut commands);
    }
    crowd.shapes.tidy();
    crowd.fits.tidy();
    crowd.shades.tidy();
}

impl Figure {
    /// Takes off what does not belong to the state, and gives the skin whose files are still to load. Until they are there,
    /// somebody with other clothes keeps the ones from before.
    fn asks(&mut self, commands: &mut Commands<'_, '_>) -> Option<SkinState> {
        let skin = self.state.skin.clone();
        let skin = skin.filter(|skin| !skin.models.is_empty());
        let is = |skeleton: &Arc<str>, models: &Arc<[SkinModel]>| {
            let skin = skin.as_ref();
            skin.is_some_and(|skin| (&skin.skeleton, &skin.models) == (skeleton, models))
        };
        self.coming
            .take_if(|coming| !is(&coming.skeleton.0, &coming.models));
        let worn = self.worn.as_ref();
        let done = worn.is_some_and(|worn| is(&worn.skeleton, &worn.models));
        // Another skeleton counts its bones in another way, and the pose is for that one.
        let skeleton = skin.as_ref().map(|skin| &skin.skeleton);
        if let Some(worn) = self.worn.take_if(|worn| skeleton != Some(&worn.skeleton)) {
            worn.take_off(commands);
        }
        skin.filter(|_| !done && self.coming.is_none())
    }

    fn leave(self, commands: &mut Commands<'_, '_>) {
        if let Some(worn) = self.worn {
            worn.take_off(commands);
        }
        commands.entity(self.entity).despawn();
    }
}

impl Worn {
    /// The entities of its parts.
    fn parts(&self) -> impl Iterator<Item = Entity> {
        self.fits.iter().flat_map(|(_, parts)| parts).copied()
    }

    fn take_off(self, commands: &mut Commands<'_, '_>) {
        let parts = self.fits.into_iter().flat_map(|(_, parts)| parts);
        for entity in parts.chain(self.bones.into_values()) {
            commands.entity(entity).despawn();
        }
    }
}

/// What a figure is made of.
#[derive(SystemParam)]
struct Workshop<'w> {
    skeletons: Res<'w, Assets<Skeleton>>,
    models: Res<'w, Assets<SkinnedModel>>,
    faces: Faces<'w>,
    images: ResMut<'w, Assets<Image>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<SurfaceMaterial>>,
    values: Res<'w, ViewBuffer>,
    binds: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    matcher: Matcher<'w>,
}

/// Puts on the skins whose files are there, as many as the portion of this frame allows, and takes the plain figure away from who
/// does not need it any more.
fn dress(
    mut commands: Commands<'_, '_>,
    mut crowd: ResMut<'_, Crowd>,
    mut workshop: Workshop<'_>,
    portion: Res<'_, Portion>,
    mut still_to_come: ResMut<'_, StillToCome>,
) {
    let Crowd {
        figures,
        shapes,
        fits,
        shades,
        ready,
        ..
    } = &mut *crowd;
    let is_limited = portion.is_limited();
    let portion = portion.begins();
    let (mut has_one, mut left) = (false, 0);
    for figure in figures.values_mut() {
        let coming = figure.coming.take_if(|coming| {
            // All faces are begun at once, also those of who is dressed in a later frame.
            let is_there = workshop.has(coming) && workshop.has_faces(coming, is_limited);
            let comes = is_there && !(has_one && portion.is_over());
            has_one |= comes;
            left += usize::from(!comes);
            comes
        });
        if let Some(mut coming) = coming {
            if let Some(before) = figure.worn.take() {
                before.take_off(&mut commands);
            }
            let models = coming.models.iter().zip(&coming.files);
            let mut faces = coming.faces.take().map(block_on).into_iter().flatten();
            let fits = models.map(|(model, files)| {
                let face = faces.next().unwrap_or_default();
                let changes = model.changes.as_ref();
                let key = FitKey {
                    skeleton: Arc::clone(&coming.skeleton.0),
                    model: Arc::clone(&model.path),
                    changes: changes.map(|changes| Arc::as_ptr(changes).addr()),
                };
                fits.get(key, || {
                    workshop.fit(shades, &coming.skeleton, (model, files), face)
                })
            });
            let fits: Vec<_> = fits.collect();
            let parts = fits.iter().map(|fitted| fitted.parts.len()).sum::<usize>();
            portion.costs(LATER * u32::try_from(parts).unwrap_or(u32::MAX));
            figure.worn = Some(Worn::on(&mut commands, figure.entity, coming, fits));
            figure.changed = true;
        }
        if figure.plain.is_empty() && !figure.changed {
            continue;
        }
        let skin = figure.worn.as_ref().is_some_and(|worn| {
            let mut fits = worn.fits.iter();
            worn.fits.iter().any(|(_, parts)| !parts.is_empty())
                && fits.all(|(fitted, _)| fitted.is_ready(ready))
        });
        let parts = figure.worn.iter().flat_map(Worn::parts);
        if skin && !figure.plain.is_empty() {
            for part in parts {
                commands.entity(part).remove::<NoFrustumCulling>();
            }
            for (part, ..) in figure.plain.drain(..) {
                commands.entity(part).despawn();
            }
        } else if !skin && figure.changed {
            // Bevy leaves out what the camera does not see, and what is left out asks for no shader.
            for part in parts {
                commands.entity(part).insert(NoFrustumCulling);
            }
            figure.show_plain(&mut commands, shapes, &mut workshop);
        }
    }
    if still_to_come.people != left {
        still_to_come.people = left;
    }
}

impl Figure {
    /// Shows the plain figure, or brings it up to date.
    fn show_plain(
        &mut self,
        commands: &mut Commands<'_, '_>,
        shapes: &mut Shared<usize, DrawnShape>,
        workshop: &mut Workshop<'_>,
    ) {
        let parts = &self.state.plain;
        let both = self.plain.iter().zip(parts.iter());
        let same = self.plain.len() == parts.len()
            && both.fold(true, |same, ((.., known), part)| {
                same && Arc::ptr_eq(&known.shape, &part.shape)
            });
        if !same {
            for (part, ..) in self.plain.drain(..) {
                commands.entity(part).despawn();
            }
            self.plain.extend(parts.iter().map(|part| {
                let shape = Arc::clone(&part.shape);
                let key = Arc::as_ptr(&shape).addr();
                let drawn = shapes.get(key, || workshop.shape(shape));
                let mesh = Mesh3d(drawn.mesh.clone());
                let looks = (mesh, MeshMaterial3d(drawn.material.clone()));
                let entity = commands.spawn((looks, stands(part), ChildOf(self.entity)));
                (entity.id(), drawn, part.clone())
            }));
            return;
        }
        for ((entity, _, known), part) in self.plain.iter_mut().zip(parts.iter()) {
            if known != part {
                commands.entity(*entity).insert(stands(part));
                known.clone_from(part);
            }
        }
    }
}

/// Where a part of a plain figure is in it.
fn stands(part: &PlainPart) -> Transform {
    Transform::from_translation(part.place).with_rotation(part.rotation)
}

impl Worn {
    /// The entities of a skin. [`stand`] says where its bones are, before anybody sees it.
    fn on(
        commands: &mut Commands<'_, '_>,
        figure: Entity,
        coming: Coming,
        fits: Vec<Arc<Fitted>>,
    ) -> Self {
        let mut bones = BTreeMap::new();
        let parts = fits.iter().flat_map(|fitted| &fitted.parts);
        for bone in parts.flat_map(|part| &part.bones) {
            let new = || commands.spawn((Bone, GlobalTransform::IDENTITY)).id();
            bones.entry(*bone).or_insert_with(new);
        }
        let mut part = |part: &FittedPart| {
            let skin = SkinnedMesh {
                inverse_bindposes: part.binds.clone(),
                joints: part.bones.iter().map(|bone| bones[bone]).collect(),
            };
            let mesh = Mesh3d(part.mesh.clone());
            let looks = (mesh, MeshMaterial3d(part.material.clone()));
            // The place of the part does not move its corners. It is there for the box around them.
            let place = (Transform::IDENTITY, ChildOf(figure));
            let around = (Aabb::default(), NoAutoAabb);
            let mut entity = commands.spawn((looks, skin, around, place));
            if let Some(moves) = &part.moves {
                entity.insert(moves.clone());
            }
            if !part.throws_a_shadow {
                entity.insert(NotShadowCaster);
            }
            if let Some(one) = part.from_outside {
                entity.insert(one);
            }
            entity.id()
        };
        let fits = fits.into_iter().map(|fitted| {
            let parts = fitted.parts.iter().map(&mut part).collect();
            (fitted, parts)
        });
        Self {
            fits: fits.collect(),
            seen: None,
            skeleton: coming.skeleton.0,
            models: coming.models,
            bones,
        }
    }
}

impl Workshop<'_> {
    /// Whether everything of a skin is there. Without a texture that is still on its way there would be a hole.
    fn has(&self, coming: &Coming) -> bool {
        let is_there = |texture: &Handle<Image>| self.images.contains(texture);
        let has = |files: &Files| {
            let textures = files.textures.iter().map(|(_, texture)| texture);
            let model = self.models.get(&files.model).is_some_and(|model| {
                let mut textures = model.parts.iter().flat_map(surface::images);
                textures.all(is_there)
            });
            model && textures.into_iter().all(is_there) && self.faces.has(files)
        };
        self.skeletons.contains(&coming.skeleton.1) && coming.files.iter().all(has)
    }

    /// Whether the faces of a skin are worked out, once all of its files are there. That is done beside the frames. Where frames
    /// have no limit it is there when somebody asks, because a picture has to be the same in every run.
    fn has_faces(&self, coming: &mut Coming, is_limited: bool) -> bool {
        if !coming.files.iter().any(Files::has_face) {
            return true;
        }
        let task = coming.faces.get_or_insert_with(|| {
            let none = ModelChanges::default();
            let models = coming.models.iter().zip(&coming.files);
            let work = models.map(|(body, files)| {
                let changes = body.changes.as_deref().unwrap_or(&none);
                let model = self.models.get(&files.model);
                let work = |model| self.faces.work(files, changes, model, &self.meshes);
                model.map_or_default(work)
            });
            let work: Vec<_> = work.collect();
            let pool = AsyncComputeTaskPool::get_or_init(TaskPool::default);
            pool.spawn(async move { work.into_iter().map(Work::does).collect() })
        });
        !is_limited || task.is_finished()
    }

    /// Puts a model on a skeleton, with what is changed in it. All of the files are there.
    fn fit(
        &mut self,
        shades: &mut Shared<usize, DrawnShade>,
        (skeleton_path, bones): &(Arc<str>, Handle<Skeleton>),
        (body, files): (&SkinModel, &Files),
        Face { mesh, picture }: Face,
    ) -> Fitted {
        let skeleton = self.skeletons.get(bones).expect("the skeleton is there");
        let model = self.models.get(&files.model).expect("the model is there");
        let none = ModelChanges::default();
        let changes = body.changes.as_deref().unwrap_or(&none);
        let head = changes.on_head.as_deref();
        let fit = self
            .matcher
            .fit((skeleton_path, skeleton), (&body.path, model), head);
        let shade = changes.shade.as_ref().map(|(parts, numbers)| {
            let key = Arc::as_ptr(numbers).addr();
            let shade = shades.get(key, || DrawnShade {
                picture: picture.map(|picture| self.images.add(picture)),
                _numbers: Arc::clone(numbers),
            });
            (parts, shade)
        });
        let shown = own::shown(&model.names, changes.without.as_deref());
        let (shaped, mut mesh) = mesh.unzip();
        let mut parts = Vec::new();
        let all = model.parts.iter().zip(&model.names).zip(fit.parts);
        for (at, ((part, name), fit)) in all.enumerate() {
            if !shown[at] || !surface::is_seen(part) {
                continue;
            }
            let shade = shade.as_ref();
            let shade = shade.filter(|(parts, _)| own::is_of(parts, name, part));
            let own = Own {
                colour: files.texture(name, part),
                tint: changes.tint,
                shade: shade.and_then(|(_, shade)| shade.picture.clone()),
            };
            let mesh = mesh.take_if(|_| shaped == Some(at));
            let mesh = mesh.map(|mesh| self.meshes.add(mesh));
            let mesh = mesh.unwrap_or_else(|| part.mesh.clone());
            parts.push(FittedPart {
                kind: Kind::of(part, &own, self.meshes.get(&mesh)),
                mesh,
                material: self
                    .materials
                    .add(surface::of_person(part, own, &self.values)),
                binds: self.binds.add(SkinnedMeshInverseBindposes::from(fit.binds)),
                bones: fit.bones,
                throws_a_shadow: surface::throws_a_shadow(part),
                from_outside: FromOutside::of(part),
                moves: MovesTexture::of(part),
            });
        }
        let rest = skeleton.places(&skeleton.rest());
        Fitted {
            parts,
            rest: rest.iter().map(Place::affine).collect(),
            _files: (bones.clone(), files.model.clone()),
            _changes: body.changes.clone(),
            _shade: shade.map(|(_, shade)| shade),
        }
    }

    fn shape(&mut self, shape: Arc<Shape>) -> DrawnShape {
        let corners = shape.triangles.as_flattened().to_vec();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, shape.points.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, shape.normals.clone())
        .with_inserted_indices(Indices::U16(corners));
        let plain = StandardMaterial {
            base_color: PLAIN,
            ..surface::plain()
        };
        DrawnShape {
            mesh: self.meshes.add(mesh),
            material: self.materials.add(surface::in_place(plain, &self.values)),
            _shape: shape,
        }
    }
}

/// Puts everybody who changed where the frame says, with their bones.
fn stand(
    mut crowd: ResMut<'_, Crowd>,
    mut places: Query<'_, '_, &mut Transform>,
    mut bones: Query<'_, '_, &mut GlobalTransform, (With<Bone>, Without<Transform>)>,
) {
    for figure in crowd.figures.values_mut() {
        if !figure.changed {
            continue;
        }
        let FigureState {
            place,
            rotation,
            skin,
            ..
        } = &figure.state;
        if let Ok(mut there) = places.get_mut(figure.entity) {
            *there = Transform::from_translation(*place).with_rotation(*rotation);
        }
        let (Some(worn), Some(SkinState { bones: pose, .. })) = (&figure.worn, skin) else {
            continue;
        };
        let figure = Affine3A::from_rotation_translation(*rotation, *place);
        let rest = worn.fits.first();
        let rest = rest.map_or(&[][..], |(fitted, _)| &fitted.rest);
        for (number, entity) in &worn.bones {
            let number = usize::from(*number);
            let bone = pose.get(number).filter(|bone| bone.is_finite());
            let bone = bone.or_else(|| rest.get(number)).copied();
            if let Ok(mut there) = bones.get_mut(*entity) {
                *there = (figure * bone.unwrap_or_default()).into();
            }
        }
    }
}

mod boxes;
mod own;
#[cfg(test)]
mod tests;
