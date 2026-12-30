// SPDX-License-Identifier: GPL-3.0-only

//! The plants that are drawn: all of a kind in one buffer, in patches of plants that are near each other.
//!
//! A patch is one entity for each part of its shape. All patches of a kind have the same material and one of a few meshes, so the
//! graphics card draws them together. A cell that comes or goes takes pages of the buffer or gives them back, and all others stay
//! where they are.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::camera::primitives::Aabb;
use bevy::camera::visibility::{NoAutoAabb, Visibility};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Query, Res, ResMut, SystemParam};
use bevy::ecs::world::{FromWorld, World};
use bevy::image::Image;
use bevy::light::NotShadowCaster;
use bevy::math::{Rect, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d, MeshTag};
use bevy::pbr::MeshMaterial3d;
use bevy::render::storage::ShaderBuffer;
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_assets::{AssetLoader, AssetReport, Edges, Model, TextureKind};
use nvengine_render::place::{PlaceFrame, Shared, TreeState, TreesState, TuftState};
use nvengine_render::{CellId, Scene};
use nvengine_settings::Settings;
use nvengine_wgpu_seam::{ViewBuffer, WALLS};

use crate::material::{Numbers, PlantMaterial};
use crate::settings::{Foliage, distance};
use crate::shape::Shape;
use crate::stand::{PATCH, Patch, Plant, Stand, patches};
use crate::thin::{COPIES, enough};
use crate::wind::Wind;

/// So many patches are laid in a frame at most. A cell full of grass comes over some frames, long before it is near.
const AT_ONCE: usize = 48;
/// The buffer of a kind has room for so many patches at first, and for twice as many whenever it is full.
const ROOM: usize = 32;

/// What is drawn as one kind.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum KindId {
    /// A grass.
    Grass(FormId),
    /// The trees of a record with one part of a picture. The numbers are the bits of its sides.
    Tree(FormId, Arc<str>, [u32; 4]),
}

/// The plants of a cell that nobody has laid yet.
#[derive(Debug, Clone)]
enum Waiting {
    Tufts(Shared<[TuftState]>),
    Trees(Vec<TreeState>),
}

/// All plants of a kind.
#[derive(Debug)]
struct Kind {
    /// The model on its way, or nothing for a tree.
    model: Option<(Arc<str>, Handle<Model>)>,
    /// What stands there, when it is known.
    drawn: Option<Drawn>,
    /// How long one swing takes, in seconds.
    period: f32,
    /// By what the colours of its picture are multiplied.
    bright: f32,
    waiting: BTreeMap<CellId, Waiting>,
    /// The patches that wait until they are laid.
    ready: Vec<(CellId, Patch)>,
    laid: BTreeMap<CellId, Vec<Laid>>,
    /// The pages of the buffer, each with a patch, and those that are free.
    stands: Vec<Stand>,
    free: Vec<usize>,
    /// The buffer has yet to get the last changes.
    is_changed: bool,
    buffer: Handle<ShaderBuffer>,
}

/// A shape with all that is needed to draw it.
#[derive(Debug)]
struct Drawn {
    reach: Vec2,
    parts: Vec<DrawnPart>,
}

#[derive(Debug)]
struct DrawnPart {
    /// One mesh for each number of [`COPIES`].
    meshes: [Handle<Mesh>; COPIES.len()],
    material: Handle<PlantMaterial>,
    /// Its [`Numbers`].
    numbers: Handle<ShaderBuffer>,
    cut: f32,
    edges: Rect,
}

/// A patch in the scene.
#[derive(Debug)]
struct Laid {
    page: usize,
    plants: usize,
    bounds: Aabb,
    /// One for each part.
    entities: Vec<Entity>,
    /// Which of its meshes is drawn.
    shown: Option<usize>,
}

/// A patch of plants with one part of its shape.
#[derive(Component, Debug)]
// state: presentation
pub struct Drawing;

