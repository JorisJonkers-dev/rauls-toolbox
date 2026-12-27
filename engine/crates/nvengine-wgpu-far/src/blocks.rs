// SPDX-License-Identifier: GPL-3.0-only

//! The blocks of far land that are drawn: one entity for each part.
//!
//! The list changes only when the scene has another block, and the look of a part only when the near cells reach under it or
//! leave it. So a frame in which the camera turns or walks inside of a cell does nothing here.

use std::collections::{BTreeMap, BTreeSet};

use bevy::asset::{AssetId, Assets, Handle};
use bevy::camera::primitives::MeshAabb;
use bevy::camera::visibility::Visibility;
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::system::{Commands, Res, ResMut, SystemParam};
use bevy::image::Image;
use bevy::light::NotShadowCaster;
use bevy::math::{Rect, Vec2, Vec3, Vec3Swizzles};
use bevy::mesh::{Mesh, Mesh3d, MeshTag};
use bevy::pbr::MeshMaterial3d;
use bevy::transform::components::Transform;
use nvdata_lod::names::is_of_far_lights;
use nvengine_assets::material::TextureRole;
use nvengine_assets::{AlphaUse, AssetLoader, Edges, Model, Part, SEGMENT, TextureKind};
use nvengine_render::Scene;
use nvengine_render::place::{FarBlockState, FarId, PlaceFrame};
use nvengine_wgpu_seam::ViewBuffer;
use nvengine_world::axes::to_bevy;

use crate::material::{FarMaterial, Look};
use crate::near::NearGround;
use crate::rim::Land;
use crate::twins::NearThings;

/// The side of a cell in the unit of a plugin.
pub const CELL: f32 = 4096.0;
/// The side of a block of far things in cells. Each of its cells has a segment: row `game-object-block-segments` of
/// `notices/lodwright-rs/provenance/rows/`.
const SIDE: u8 = 4;
/// Where the alpha below which nothing is drawn stands in the tag of a part. Below it is one bit for each cell of the block, which
/// is on when the near things of the cell are drawn.
const HOLES: u32 = 16;
/// The alpha below which nothing of a far thing or a far tree is drawn: 0.3, of 255. Their files ask for none, but the picture that
/// they share has alpha, and a tree without it is a black board. The number is a choice of this engine: with a half the thin parts
/// of masts are gone far away, where the smaller copies of the picture mix them with what is empty. What the game takes is a
/// `[hypothesis]`.
pub const FAINT: u8 = 77;

/// A picture that is there once and does not repeat, as the kinds of pictures in the head of `far` of `nvengine-places` say.
pub const ONCE: Edges = Edges {
    across: false,
    down: false,
};

/// A part of a block. A test can count them.
#[derive(Component, Debug)]
// state: presentation
pub struct Drawing;

/// The blocks that are drawn.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Blocks {
    land: BTreeMap<FarId, Block>,
    things: BTreeMap<FarId, Block>,
    /// The square of near cells for which the parts are cut.
    near: Option<Rect>,
    /// The cells whose things are not drawn, because the near ones are.
    empty: BTreeSet<[i32; 2]>,
}

#[derive(Debug)]
struct Block {
    state: FarBlockState,
    is_land: bool,
    model: Handle<Model>,
    /// The pictures that it has instead of those of its model.
    pictures: Option<[Handle<Image>; 2]>,
    /// Nothing until the model is there.
    parts: Option<Vec<Drawn>>,
}

/// A part that is drawn.
#[derive(Debug)]
struct Drawn {
    entity: Entity,
    mesh: Handle<Mesh>,
    stands: Vec3,
    /// What it covers of the ground, east and south.
    covers: Rect,
    /// The block in whose cells its triangles stand, when each of them says in which.
    cells: Option<FarId>,
    /// The alpha below which nothing is drawn, of 255.
    holes: u8,
    material: FarMaterial,
    /// The same material, whole and cut, when it was needed so.
    made: [Option<Handle<FarMaterial>>; 2],
    /// The walls below the sides of the block when its file has none, and below the edge that the near cells cut into it.
    walls: [Option<Entity>; 2],
    /// The material and the tag that its entities have.
    look: Option<(AssetId<FarMaterial>, u32)>,
}

/// What the blocks are made of.
#[derive(SystemParam)]
pub struct Store<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<FarMaterial>>,
    view: Res<'w, ViewBuffer>,
    near: Res<'w, NearGround>,
    things: Res<'w, NearThings>,
}

impl Blocks {
    /// How many blocks of land are drawn.
    #[must_use]
    pub fn land(&self) -> usize {
        drawn(&self.land)
    }

