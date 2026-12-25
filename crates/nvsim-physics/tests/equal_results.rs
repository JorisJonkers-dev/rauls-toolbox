// SPDX-License-Identifier: GPL-3.0-only

//! The same questions about space have the same answers on every system, bit for bit.
//!
//! The library gives no promise of that for itself, so this is the measurement on which the crate rests. The merge
//! queue runs it on Linux, macOS and Windows, on two kinds of processor.

use std::fmt::Write as _;

use nvbase_digest::Sha256;
use nvdata_testkit::rng::Rng;
use parry3d::bounding_volume::Aabb;
use parry3d::math::{Pose, Rotation, Vector};
use parry3d::partitioning::{Bvh, BvhBuildStrategy};
use parry3d::query::{
    ClosestPoints, Ray, ShapeCastOptions, cast_shapes, closest_points, contact, distance,
    intersection_test,
};
use parry3d::shape::{Capsule, ConvexPolyhedron, Cuboid, Segment, Shape, TriMesh, Triangle};

/// How many questions are asked.
const QUESTIONS: usize = 10_000;

/// The hash of all answers.
const ALL: &str = "6094e325c8d41a455d4e123216ae081e5a2ef8de3a517b269cade49ca7f47e8c";

/// Every kind of question, with the first digits of the hash of its answers. They are there for the machine that
/// differs: it says in which kind.
const KINDS: [(Kind, &str); 7] = [
    (Kind::Line, "77a281c0"),
    (Kind::MovingPerson, "f00d7e02"),
    (Kind::MovingMiddle, "6827739f"),
    (Kind::Distance, "467f336e"),
    (Kind::ClosestPoints, "2feb41ed"),
    (Kind::Contact, "44145bc8"),
    (Kind::Tree, "6455f465"),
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
}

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

    fn word(&mut self, word: u32) {
        self.bytes.extend_from_slice(&word.to_le_bytes());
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
        let (radius, half) = (18.0, 46.0);
        let person = Capsule::new(Vector::Z * -half, Vector::Z * half, radius);
        let middle = Segment::new(Vector::Z * -half, Vector::Z * half);
        // Where its middle is when it touches the spot, seen along the way out there.
        let reach = solid.out * radius + Vector::Z * if solid.out.z < 0.0 { -half } else { half };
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
                        answers.hit(&[hit.time_of_impact], &[hit.normal]);
                    }
                    None => answers.miss(),
                }
            }
            Kind::MovingPerson | Kind::MovingMiddle => {
                let (moving, keep): (&dyn Shape, f32) = match kind {
                    Kind::MovingPerson => (&person, 0.0),
                    _ => (&middle, radius),
                };
                let options = ShapeCastOptions {
                    max_time_of_impact: 1.0,
                    target_distance: keep,
                    stop_at_penetration: !number.is_multiple_of(3),
                    compute_impact_geometry_on_penetration: true,
                };
                match cast_shapes(&at, way, moving, pose, Vector::ZERO, shape, options).unwrap() {
                    Some(hit) => {
                        answers.word(hit.status as u32);
                        answers.word(hit.subshape2);
                        answers.hit(&[hit.time_of_impact], &[hit.witness2, hit.normal2]);
                    }
                    None => answers.miss(),
                }
            }
            Kind::Distance => {
                let found = distance(&at, &person, pose, shape).unwrap();
                answers.word(u32::from(
                    intersection_test(&at, &person, pose, shape)
                        .unwrap()
                        .intersecting,
                ));
                answers.hit(&[found.distance], &[]);
            }
            Kind::ClosestPoints => match closest_points(&at, &middle, pose, shape, 64.0).unwrap() {
                ClosestPoints::WithinMargin(one, other) => {
                    answers.hit(&[], &[one, other]);
                }
                ClosestPoints::Intersecting => answers.hit(&[], &[]),
                ClosestPoints::Disjoint => answers.miss(),
            },
            Kind::Contact => match contact(&at, &person, pose, shape, 2.0).unwrap() {
                Some(found) => {
                    answers.hit(&[found.dist], &[found.point2, found.normal2]);
                }
                None => answers.miss(),
            },
            Kind::Tree => {
                let boxes: Vec<_> = (0..40)
                    .map(|_| Aabb::from_half_extents(self.vector(256.0), self.vector(64.0).abs()))
                    .collect();
                let tree = Bvh::from_leaves(BvhBuildStrategy::Binned, &boxes);
                let asked = Aabb::from_half_extents(self.vector(256.0), self.vector(64.0).abs());
                for found in tree.intersect_aabb(&asked) {
                    answers.word(found);
                }
                let around = shape.compute_aabb(pose);
                answers.hit(&[], &[around.mins, around.maxs]);
            }
        }
    }
}

/// The ground of a cell: 33 by 33 points that are 128 apart, with hills in steps of 8.
fn land(rng: &mut Rng) -> TriMesh {
    let mut height = 0.0;
    let mut points = Vec::new();
    for number in 0..33 * 33_u16 {
        height += (f32::from(u8::try_from(rng.below(17)).unwrap()) - 8.0) * 8.0;
        let [x, y] = [number % 33, number / 33].map(|side| f32::from(side) * 128.0);
        points.push(Vector::new(x, y, height));
    }
    let squares = (0..32).flat_map(|y| (0..32).map(move |x| y * 33 + x));
    let triangles =
        squares.flat_map(|west| [[west, west + 1, west + 34], [west, west + 34, west + 33]]);
    TriMesh::new(points, triangles.collect()).unwrap()
}
