// SPDX-License-Identifier: GPL-3.0-only

//! The same questions about space have the same answers on every system, bit for bit.
//!
//! The library gives no promise of that for itself, so this is the measurement on which the crate rests. The merge
//! queue runs it on Linux, macOS and Windows, on two kinds of processor.

use std::fmt::Write as _;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_nif::model::Transform;
use nvdata_nif::solid::{Form, Material, SolidBody, SolidModel, SolidShape};
use nvdata_resolve::FormId;
use nvdata_testkit::rng::Rng;
use nvsim_physics::{
    Body, CellKey, Contents, Motion, Rules, Shapes, Solids, SolidsCache, Thing, Wish, step_body,
};
use nvsim_testkit::id;
use parry3d::bounding_volume::Aabb;
use parry3d::math::{Pose, Rotation, Vector};
use parry3d::partitioning::{Bvh, BvhBuildStrategy};
use parry3d::query::details::closest_points_segment_segment;
use parry3d::query::{
    ClosestPoints, Ray, ShapeCastOptions, cast_shapes, closest_points, contact, distance,
    intersection_test,
};
use parry3d::shape::{
    Capsule, ConvexPolyhedron, Cuboid, FeatureId, Segment, Shape, TriMesh, Triangle,
};

/// How many questions are asked.
const QUESTIONS: usize = 10_000;

/// The hash of all answers.
const ALL: &str = "aa7799bcaead9450b17d400b4d8a4f027ad6d9e6e22aa625080541d5c0fa640e";

/// Every kind of question, with the first digits of the hash of its answers. They are there for the machine that
/// differs: it says in which kind.
const KINDS: [(Kind, &str); 9] = [
    (Kind::Line, "b8a15b18"),
    (Kind::MovingPerson, "954caeb2"),
    (Kind::MovingMiddle, "73269029"),
    (Kind::Distance, "bd58c993"),
    (Kind::ClosestPoints, "24f65e76"),
    (Kind::Contact, "389e1c3e"),
    (Kind::Tree, "c9df2824"),
    (Kind::Rest, "0a9d4bec"),
    (Kind::Corner, "a5c36285"),
];

#[derive(Debug, Clone, Copy)]
enum Kind {
    /// The first thing on a line.
    Line,
    /// The first thing that a moving person meets, with the round shape of the library.
    MovingPerson,
    /// The same with the line in the middle of the person and its thickness as a distance to keep.
    MovingMiddle,
    /// How far two shapes are from each other, and whether they touch.
    Distance,
    /// Where two shapes are nearest to each other.
    ClosestPoints,
    /// How deep two shapes are in each other, and which way is out.
    Contact,
    /// What a tree of boxes finds.
    Tree,
    /// Everything that is asked for a person who stands still or goes one tick, and who touches a thing exactly.
    Rest,
    /// The same for one who touches a floor and a wall.
    Corner,
}

/// The first digits of the hash of the ways of the walkers, one for each kind of shape that is all around them, and of one
/// among all kinds.
const WALKS: [(&str, &str); 6] = [
    ("boxes", "5e37485d"),
    ("balls", "a0a13338"),
    ("capsules", "8b04ba50"),
    ("hulls", "931dca33"),
    ("meshes", "f492bc45"),
    ("all", "9cbd9d50"),
];

/// The same among all kinds, when the things are smaller and larger than their models.
const GROWN: &str = "04b40a2e";

/// A person: this wide around his middle, this far from there to the middle of the ball at each end, and kept this far
/// from everything.
const RADIUS: f32 = 18.0;
const HALF: f32 = 46.0;
const SKIN: f32 = 0.125;

/// When this fails on one system only, the library gives other answers there, and no two machines of different systems
/// can play together. When it fails everywhere, the library or its features changed: every session, save and replay then
/// needs the new program, as with the hashes of `nvsim-game`.
#[test]
fn ten_thousand_questions_have_one_hash_on_every_system() {
    let mut asker = Asker::new(473);
    let mut each = KINDS.map(|_| Answers::default());
    for number in 0..QUESTIONS {
        let kind = number % KINDS.len();
        asker.ask(KINDS[kind].0, number / KINDS.len(), &mut each[kind]);
    }
    let mut told = String::new();
    let mut all = Vec::new();
    for ((kind, expected), answers) in KINDS.iter().zip(&each) {
        let hash = Sha256::of(&answers.bytes);
        all.extend_from_slice(hash.as_bytes());
        let hash = &hash.to_hex()[..8];
        let same = if hash == *expected { "same" } else { "OTHER" };
        let Answers {
            some, none, odd, ..
        } = answers;
        writeln!(told, "{kind:?}: {same} answers, {hash}; {some} hits, {none} misses, {odd} with something that is no number").unwrap();
    }
    assert_eq!(Sha256::of(&all).to_hex(), ALL, "\n{told}");
}