    /// How many blocks of things are drawn.
    #[must_use]
    pub fn things(&self) -> usize {
        drawn(&self.things)
    }

    /// Whether every block of the scene is drawn. A loading screen can wait for it.
    #[must_use]
    pub fn is_settled(&self) -> bool {
        let mut all = self.land.values().chain(self.things.values());
        all.all(|block| block.parts.is_some())
    }

    fn all(&mut self) -> impl Iterator<Item = (&FarId, &mut Block)> {
        self.land.iter_mut().chain(&mut self.things)
    }
}

fn parts(blocks: &mut BTreeMap<FarId, Block>) -> impl Iterator<Item = &mut Drawn> {
    let parts = blocks.values_mut().flat_map(|block| &mut block.parts);
    parts.flatten()
}

fn drawn(blocks: &BTreeMap<FarId, Block>) -> usize {
    let there = blocks.values().filter(|block| block.parts.is_some());
    there.count()
}

/// Takes the blocks that are new in the scene, and lets go of those that are not there any more.
pub fn take(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    mut blocks: ResMut<'_, Blocks>,
    mut models: AssetLoader<'_, Model>,
    mut images: AssetLoader<'_, Image>,
) {
    let PlaceFrame {
        far_land,
        far_things,
        ..
    } = &scene.frame().place;
    if far_land.changed().len() + far_things.changed().len() == 0 {
        return;
    }
    let Blocks { land, things, .. } = &mut *blocks;
    for (tracked, all, is_land) in [(far_land, land, true), (far_things, things, false)] {
        for id in tracked.changed() {
            let state = tracked.current(id);
            if all.get(&id).map(|block| &block.state) == state {
                continue;
            }
            if let Some(gone) = all.remove(&id) {
                gone.go(&mut commands);
            }
            let Some(state) = state else { continue };
            // They are in memory already, so this finds them and reads no file.
            let pictures = state.pictures.as_ref().map(|pictures| {
                [
                    images.load(&pictures.colours, TextureKind::ColourTo(ONCE)),
                    images.load(&pictures.normals, TextureKind::ValuesTo(ONCE)),
                ]
            });
            let block = Block {
                state: state.clone(),
                is_land,
                model: models.load(&state.model, ()),
                pictures,
                parts: None,
            };
            all.insert(id, block);
        }
    }
}

/// Draws the blocks whose model is there, and cuts everything along the near cells when those are others.
pub fn draw(
    mut commands: Commands<'_, '_>,
    scene: Res<'_, Scene>,
    mut blocks: ResMut<'_, Blocks>,
    models: Res<'_, Assets<Model>>,
    mut store: Store<'_>,
) {
    let near = scene.frame().place.near;
    let is_other = blocks.near != near;
    let is_emptier = blocks.empty != *store.things.cells();
    if !is_other && !is_emptier && blocks.is_settled() {
        return;
    }
    if is_other {
        blocks.near = near;
        for part in parts(&mut blocks.land) {
            part.cut(near, &mut commands, &mut store);
        }
    }
    if is_other || is_emptier {
        blocks.empty.clone_from(store.things.cells());
        for part in parts(&mut blocks.things) {
            part.cut(near, &mut commands, &mut store);
        }
    }
    for (id, block) in blocks.all().filter(|(_, block)| block.parts.is_none()) {
        if let Some(model) = models.get(&block.model) {
            let parts = model.parts.iter();
            let parts = parts
                .filter_map(|part| Drawn::new(part, *id, block, near, &mut commands, &mut store));
            block.parts = Some(parts.collect());
        }
    }
}

impl Block {
    /// Nothing of it is in the picture any more.
    fn go(self, commands: &mut Commands<'_, '_>) {
        for part in self.parts.into_iter().flatten() {
            let walls = part.walls.into_iter().flatten();
            for entity in walls.chain([part.entity]) {
                commands.entity(entity).despawn();
            }
        }
    }

    /// The alpha below which nothing of a part is drawn, of 255.
    fn holes(&self, part: &Part) -> u8 {
        match part.look.alpha {
            #[allow(clippy::cast_possible_truncation, reason = "it is from 0 to 255")]
            #[allow(clippy::cast_sign_loss, reason = "it is from 0 to 255")]
            AlphaUse::Cut(alpha) => (alpha.clamp(0.0, 1.0) * 255.0).round() as u8,
            _ if self.is_land => 0,
            _ => FAINT,
        }
    }

