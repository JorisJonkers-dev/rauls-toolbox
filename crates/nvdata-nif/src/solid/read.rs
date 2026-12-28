// SPDX-License-Identifier: GPL-3.0-only
//! Reads the blocks of a body and of its shapes.

use super::{
    Filter, Form, LARGEST, MAX_DEPTH, Material, SolidBody, SolidShape, UNITS, Whose, WindFlags,
};
use crate::block::{AvObject, Body};
use crate::io::Reader;
use crate::links::{Links, Result, Wrong, ended, wrong};
use crate::model::{Transform, Why};
use crate::motion::Pose;

type Read<T> = std::result::Result<T, Wrong>;

/// What it costs to look at a shape, in bytes. Many lists can name one shape, so the way through them needs an end too.
const LOOK: usize = 64;

/// What a piece of a mesh costs besides its points and triangles, in bytes and rounded up.
const PIECE: usize = 64;

/// How far three rows may be from a turn.
const TURN: f32 = 0.01;

/// Below this stream the block that joins a body to a bone has two numbers more (claim C1 of `specs/nif/joints.md`).
const OLD_BLEND: u32 = 9;

/// Reads a block from its first field to its last.
fn fields<'a, T>(
    block: usize,
    bytes: &'a [u8],
    read: impl FnOnce(&mut Reader<'a>) -> Read<T>,
) -> Result<T> {
    let mut reader = Reader::new(bytes);
    let all = read(&mut reader).and_then(|all| ended(&reader).map(|()| all));
    all.map_err(|what| what.at(block))
}

/// A body that was found, before its joints are looked at.
pub(crate) struct Found {
    pub body: SolidBody,
    /// Its block.
    pub block: usize,
    /// From the space of its fields to that of the model.
    pub place: Transform,
    /// The joints that it names.
    pub joints: Vec<i32>,
    pub numbers: Numbers,
}

/// What a body has beside [`SolidBody`], as the file has it: any of these can be no number.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Numbers {
    /// Its middle, in its own space.
    pub middle: [f32; 3],
    /// How much of its speed and of its turning it loses in a second.
    pub slows: [f32; 2],
    pub friction: f32,
    pub bounce: f32,
}

/// The body that hangs from a node or a drawn shape, when there is one with a shape (claims C1 to C10).
pub(crate) fn body(
    links: &mut Links<'_>,
    whose: Whose,
    from: usize,
    av: &AvObject,
    outer: &Transform,
    hidden: bool,
) -> Result<Option<Found>> {
    let Some(object) = links.link(from, av.collision_object)? else {
        return Ok(None);
    };
    let kind = links.kind(object);
    let of_a_bone = kind == b"bhkBlendCollisionObject";
    let why = match kind {
        b"bhkCollisionObject" => None,
        b"bhkBlendCollisionObject" if whose == Whose::Bones => None,
        b"bhkBlendCollisionObject" => Some(Why::Ragdoll),
        b"bhkPCollisionObject" | b"bhkSPCollisionObject" => Some(Why::Region),
        _ => Some(Why::Unknown),
    };
    if let Some(why) = why {
        links.leave_out(object, why);
        return Ok(None);
    }
    let old = links.profile().user_version2 < OLD_BLEND;
    let bytes = links.look_at(object, kind)?;
    let (target, flags, body) = fields(object, bytes, |r| {
        let all = (r.i32()?, r.u16()?, r.i32()?);
        if of_a_bone {
            // How an animation and the body go together. In the files of an older game two more numbers follow.
            r.take(if old { 16 } else { 8 })?;
        }
        Ok(all)
    })?;
    links.link(object, target)?;
    let Some(block) = links.link(object, body)? else {
        links.leave_out(object, Why::Empty);
        return Ok(None);
    };
    let kind = links.kind(block);
    let why = match kind {
        b"bhkRigidBody" | b"bhkRigidBodyT" => None,
        b"bhkSimpleShapePhantom" | b"bhkAabbPhantom" => Some(Why::Region),
        _ => Some(Why::Unknown),
    };
    if let Some(why) = why {
        links.leave_out(block, why);
        return Ok(None);
    }
    let bytes = links.look_at(block, kind)?;
    links.spend(block, bytes.len())?;
    let body = fields(block, bytes, |r| BodyFields::read(r, kind.ends_with(b"T")))?;
    let Some(place) = body.place else {
        links.leave_out(block, Why::Place);
        return no_joints(links, block, &body.joints);
    };
    let place = outer.after(&place);
    let mut shapes = Shapes {
        links,
        found: Vec::new(),
        above: Vec::new(),
    };
    shapes.link(block, body.shape, &place)?;
    let shapes = shapes.found;
    if shapes.is_empty() {
        return no_joints(links, block, &body.joints);
    }
    Ok(Some(Found {
        body: SolidBody {
            node: links.text(from, av.net.name)?,
            hidden,
            filter: body.filter,
            flags,
            motion: body.motion,
            quality: body.quality,
            mass: body.mass,
            wind: body.wind,
            shapes,
            joints: Vec::new(),
        },
        block,
        place,
        joints: body.joints,
        numbers: body.numbers,
    }))
}

