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
use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::Hash;
use std::mem::{Discriminant, discriminant};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Weak};

use bevy::app::{App, Update};
use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::visibility::{
    DynamicSkinnedMeshBounds, NoFrustumCulling, Visibility, VisibleEntities,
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
use bevy::transform::components::{GlobalTransform, Transform};
use nvengine_assets::{AlphaUse, AssetLoader, Matcher, Part, Place, Skeleton, SkinnedModel};
use nvengine_loop::Stage;
use nvengine_render::{FigureState, InstanceId, PlainPart, Shape, SkinState};
use nvengine_wgpu_seam::{SceneCamera, ViewBuffer};

use crate::backend::{Inbox, WgpuBackend};
use crate::surface::{self, SurfaceKey, SurfaceMaterial};

/// The colour of a plain figure. It is a choice of this engine.
const PLAIN: Color = Color::srgb(0.68, 0.62, 0.54);

/// Everybody who is drawn.
#[derive(Resource)]
// state: presentation
struct Crowd {
    inbox: Inbox,
    figures: HashMap<InstanceId, Figure>,
    /// By where the shape is in memory. What is kept here holds the shape, so no other one can be there.
    shapes: Shared<usize, DrawnShape>,
    /// By the paths of a skeleton and a model.
    fits: Shared<[Arc<str>; 2], Fitted>,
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

/// A model on a skeleton, for everybody who has both.
struct Fitted {
    /// These keep the files loaded.
    _files: (Handle<Skeleton>, Handle<SkinnedModel>),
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
    kind: Kind,
}

/// What Bevy makes the shaders of a part from. There are only a few.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Kind {
    corners: Vec<MeshVertexAttributeId>,
    textured: bool,
    unlit: bool,
    double_sided: bool,
    alpha: Discriminant<AlphaUse>,
    surface: SurfaceKey,
}

impl Kind {
    fn of(part: &Part, mesh: Option<&Mesh>) -> Self {
        let corners = mesh.into_iter().flat_map(Mesh::attributes);
        Self {
            corners: corners.map(|(attribute, _)| attribute.id).collect(),
            textured: part.colour.is_some(),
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
    /// The state is another one than in the last frame.
    changed: bool,
    /// The parts of the plain figure, as long as it is seen.
    plain: Vec<(Entity, Arc<DrawnShape>, PlainPart)>,
    worn: Option<Worn>,
    coming: Option<Coming>,
}

/// A skin that is drawn.
struct Worn {
    skeleton: Arc<str>,
    models: Arc<[Arc<str>]>,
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
    models: Arc<[Arc<str>]>,
    handles: Vec<Handle<SkinnedModel>>,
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
        .insert_resource(Crowd {
            inbox: backend.inbox(),
            figures: HashMap::new(),
            shapes: Shared(HashMap::new()),
            fits: Shared(HashMap::new()),
            ready: HashSet::new(),
        })
        .add_systems(
            Update,
            (was_seen, take, dress, stand).chain().after(Stage::Present),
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

/// Takes in who came, who is another one than before, and who is gone.
fn take(
    mut commands: Commands<'_, '_>,
    mut crowd: ResMut<'_, Crowd>,
    mut skeletons: AssetLoader<'_, Skeleton>,
    mut models: AssetLoader<'_, SkinnedModel>,
) {
    let (changes, off) = crowd
        .inbox
        .with(|news| (std::mem::take(&mut news.figures), news.off));
    let crowd = &mut *crowd;
    if off {
        for (_, figure) in crowd.figures.drain() {
            figure.leave(&mut commands);
        }
    }
    if changes.is_empty() && !off {
        return;
    }
    for (id, state) in changes.into_iter().filter(|_| !off) {
        let known = crowd.figures.remove(&id);
        let Some(state) = state else {
            if let Some(figure) = known {
                figure.leave(&mut commands);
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
            let paths = skin.models.iter();
            figure.coming = Some(Coming {
                skeleton: (
                    Arc::clone(&skin.skeleton),
                    skeletons.load(&skin.skeleton, ()),
                ),
                handles: paths.map(|model| models.load(model, ())).collect(),
                models: skin.models,
            });
        }
        crowd.figures.insert(id, figure);
    }
    crowd.shapes.tidy();
    crowd.fits.tidy();
}

impl Figure {
    /// Takes off what does not belong to the state, and gives the skin whose files are still to load. Until they are there,
    /// somebody with other clothes keeps the ones from before.
    fn asks(&mut self, commands: &mut Commands<'_, '_>) -> Option<SkinState> {
        let skin = self.state.skin.clone();
        let skin = skin.filter(|skin| !skin.models.is_empty());
        let is = |skeleton: &Arc<str>, models: &Arc<[Arc<str>]>| {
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
    images: Res<'w, Assets<Image>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<SurfaceMaterial>>,
    values: Res<'w, ViewBuffer>,
    binds: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    matcher: Matcher<'w>,
}

/// Puts on every skin whose files are there, and takes the plain figure away from who does not need it any more.
fn dress(mut commands: Commands<'_, '_>, mut crowd: ResMut<'_, Crowd>, mut workshop: Workshop<'_>) {
    let Crowd {
        figures,
        shapes,
        fits,
        ready,
        ..
    } = &mut *crowd;
    for figure in figures.values_mut() {
        if let Some(coming) = figure.coming.take_if(|coming| workshop.has(coming)) {
            if let Some(before) = figure.worn.take() {
                before.take_off(&mut commands);
            }
            let models = coming.models.iter().zip(&coming.handles);
            let fits = models.map(|(path, model)| {
                let key = [Arc::clone(&coming.skeleton.0), Arc::clone(path)];
                fits.get(key, || workshop.fit(&coming.skeleton, (path, model)))
            });
            let fits = fits.collect();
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
            let mut entity = commands.spawn((looks, skin, DynamicSkinnedMeshBounds, place));
            if !part.throws_a_shadow {
                entity.insert(NotShadowCaster);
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
        let has = |handle| {
            self.models.get(handle).is_some_and(|model| {
                let mut images = model.parts.iter().flat_map(surface::images);
                images.all(|image| self.images.contains(image))
            })
        };
        self.skeletons.contains(&coming.skeleton.1) && coming.handles.iter().all(has)
    }

    /// Puts a model on a skeleton. Both are there.
    fn fit(
        &mut self,
        (skeleton_path, bones): &(Arc<str>, Handle<Skeleton>),
        (model_path, body): (&str, &Handle<SkinnedModel>),
    ) -> Fitted {
        let skeleton = self.skeletons.get(bones).expect("the skeleton is there");
        let model = self.models.get(body).expect("the model is there");
        let fit = self
            .matcher
            .fit((skeleton_path, skeleton), (model_path, model));
        let parts = model.parts.iter().zip(fit.parts);
        let parts = parts.filter(|(part, _)| surface::is_seen(part));
        let parts = parts.map(|(part, fit)| FittedPart {
            kind: Kind::of(part, self.meshes.get(&part.mesh)),
            mesh: part.mesh.clone(),
            material: self.materials.add(surface::of_part(part, &self.values)),
            binds: self.binds.add(SkinnedMeshInverseBindposes::from(fit.binds)),
            bones: fit.bones,
            throws_a_shadow: surface::throws_a_shadow(part),
        });
        let rest = skeleton.places(&skeleton.rest());
        Fitted {
            parts: parts.collect(),
            rest: rest.iter().map(Place::affine).collect(),
            _files: (bones.clone(), body.clone()),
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
        if !std::mem::take(&mut figure.changed) {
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

#[cfg(test)]
mod tests;