/// All plants that are drawn, and the wind in them.
#[derive(Resource, Debug)]
// state: presentation
pub struct Field {
    kinds: BTreeMap<KindId, Kind>,
    wind: Wind,
    buffer: Handle<ShaderBuffer>,
}

impl FromWorld for Field {
    fn from_world(world: &mut World) -> Self {
        let wind = Wind::default();
        let mut buffers = world.resource_mut::<Assets<ShaderBuffer>>();
        Self {
            kinds: BTreeMap::new(),
            wind,
            buffer: buffers.add(moment(wind, wind, Vec3::ZERO)),
        }
    }
}

impl Field {
    /// Whether every plant of the scene is drawn. A loading screen can wait for it.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        let kinds = self.kinds.values();
        kinds
            .into_iter()
            .all(|kind| kind.waiting.is_empty() && kind.ready.is_empty())
    }

    /// How many plants there are, near and far.
    #[must_use]
    pub fn plants(&self) -> usize {
        let laid = self.kinds.values().flat_map(|kind| kind.laid.values());
        laid.flatten().map(|laid| laid.plants).sum()
    }
}

/// The numbers of `Moment` in `stand.wesl`, in the same order: the wind now and in the frame before, and from where the plants are
/// seen.
fn moment(now: Wind, before: Wind, eye: Vec3) -> ShaderBuffer {
    let eye = [eye.extend(0.0).to_array()];
    let numbers = [now.numbers().as_slice(), &before.numbers(), &eye].concat();
    ShaderBuffer::new(numbers, RenderAssetUsages::default())
}

/// What the plants are made of.
#[derive(SystemParam)]
pub struct Store<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<PlantMaterial>>,
    buffers: ResMut<'w, Assets<ShaderBuffer>>,
    models: Res<'w, Assets<Model>>,
    pictures: AssetLoader<'w, Image>,
    report: Res<'w, AssetReport>,
    view: Res<'w, ViewBuffer>,
}

/// Takes what is new in the scene.
pub fn take(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    mut field: ResMut<'_, Field>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut models: AssetLoader<'_, Model>,
) {
    let PlaceFrame { grasses, trees, .. } = &scene.frame().place;
    let kinds = &mut field.kinds;
    for id in grasses.changed() {
        let kind = KindId::Grass(id.kind);
        if let Some(kind) = kinds.get_mut(&kind) {
            kind.forget(id.cell, &mut commands);
        }
        let Some(state) = grasses.current(id) else {
            continue;
        };
        let kind = kinds.entry(kind).or_insert_with(|| {
            let model = models.load(&state.model, ());
            Kind::new(Some((Arc::clone(&state.model), model)), &mut buffers)
        });
        kind.period = state.period;
        kind.waiting
            .insert(id.cell, Waiting::Tufts(state.tufts.clone()));
    }
    for id in trees.changed() {
        for (kind_id, kind) in kinds.iter_mut() {
            if matches!(kind_id, KindId::Tree(record, ..) if *record == id.kind) {
                kind.forget(id.cell, &mut commands);
            }
        }
        let Some(TreesState {
            picture,
            bright,
            trees,
        }) = trees.current(id)
        else {
            continue;
        };
        let mut parts = BTreeMap::<[u32; 4], Vec<TreeState>>::new();
        for tree in &**trees {
            let Rect { min, max } = tree.part;
            let part = [min.x, min.y, max.x, max.y].map(f32::to_bits);
            parts.entry(part).or_default().push(*tree);
        }
        for (part, trees) in parts {
            let kind_id = KindId::Tree(id.kind, Arc::clone(picture), part);
            let kind = kinds
                .entry(kind_id)
                .or_insert_with(|| Kind::new(None, &mut buffers));
            kind.period = crate::settings::TREE_PERIOD;
            kind.bright = *bright;
            kind.waiting.insert(id.cell, Waiting::Trees(trees));
        }
    }

    kinds.retain(|_, kind| !kind.is_gone());
}