/// Names the joints of a body that is not read.
fn no_joints(links: &mut Links<'_>, body: usize, joints: &[i32]) -> Result<Option<Found>> {
    for joint in joints {
        links.leave_out_link(body, *joint, Why::Joint)?;
    }
    Ok(None)
}

/// The fields of a body that are taken (claim C3).
struct BodyFields {
    shape: i32,
    filter: Filter,
    /// Where the body stands on its node. Nothing when its turn is none.
    place: Option<Transform>,
    mass: f32,
    motion: u8,
    quality: u8,
    joints: Vec<i32>,
    wind: WindFlags,
    numbers: Numbers,
}

impl BodyFields {
    fn read(r: &mut Reader<'_>, placed: bool) -> Read<Self> {
        let shape = r.i32()?;
        let filter = filter(r)?;
        // What it is for the search, how it answers a bump, and the filter once more.
        r.take(20 + 4 + 20)?;
        let [move_x, move_y, move_z, _] = r.f32s()?;
        let turn = r.f32s()?;
        // Its two speeds, and how its weight is spread.
        r.take(16 + 16 + 48)?;
        let [middle_x, middle_y, middle_z, _] = r.f32s()?;
        let mass = size(r.f32()?)?;
        let [slows, slows_turning, friction, bounce] = r.f32s()?;
        // Its limits.
        r.take(3 * 4)?;
        let motion = r.u8()?;
        r.take(2)?;
        let quality = r.u8()?;
        r.take(12)?;
        let count = r.count32("joints", 4)?;
        let joints = r.i32s(count)?;
        let wind = WindFlags(r.u32()?);
        let place = if placed {
            turned(turn, lengths([move_x, move_y, move_z], UNITS)?)?
        } else {
            Some(Transform::default())
        };
        Ok(Self {
            shape,
            filter,
            place,
            mass,
            motion,
            quality,
            joints,
            wind,
            numbers: Numbers {
                middle: [middle_x, middle_y, middle_z],
                slows: [slows, slows_turning],
                friction,
                bounce,
            },
        })
    }
}

/// The place of a body from the four numbers of its turn, x, y, z and w (claims C5 and C6), and its move. Nothing when
/// they are no turn.
fn turned(turn: [f32; 4], translation: [f32; 3]) -> Read<Option<Transform>> {
    let [x, y, z, w] = turn;
    for n in turn {
        number(n)?;
    }
    let pose = Pose {
        translation: Some(translation),
        rotation: Some([w, x, y, z]),
        scale: None,
    };
    let length = x * x + y * y + z * z + w * w;
    let is_one = (length - 1.0).abs() <= TURN;
    Ok(is_one.then(|| pose.over(&Transform::default())))
}

fn filter(r: &mut Reader<'_>) -> Read<Filter> {
    Ok(Filter {
        layer: r.u8()?,
        flags: r.u8()?,
        group: r.u16()?,
    })
}

pub(crate) fn number(n: f32) -> Read<f32> {
    if n.abs() <= LARGEST {
        Ok(n)
    } else {
        Err(Wrong("has something that is no number or is far too large"))
    }
}