/// The switch for equal results is on. Without it the maths uses the vector instructions of the processor, and a rotation
/// then lies on a border of 16 bytes for them. The hash alone does not tell: without the switch it is the same on a plain
/// processor, and other than that on one for which the program may also multiply and add in one step.
#[test]
fn the_switch_for_equal_results_is_on() {
    assert_eq!(align_of::<Rotation>(), align_of::<f32>());
}

/// What the crate makes of the shapes of a model, and where bodies come among them: over a hilly floor of triangles, with
/// things on it whose models are made of any shapes, in the middle of the world and at its end.
#[test]
fn a_walk_among_shapes_has_one_hash_on_every_system() {
    let mut told = Vec::new();
    for (kind, _) in WALKS {
        let mut asker = Asker::new(514);
        let mut answers = Answers::default();
        for grid in [[0, 0], [31, -32]] {
            asker.walk(kind, &[1.0], grid, &mut answers);
        }
        told.push((kind, answers.of_a_walk()));
    }
    assert_eq!(told, WALKS.map(|(kind, hash)| (kind, hash.to_owned())));
}

#[test]
fn a_walk_among_grown_things_has_one_hash_on_every_system() {
    let mut asker = Asker::new(571);
    let mut answers = Answers::default();
    for grid in [[0, 0], [31, -32]] {
        asker.walk("all", &[0.35, 0.8, 1.7, 2.9], grid, &mut answers);
    }
    assert_eq!(answers.of_a_walk(), GROWN);
}

/// The answers to one kind of question.
#[derive(Debug, Default)]
struct Answers {
    /// The exact bits of every number.
    bytes: Vec<u8>,
    some: u32,
    none: u32,
    /// Answers with something in them that is no number.
    odd: u32,
}

impl Answers {
    /// The first digits of the hash of a walk.
    fn of_a_walk(&self) -> String {
        // They stand and fly often enough for both to count.
        let Self {
            some, none, odd, ..
        } = self;
        assert!(
            *some > 1000 && *none > 1000 && *odd == 0,
            "{some} {none} {odd}"
        );
        Sha256::of(&self.bytes).to_hex()[..8].to_owned()
    }

    /// Something was found, and these are its numbers.
    fn hit(&mut self, numbers: &[f32], vectors: &[Vector]) {
        self.some += 1;
        self.bytes.push(1);
        let vectors = vectors.iter().flat_map(Vector::to_array);
        let numbers: Vec<_> = numbers.iter().copied().chain(vectors).collect();
        self.odd += u32::from(numbers.iter().any(|number| number.is_nan()));
        for number in numbers {
            // What is no number has bits that differ between processors, and nothing can be read from them.
            let bits = if number.is_nan() {
                u32::MAX
            } else {
                number.to_bits()
            };
            self.bytes.extend_from_slice(&bits.to_le_bytes());
        }
    }

    fn miss(&mut self) {
        self.none += 1;
        self.bytes.push(0);
    }

    /// Which part of a shape it was.
    fn part(&mut self, feature: FeatureId, piece: u32) {
        let (kind, number) = match feature {
            FeatureId::Vertex(number) => (0, number),
            FeatureId::Edge(number) => (1, number),
            FeatureId::Face(number) => (2, number),
            FeatureId::Unknown => (3, 0),
        };
        self.words([kind, number, piece]);
    }

    fn words(&mut self, words: impl IntoIterator<Item = u32>) {
        let bytes = words.into_iter().flat_map(u32::to_le_bytes);
        self.bytes.extend(bytes);
    }
}

/// A solid thing with a point on it, and the way out there.
struct Solid {
    shape: Box<dyn Shape>,
    pose: Pose,
    spot: Vector,
    out: Vector,
}

/// Makes the questions. Everything follows from the seed, with operations that are exact on every system: whole numbers,
/// the four sums and the square root.
struct Asker {
    rng: Rng,
    land: TriMesh,
}