/// Finds the shape of the kinds that have none yet, as soon as its files are there.
pub fn find(mut field: ResMut<'_, Field>, mut store: Store<'_>) {
    let Field { kinds, buffer, .. } = &mut *field;
    for (id, kind) in kinds.iter_mut().filter(|(_, kind)| kind.drawn.is_none()) {
        kind.drawn = kind.find(id, buffer, &mut store);
    }
}

/// Lays some of the plants that wait.
pub fn lay(
    mut commands: Commands<'_, '_>,
    mut field: ResMut<'_, Field>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut materials: ResMut<'_, Assets<PlantMaterial>>,
) {
    let mut left = AT_ONCE;
    for (id, kind) in &mut field.kinds {
        let casts = matches!(id, KindId::Tree(..));
        kind.lay(
            casts,
            &mut left,
            &mut commands,
            &mut buffers,
            &mut materials,
        );
    }
}

impl Kind {
    fn new(model: Option<(Arc<str>, Handle<Model>)>, buffers: &mut Assets<ShaderBuffer>) -> Self {
        Self {
            model,
            drawn: None,
            period: 0.0,
            bright: 1.0,
            waiting: BTreeMap::new(),
            ready: Vec::new(),
            laid: BTreeMap::new(),
            stands: vec![[0; 8]; ROOM * PATCH],
            free: (0..ROOM).rev().collect(),
            is_changed: true,
            buffer: buffers.reserve_handle(),
        }
    }

    /// Whether nothing of it is in the scene any more.
    fn is_gone(&self) -> bool {
        self.waiting.is_empty() && self.ready.is_empty() && self.laid.is_empty()
    }

    /// The plants of a cell go.
    fn forget(&mut self, cell: CellId, commands: &mut Commands<'_, '_>) {
        self.waiting.remove(&cell);
        self.ready.retain(|(of, _)| *of != cell);
        for laid in self.laid.remove(&cell).into_iter().flatten() {
            self.free.push(laid.page);
            for entity in laid.entities {
                commands.entity(entity).despawn();
            }
        }
    }

    /// The shape of the kind, as soon as its files are there. One that nobody can draw has no parts, and the report of the files
    /// has the reason.
    fn find(
        &self,
        id: &KindId,
        wind: &Handle<ShaderBuffer>,
        store: &mut Store<'_>,
    ) -> Option<Drawn> {
        let shape = match (id, &self.model) {
            (KindId::Tree(_, picture, part), _) => {
                let edges = Edges {
                    across: false,
                    down: false,
                };
                let picture = store.pictures.load(picture, TextureKind::colours(edges));
                let [left, top, right, bottom] = part.map(f32::from_bits);
                Shape::crossed(picture, Rect::new(left, top, right, bottom))
            }
            (KindId::Grass(_), Some((path, model))) => {
                // What stands in for a missing model would stand there some thousand times.
                if store
                    .report
                    .problems()
                    .any(|problem| is_same(&problem.path, path))
                {
                    Shape {
                        parts: Vec::new(),
                        reach: Vec2::ZERO,
                    }
                } else {
                    let model = store.models.get(model)?;
                    let is_there = |part: &nvengine_assets::Part| store.meshes.contains(&part.mesh);
                    if !model.parts.iter().all(is_there) {
                        return None;
                    }
                    Shape::of(model, &store.meshes)
                }
            }
            (KindId::Grass(_), None) => return None,
        };
        let parts = shape.parts.iter().map(|part| {
            let numbers = store.buffers.reserve_handle();
            DrawnPart {
                meshes: COPIES.map(|copies| store.meshes.add(part.copies(copies))),
                material: store.materials.add(PlantMaterial {
                    view: store.view.0.clone(),
                    wind: wind.clone(),
                    kind: numbers.clone(),
                    stands: self.buffer.clone(),
                    picture: part.picture.clone(),
                    walls: WALLS,
                }),
                numbers,
                cut: part.cut,
                edges: part.edges(),
            }
        });
        Some(Drawn {
            reach: shape.reach,
            parts: parts.collect(),
        })
    }

