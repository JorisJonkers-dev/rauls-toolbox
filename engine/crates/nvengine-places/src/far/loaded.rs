// SPDX-License-Identifier: GPL-3.0-only

//! The blocks of one worldspace that are in memory, and how they come and go.
//!
//! A block comes in two steps. A thread reads its file and says whether it is sound and how much memory it takes. Then
//! [`AssetLoader`] makes a model of it, with its pictures. It is there when all of that is, and until then the picture does
//! without it. Whoever draws asks [`AssetLoader`] for the same paths and gets the same assets, because this holds them.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::panic::catch_unwind;
use std::sync::Arc;

use bevy::asset::{Assets, Handle};
use bevy::image::Image;
use bevy::math::{Rect, Vec2, Vec3};
use bevy::tasks::{IoTaskPool, Task, TaskPool, block_on};
use nvdata_lod::block::{FarBlock, PartKind};
use nvdata_lod::files::WorldFiles;
use nvdata_lod::kinds::{FarTree, TreeKinds};
use nvdata_lod::names::{BlockId, FarFile, diffuse_path, normal_path, tree_atlas_path};
use nvdata_lod::trees::parse_block;
use nvdata_vfs::VPath;
use nvengine_assets::{
    AssetError, AssetLoader, AssetProblem, AssetReport, AssetSource, Edges, Model, TextureKind,
};
use nvengine_render::Place;
use nvengine_render::place::{FarBlockState, FarId, FarPictures, TreeState, TreesState};
use nvengine_world::axes::to_bevy;
use nvsim_world::forms::cell::CellForm;

use super::choose::{Blocks, FarKind, Key, View};
use super::worlds::{FarFilesOf, refused};

/// How the picture of far trees, and one with colours that a block of land does not name itself, is asked for.
pub const COLOURS: TextureKind = TextureKind::ColourTo(ONCE);
/// The same for the directions of the land.
pub const NORMALS: TextureKind = TextureKind::ValuesTo(ONCE);

/// A picture that is there once and does not repeat.
const ONCE: Edges = Edges {
    across: false,
    down: false,
};

/// So many blocks are on their way at one time. No more than that are ready in one frame, and have to go to the graphics
/// card then.
const ON_THE_WAY: usize = 8;
/// So many blocks go in one frame.
const GO: usize = 8;

/// What a thread read of a block.
enum Found {
    /// The model of a block.
    Model {
        /// What its meshes take on the graphics card.
        bytes: u64,
        /// The pictures of land whose own ones nobody has.
        pictures: Option<[String; 2]>,
    },
    /// The trees with the cell of each.
    Trees(Vec<([i32; 2], TreeState)>),
}

enum State {
    /// A thread reads its file.
    Reading(Task<Result<Found, AssetError>>),
    /// The file is sound, and nobody asked for its assets yet.
    Read(Found),
    /// Its model and its pictures are on their way.
    Coming(Held),
    /// It can be seen.
    There(Held),
}

/// What keeps a block in memory, and what the scene gets of it.
struct Held {
    model: Option<Handle<Model>>,
    pictures: Vec<(Arc<str>, Handle<Image>)>,
    /// What it takes without its pictures.
    bytes: u64,
    shown: Shown,
}

enum Shown {
    Block(FarBlockState),
    Trees(Vec<([i32; 2], TreeState)>, TreesState),
}

/// What a block takes on the graphics card. That stays known when the block goes.
struct Size {
    own: u64,
    /// Its pictures. Several blocks can have the same one.
    pictures: Vec<(String, u64)>,
}

/// The far land of one worldspace.
pub struct Loaded {
    source: Arc<AssetSource>,
    name: Arc<str>,
    trees: Arc<TreeKinds>,
    /// The blocks that it has, without those that were refused.
    all: Blocks,
    /// The blocks that are ready.
    there: Blocks,
    states: BTreeMap<Key, State>,
    sizes: BTreeMap<Key, Size>,
    /// For what everything is in its place, so that nothing has to be done until that changes.
    settled: Option<(View, u64)>,
    /// What the scene has.
    shown: Option<View>,
}

