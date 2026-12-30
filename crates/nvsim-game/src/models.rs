// SPDX-License-Identifier: GPL-3.0-only

//! [`Models`]: what is solid of the models of a game.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};

use nvdata_nif::NifFile;
use nvdata_nif::figure::Figure;
use nvdata_nif::joints::JointedBones;
use nvdata_nif::model::{LeftOut, Model, ModelError, Why};
use nvdata_nif::solid::{Filter, SolidModel};
use nvsim_physics::Shapes;

use crate::on_places::{self, OfFiles};
use crate::skeletons::Skeleton;

/// Gives the bytes of a file of the game by its path, such as `meshes\made\up.nif`.
type Read = Box<dyn Fn(&str) -> io::Result<Vec<u8>> + Send + Sync>;

/// The solid shapes of the models, each made once, however many things have the model.
///
/// It is no state: what is solid follows from the files. Nobody compares those of the machines of a session yet, and
/// `docs/design/co-op.md` says what happens when they differ. A tick that needs a model which nobody has read yet reads it
/// then, and no cell takes part without its shapes. So a file that comes late makes a tick slow and never different.
/// [`Models::warm`] reads one beforehand, on any thread. A file is read once: one that could not be read then stays left
/// out until the next start, because a wall that appears during play would differ between two machines.
///
/// Whoever starts the game says where the files are: [`Simulation::with_models`](crate::Simulation::with_models). Until then
/// nothing has a model, and only the land is solid.
#[derive(Default)]
pub struct Models {
    /// The last one counts: whoever starts a game gives the files, and a test can say others afterwards.
    read: RwLock<Option<Read>>,
    held: Mutex<Held>,
    places: Mutex<OfFiles>,
    late: AtomicU64,
}

#[derive(Default)]
struct Held {
    /// By the path in small letters: the game does not tell them from capitals.
    models: BTreeMap<String, Option<Solid>>,
    left_out: BTreeSet<ModelLeftOut>,
}

/// What is solid of a model.
#[derive(Debug, Clone)]
pub struct Solid {
    /// The corner with the smallest numbers of the box around what is drawn.
    pub low: [f32; 3],
    /// The corner with the greatest numbers.
    pub high: [f32; 3],
    /// Its solid shapes. Without them the box is solid.
    pub shapes: Option<Arc<Shapes>>,
}

/// Something that is wrong with a model, or that nobody can read yet. The game goes on without it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModelLeftOut {
    /// The path of the file, in small letters.
    pub path: String,
    /// What is left out, and why.
    pub what: String,
}

impl fmt::Display for ModelLeftOut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { path, what } = self;
        write!(f, "{path}: {what}")
    }
}

impl fmt::Debug for Models {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.held().models.len();
        f.debug_struct("Models").field("held", &count).finish()
    }
}

impl Models {
    /// Reads the files with this function from now on. It takes the place of the last one, so that a test can say
    /// others after whoever started the game.
    pub(crate) fn read_with(
        &self,
        read: impl Fn(&str) -> io::Result<Vec<u8>> + Send + Sync + 'static,
    ) {
        let mut held = self.read.write().unwrap_or_else(PoisonError::into_inner);
        *held = Some(Box::new(read));
    }

    /// The one that reads the files now, if anybody.
    fn reader(&self) -> RwLockReadGuard<'_, Option<Read>> {
        self.read.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads a model before a tick needs it. It can run on any thread, and one that is there already costs nothing.
    pub fn warm(&self, path: &str) {
        self.get(path, false);
    }

    /// Whether somebody has said where the files are.
    pub(crate) fn can_read(&self) -> bool {
        self.reader().is_some()
    }

    /// Whether nobody has read this model yet, so that it is worth to call [`Models::warm`].
    pub(crate) fn lacks(&self, path: &str) -> bool {
        self.can_read() && !self.held().models.contains_key(&path.to_ascii_lowercase())
    }

    /// Reads one of the [`files_of_places`](crate::files_of_places) before somebody sits down, as [`Models::warm`] does it.
    pub fn warm_place(&self, path: &str) {
        on_places::warm(self, path);
    }