impl Asker {
    fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        Self {
            land: land(&mut rng),
            rng,
        }
    }

    /// A number from `-most` to `most`, in steps of a 2,048th of it.
    fn number(&mut self, most: f32) -> f32 {
        let step = u16::try_from(self.rng.below(4097)).unwrap();
        (f32::from(step) - 2048.0) / 2048.0 * most
    }

    fn vector(&mut self, most: f32) -> Vector {
        Vector::new(self.number(most), self.number(most), self.number(most))
    }

    /// A direction of length 1. Every second one is along an axis, because those are what a house is made of.
    fn direction(&mut self) -> Vector {
        let axis = [Vector::X, Vector::Y, Vector::Z][self.rng.below(3) as usize];
        match self.rng.below(4) {
            0 => axis,
            1 => -axis,
            _ => self.vector(1.0).normalize_or(axis),
        }
    }

    /// Upright, turned about the upright axis, or turned in any way.
    fn turn(&mut self) -> Rotation {
        let [x, y, z, w] = [(); 4].map(|()| self.number(1.0));
        let (x, y) = if self.rng.below(2) == 0 {
            (0.0, 0.0)
        } else {
            (x, y)
        };
        let length = (x * x + y * y + z * z + w * w).sqrt();
        if self.rng.below(3) == 0 || length < 0.1 {
            Rotation::IDENTITY
        } else {
            Rotation::from_xyzw(x / length, y / length, z / length, w / length)
        }
    }

    /// Where the scene is: in the middle of the world, or as far out as a world goes.
    fn place(&mut self) -> Vector {
        let far = [0.0, 0.0, 4096.0, 131_072.0][self.rng.below(4) as usize];
        let mut place = self.vector(far);
        // Heights are never that large.
        place.z /= 8.0;
        place + self.vector(64.0)
    }

    fn solid(&mut self, which: usize) -> Solid {
        let pose = Pose::from_parts(self.place(), self.turn());
        let of = |shape: Box<dyn Shape>, spot: Vector, out: Vector| Solid {
            shape,
            spot: pose.transform_point(spot),
            out: pose.transform_vector(out),
            pose,
        };
        // How far along the first and the second side: at a corner, on an edge, or in between.
        let [along, across] =
            [(); 2].map(|()| [-1.0, 0.0, 1.0, self.number(1.0)][self.rng.below(4) as usize]);
        let half = match which % 6 {
            0 => {
                // A piece of ground, with corners 128 apart and heights in steps of 8.
                let [a, b, c] =
                    [(); 3].map(|()| f32::from(u8::try_from(self.rng.below(17)).unwrap()) * 8.0);
                let ground = Triangle::new(
                    Vector::new(0.0, 0.0, a),
                    Vector::new(128.0, 0.0, b),
                    Vector::new(0.0, 128.0, c),
                );
                let [along, across] = [along, across].map(|part: f32| (part + 1.0) / 4.0);
                let spot =
                    ground.a + (ground.b - ground.a) * along + (ground.c - ground.a) * across;
                return of(Box::new(ground), spot, ground.normal().unwrap());
            }
            1 => {
                // Any triangle, also one that is thin as a hair or has no area at all.
                let corners = [(); 3].map(|()| self.vector(64.0));
                let [a, mut b, c] = corners;
                if self.rng.below(4) == 0 {
                    b = a + (c - a) * [0.5, 1.0, 0.500_001][self.rng.below(3) as usize];
                }
                let piece = Triangle::new(a, b, c);
                return of(
                    Box::new(piece),
                    a + (c - a) * (f32::midpoint(along, 1.0)),
                    piece.normal().unwrap_or(Vector::Z),
                );
            }
            2 => {
                let points: Vec<_> = (0..12).map(|_| self.vector(64.0)).collect();
                let hull = ConvexPolyhedron::from_convex_hull(&points).unwrap();
                let spot = hull.points()[0];
                return of(Box::new(hull), spot, spot.normalize_or(Vector::X));
            }
            3 => {
                let number = self.rng.below(33 * 33) as usize;
                let spot = self.land.vertices()[number];
                return Solid {
                    pose: Pose::from_translation(pose.translation),
                    spot: spot + pose.translation,
                    out: Vector::Z,
                    shape: Box::new(self.land.clone()),
                };
            }
            // A thin wall, and a block.
            4 => Vector::new(2.0, 128.0, 64.0),
            _ => Vector::new(16.0, 32.0, 8.0) + self.vector(4.0).abs(),
        };
        let faces = [Vector::X, Vector::Y, Vector::Z];
        let face = self.rng.below(3) as usize;
        let [out, one, other] = [faces[face], faces[(face + 1) % 3], faces[(face + 2) % 3]];
        of(
            Box::new(Cuboid::new(half)),
            (out + one * along + other * across) * half,
            out,
        )
    }

    fn ask(&mut self, kind: Kind, number: usize, answers: &mut Answers) {
        let solid = self.solid(number);
        // A person: 128 high and 36 wide. Around the middle, so that the numbers stay small.
        let person = Capsule::new(Vector::Z * -HALF, Vector::Z * HALF, RADIUS);
        let middle = Segment::new(Vector::Z * -HALF, Vector::Z * HALF);
        // Where its middle is when it touches the spot, seen along the way out there.
        let end = Vector::Z * if solid.out.z < 0.0 { -HALF } else { HALF };
        let reach = solid.out * RADIUS + end;
        let touching = solid.spot + reach;
        let away = self.direction();
        let along = solid.out.cross(away).normalize_or(away);
        let far = self.number(200.0).abs();
        // From where to where: it stands and touches, goes along the thing and touches, comes towards it, goes away from it,
        // starts in it, passes it, and does not move at all.
        let (from, way) = match number / 6 % 8 {
            0 => (touching, along * far),
            1 => (touching + solid.out * far, solid.out * -200.0),
            2 => (touching + solid.out * far, solid.out * -far),
            3 => (touching + away * far, along * 100.0),
            4 => (solid.spot - solid.out * 4.0, away * 100.0),
            5 => (solid.spot, solid.out * 100.0),
            6 => (touching + away * far, away * -200.0),
            _ => (touching + away * (far / 16.0), Vector::ZERO),
        };
        let at = Pose::from_translation(from);
        let Solid { shape, pose, .. } = &solid;
        let shape = &**shape;
        match kind {
            Kind::Line => {
                let line = Ray::new(from - reach, way);
                match shape.cast_ray_and_get_normal(pose, &line, 1.0, number.is_multiple_of(2)) {
                    Some(hit) => {
                        answers.part(hit.feature, hit.subshape);
                        answers.hit(&[hit.time_of_impact], &[hit.normal]);
                    }
                    None => answers.miss(),
                }
            }
            Kind::MovingPerson => {
                let stop = !number.is_multiple_of(3);
                answers.cast(&person, 0.0, (from, way), &solid, stop);
            }
            Kind::MovingMiddle => {
                let stop = !number.is_multiple_of(3);
                answers.cast(&middle, RADIUS, (from, way), &solid, stop);
            }
            Kind::Distance => {
                let found = distance(&at, &person, pose, shape).unwrap();
                let touch = intersection_test(&at, &person, pose, shape).unwrap();
                // Which parts touch means nothing when none does.
                answers.words(if touch.intersecting {
                    [touch.subshape1, touch.subshape2]
                } else {
                    [u32::MAX; 2]
                });
                answers.words([found.subshape1, found.subshape2]);
                answers.hit(&[found.distance], &[]);
            }
            Kind::ClosestPoints => answers.nearest(&middle, from, &solid),
            Kind::Contact => match contact(&at, &person, pose, shape, 2.0).unwrap() {
                Some(found) => {
                    answers.words([found.subshape1, found.subshape2]);
                    let points = [found.point1, found.point2, found.normal1, found.normal2];
                    answers.hit(&[found.dist], &points);
                }
                None => answers.miss(),
            },
            Kind::Tree => {
                let boxes: Vec<_> = (0..40)
                    .map(|_| Aabb::from_half_extents(self.vector(256.0), self.vector(64.0).abs()))
                    .collect();
                let tree = Bvh::from_leaves(BvhBuildStrategy::Binned, &boxes);
                let asked = Aabb::from_half_extents(self.vector(256.0), self.vector(64.0).abs());
                answers.words(tree.intersect_aabb(&asked));
                let around = shape.compute_aabb(pose);
                answers.hit(&[], &[around.mins, around.maxs]);
            }
            Kind::Rest => {
                let rests = solid.spot + solid.out * (RADIUS + SKIN) + end;
                let ways = [
                    along,
                    -along,
                    solid.out,
                    -solid.out,
                    -Vector::Z,
                    Vector::ZERO,
                ];
                answers.tick(rests, ways[number % 6], &[solid]);
            }
            Kind::Corner => self.corner(number, answers),
        }
    }

    /// A floor and a wall, turned about the upright axis or not, and a person who touches both.
    fn corner(&mut self, number: usize, answers: &mut Answers) {
        let turn = match self.vector(1.0).with_x(0.0).with_y(0.0) {
            half if number.is_multiple_of(2) => {
                let length = (half.z * half.z + 1.0).sqrt();
                Rotation::from_xyzw(0.0, 0.0, half.z / length, 1.0 / length)
            }
            _ => Rotation::IDENTITY,
        };
        let scene = Pose::from_parts(self.place(), turn);
        let solid = |half: Vector, middle: Vector| Solid {
            shape: Box::new(Cuboid::new(half)),
            pose: Pose::from_parts(scene.transform_point(middle), turn),
            spot: middle,
            out: Vector::ZERO,
        };
        // The corner between them is the Y axis of the scene.
        let block = solid(Vector::new(128.0, 128.0, 8.0), Vector::Z * -8.0);
        let wall = solid(Vector::new(2.0, 128.0, 64.0), Vector::new(-2.0, 0.0, 64.0));
        let along = self.number(140.0);
        let piece = |corners: [[f32; 2]; 3]| {
            let corners = corners.map(|[x, y]| scene.transform_point(Vector::new(x, y, 0.0)));
            let [a, b, c] = corners;
            Solid {
                shape: Box::new(Triangle::new(a, b, c)),
                pose: Pose::IDENTITY,
                spot: a,
                out: Vector::Z,
            }
        };
        let solids = if number.is_multiple_of(3) {
            vec![block, wall]
        } else {
            // The floor is of ground, and the person can be over the edge between its two triangles.
            let [near, far] = [-128.0, 128.0];
            let south = piece([[near, near], [far, near], [far, far]]);
            let north = piece([[near, near], [far, far], [near, far]]);
            vec![south, north, wall]
        };
        let kept = RADIUS + SKIN;
        let from = scene.transform_point(Vector::new(kept, along, kept + HALF));
        let (x, y, z) = (Vector::X, Vector::Y, Vector::Z);
        let ways = [y, -y, x, -x, z, -z, y - x, -x - z, y - x - z, Vector::ZERO];
        let way = scene.transform_vector(ways[number % 10]);
        answers.tick(from, way.normalize_or_zero(), &solids);
    }
}