    /// What a part of it is drawn with. Land without a picture is water, or an empty shape before it: the head of `far` of
    /// `nvengine-places`.
    fn material(&self, part: &Part, store: &Store<'_>) -> Option<FarMaterial> {
        let colours = part.colour.clone().filter(|_| !is_of_the_night(part))?;
        let (colours, directions) = if let Some([colours, directions]) = &self.pictures {
            (colours.clone(), Some(directions.clone()))
        } else {
            let directions = part.material.texture(TextureRole::Direction);
            (colours, directions.and_then(|one| one.image.clone()))
        };
        Some(FarMaterial {
            view: store.view.0.clone(),
            near: store.near.buffer.clone(),
            colours,
            directions,
            look: Look {
                is_land: self.is_land,
                is_cut: false,
                has_holes: self.holes(part) > 0,
            },
        })
    }
}

impl Drawn {
    /// Draws a part. One without what the shader needs is not drawn.
    fn new(
        part: &Part,
        id: FarId,
        block: &Block,
        near: Option<Rect>,
        commands: &mut Commands<'_, '_>,
        store: &mut Store<'_>,
    ) -> Option<Self> {
        let material = block.material(part, store)?;
        let mesh = store.meshes.get(&part.mesh)?;
        if !mesh.contains_attribute(Mesh::ATTRIBUTE_UV_0) {
            return None;
        }
        let bounds = mesh.get_aabb()?;
        let (low, high) = (bounds.min(), bounds.max());
        let has_cells = !block.is_land && id.side == SIDE && mesh.contains_attribute(SEGMENT);
        let from = block.state.place.xz();
        let land = Land::of(mesh, block.state.place).filter(|_| block.is_land);
        let walls = land.and_then(|land| land.walls_of(square(id)));
        let entity = commands.spawn((
            Drawing,
            Mesh3d(part.mesh.clone()),
            Transform::from_translation(block.state.place),
            Visibility::default(),
            bounds,
            NotShadowCaster,
        ));
        let mut drawn = Self {
            entity: entity.id(),
            mesh: part.mesh.clone(),
            stands: block.state.place,
            covers: Rect::from_corners(from + low.xz(), from + high.xz()),
            cells: has_cells.then_some(id),
            holes: block.holes(part),
            material,
            made: [None, None],
            walls: [None, None],
            look: None,
        };
        drawn.walls[0] = walls.map(|walls| {
            let material = drawn.make(&mut store.materials);
            Self::wall(walls, material, commands, &mut store.meshes)
        });
        drawn.cut_as(near, commands, store);
        Some(drawn)
    }

    /// Cuts it along these near cells, or makes it whole when it lies under none of them.
    fn cut(&mut self, near: Option<Rect>, commands: &mut Commands<'_, '_>, store: &mut Store<'_>) {
        let was_cut = self.material.look.is_cut || self.walls[1].is_some();
        if was_cut || self.cells.is_some() || self.lies_under(near) {
            self.cut_as(near, commands, store);
        }
    }

    fn cut_as(
        &mut self,
        near: Option<Rect>,
        commands: &mut Commands<'_, '_>,
        store: &mut Store<'_>,
    ) {
        let lies_under = self.lies_under(near);
        self.material.look.is_cut = lies_under && self.cells.is_none();
        let material = self.make(&mut store.materials);
        let tag = self.tag(store.things.cells());
        let now = Some((material.id(), tag));
        if self.look != now {
            self.look = now;
            for entity in self.walls[0].into_iter().chain([self.entity]) {
                let looks = (MeshMaterial3d(material.clone()), MeshTag::new(tag));
                commands.entity(entity).insert(looks);
            }
        }
        if let Some(walls) = self.walls[1].take() {
            commands.entity(walls).despawn();
        }
        let edge = near.filter(|_| lies_under && self.material.look.is_land);
        let walls = edge.and_then(|near| {
            let mesh = store.meshes.get(&self.mesh)?;
            Land::of(mesh, self.stands)?.walls_around(near)
        });
        if let Some(walls) = walls {
            // They stand on the line along which the land is cut, so nothing of them may be cut.
            self.material.look.is_cut = false;
            let whole = self.make(&mut store.materials);
            self.material.look.is_cut = true;
            self.walls[1] = Some(Self::wall(walls, whole, commands, &mut store.meshes));
        }
    }

    fn wall(
        walls: Mesh,
        material: Handle<FarMaterial>,
        commands: &mut Commands<'_, '_>,
        meshes: &mut Assets<Mesh>,
    ) -> Entity {
        let bounds = walls.get_aabb();
        let mut entity = commands.spawn((
            Drawing,
            Mesh3d(meshes.add(walls)),
            MeshMaterial3d(material),
            Transform::default(),
            Visibility::default(),
            NotShadowCaster,
        ));
        if let Some(bounds) = bounds {
            entity.insert(bounds);
        }
        entity.id()
    }