impl fmt::Debug for Loaded {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, there, on_the_way) = (&self.name, self.states.len(), self.on_the_way());
        write!(
            f,
            "Loaded({name}: {there} blocks, {on_the_way} on their way)"
        )
    }
}

impl Loaded {
    /// Nothing is in memory yet.
    pub fn new(source: Arc<AssetSource>, name: Arc<str>, files: FarFilesOf) -> Self {
        let there = Blocks {
            corner: files.blocks.corner,
            files: WorldFiles::default(),
        };
        Self {
            source,
            name,
            trees: Arc::new(files.trees),
            all: files.blocks,
            there,
            states: BTreeMap::new(),
            sizes: BTreeMap::new(),
            settled: None,
            shown: None,
        }
    }

    /// The blocks that can be seen now.
    pub const fn there(&self) -> &Blocks {
        &self.there
    }

    /// How many blocks are on their way.
    pub fn on_the_way(&self) -> usize {
        let ready = |state: &&State| matches!(state, State::There(_));
        self.states.len() - self.states.values().filter(ready).count()
    }

    /// Whether everything that is needed from here is there, as far as the memory suffices.
    pub const fn is_settled(&self) -> bool {
        self.settled.is_some()
    }

    /// What the blocks that are there take on the graphics card, in bytes.
    pub fn bytes(&self) -> u64 {
        let there = self.states.iter();
        let there = there.filter(|(_, state)| matches!(state, State::There(_)));
        let mut sum = Sum::default();
        for (key, _) in there {
            sum.add(self.sizes.get(key), 0);
        }
        sum.bytes
    }

    /// Takes in what is ready, and gives the files that are refused.
    pub fn receive(
        &mut self,
        models: &Assets<Model>,
        images: &Assets<Image>,
        report: &AssetReport,
    ) -> Vec<AssetProblem> {
        let mut problems = Vec::new();
        let on_the_way = |(key, state): (&Key, &State)| match state {
            State::Reading(task) => task.is_finished().then_some(*key),
            State::Coming(held) => held.is_ready(models, images).then_some(*key),
            State::Read(_) | State::There(_) => None,
        };
        let ready: Vec<Key> = self.states.iter().filter_map(on_the_way).collect();
        for key in ready {
            let path = self.path(key);
            let state = match self.states.remove(&key) {
                Some(State::Reading(task)) => block_on(task).map(State::Read),
                // The report has what the loader refused, and a stand-in for a model has no place in the far land.
                Some(State::Coming(_))
                    if let Some(problem) = report.problems().find(|one| one.path == path) =>
                {
                    Err(problem.reason.clone())
                }
                Some(State::Coming(held)) => {
                    self.sizes.insert(key, held.size(models, images));
                    blocks(&mut self.there.files, key.0).insert(key.1);
                    self.shown = None;
                    Ok(State::There(held))
                }
                _ => continue,
            };
            match state {
                Ok(state) => {
                    self.states.insert(key, state);
                }
                Err(reason) => {
                    problems.push(refused(&self.source, &path, reason));
                    blocks(&mut self.all.files, key.0).remove(&key.1);
                }
            }
        }
        problems
    }

    /// Lets go of what nobody needs from here, and asks for what is missing, a few of each.
    pub fn follow(
        &mut self,
        view: View,
        limit: u64,
        models: &mut AssetLoader<'_, Model>,
        images: &mut AssetLoader<'_, Image>,
    ) {
        // What is near changes nothing in memory.
        let from = View { near: None, ..view };
        if self.settled == Some((from, limit)) {
            return;
        }
        let mut wanted = from.needed(&self.all);
        wanted.truncate(self.fitting(&wanted, limit));
        let set: BTreeSet<Key> = wanted.iter().copied().collect();
        let gone = self.states.keys().filter(|key| !set.contains(key));
        let gone: Vec<Key> = gone.take(GO).copied().collect();
        for key in &gone {
            self.states.remove(key);
            blocks(&mut self.there.files, key.0).remove(&key.1);
            self.shown = None;
        }
        self.ask(models, images);
        let missing = wanted.iter().filter(|key| !self.states.contains_key(key));
        let room = ON_THE_WAY.saturating_sub(self.on_the_way());
        let new: Vec<Key> = missing.take(room).copied().collect();
        for key in new {
            let task = self.read(key);
            self.states.insert(key, State::Reading(task));
        }
        if gone.is_empty() && self.on_the_way() == 0 {
            self.settled = Some((from, limit));
        } else {
            self.settled = None;
        }
    }