    /// Lays some of the plants that wait.
    fn lay(
        &mut self,
        casts: bool,
        left: &mut usize,
        commands: &mut Commands<'_, '_>,
        buffers: &mut Assets<ShaderBuffer>,
        materials: &mut Assets<PlantMaterial>,
    ) {
        let Some(drawn) = &self.drawn else { return };
        // What nobody can draw needs no place.
        if drawn.parts.is_empty() {
            self.waiting.clear();
            return;
        }
        while self.ready.len() < *left
            && let Some((cell, plants)) = self.waiting.pop_first()
        {
            // The leaves move a little beyond the shape.
            let reach = drawn.reach + 0.1;
            let made = match plants {
                Waiting::Tufts(tufts) => patches(tufts.iter().map(Plant::from), reach),
                Waiting::Trees(trees) => patches(trees.iter().map(Plant::from), reach),
            };
            self.ready
                .extend(made.into_iter().map(|patch| (cell, patch)));
        }
        let count = self.ready.len().min(*left);
        *left -= count;
        for (cell, patch) in self.ready.drain(..count) {
            let page = self.free.pop().unwrap_or_else(|| {
                let pages = self.stands.len() / PATCH;
                self.stands.resize(pages * 2 * PATCH, [0; 8]);
                self.free.extend((pages + 1..pages * 2).rev());
                // Until the new buffer is there, the material goes on with the old one, where the others have the same pages.
                self.buffer = buffers.reserve_handle();
                for part in &drawn.parts {
                    if let Some(mut material) = materials.get_mut(&part.material) {
                        material.stands = self.buffer.clone();
                    }
                }
                pages
            });
            let first = page * PATCH;
            self.stands[first..first + PATCH].copy_from_slice(&patch.stands);
            self.is_changed = true;
            let middle = Vec3::from(patch.bounds.center);
            let around = Aabb {
                center: bevy::math::Vec3A::ZERO,
                half_extents: patch.bounds.half_extents,
            };
            let entities = drawn.parts.iter().map(|part| {
                let mut entity = commands.spawn((
                    Drawing,
                    Mesh3d(part.meshes[0].clone()),
                    MeshMaterial3d(part.material.clone()),
                    MeshTag::new(u32::try_from(first).unwrap_or(u32::MAX)),
                    Transform::from_translation(middle),
                    around,
                    NoAutoAabb,
                    // The next system says what is drawn of it.
                    Visibility::Hidden,
                ));
                if !casts {
                    entity.insert(NotShadowCaster);
                }
                entity.id()
            });
            let laid = Laid {
                page,
                plants: patch.plants,
                bounds: patch.bounds,
                entities: entities.collect(),
                shown: None,
            };
            self.laid.entry(cell).or_default().push(laid);
        }
        if self.is_changed {
            self.is_changed = false;
            let stands = ShaderBuffer::new(self.stands.clone(), RenderAssetUsages::RENDER_WORLD);
            buffers
                .insert(&self.buffer, stands)
                .expect("the buffer is there for as long as its kind");
        }
    }

    /// What all parts of the shape have in common.
    fn numbers(&self, id: &KindId, [now, before]: [Duration; 2], look: Look) -> Numbers {
        let drawn = self.drawn.as_ref();
        let turn = |time: Duration| {
            if self.period <= 0.0 {
                return 0.0;
            }
            #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
            let turn = (time.as_secs_f64() / f64::from(self.period)).fract() as f32;
            turn
        };
        let is_tree = matches!(id, KindId::Tree(..));
        let sways = is_tree || self.period > 0.0;
        let form = if is_tree { Form::TREE } else { Form::GRASS };
        let Look { distance, foliage } = look;
        Numbers {
            height: drawn.map_or(1.0, |drawn| drawn.reach.y),
            turns: [turn(now), turn(before)],
            lean: if sways { form.lean } else { 0.0 },
            distance: if is_tree { EVERYWHERE } else { distance },
            flutter: if sways { form.flutter } else { 0.0 },
            round: form.round,
            soft: form.soft,
            cut: 0.5,
            edges: Rect::default(),
            through: foliage.through(),
            dark: foliage.dark() * form.dark,
            bright: self.bright,
        }
    }
}

