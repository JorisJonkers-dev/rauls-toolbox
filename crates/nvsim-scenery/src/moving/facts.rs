// SPDX-License-Identifier: GPL-3.0-only

//! What the rule looks at in a model: the shape and the surface of its parts, its solids with their joints, and what moves it.

use nvdata_nif::NifFile;
use nvdata_nif::figure::{Figure, FigurePart};
use nvdata_nif::model::{ModelError, Transform, Why};
use nvdata_nif::motion::{
    Channel, Curve, Motion, Movement, Points, Track, TransformTrack, Turning,
};
use nvdata_nif::solid::{Form, Joint, SolidBody, SolidModel, SolidShape};
use nvdata_nif::surface::{ShaderFlag, ShaderKind};

/// The controllers that change the place or the shape of something, by the names of their blocks. `[documented]`: the public
/// description of the format, <https://github.com/niftools/nifxml/blob/292bb9403cbf4052c58d66e80906b6bde1700779/nif.xml>,
/// read 2026-12-26.
const MOVERS: [&str; 10] = [
    "NiTransformController",
    "NiKeyframeController",
    "BSKeyframeController",
    "NiMultiTargetTransformController",
    "NiGeomMorpherController",
    "NiMorpherController",
    "NiMorphController",
    "NiPathController",
    "NiLookAtController",
    "NiRollController",
];
/// The block that plays the sequences of a model.
const MANAGER: &str = "NiControllerManager";

/// The layer of the trees, and that of what nothing bumps into (claim C7 of `specs/nif/solid-shapes.md`).
const TREES: u8 = 9;
const NOT_SOLID: u8 = 15;
/// That of small things through which one sees, such as a grating or a bush. `[hypothesis]` for the bush.
const SEEN_THROUGH: u8 = 26;

/// The flag of a shader for the leaves of a tree, by its number.
const LEAVES: Option<ShaderFlag> = ShaderFlag::new(22);

/// How near two directions have to be for a surface to be flat: the share of it that faces one way.
const FLAT: f64 = 0.8;
/// How much thinner than wide a sheet is.
const THIN: f32 = 0.2;

/// What a model file says of itself, as far as the wind is concerned.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    /// The nodes with the number of the one above, each behind that one.
    nodes: Vec<(String, Option<usize>)>,
    pub(super) parts: Vec<Part>,
    /// Nothing when the solids do not read.
    pub(super) bodies: Option<Vec<Body>>,
    pub(super) joints: Vec<Joint>,
    /// The kinds of controllers that move something in it.
    movers: Vec<&'static str>,
}

/// One drawn shape.
#[derive(Debug, Clone)]
pub(super) struct Part {
    name: String,
    node: Option<usize>,
    /// The file shows it from the start.
    pub shown: bool,
    pub bounds: Bounds,
    /// The middle of its uppermost corners.
    pub top: [f32; 3],
    pub faces: Faces,
    /// It is seen from behind too.
    pub both_sides: bool,
    /// It shines by itself, as an effect does.
    unlit: bool,
    pub leaf: Leaf,
}

/// Whether a surface can be that of leaves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Leaf {
    No,
    /// Holes are cut into it by its texture, as into a card with leaves.
    CutOut,
    /// It is made for leaves or for tall grass.
    Made,
}

/// One solid body.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one thing that the file says"
)]
pub(super) struct Body {
    pub node: String,
    pub bounds: Bounds,
    /// It can be pushed. What cannot stays where it is.
    pub free: bool,
    pub wind: bool,
    /// Where its shapes of cloth are.
    pub cloth: Vec<Bounds>,
    /// A shape of it is of something else than cloth or plants, and is in the way.
    pub hard: bool,
    /// A shape of it is of wood.
    pub wood: bool,
    /// It is what a plant can have: wood, earth or something soft, or it is in a layer that is hardly in the way.
    pub of_plant: bool,
    pub tree: bool,
}

/// The box around something.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Bounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

/// Which ways a surface faces: the sum over its triangles of the area times the direction with itself.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Faces([[f64; 3]; 3]);