    /// Writes what is seen into the scene, when that is something else than before.
    pub fn show(&mut self, view: View, place: &mut Place) {
        if self.shown == Some(view) {
            return;
        }
        clear(place);
        for chosen in view.choose(&self.there) {
            let Some(State::There(held)) = self.states.get(&(chosen.kind, chosen.id)) else {
                continue;
            };
            let BlockId { level, x, y } = chosen.id;
            let id = FarId {
                side: u8::try_from(level).unwrap_or(u8::MAX),
                grid: [x, y],
            };
            match &held.shown {
                Shown::Block(block) => {
                    let blocks = match chosen.kind {
                        FarKind::Land => &mut place.far_land,
                        _ => &mut place.far_things,
                    };
                    blocks.insert(id, block.clone());
                }
                Shown::Trees(_, state) if !chosen.cut => {
                    place.far_trees.insert(id, state.clone());
                }
                Shown::Trees(trees, state) => {
                    // The cells that are near have their own trees.
                    let is_near = |cell| view.near.is_some_and(|near| near.contains(cell));
                    let far = trees.iter().filter(|(cell, _)| !is_near(*cell));
                    let far: Vec<TreeState> = far.map(|(_, tree)| *tree).collect();
                    let picture = Arc::clone(&state.picture);
                    let trees = far.into();
                    place.far_trees.insert(
                        id,
                        TreesState {
                            picture,
                            bright: 1.0,
                            trees,
                        },
                    );
                }
            }
        }
        self.shown = Some(view);
    }

    /// Nothing of it is in the scene any more.
    pub fn hide(&mut self, place: &mut Place) {
        if self.shown.take().is_some() {
            clear(place);
        }
    }

    /// How many of these blocks fit into so much memory, from the first one on. One whose size nobody knows yet counts like
    /// the largest one of its kind.
    fn fitting(&self, wanted: &[Key], limit: u64) -> usize {
        let mut largest = BTreeMap::<FarKind, u64>::new();
        for ((kind, _), size) in &self.sizes {
            let most = largest.entry(*kind).or_default();
            *most = size.own.max(*most);
        }
        let mut sum = Sum::default();
        let too_much = wanted.iter().position(|key| {
            let guess = largest.get(&key.0).copied().unwrap_or(0);
            sum.add(self.sizes.get(key), guess);
            sum.bytes > limit
        });
        too_much.unwrap_or(wanted.len())
    }

    /// Asks for the assets of the blocks whose files are read.
    fn ask(&mut self, models: &mut AssetLoader<'_, Model>, images: &mut AssetLoader<'_, Image>) {
        let read = |(key, state): (&Key, &State)| matches!(state, State::Read(_)).then_some(*key);
        let read: Vec<Key> = self.states.iter().filter_map(read).collect();
        for key in read {
            let path = self.path(key);
            let Some(State::Read(found)) = self.states.remove(&key) else {
                continue;
            };
            let mut image = |path: &str, kind| (Arc::from(path), images.load(path, kind));
            let held = match found {
                Found::Model { bytes, pictures } => {
                    let pictures = pictures.map(|[colours, normals]| {
                        [image(&colours, COLOURS), image(&normals, NORMALS)]
                    });
                    let state = FarBlockState {
                        model: path.as_str().into(),
                        // The place is in the file, and the converter works it in.
                        place: Vec3::ZERO,
                        pictures: pictures.as_ref().map(|[colours, normals]| FarPictures {
                            colours: Arc::clone(&colours.0),
                            normals: Arc::clone(&normals.0),
                        }),
                    };
                    Held {
                        model: Some(models.load(&path, ())),
                        pictures: pictures.into_iter().flatten().collect(),
                        bytes,
                        shown: Shown::Block(state),
                    }
                }
                Found::Trees(trees) => {
                    let picture = image(tree_atlas_path(&self.name), COLOURS);
                    let all: Vec<TreeState> = trees.iter().map(|(_, tree)| *tree).collect();
                    let state = TreesState {
                        bright: 1.0,
                        picture: Arc::clone(&picture.0),
                        trees: all.into(),
                    };
                    Held {
                        model: None,
                        pictures: vec![picture],
                        bytes: size_of_val(&*state.trees) as u64,
                        shown: Shown::Trees(trees, state),
                    }
                }
            };
            self.states.insert(key, State::Coming(held));
        }
    }