/// Walks among the shapes of models.
impl Asker {
    /// A shape of one kind, with sizes that are all in the world of a house.
    fn form(&mut self, kind: &str) -> Form {
        let mut point = |most: f32| self.vector(most).to_array();
        let shell = 0.375;
        match kind {
            "boxes" => {
                let half = point(40.0).map(f32::abs);
                Form::Box { half, shell }
            }
            "balls" => {
                let radius = 1.0 + point(40.0)[0].abs();
                Form::Ball { radius }
            }
            "capsules" => {
                let (ends, radius) = ([point(80.0), point(80.0)], point(20.0)[0].abs());
                Form::Capsule { ends, radius }
            }
            "hulls" => {
                let points = (0..20).map(|_| point(60.0)).collect();
                Form::Hull { points, shell }
            }
            "meshes" => {
                let points = (0..30).map(|_| point(90.0)).collect();
                let triangles = (0..10).map(|first| [first * 3, first * 3 + 1, first * 3 + 2]);
                let triangles = triangles.collect();
                #[rustfmt::skip]
                let mesh = Form::Mesh { points, triangles, shell };
                mesh
            }
            _ => {
                let kind = WALKS[self.rng.below(5) as usize].0;
                self.form(kind)
            }
        }
    }

    /// A model with two shapes, each in a place of its own.
    fn two(&mut self, forms: [Form; 2]) -> Arc<Shapes> {
        let shapes = forms.map(|form| {
            let turn = parry3d::math::Matrix::from_quat(self.turn()).transpose();
            let place = Transform {
                rotation: [turn.x_axis, turn.y_axis, turn.z_axis].map(|row| row.to_array()),
                translation: self.vector(20.0).to_array(),
                scale: 1.0 + self.number(0.5),
            };
            shape(place, form)
        });
        model(shapes.into())
    }