/// A length, a weight or something else that is never below 0.
fn size(n: f32) -> Read<f32> {
    if number(n)? < 0.0 {
        return Err(Wrong("has a size below 0"));
    }
    Ok(n)
}

/// A place or a way, and what each of its numbers is worth.
pub(crate) fn lengths(numbers: [f32; 3], unit: f32) -> Read<[f32; 3]> {
    let [x, y, z] = numbers.map(number);
    Ok([x? * unit, y? * unit, z? * unit])
}

/// Three rows that turn and neither stretch nor mirror.
fn is_turn(rows: &[[f32; 3]; 3]) -> bool {
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let [x, y, z] = *rows;
    let across = [
        x[1] * y[2] - x[2] * y[1],
        x[2] * y[0] - x[0] * y[2],
        x[0] * y[1] - x[1] * y[0],
    ];
    let ones = [dot(x, x), dot(y, y), dot(z, z), dot(across, z)];
    let noughts = [dot(x, y), dot(y, z), dot(z, x)];
    ones.iter().all(|n| (n - 1.0).abs() <= TURN) && noughts.iter().all(|n| n.abs() <= TURN)
}

/// The way through the shapes of a body.
struct Shapes<'l, 'a> {
    links: &'l mut Links<'a>,
    found: Vec<SolidShape>,
    /// The shapes that the present one stands in.
    above: Vec<usize>,
}