    /// The path of the file of a block.
    fn path(&self, (kind, id): Key) -> String {
        let file = match kind {
            FarKind::Land => FarFile::Land(id),
            FarKind::Things => FarFile::Things(id),
            FarKind::HighThings => FarFile::HighThings(id),
            FarKind::Trees => FarFile::Trees(id),
        };
        file.path(&self.name).expect("the name was found in a path")
    }

    fn read(&self, key: Key) -> Task<Result<Found, AssetError>> {
        let (source, trees) = (Arc::clone(&self.source), Arc::clone(&self.trees));
        let (name, path) = (Arc::clone(&self.name), self.path(key));
        // The pool is there when Bevy's own plugin made it, and made here otherwise.
        IoTaskPool::get_or_init(TaskPool::default).spawn(async move {
            // A reader has no state that a panic could leave half done.
            let read = std::panic::AssertUnwindSafe(|| read(&source, &name, &path, key, &trees));
            catch_unwind(read).unwrap_or(Err(AssetError::Crashed))
        })
    }
}

/// A sum of sizes in which each picture counts once.
#[derive(Default)]
struct Sum<'a> {
    bytes: u64,
    pictures: BTreeSet<&'a str>,
}

impl<'a> Sum<'a> {
    fn add(&mut self, size: Option<&'a Size>, guess: u64) {
        let Some(size) = size else {
            self.bytes += guess;
            return;
        };
        self.bytes += size.own;
        for (path, bytes) in &size.pictures {
            if self.pictures.insert(path) {
                self.bytes += bytes;
            }
        }
    }
}

impl Held {
    /// Whether the model and every picture of it are there.
    fn is_ready(&self, models: &Assets<Model>, images: &Assets<Image>) -> bool {
        let model = match &self.model {
            Some(model) => models.get(model).is_some_and(|model| {
                let mut pictures = pictures(model);
                pictures.all(|(_, picture)| images.contains(picture))
            }),
            None => true,
        };
        model && self.pictures.iter().all(|(_, one)| images.contains(one))
    }

    fn size(&self, models: &Assets<Model>, images: &Assets<Image>) -> Size {
        let model = self.model.as_ref().and_then(|model| models.get(model));
        let own = model.into_iter().flat_map(pictures);
        let others = self.pictures.iter().map(|(path, one)| (&**path, one));
        let pictures = own.chain(others).map(|(path, picture)| {
            let image = images.get(picture);
            let bytes = image.and_then(|image| Some(image.data.as_ref()?.len()));
            (one_spelling(path), bytes.unwrap_or(0) as u64)
        });
        Size {
            own: self.bytes,
            pictures: pictures.collect(),
        }
    }
}

/// The pictures of a model that are asked for, with their paths.
fn pictures(model: &Model) -> impl Iterator<Item = (&str, &Handle<Image>)> {
    let textures = model.parts.iter().flat_map(|part| &part.material.textures);
    textures.filter_map(|texture| Some((texture.path.as_str(), texture.image.as_ref()?)))
}

fn one_spelling(path: &str) -> String {
    VPath::new(path).map_or_else(|_| path.to_owned(), |path| path.as_str().to_owned())
}