    /// Eight bodies that go to and fro in a cell, and every place to which each comes. The things have these sizes by turns.
    fn walk(&mut self, kind: &str, sizes: &[f32], grid: [i32; 2], answers: &mut Answers) {
        const SPACE: FormId = FormId::MAX;
        let key = CellKey {
            space: SPACE,
            grid: Some(grid),
        };
        #[allow(clippy::cast_precision_loss, reason = "a world is small enough")]
        let corner = grid.map(|number| number as f32 * 4096.0);
        let thing = |local: u32, at: [f32; 3], turn: [f32; 4], shapes: &Arc<Shapes>| Thing {
            id: id(0, local),
            at,
            turn,
            size: 1.0,
            low: [0.0; 3],
            high: [0.0; 3],
            shapes: Some(Arc::clone(shapes)),
        };
        // The floor is a sheet of triangles, without a back.
        let ground = hills();
        let height = |x: f32, y: f32| {
            let near = |point: &&Vector| (point.x - x).abs().max((point.y - y).abs()) <= 64.0;
            ground.vertices().iter().find(near).unwrap().z
        };
        let triangles = ground.indices().iter();
        let triangles =
            triangles.map(|triangle| triangle.map(|corner| u16::try_from(corner).unwrap()));
        let floor = model(vec![shape(
            Transform::default(),
            Form::Mesh {
                points: ground.vertices().iter().map(Vector::to_array).collect(),
                triangles: triangles.collect(),
                shell: 0.0,
            },
        )]);
        let mut things = vec![thing(
            1,
            [corner[0], corner[1], 0.0],
            [0.0, 0.0, 0.0, 1.0],
            &floor,
        )];
        let models: Vec<_> = (0..12)
            .map(|_| {
                let forms = [self.form(kind), self.form(kind)];
                self.two(forms)
            })
            .collect();
        // In the middle 800 by 800 units of the cell.
        for (local, model) in (2..200).zip(models.iter().cycle()) {
            let [x, y] = [(); 2].map(|()| 2048.0 + self.number(500.0));
            let height = height(x, y) + self.number(100.0).abs();
            let turn = self.turn().to_array();
            let at = [corner[0] + x, corner[1] + y, height];
            things.push(Thing {
                size: sizes[local as usize % sizes.len()],
                ..thing(local, at, turn, model)
            });
        }
        let things = things.into();
        let contents = Contents { land: None, things };
        let cache = SolidsCache::new();
        cache.warm(Arc::new(Solids::of(key, contents.clone())));
        for _ in 0..8 {
            let [x, y] = [(); 2].map(|()| 2048.0 + self.number(400.0));
            let mut body = Body {
                at: [corner[0] + x, corner[1] + y, height(x, y) + 400.0],
                motion: Motion::default(),
            };
            let mut wish = Wish::default();
            for tick in 0..300 {
                if tick % 30 == 0 {
                    let home = [0, 1].map(|axis| (corner[axis] + 2048.0 - body.at[axis]) / 500.0);
                    wish.walk = home.map(|home| home + self.number(1.0));
                }
                wish.jump = self.rng.below(100) == 0;
                let near = CellKey::at(SPACE, false, body.at).unwrap();
                let solids = cache.around(near, |cell| {
                    if cell == key {
                        contents.clone()
                    } else {
                        Contents::default()
                    }
                });
                body = step_body(body, wish, &Rules::default(), 1.0 / 60.0, &solids);
                let Body { at, motion } = body;
                // The lowest place of the floor is at zero.
                assert!(at[2] > -1.0, "{kind}: {body:?} is under the floor");
                let numbers = [at, motion.speed].concat();
                if motion.on_ground {
                    answers.hit(&numbers, &[]);
                } else {
                    answers.miss();
                    answers.words(numbers.iter().map(|number| number.to_bits()));
                }
            }
        }
    }
}