impl Facts {
    /// Reads the facts of a model file.
    ///
    /// Solids that do not read are as unknown, and so nothing is said to be without them.
    ///
    /// # Errors
    ///
    /// Those of [`Figure::of`]: then nothing of the model can be drawn either.
    pub fn read(file: &NifFile) -> Result<Self, ModelError> {
        let figure = Figure::of(file)?;
        let (solid, motion) = (SolidModel::of(file), Motion::of(file));
        Ok(Self::new(
            &figure,
            solid.as_ref().ok(),
            motion.as_ref().ok(),
        ))
    }

    /// The same for someone who has read the file already. Nothing stands for solids or movements that do not read.
    #[must_use]
    pub fn new(figure: &Figure, solid: Option<&SolidModel>, motion: Option<&Motion>) -> Self {
        let places = figure.places(|_, node| node.transform);
        let part = |part: &FigurePart| {
            let above = part.node.and_then(|node| places.get(node));
            let place = above.map_or(part.part.transform, |above| {
                above.after(&part.part.transform)
            });
            Part::new(part, &place)
        };
        Self {
            nodes: figure
                .nodes
                .iter()
                .map(|node| (node.name.clone(), node.parent))
                .collect(),
            parts: figure.parts.iter().map(part).collect(),
            bodies: solid.map(|solid| solid.bodies.iter().map(Body::new).collect()),
            joints: solid.map_or_else(Vec::new, joints),
            movers: movers(figure, motion),
        }
    }

    /// The names of the blocks that move something in the model, each once.
    #[must_use]
    pub fn movers(&self) -> &[&'static str] {
        &self.movers
    }

    /// The parts that are shown and whose name, or that of a node above them, fits.
    pub(super) fn named(&self, fits: impl Fn(&str) -> bool) -> Vec<usize> {
        let mut below: Vec<bool> = Vec::with_capacity(self.nodes.len());
        let is_below = |below: &[bool], node: Option<usize>| {
            node.and_then(|node| below.get(node)) == Some(&true)
        };
        for (name, above) in &self.nodes {
            below.push(fits(name) || is_below(&below, *above));
        }
        self.shown(|part| fits(&part.name) || is_below(&below, part.node))
    }

    /// The parts that are shown and fit.
    pub(super) fn shown(&self, fits: impl Fn(&Part) -> bool) -> Vec<usize> {
        let parts = self.parts.iter().enumerate();
        let parts = parts.filter(|(_, part)| part.shown && fits(part));
        parts.map(|(number, _)| number).collect()
    }

    /// The names of the nodes and of the parts that are shown.
    pub(super) fn names(&self) -> impl Iterator<Item = &str> {
        let nodes = self.nodes.iter().map(|(name, _)| name.as_str());
        let parts = self.parts.iter().filter(|part| part.shown);
        nodes.chain(parts.map(|part| part.name.as_str()))
    }

    pub(super) fn bodies(&self) -> &[Body] {
        self.bodies.as_deref().unwrap_or_default()
    }
}