    fn lies_under(&self, near: Option<Rect>) -> bool {
        near.is_some_and(|near| {
            let common = near.intersect(self.covers);
            common.width() > 0.0 && common.height() > 0.0
        })
    }

    /// Which cells of the block show nothing, and below which alpha nothing is drawn.
    fn tag(&self, empty: &BTreeSet<[i32; 2]>) -> u32 {
        let cells = self.cells.map_or(0, |id| cells_in(id, empty));
        tag_of(self.holes) | cells
    }

    /// Its material as it is now. Each of the two is made once.
    fn make(&mut self, materials: &mut Assets<FarMaterial>) -> Handle<FarMaterial> {
        let Self { material, made, .. } = self;
        made[usize::from(material.look.is_cut)]
            .get_or_insert_with(|| materials.add(material.clone()))
            .clone()
    }
}

/// Whether a part is points of light. Raul makes such parts, and nothing draws them yet: by day they would be dark spots.
fn is_of_the_night(part: &Part) -> bool {
    let colours = part.material.texture(TextureRole::Colour);
    part.look.unlit && colours.is_some_and(|picture| is_of_far_lights(&picture.path))
}

/// The tag of a part of which nothing is drawn below this alpha, and that says nothing of cells.
pub fn tag_of(holes: u8) -> u32 {
    u32::from(holes) << HOLES
}

/// A bit for each cell of a block of things that is in this list. They go from south to north first, and then to the east.
fn cells_in(id: FarId, list: &BTreeSet<[i32; 2]>) -> u32 {
    let side = i32::from(SIDE);
    let is_there = |segment: &i32| {
        let cell = [id.grid[0] + segment / side, id.grid[1] + segment % side];
        list.contains(&cell)
    };
    let there = (0..side * side).filter(is_there);
    there.fold(0, |bits, segment| bits | 1 << segment)
}

/// So many cells of the grid to the east and to the north, as a place on the ground of the engine.
pub fn corner(cells: [f32; 2]) -> Vec2 {
    let [east, north] = cells.map(|cells| cells * CELL);
    let place: Vec3 = to_bevy([east, north, 0.0]);
    place.xz()
}

#[allow(clippy::cast_precision_loss, reason = "a cell has a small number")]
pub fn middle(cell: [i32; 2]) -> Vec2 {
    corner(cell.map(|cell| cell as f32 + 0.5))
}

/// The square of a block.
#[allow(clippy::cast_precision_loss, reason = "a cell has a small number")]
fn square(id: FarId) -> Rect {
    let from = id.grid.map(|cell| cell as f32);
    Rect::from_corners(
        corner(from),
        corner(from.map(|cell| cell + f32::from(id.side))),
    )
}

#[cfg(test)]
mod tests {
    use nvengine_assets::Material;
    use nvengine_assets::material::MaterialTexture;

    use super::*;

    #[test]
    fn points_of_light_are_left_out_and_nothing_else_is() {
        let part = |path: &str, unlit: bool| Part {
            mesh: Handle::default(),
            colour: Some(Handle::default()),
            look: nvengine_assets::Look {
                unlit,
                ..nvengine_assets::Look::default()
            },
            material: Material {
                textures: vec![MaterialTexture {
                    role: TextureRole::Colour,
                    path: path.to_owned(),
                    kind: TextureKind::Colour,
                    image: None,
                }],
                ..Material::default()
            },
        };
        let lights = "textures/landscape/lod/made/blocks/made.farlights.dds";
        assert!(is_of_the_night(&part(lights, true)));
        assert!(!is_of_the_night(&part(lights, false)));
        assert!(!is_of_the_night(&part("textures/made/roofs.dds", true)));
    }

    #[test]
    fn a_block_has_a_bit_for_each_of_its_cells_that_shows_nothing() {
        let id = FarId {
            side: SIDE,
            grid: [-4, 8],
        };
        let edge = corner([f32::from(SIDE), 0.0]).x;
        assert!(square(id).size().abs_diff_eq(Vec2::splat(edge), 0.001));
        let bits = |east: std::ops::Range<i32>, north: std::ops::Range<i32>| {
            let cells = east.flat_map(|east| north.clone().map(move |north| [east, north]));
            cells_in(id, &cells.collect())
        };
        // The numbers go from south to north first, and then to the east.
        assert_eq!(bits(-4..0, 8..12), 0xffff);
        assert_eq!(bits(-9..-3, 0..30), 0x000f);
        assert_eq!(bits(-9..9, 0..9), 0x1111);
    }
}