fn shape(place: Transform, form: Form) -> SolidShape {
    SolidShape {
        place,
        material: Material::default(),
        filter: None,
        form,
    }
}

/// What the crate makes of a model with these shapes.
fn model(shapes: Vec<SolidShape>) -> Arc<Shapes> {
    let body = SolidBody {
        shapes,
        ..SolidBody::default()
    };
    let shapes = Shapes::of(&SolidModel {
        bodies: vec![body],
        left_out: Vec::new(),
    });
    assert_eq!(shapes.left_out(), []);
    Arc::new(shapes)
}

/// The questions that are asked in more than one place.
impl Answers {
    /// What a shape meets first on its way, when it is to keep some distance.
    fn cast(
        &mut self,
        moving: &dyn Shape,
        keep: f32,
        (from, way): (Vector, Vector),
        solid: &Solid,
        stop: bool,
    ) {
        let options = ShapeCastOptions {
            max_time_of_impact: 1.0,
            target_distance: keep,
            stop_at_penetration: stop,
            compute_impact_geometry_on_penetration: true,
        };
        let Solid { shape, pose, .. } = solid;
        let at = Pose::from_translation(from);
        match cast_shapes(&at, way, moving, pose, Vector::ZERO, &**shape, options).unwrap() {
            Some(hit) => {
                self.words([hit.status as u32, hit.subshape1, hit.subshape2]);
                let points = [hit.witness1, hit.witness2, hit.normal1, hit.normal2];
                self.hit(&[hit.time_of_impact], &points);
            }
            None => self.miss(),
        }
    }