/// Reads the file of a block, and nothing of it reaches the picture unless it is sound.
fn read(
    source: &AssetSource,
    name: &str,
    path: &str,
    (kind, id): Key,
    trees: &TreeKinds,
) -> Result<Found, AssetError> {
    const ALL: [PartKind; 4] = [
        PartKind::Land,
        PartKind::Water,
        PartKind::Things,
        PartKind::Lights,
    ];
    let wrong = |error: &dyn fmt::Display| AssetError::Format(error.to_string());
    let bytes = source.open(path)?;
    let block = match kind {
        FarKind::Land => FarBlock::land(&bytes, id),
        FarKind::Things | FarKind::HighThings => FarBlock::things(&bytes),
        FarKind::Trees => {
            let list = parse_block(&bytes).map_err(|error| wrong(&error))?;
            let trees = trees.trees(&list).trees;
            return Ok(Found::Trees(trees.iter().filter_map(tree).collect()));
        }
    };
    let block = block.map_err(|error| wrong(&error))?;
    let pictures = match kind {
        FarKind::Land => pictures_by_name(source, name, id, &block),
        _ => None,
    };
    Ok(Found::Model {
        bytes: block.bytes(&ALL) as u64,
        pictures,
    })
}

/// The pictures that belong to a block of land by its name, when they are there and those that it names itself are not.
fn pictures_by_name(
    source: &AssetSource,
    name: &str,
    id: BlockId,
    block: &FarBlock,
) -> Option<[String; 2]> {
    let is_there = |path: &str| source.provider(path).is_some();
    let own = |path: &String| {
        let path = one_spelling(path);
        is_there(path.strip_prefix("data/").unwrap_or(&path))
    };
    let mut land = block
        .parts
        .iter()
        .filter(|part| part.kind == PartKind::Land);
    if land.all(|part| part.pictures.iter().flatten().all(own)) {
        return None;
    }
    let by_name = [diffuse_path(name, id).ok()?, normal_path(name, id).ok()?];
    by_name.iter().all(|path| is_there(path)).then_some(by_name)
}

/// A tree with the cell in which it stands. One at no place is none.
fn tree(tree: &FarTree) -> Option<([i32; 2], TreeState)> {
    let size = to_bevy([tree.width, 0.0, tree.height]);
    let [left, top, right, bottom] = tree.uv;
    let state = TreeState {
        place: to_bevy(tree.pos),
        size: Vec2::new(size.x, size.y),
        part: Rect::new(left, top, right, bottom),
    };
    Some((CellForm::grid_at(tree.pos)?, state))
}

fn blocks(files: &mut WorldFiles, kind: FarKind) -> &mut BTreeSet<BlockId> {
    match kind {
        FarKind::Land => &mut files.land,
        FarKind::Things => &mut files.things,
        FarKind::HighThings => &mut files.high_things,
        FarKind::Trees => &mut files.trees,
    }
}

fn clear(place: &mut Place) {
    place.far_land.clear();
    place.far_things.clear();
    place.far_trees.clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_blocks_as_the_memory_takes_are_wanted_and_a_shared_picture_counts_once() {
        let at = |x| {
            let id = BlockId { level: 4, x, y: 0 };
            (FarKind::Things, id)
        };
        let mut loaded = Loaded::new(Arc::default(), "Mojave".into(), FarFilesOf::default());
        let wanted = [at(0), at(4), at(8), at(12)];
        // Nobody knows how large they are, so all of them are asked for.
        assert_eq!(loaded.fitting(&wanted, 100), 4);
        let size = |own| Size {
            own,
            pictures: vec![("shared".to_owned(), 50)],
        };
        loaded.sizes.insert(at(0), size(10));
        loaded.sizes.insert(at(4), size(20));
        // The two that are not known count like the larger one.
        assert_eq!(
            [79, 80, 99, 100, 120].map(|limit| loaded.fitting(&wanted, limit)),
            [1, 2, 2, 3, 4]
        );
        loaded.sizes.insert(at(8), size(1));
        assert_eq!(
            [81, 100, 101].map(|limit| loaded.fitting(&wanted, limit)),
            [3, 3, 4]
        );
        assert_eq!(loaded.fitting(&wanted, 59), 0);
    }
}