/// What the player chose.
#[derive(Debug, Clone, Copy)]
struct Look {
    distance: f32,
    foliage: Foliage,
}

/// Trees come and go with their cells, whatever the player says of grass.
const EVERYWHERE: f32 = 1.0e9;

/// How grass and trees differ. All of it is a choice of this engine.
struct Form {
    lean: f32,
    flutter: f32,
    round: f32,
    soft: f32,
    dark: f32,
}

impl Form {
    const GRASS: Self = Self {
        lean: 1.0,
        flutter: 0.02,
        round: 0.0,
        soft: 0.75,
        dark: 1.0,
    };
    const TREE: Self = Self {
        lean: 0.07,
        flutter: 0.12,
        round: 0.8,
        soft: 0.75,
        dark: 0.4,
    };
}

/// Whether both are the path of the same file. A record can have it in any case and with either separator.
fn is_same(one: &str, other: &str) -> bool {
    let spelled = |path: &str| path.replace('\\', "/").to_ascii_lowercase();
    spelled(one) == spelled(other)
}

/// Lets the wind blow, and draws no more of the grass than can be seen from here.
pub fn blow(
    scene: Res<'_, Scene>,
    settings: Res<'_, Settings>,
    mut field: ResMut<'_, Field>,
    mut buffers: ResMut<'_, Assets<ShaderBuffer>>,
    mut drawings: Query<'_, '_, (&mut Mesh3d, &mut Visibility), With<Drawing>>,
) {
    let frame = scene.frame();
    let place = &frame.place;
    let camera = Vec2::new(frame.camera.place.x, frame.camera.place.z);
    let look = Look {
        distance: distance(&settings),
        foliage: Foliage::chosen(&settings),
    };
    let field = &mut *field;
    let before = field.wind;
    field.wind = before.next(place.wind, place.time);
    buffers
        .insert(
            &field.buffer,
            moment(field.wind, before, frame.camera.place),
        )
        .expect("the buffer is there for as long as the field");
    for (id, kind) in &mut field.kinds {
        let numbers = kind.numbers(id, [field.wind.time, before.time], look);
        let Some(drawn) = &kind.drawn else { continue };
        for part in &drawn.parts {
            let numbers = Numbers {
                cut: part.cut,
                edges: part.edges,
                ..numbers
            };
            buffers
                .insert(&part.numbers, numbers.buffer())
                .expect("the buffer is there for as long as its part");
        }
        for laid in kind.laid.values_mut().flatten() {
            let half = Vec2::new(laid.bounds.half_extents.x, laid.bounds.half_extents.z);
            let middle = Vec2::new(laid.bounds.center.x, laid.bounds.center.z);
            let away = ((camera - middle).abs() - half).max(Vec2::ZERO).length();
            let shown = enough(laid.plants, away, numbers.distance);
            if shown == laid.shown {
                continue;
            }
            for (part, entity) in drawn.parts.iter().zip(&laid.entities) {
                // One that was laid in this frame is there from the next one on.
                let Ok((mut mesh, mut visibility)) = drawings.get_mut(*entity) else {
                    continue;
                };
                *visibility = match shown {
                    Some(step) => {
                        mesh.0 = part.meshes[step].clone();
                        Visibility::Inherited
                    }
                    None => Visibility::Hidden,
                };
                laid.shown = shown;
            }
        }
    }
}