    /// How often a tick had to read a file itself, or to make what follows from one for whoever falls down. It is no part of
    /// the game: it says whether whoever calls [`Models::warm`] and [`Models::warm_place`], and whoever makes what
    /// [`NeededSoon`](crate::NeededSoon) gives, is early enough.
    #[must_use]
    pub fn late(&self) -> u64 {
        self.late.load(Ordering::Relaxed)
    }

    /// What is left out of the models that were read so far, for the report of the start.
    #[must_use]
    pub fn left_out(&self) -> Vec<ModelLeftOut> {
        self.held().left_out.iter().cloned().collect()
    }

    /// What is solid of the model with this path, for a tick. Nothing for one that holds nobody.
    pub(crate) fn solid(&self, path: &str) -> Option<Solid> {
        self.get(path, true)
    }

    /// The bytes of a file by its path, for a part of the game that needs something else of it. Nothing before somebody says
    /// where the files are. Whoever asks keeps what he finds: this reads the file again every time.
    pub(crate) fn bytes(&self, path: &str) -> Option<io::Result<Vec<u8>>> {
        self.reader().as_ref().map(|read| read(path))
    }

    /// A tick has to read a file now, or to make what follows from one.
    pub(crate) fn is_late(&self) {
        self.late.fetch_add(1, Ordering::Relaxed);
    }

    /// What was read of the places on furniture so far.
    pub(crate) fn places(&self) -> MutexGuard<'_, OfFiles> {
        self.places.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Adds something to [`Models::left_out`].
    pub(crate) fn leave_out(&self, path: &str, what: String) {
        let path = path.to_ascii_lowercase();
        self.held().left_out.insert(ModelLeftOut { path, what });
    }

    /// What a fall needs of the file of a skeleton, by the path in small letters. It is not kept here.
    pub(crate) fn skeleton(&self, path: &str) -> Option<Skeleton> {
        let bytes = self.bytes(path)?.map_err(|error| error.to_string());
        let read = bytes.and_then(|bytes| skeleton(&bytes).map_err(|error| error.to_string()));
        let (bodies, bones) = match read {
            Ok(read) => read,
            Err(error) => {
                let what = format!("nobody with this skeleton can fall down: {error}");
                self.leave_out(path, what);
                return None;
            }
        };
        let left_out = |error| self.leave_out(path, format!("its bones cannot be read: {error}"));
        let bones = bones.map_err(left_out).ok();
        let has_any = !bodies.bones.is_empty();
        has_any.then_some(Skeleton { bodies, bones })
    }

    fn get(&self, path: &str, is_late: bool) -> Option<Solid> {
        let reader = self.reader();
        let read = reader.as_ref()?;
        let path = path.to_ascii_lowercase();
        if let Some(known) = self.held().models.get(&path) {
            return known.clone();
        }
        if is_late {
            self.is_late();
        }
        // Another thread can read the same file now. Both find the same, and the first one that is done counts, so that all
        // things share one.
        let mut left_out = Vec::new();
        let found = match read(&path) {
            Ok(bytes) => solid(&bytes, &mut left_out),
            Err(error) => {
                left_out.push(format!("nothing of it is solid: {error}"));
                None
            }
        };
        let mut held = self.held();
        let left_out = left_out.into_iter().map(|what| ModelLeftOut {
            path: path.clone(),
            what,
        });
        held.left_out.extend(left_out);
        held.models.entry(path).or_insert(found).clone()
    }