impl<'a> Shapes<'_, 'a> {
    /// The shape that a block names.
    fn link(&mut self, from: usize, link: i32, place: &Transform) -> Result<()> {
        let Some(block) = self.links.link(from, link)? else {
            self.links.leave_out(from, Why::Empty);
            return Ok(());
        };
        if self.above.contains(&block) {
            return Err(wrong(block, "is a shape that contains itself"));
        }
        if self.above.len() == MAX_DEPTH {
            return Err(wrong(block, "stands in more shapes than are read"));
        }
        self.links.spend(block, LOOK)?;
        self.above.push(block);
        self.shape(block, place)?;
        self.above.pop();
        Ok(())
    }

    fn shape(&mut self, block: usize, place: &Transform) -> Result<()> {
        let kind = self.links.kind(block);
        let read = match kind {
            b"bhkSphereShape" => Self::ball,
            b"bhkBoxShape" => Self::cuboid,
            b"bhkCapsuleShape" => Self::capsule,
            b"bhkConvexVerticesShape" => Self::hull,
            b"bhkMultiSphereShape" => Self::balls,
            b"bhkTransformShape" | b"bhkConvexTransformShape" => Self::placed,
            b"bhkListShape" => Self::list,
            b"bhkConvexListShape" => Self::convex_list,
            b"bhkMoppBvTreeShape" => Self::tree,
            b"bhkPackedNiTriStripsShape" => Self::packed,
            b"bhkNiTriStripsShape" => Self::strips,
            _ => {
                self.links.leave_out(block, Why::Unknown);
                return Ok(());
            }
        };
        let bytes = self.links.look_at(block, kind)?;
        read(self, block, bytes, place)
    }

    /// Takes a shape, when it stands somewhere.
    fn found(
        &mut self,
        block: usize,
        place: &Transform,
        material: Material,
        filter: Option<Filter>,
        form: Form,
    ) -> Result<()> {
        if !place.is_finite() {
            return Err(wrong(block, "has a place that is no number"));
        }
        if place.scale <= 0.0 || !is_turn(&place.rotation) {
            self.links.leave_out(block, Why::Place);
            return Ok(());
        }
        let far = place.translation.iter().any(|n| n.abs() > LARGEST);
        if far || place.scale > LARGEST {
            return Err(wrong(block, "has a place that is far too large"));
        }
        self.links.spend(block, size_of::<SolidShape>())?;
        self.found.push(SolidShape {
            place: *place,
            material,
            filter,
            form,
        });
        Ok(())
    }

    /// Claim C15.
    fn ball(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (material, radius) = fields(block, bytes, convex)?;
        if radius == 0.0 {
            self.links.leave_out(block, Why::Empty);
            return Ok(());
        }
        self.found(block, place, material, None, Form::Ball { radius })
    }

    /// Claim C16.
    fn cuboid(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (material, shell, half) = fields(block, bytes, |r| {
            let (material, shell) = convex(r)?;
            r.take(8)?;
            let [x, y, z, _] = r.f32s()?;
            let half = lengths([size(x)?, size(y)?, size(z)?], UNITS)?;
            Ok((material, shell, half))
        })?;
        if half.iter().all(|n| *n == 0.0) {
            self.links.leave_out(block, Why::Empty);
            return Ok(());
        }
        self.found(block, place, material, None, Form::Box { half, shell })
    }

    /// Claim C17.
    fn capsule(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (material, radius, ends) = fields(block, bytes, |r| {
            let (material, radius) = convex(r)?;
            r.take(8)?;
            // The fourth number of each is the radius once more.
            let [[ax, ay, az, _], [bx, by, bz, _]] = [r.f32s()?, r.f32s()?];
            let ends = [lengths([ax, ay, az], UNITS)?, lengths([bx, by, bz], UNITS)?];
            Ok((material, radius, ends))
        })?;
        if radius == 0.0 {
            self.links.leave_out(block, Why::Empty);
            return Ok(());
        }
        self.found(block, place, material, None, Form::Capsule { ends, radius })
    }

    /// Claim C18.
    fn hull(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let links = &mut *self.links;
        let (material, shell, points) = fields(block, bytes, |r| {
            let (material, shell) = convex(r)?;
            r.take(24)?;
            let count = r.count32("points", 16)?;
            links.count(count * size_of::<[f32; 3]>())?;
            let mut points = Vec::with_capacity(count);
            for _ in 0..count {
                let [x, y, z, _] = r.f32s()?;
                points.push(lengths([x, y, z], UNITS)?);
            }
            let planes = r.count32("planes", 16)?;
            r.take(planes * 16)?;
            Ok((material, shell, points))
        })?;
        if points.is_empty() {
            self.links.leave_out(block, Why::Empty);
            return Ok(());
        }
        self.found(block, place, material, None, Form::Hull { points, shell })
    }

    /// Claim C19.
    fn balls(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (material, balls) = fields(block, bytes, |r| {
            let material = Material(r.u32()?);
            r.take(12)?;
            let count = r.count32("balls", 16)?;
            Ok((material, r.take(count * 16)?))
        })?;
        let mut balls = Reader::new(balls);
        let mut any = false;
        while balls.remaining() > 0 {
            let ball = balls.f32s().map_err(Wrong::from);
            let ball = ball.and_then(|[x, y, z, radius]| {
                Ok((lengths([x, y, z], UNITS)?, size(radius)? * UNITS))
            });
            let (translation, radius) = ball.map_err(|what| what.at(block))?;
            if radius > 0.0 {
                any = true;
                let place = place.after(&Transform {
                    translation,
                    ..Transform::default()
                });
                self.found(block, &place, material, None, Form::Ball { radius })?;
            }
        }
        if !any {
            self.links.leave_out(block, Why::Empty);
        }
        Ok(())
    }

    /// A shape that is turned and moved (claims C20 and C21).
    fn placed(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (shape, own) = fields(block, bytes, |r| {
            let shape = r.i32()?;
            r.take(4 + 4 + 8)?; // the material, the radius and nothing
            let columns: [[f32; 4]; 4] = [r.f32s()?, r.f32s()?, r.f32s()?, r.f32s()?];
            let [x, y, z, [move_x, move_y, move_z, _]] = columns;
            let own = Transform {
                rotation: [
                    lengths([x[0], y[0], z[0]], 1.0)?,
                    lengths([x[1], y[1], z[1]], 1.0)?,
                    lengths([x[2], y[2], z[2]], 1.0)?,
                ],
                scale: 1.0,
                translation: lengths([move_x, move_y, move_z], UNITS)?,
            };
            Ok((shape, own))
        })?;
        self.link(block, shape, &place.after(&own))
    }

    /// Claim C22.
    fn list(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let shapes = fields(block, bytes, |r| {
            let count = r.count32("shapes", 4)?;
            let shapes = r.take(count * 4)?;
            r.take(4 + 24)?; // the material, and what it says of its shapes
            let count = r.count32("filters", 4)?;
            r.take(count * 4)?;
            Ok(shapes)
        })?;
        self.all(block, shapes, place)
    }

    /// Claim C22.
    fn convex_list(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let shapes = fields(block, bytes, |r| {
            let count = r.count32("shapes", 4)?;
            let shapes = r.take(count * 4)?;
            r.take(4 + 4 + 8 + 12 + 1 + 4)?;
            Ok(shapes)
        })?;
        self.all(block, shapes, place)
    }

    fn all(&mut self, block: usize, shapes: &[u8], place: &Transform) -> Result<()> {
        if shapes.is_empty() {
            self.links.leave_out(block, Why::Empty);
        }
        for link in shapes.as_chunks().0 {
            let link = i32::from_le_bytes(*link);
            if link != -1 {
                self.link(block, link, place)?;
            }
        }
        Ok(())
    }

    /// The tree finds triangles faster and is not taken (claims C24 and C25).
    fn tree(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (shape, scale) = fields(block, bytes, |r| {
            let shape = r.i32()?;
            r.take(12)?;
            let scale = r.f32()?;
            let length = r.u32()?;
            r.take(16)?;
            let length = r.check_count("the tree", length, 1)?;
            r.take(length)?;
            Ok((shape, scale))
        })?;
        if scale.to_bits() != 1.0_f32.to_bits() {
            self.links.leave_out(block, Why::Scale);
        }
        self.link(block, shape, place)
    }

    /// Claims C26 to C32.
    fn packed(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (shell, scale, data) = fields(block, bytes, |r| {
            r.take(8)?;
            let shell = size(r.f32()?)? * UNITS;
            r.take(4)?;
            let [x, y, z, _] = r.f32s()?;
            r.take(4 + 16)?; // the radius and the scale once more
            Ok((shell, lengths([x, y, z], 1.0)?, r.i32()?))
        })?;
        let Some(data) = self.links.link(block, data)? else {
            self.links.leave_out(block, Why::Empty);
            return Ok(());
        };
        if scale.iter().any(|n| *n <= 0.0) {
            self.links.leave_out(block, Why::Place);
            return Ok(());
        }
        let bytes = self.links.look_at(data, b"hkPackedNiTriStripsData")?;
        let links = &mut *self.links;
        let pieces = fields(data, bytes, |r| pieces(r, links, scale))?;
        let Some(pieces) = pieces else {
            self.links.leave_out(data, Why::Packed);
            return Ok(());
        };
        let mut any = false;
        for piece in pieces {
            if !piece.triangles.is_empty() {
                any = true;
                let form = Form::Mesh {
                    points: piece.points,
                    triangles: piece.triangles,
                    shell,
                };
                self.found(data, place, piece.material, Some(piece.filter), form)?;
            }
        }
        if !any {
            self.links.leave_out(data, Why::Empty);
        }
        Ok(())
    }

    /// Claims C33 to C36.
    fn strips(&mut self, block: usize, bytes: &'a [u8], place: &Transform) -> Result<()> {
        let (material, shell, scale, all, filters) = fields(block, bytes, |r| {
            let (material, shell) = convex(r)?;
            r.take(20 + 4)?;
            let [x, y, z, _] = r.f32s()?;
            let scale = lengths([x, y, z], 1.0)?;
            let count = r.count32("meshes", 4)?;
            let all = r.take(count * 4)?;
            let count = r.count32("filters", 4)?;
            Ok((material, shell, scale, all, r.take(count * 4)?))
        })?;
        if all.is_empty() {
            self.links.leave_out(block, Why::Empty);
        }
        if scale.iter().any(|n| *n <= 0.0) {
            self.links.leave_out(block, Why::Place);
            return Ok(());
        }
        let mut filters = Reader::new(filters);
        for link in all.as_chunks().0 {
            let link = i32::from_le_bytes(*link);
            let filter = filter(&mut filters).ok();
            let Some(data) = self.links.link(block, link)? else {
                continue;
            };
            let Body::TriStripsData(mesh) = self.links.body(data) else {
                return Err(wrong(data, "is of another type than its place asks for"));
            };
            let places = mesh.geometry.vertices.as_deref().unwrap_or_default();
            let corners = mesh.strips.iter().flatten().flatten().count();
            let bytes = size_of_val(places) + corners * size_of::<[u16; 3]>();
            self.links.spend(data, LOOK + bytes)?;
            let triangles = mesh.to_triangles();
            if triangles.is_empty() {
                self.links.leave_out(data, Why::Empty);
                continue;
            }
            let last = triangles.as_flattened().iter().copied().max();
            if last.map_or(0, usize::from) >= places.len() {
                return Err(wrong(
                    data,
                    "has a triangle with a corner that is not there",
                ));
            }
            let points = places.iter().map(|at| scaled(*at, scale));
            let form = Form::Mesh {
                points: points.collect::<Read<_>>().map_err(|what| what.at(data))?,
                triangles,
                shell,
            };
            self.found(data, place, material, filter, form)?;
        }
        Ok(())
    }
}