    /// Where the line in the middle of a person is nearest to a thing.
    fn nearest(&mut self, middle: &Segment, from: Vector, solid: &Solid) {
        let Solid { shape, pose, .. } = solid;
        let at = Pose::from_translation(from);
        match closest_points(&at, middle, pose, &**shape, 64.0).unwrap() {
            ClosestPoints::WithinMargin(one, other) => self.hit(&[], &[one, other]),
            ClosestPoints::Intersecting => self.hit(&[], &[]),
            ClosestPoints::Disjoint => self.miss(),
        }
    }

    /// What is asked for a person in one tick, before his way and after it. The way has a length of 1 or none.
    fn tick(&mut self, from: Vector, way: Vector, solids: &[Solid]) {
        // The way of a person in one tick, and the little one of a fall that has just begun.
        const WAYS: [f32; 2] = [350.0 / 60.0, 686.7 / 3600.0];
        let person = Capsule::new(Vector::Z * -HALF, Vector::Z * HALF, RADIUS);
        let middle = Segment::new(Vector::Z * -HALF, Vector::Z * HALF);
        for solid in solids {
            for length in WAYS {
                let way = (from, way * length);
                self.cast(&person, SKIN, way, solid, true);
                self.cast(&middle, RADIUS + SKIN, way, solid, false);
            }
            for place in [from, from + way * WAYS[0]] {
                self.nearest(&middle, place, solid);
                // The points of a thing that are nearest to the ends of the line, and to the line on each edge.
                for end in [middle.a, middle.b].map(|end| end + place) {
                    let (found, part) = solid.shape.project_point_and_get_feature(&solid.pose, end);
                    self.part(part, u32::from(found.is_inside));
                    self.hit(&[], &[found.point]);
                }
                let edges = solid.shape.as_triangle().map(Triangle::edges);
                for edge in edges.iter().flatten() {
                    let at = Pose::from_translation(-place) * solid.pose;
                    match closest_points_segment_segment(&at, &middle, edge, f32::MAX) {
                        ClosestPoints::WithinMargin(one, other) => self.hit(&[], &[one, other]),
                        ClosestPoints::Disjoint | ClosestPoints::Intersecting => self.miss(),
                    }
                }
            }
        }
    }
}

/// The ground of a cell: 33 by 33 points that are 128 apart, with hills in steps of 8.
fn land(rng: &mut Rng) -> TriMesh {
    let mut height = 0.0;
    sheet(|_, _| {
        height += (f32::from(u8::try_from(rng.below(17)).unwrap()) - 8.0) * 8.0;
        height
    })
}

/// Hills on which one can walk, but not everywhere.
fn hills() -> TriMesh {
    sheet(|x, y| f32::from((x * 7 + y * 3) % 11 + (y * 5) % 7) * 8.0)
}

fn sheet(mut height: impl FnMut(u16, u16) -> f32) -> TriMesh {
    let points = (0..33 * 33_u16).map(|number| {
        let [x, y] = [number % 33, number / 33];
        Vector::new(f32::from(x) * 128.0, f32::from(y) * 128.0, height(x, y))
    });
    let points = points.collect();
    let squares = (0..32).flat_map(|y| (0..32).map(move |x| y * 33 + x));
    let triangles =
        squares.flat_map(|west| [[west, west + 1, west + 34], [west, west + 34, west + 33]]);
    TriMesh::new(points, triangles.collect()).unwrap()
}