impl Part {
    fn new(part: &FigurePart, place: &Transform) -> Self {
        let (own, shape) = (part, &part.part);
        let points: Vec<[f32; 3]> = shape
            .positions
            .iter()
            .map(|point| place.point(*point))
            .collect();
        let bounds = Bounds::around(points.iter().copied());
        let [_, _, height] = bounds.size();
        let mut faces = Faces::default();
        for corners in &shape.triangles {
            let [Some(first), Some(second), Some(third)] =
                corners.map(|corner| points.get(usize::from(corner)))
            else {
                continue;
            };
            faces.add([*first, *second, *third]);
        }
        let shader = shape
            .surface
            .as_ref()
            .and_then(|surface| surface.shader.as_ref());
        // An effect, a decal, a face, hair and what somebody wears can be cut out too, and are no leaves.
        let other = shape.unlit
            || own.skin.is_some()
            || shader.is_some_and(|shader| {
                let decal = [
                    ShaderFlag::DECAL,
                    ShaderFlag::DYNAMIC_DECAL,
                    ShaderFlag::ALPHA_DECAL,
                    ShaderFlag::HAIR,
                    ShaderFlag::FACE,
                ];
                shader.flags.any(&decal) || matches!(shader.kind, ShaderKind::Hair)
            });
        let leaves = shader.is_some_and(|shader| {
            let kind = matches!(shader.kind, ShaderKind::TallGrass | ShaderKind::DistantTree);
            kind || LEAVES.is_some_and(|leaves| shader.flags.has(leaves))
        });
        let leaf = if leaves {
            Leaf::Made
        } else if !other && shape.alpha.test.is_some_and(|test| test.function != 0) {
            Leaf::CutOut
        } else {
            Leaf::No
        };
        Self {
            name: own.name.clone(),
            node: own.node,
            shown: !own.hidden,
            bounds,
            top: middle(points.iter().copied(), bounds.max[2] - 0.05 * height),
            faces,
            both_sides: shape.double_sided,
            unlit: shape.unlit,
            leaf,
        }
    }

    /// Whether it is a cloth by its shape: seen from both sides, flat or thin. An effect is none.
    pub(super) fn is_sheet(&self) -> bool {
        !self.unlit && (self.both_sides || self.faces.are_one() || self.bounds.is_thin())
    }

    /// Whether it lies as a carpet does: flat, and nobody sees its lower side.
    pub(super) fn lies(&self) -> bool {
        !self.both_sides
            && (self.faces.are_one() && self.faces.main()[2].abs() > 0.9 || self.bounds.is_level())
    }
}

/// The middle of the points that are at least so high.
fn middle(points: impl Iterator<Item = [f32; 3]>, height: f32) -> [f32; 3] {
    let (mut sum, mut count) = ([0.0_f64; 3], 0.0_f64);
    for point in points.filter(|point| point[2] >= height) {
        for (sum, own) in sum.iter_mut().zip(point) {
            *sum += f64::from(own);
        }
        count += 1.0;
    }
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the middle of numbers of 32 bits is one"
    )]
    sum.map(|sum| (sum / count.max(1.0)) as f32)
}

impl Bounds {
    /// Around nothing.
    pub const NOTHING: Self = Self {
        min: [f32::INFINITY; 3],
        max: [f32::NEG_INFINITY; 3],
    };

    pub(super) fn around(points: impl Iterator<Item = [f32; 3]>) -> Self {
        points.fold(Self::NOTHING, |all, point| {
            all.with(&Self {
                min: point,
                max: point,
            })
        })
    }

    pub(super) fn with(&self, other: &Self) -> Self {
        Self {
            min: std::array::from_fn(|axis| self.min[axis].min(other.min[axis])),
            max: std::array::from_fn(|axis| self.max[axis].max(other.max[axis])),
        }
    }

    /// Whether the middle of another box is in it, or near to it for its size.
    pub(super) fn has_middle_of(&self, other: &Self) -> bool {
        let near = 0.05 * self.size().into_iter().fold(0.0, f32::max);
        (0..3).all(|axis| {
            let middle = f32::midpoint(other.min[axis], other.max[axis]);
            (self.min[axis] - near..=self.max[axis] + near).contains(&middle)
        })
    }

    /// Its size along X, Y and Z, or 0 around nothing.
    pub(super) fn size(&self) -> [f32; 3] {
        std::array::from_fn(|axis| (self.max[axis] - self.min[axis]).max(0.0))
    }

    /// Whether another box is not much larger than this one along any side.
    pub(super) fn is_as_large_as(&self, other: &Self) -> bool {
        let (own, other) = (self.size(), other.size());
        let more = 0.15 * own.into_iter().fold(0.0, f32::max);
        (0..3).all(|axis| other[axis] <= 1.5 * own[axis] + more)
    }

    /// Whether it is low and wide, as a floor is.
    pub(super) fn is_level(&self) -> bool {
        let [x, y, z] = self.size();
        z <= THIN * x.min(y)
    }