/// What a convex shape begins with: its material and its radius (claim C13).
fn convex(r: &mut Reader<'_>) -> Read<(Material, f32)> {
    Ok((Material(r.u32()?), size(r.f32()?)? * UNITS))
}

/// A point of a mesh that is stretched along its axes (claims C27 and C35).
fn scaled(point: [f32; 3], scale: [f32; 3]) -> Read<[f32; 3]> {
    let [x, y, z] = lengths(point, 1.0)?;
    lengths([x * scale[0], y * scale[1], z * scale[2]], 1.0)
}

/// A piece of a packed mesh, with its own points.
struct Piece {
    filter: Filter,
    material: Material,
    /// Its first point in the block.
    first: usize,
    points: Vec<[f32; 3]>,
    triangles: Vec<[u16; 3]>,
}

/// The pieces of a packed mesh (claims C28 to C31), or nothing when its points are in another form (claim C32).
fn pieces(r: &mut Reader<'_>, links: &mut Links<'_>, scale: [f32; 3]) -> Read<Option<Vec<Piece>>> {
    let count = r.count32("triangles", 8)?;
    let triangles = r.take(count * 8)?;
    let count = r.u32()?;
    let packed = r.u8()? != 0;
    let wide = if packed { 6 } else { 12 };
    let count = r.check_count("points", count, wide)?;
    let points = r.take(count * wide)?;
    let mut pieces = Vec::new();
    let mut first = 0;
    let own = r.count16("pieces", 12)?;
    if packed {
        r.take(own * 12)?;
        return Ok(None);
    }
    links.count(points.len() + triangles.len() + own * PIECE)?;
    let mut points = Reader::new(points);
    for _ in 0..own {
        let filter = filter(r)?;
        let length = points.check_count("the points of a piece", r.u32()?, 12);
        let length = length.map_err(|_| Wrong("has a piece with points that are not there"))?;
        let mut piece = Piece {
            filter,
            material: Material(r.u32()?),
            first,
            points: Vec::with_capacity(length),
            triangles: Vec::new(),
        };
        first += length;
        for _ in 0..length {
            let [x, y, z] = scaled(points.f32s()?, scale)?;
            piece.points.push([x * UNITS, y * UNITS, z * UNITS]);
        }
        pieces.push(piece);
    }
    let mut triangles = Reader::new(triangles);
    while triangles.remaining() > 0 {
        let corners = [triangles.u16()?, triangles.u16()?, triangles.u16()?];
        triangles.u16()?; // how it goes on into its neighbours
        // The last piece that does not begin behind the first corner.
        let at = pieces.partition_point(|piece| piece.first <= usize::from(corners[0]));
        let piece = at.checked_sub(1).and_then(|at| pieces.get_mut(at));
        let Some(piece) = piece else {
            return Err(Wrong("has a triangle and no piece"));
        };
        let mut own = [0; 3];
        for (own, corner) in own.iter_mut().zip(corners) {
            let at = usize::from(corner).checked_sub(piece.first);
            let at = at.filter(|at| *at < piece.points.len());
            let at = at.and_then(|at| u16::try_from(at).ok());
            *own = at.ok_or(Wrong("has a triangle with a corner outside its piece"))?;
        }
        piece.triangles.push(own);
    }
    Ok(Some(pieces))
}