    /// Whoever panicked with it in his hands left whole entries behind, so it goes on.
    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The bodies and the bones of a skeleton with these bytes. The picture has the same bodies: `SkeletonConverter` of
/// `nvengine-assets`.
fn skeleton(bytes: &[u8]) -> Result<(JointedBones, Result<Figure, ModelError>), ModelError> {
    let file = NifFile::read_ignoring_trailing_bytes(bytes)?;
    let bodies = JointedBones::of(&file)?;
    let bones = Figure::of(&file);
    Ok(match bones {
        Ok(bones) => (bodies.or_one_for_all(&bones), Ok(bones)),
        Err(error) if bodies.bones.is_empty() => return Err(error),
        Err(error) => (bodies, Err(error)),
    })
}

/// What is solid of the file with these bytes.
///
/// A model that has no body in its file holds nobody: a beam of light, smoke, a mark on a wall and grass are such models.
/// That the game does the same is a `[hypothesis]`; a player who stands on such a model would refute it. One with a body
/// that this reader cannot use is as solid as the box around what is drawn of it, and a line in `left_out` says so.
fn solid(bytes: &[u8], left_out: &mut Vec<String>) -> Option<Solid> {
    let file = match NifFile::read_ignoring_trailing_bytes(bytes) {
        Ok(file) => file,
        Err(error) => {
            left_out.push(format!("nothing of it is solid: {error}"));
            return None;
        }
    };
    let shapes = match SolidModel::of(&file) {
        Ok(mut model) => {
            let is_unread = model.left_out.iter().filter(|it| is_body(it));
            left_out.extend(is_unread.clone().map(|it| {
                let LeftOut { block, kind, why } = it;
                format!("the solid shape of block {block} ({kind}) is left out: {why:?}")
            }));
            let has_unread = is_unread.count() > 0;
            model.bodies.retain(|body| holds(body.filter));
            for body in &mut model.bodies {
                body.shapes.retain(|shape| shape.filter.is_none_or(holds));
            }
            let has_body = model.bodies.iter().any(|body| !body.shapes.is_empty());
            if !has_body && !has_unread {
                return None;
            }
            let shapes = Shapes::of(&model);
            left_out.extend(shapes.left_out().iter().map(|it| {
                let (node, body, shape, why) = (&it.node, it.body, it.shape, it.why);
                let part = it
                    .triangles
                    .map_or_else(String::new, |count| format!("{count} triangles of "));
                format!("{part}shape {shape} of body {body} at `{node}` is left out: {why:?}")
            }));
            (!shapes.is_empty()).then(|| Arc::new(shapes))
        }
        Err(error) => {
            left_out.push(format!("its solid shapes cannot be read: {error}"));
            None
        }
    };
    let Some((low, high)) = drawn(&file, left_out) else {
        // The box counts only without shapes.
        let (low, high) = ([0.0; 3], [0.0; 3]);
        return shapes.map(|shapes| Solid {
            low,
            high,
            shapes: Some(shapes),
        });
    };
    if shapes.is_none() {
        left_out.push("the box around what is drawn is solid in its place".to_owned());
    }
    Some(Solid { low, high, shapes })
}

/// Whether something that the reader left out is a body for somebody to bump into, or a part of one.
fn is_body(left_out: &LeftOut) -> bool {
    let is_solid = left_out.kind.starts_with("bhk") || left_out.kind.starts_with("hk");
    let is_solid = is_solid || left_out.kind == "NiCollisionData";
    is_solid
        && matches!(
            left_out.why,
            Why::Unknown | Why::Place | Why::Packed | Why::Scale
        )
}

/// Whether what has this filter holds a body. The layer 15 and the bit 6 of the flags say that nothing bumps into it:
/// `[documented]`, claim C7 of `specs/nif/solid-shapes.md`. Which of the other layers meet a person is an open question (B4 in
/// `docs/design/first-playable.md`), so all of them do.
const fn holds(filter: Filter) -> bool {
    filter.layer != 15 && filter.flags & 1 << 6 == 0
}

/// The box around what is drawn of a model. Nothing when nothing is.
fn drawn(file: &NifFile, left_out: &mut Vec<String>) -> Option<([f32; 3], [f32; 3])> {
    let model = match Model::of(file) {
        Ok(model) => model,
        Err(error) => {
            left_out.push(format!("what is drawn of it cannot be read: {error}"));
            return None;
        }
    };
    let points = model.parts.iter().flat_map(|part| {
        let places = part.positions.iter();
        places.map(|place| part.transform.point(*place))
    });
    let points = points.filter(|point| point.iter().all(|number| number.is_finite()));
    points.fold(None, |found, point| {
        let (low, high) = found.unwrap_or((point, point));
        let with = |edge: [f32; 3], of: fn(f32, f32) -> f32| {
            [0, 1, 2].map(|axis| of(edge[axis], point[axis]))
        };
        Some((with(low, f32::min), with(high, f32::max)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::made_models::{Corners, STATIC, blocks, drawn, file, unknown};

    const WALL: Corners = ([-10.0, 0.0, 0.0], [10.0, 5.0, 100.0]);
    const DRAWN: Corners = ([-20.0, -1.0, 0.0], [20.0, 6.0, 120.0]);

    /// The models of a game with this one file.
    fn models(bytes: Vec<u8>) -> Models {
        let models = Models::default();
        models.read_with(move |path| match path {
            "meshes\\made\\up.nif" => Ok(bytes.clone()),
            _ => Err(io::ErrorKind::NotFound.into()),
        });
        models
    }

    fn found(bytes: Vec<u8>) -> (Option<Solid>, Vec<String>) {
        let models = models(bytes);
        let found = models.solid("meshes\\made\\up.nif");
        let said = models.left_out().into_iter().map(|it| it.what);
        (found, said.collect())
    }

    #[test]
    fn a_model_is_read_once_and_every_thing_shares_its_shapes() {
        let models = models(file(&blocks(&[WALL], STATIC), Some(&drawn(DRAWN))));
        let shapes = |path| models.solid(path).unwrap().shapes.unwrap();
        let first = shapes("meshes\\made\\up.nif");
        assert_eq!(models.late(), 1);
        // The files of the game do not tell a capital from a small letter.
        assert!(Arc::ptr_eq(&first, &shapes("meshes\\Made\\UP.nif")));
        models.warm("meshes\\made\\up.nif");
        assert_eq!(models.late(), 1);
        assert_eq!(models.left_out(), []);
        let solid = models.solid("meshes\\made\\up.nif").unwrap();
        assert_eq!((solid.low, solid.high), DRAWN);
    }

    #[test]
    fn a_model_that_was_read_beforehand_is_not_late() {
        let models = models(file(&blocks(&[WALL], STATIC), None));
        assert!(models.lacks("meshes\\made\\up.nif"));
        models.warm("meshes\\made\\up.nif");
        assert!(!models.lacks("meshes\\Made\\Up.nif"));
        assert!(models.solid("meshes\\made\\up.nif").is_some());
        assert_eq!(models.late(), 0);
    }

    #[test]
    fn a_model_without_a_body_holds_nobody() {
        let light = drawn(DRAWN).to_file().unwrap().write().unwrap();
        let (found, said) = found(light);
        assert!(found.is_none() && said.is_empty(), "{said:?}");
        // The file has a body and says that nothing bumps into it.
        let (found, said) = self::found(file(&blocks(&[WALL], 15), Some(&drawn(DRAWN))));
        assert!(found.is_none() && said.is_empty(), "{said:?}");
    }

    #[test]
    fn a_body_that_nobody_can_read_is_the_box_around_what_is_drawn() {
        let (found, said) = found(unknown(&blocks(&[WALL], STATIC), Some(&drawn(DRAWN))));
        let solid = found.unwrap();
        assert!(solid.shapes.is_none());
        assert_eq!((solid.low, solid.high), DRAWN);
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(said[0].starts_with("the box around"), "{said:?}");
        assert!(said[1].contains("bhkCylinderShape"), "{said:?}");
    }

    #[test]
    fn a_file_that_is_missing_or_damaged_holds_nobody_and_is_named() {
        let models = models(b"no model".to_vec());
        assert!(models.solid("meshes\\made\\up.nif").is_none());
        assert!(models.solid("meshes\\made\\Gone.nif").is_none());
        let said: Vec<_> = models.left_out().iter().map(ToString::to_string).collect();
        assert_eq!(said.len(), 2);
        assert!(said[0].starts_with("meshes\\made\\gone.nif: nothing of it is solid"));
        assert!(said[1].starts_with("meshes\\made\\up.nif: nothing of it is solid"));
    }

    #[test]
    fn nothing_is_solid_before_somebody_says_where_the_files_are() {
        let models = Models::default();
        assert!(models.solid("meshes\\made\\up.nif").is_none());
        assert!(!models.lacks("meshes\\made\\up.nif"));
        assert_eq!((models.late(), models.left_out().len()), (0, 0));
    }
}