    /// Whether it is much thinner in one direction than in the two others.
    pub(super) fn is_thin(&self) -> bool {
        let mut size = self.size();
        size.sort_by(f32::total_cmp);
        size[1] > 0.0 && size[0] <= THIN * size[1]
    }
}

impl Faces {
    fn add(&mut self, corners: [[f32; 3]; 3]) {
        let [first, second, third] = corners.map(|corner| corner.map(f64::from));
        let side =
            |to: [f64; 3]| -> [f64; 3] { std::array::from_fn(|axis| to[axis] - first[axis]) };
        let (u, v) = (side(second), side(third));
        let across = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        // Twice the area. A triangle without one faces no way.
        let double = dot(across, across).sqrt();
        if double > 0.0 {
            for (row, own) in self.0.iter_mut().zip(across) {
                for (sum, other) in row.iter_mut().zip(across) {
                    *sum += own * other / (2.0 * double);
                }
            }
        }
    }

    /// Those of several parts together.
    pub(super) fn of<'a>(parts: impl Iterator<Item = &'a Part>) -> Self {
        let mut all = Self::default();
        for part in parts {
            let rows = all.0.as_flattened_mut().iter_mut();
            for (sum, own) in rows.zip(part.faces.0.as_flattened()) {
                *sum += own;
            }
        }
        all
    }

    /// The area of the surface.
    pub(super) fn area(&self) -> f64 {
        self.0[0][0] + self.0[1][1] + self.0[2][2]
    }

    /// The direction that most of the surface faces, forward or back.
    fn main(&self) -> [f64; 3] {
        let largest = (0..3).max_by(|a, b| self.0[*a][*a].total_cmp(&self.0[*b][*b]));
        let mut way = self.0[largest.unwrap_or(0)];
        // Each step turns it nearer to the direction with the largest share.
        for _ in 0..16 {
            let length = dot(way, way).sqrt();
            if length <= 0.0 {
                break;
            }
            let one = way.map(|n| n / length);
            way = self.0.map(|row| dot(row, one));
        }
        let length = dot(way, way).sqrt();
        way.map(|n| if length > 0.0 { n / length } else { 0.0 })
    }

    /// Whether nearly all of the surface faces one way.
    pub(super) fn are_one(&self) -> bool {
        let main = self.main();
        let area = self.area();
        area > 0.0 && dot(self.0.map(|row| dot(row, main)), main) >= FLAT * area
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Body {
    fn new(body: &SolidBody) -> Self {
        let is_cloth = made_of(&["cloth"]);
        let of_cloth = body.shapes.iter().filter(|shape| is_cloth(shape));
        let soft = made_of(&["cloth", "grass", "organic", "dirt", "water"]);
        let wood = made_of(&["wood", "heavy wood"]);
        Self {
            node: body.node.clone(),
            bounds: body
                .shapes
                .iter()
                .map(around)
                .fold(Bounds::NOTHING, |all, one| all.with(&one)),
            free: can_be_pushed(body),
            wind: body.wind.moves() == Some(true),
            cloth: of_cloth.map(around).collect(),
            hard: body.filter.layer != NOT_SOLID && !body.shapes.iter().all(&soft),
            wood: body.shapes.iter().any(&wood),
            of_plant: matches!(body.filter.layer, TREES | NOT_SOLID | SEEN_THROUGH)
                || body.shapes.iter().all(|shape| soft(shape) || wood(shape)),
            tree: body.filter.layer == TREES,
        }
    }
}

/// Whether something can push a body, by its mass and its kind of motion. What nothing can push stays where it is.
#[must_use]
pub fn can_be_pushed(body: &SolidBody) -> bool {
    body.mass > 0.0 && matches!(body.motion, 1..=5 | 8)
}

/// The joints of all bodies. One of a body that is not there is not taken: a reader gives none, but a model can be made.
fn joints(solid: &SolidModel) -> Vec<Joint> {
    let all = solid.bodies.iter().flat_map(|body| &body.joints);
    let there = |joint: &&Joint| {
        let mut ends = joint.ends.iter().flatten();
        ends.all(|end| end.body < solid.bodies.len())
    };
    all.filter(there).cloned().collect()
}

/// Whether a solid shape is of one of these materials.
fn made_of(names: &'static [&'static str]) -> impl Fn(&SolidShape) -> bool {
    |shape| {
        shape
            .material
            .name()
            .is_some_and(|name| names.contains(&name))
    }
}

/// The box around a solid shape.
fn around(shape: &SolidShape) -> Bounds {
    let place = |points: &[[f32; 3]], more: f32| {
        let all = Bounds::around(points.iter().map(|point| shape.place.point(*point)));
        let more = more * shape.place.scale;
        Bounds {
            min: all.min.map(|n| n - more),
            max: all.max.map(|n| n + more),
        }
    };
    match &shape.form {
        Form::Box { half, .. } => {
            let sign = |bit: usize, axis: usize| if bit >> axis & 1 == 0 { -1.0 } else { 1.0 };
            let corner = |bit| std::array::from_fn(|axis| sign(bit, axis) * half[axis]);
            place(&std::array::from_fn::<_, 8, _>(corner), 0.0)
        }
        Form::Ball { radius } => place(&[[0.0; 3]], *radius),
        Form::Capsule { ends, radius } => place(ends, *radius),
        Form::Hull { points, .. } | Form::Mesh { points, .. } => place(points, 0.0),
    }
}

/// What moves something in the model, each kind once.
fn movers(figure: &Figure, motion: Option<&Motion>) -> Vec<&'static str> {
    let mut found = Vec::new();
    for left_out in figure
        .left_out
        .iter()
        .filter(|one| one.why == Why::Movement)
    {
        let kind = left_out.kind.as_str();
        let mover = if kind == MANAGER {
            // Its sequences can also change nothing but a colour. When they do not read, they may move something.
            let sequences = motion.map(|motion| motion.sequences.iter());
            let moves = sequences.is_none_or(|mut all| all.any(|one| one.tracks.iter().any(moves)));
            moves.then_some(MANAGER)
        } else {
            mover(kind)
        };
        found.extend(mover);
    }
    found.sort_unstable();
    found.dedup();
    found
}

fn mover(kind: &str) -> Option<&'static str> {
    MOVERS.into_iter().find(|mover| *mover == kind)
}

/// Whether a track of a sequence changes a place or a shape.
fn moves(track: &Track) -> bool {
    match &track.movement {
        Some(Movement::Transform(track)) => turns_or_goes(track),
        Some(Movement::Number(_)) | None => mover(&track.target.controller).is_some(),
        Some(_) => false,
    }
}

/// Whether a place has more than one value in a track.
fn turns_or_goes(track: &TransformTrack) -> bool {
    let turns = match &track.rotation.curve {
        None => false,
        Some(Turning::Linear(keys) | Turning::Quadratic(keys) | Turning::Step(keys)) => {
            keys.len() > 1
        }
        Some(Turning::Tbc(keys)) => keys.len() > 1,
        Some(Turning::Angles(axes)) => axes.iter().flatten().any(changes),
        Some(Turning::Spline(spline)) => several(&spline.points),
    };
    let goes = |channel: &Channel<3>| channel.curve.as_ref().is_some_and(changes);
    let grows = |channel: &Channel<1>| channel.curve.as_ref().is_some_and(changes);
    turns || goes(&track.translation) || grows(&track.scale)
}

fn changes<const N: usize>(curve: &Curve<N>) -> bool {
    match curve {
        Curve::Linear(keys) | Curve::Step(keys) => keys.len() > 1,
        Curve::Hermite(keys) => keys.len() > 1,
        Curve::Tbc(keys) => keys.len() > 1,
        Curve::Spline(spline) => several(&spline.points),
    }
}

const fn several<const N: usize>(points: &Points<N>) -> bool {
    match points {
        Points::Whole(points) => points.len() > 1,
        Points::Packed { points, .. } => points.len() > 1,
    }
}
