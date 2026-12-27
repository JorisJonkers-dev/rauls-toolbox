// SPDX-License-Identifier: GPL-3.0-only

//! Where on an emitter a particle begins, and which way is straight ahead there.

use nvdata_nif::model::Transform;
use nvdata_nif::particles::{Emission, EmitterShape, FirstWay, ObjectKind, Particles};

use crate::chance::{For, Key};
use crate::maths::{Turn, Vector, add, cross, direction, length, less, sine_and_cosine, times};

/// The shape of an emitter with its place in the space of the model.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    place: Transform,
    kind: Kind,
}

#[derive(Debug, Clone, PartialEq)]
enum Kind {
    /// The sides along the axes X, Y and Z of the object, which is the middle: claim C33 of `specs/nif/particles.md`, a
    /// `[hypothesis]`.
    Box(Vector),
    /// Around Z, by the same claim: how wide it is from its middle, and how high.
    Cylinder([f32; 2]),
    /// How wide it is from its middle.
    Ball(f32),
    Pieces(Pieces),
}

/// Points, lines or triangles in the space of the model.
#[derive(Debug, Clone, PartialEq)]
struct Pieces {
    /// A line has its end twice and a point has itself three times.
    corners: Vec<Turn>,
    /// Which way is straight ahead on each.
    ahead: Vec<Vector>,
    /// How large each is together with all before it.
    sums: Vec<f32>,
    is_flat: bool,
    is_any_way: bool,
}

/// Where a particle begins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beginning {
    pub place: Vector,
    /// The three directions from which its two angles count, the last one straight ahead.
    axes: Turn,
    /// Its way, when the angles say nothing.
    way: Option<Vector>,
}

impl Beginning {
    /// The way with these two angles in radians, as claim C31 of `specs/nif/particles.md` has them: the first one away from
    /// straight ahead, and the second one around it.
    pub fn way(&self, declination: f32, planar: f32) -> Vector {
        if let Some(way) = self.way {
            return way;
        }
        let [aside, ahead] = sine_and_cosine(declination);
        let [sine, cosine] = sine_and_cosine(planar);
        let [x, y, z] = self.axes;
        let across = add(times(x, cosine), times(y, sine));
        add(times(across, aside), times(z, ahead))
    }
}

/// Three directions, each at a right angle to the others, the last of which is this one.
fn axes(ahead: Vector) -> Turn {
    let other = if ahead[0].abs() < 0.8 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let y = direction(cross(ahead, other)).unwrap_or(other);
    [cross(y, ahead), y, ahead]
}

impl Shape {
    /// The shape of an emitter of a system. `places` are the places of all objects in the space of the model.
    pub fn of(
        shape: &EmitterShape,
        own: usize,
        particles: &Particles,
        places: &[Transform],
    ) -> Self {
        let place = |object: Option<usize>| places[object.unwrap_or(own)];
        match shape {
            EmitterShape::Box {
                object,
                width,
                height,
                depth,
            } => Self {
                place: place(*object),
                kind: Kind::Box([*width, *height, *depth]),
            },
            EmitterShape::Cylinder {
                object,
                radius,
                height,
            } => Self {
                place: place(*object),
                kind: Kind::Cylinder([*radius, *height]),
            },
            EmitterShape::Ball { object, radius } => Self {
                place: place(*object),
                kind: Kind::Ball(*radius),
            },
            EmitterShape::Nodes { object } => Self {
                place: place(*object),
                kind: lines(object.unwrap_or(own), particles, places),
            },
            EmitterShape::Meshes {
                meshes,
                first_way,
                emission,
                axis,
            } => {
                let way = at(&FirstWay::ALL, *first_way).unwrap_or(FirstWay::Normal);
                let emission = at(&Emission::ALL, *emission).unwrap_or(Emission::Vertices);
                Self {
                    place: places[own],
                    kind: surfaces(meshes, way_of(way, *axis), emission, particles, places),
                }
            }
        }
    }

    pub fn begin(&self, key: Key) -> Beginning {
        let [across, along, up] =
            [For::PlaceAcross, For::PlaceAlong, For::PlaceUp].map(|what| key.share(what));
        let local = match &self.kind {
            Kind::Box(sides) => {
                let shares = [across, along, up];
                std::array::from_fn(|axis| sides[axis] * (shares[axis] - 0.5))
            }
            Kind::Cylinder([radius, height]) => {
                let [sine, cosine] = sine_and_cosine(along * std::f32::consts::TAU);
                let away = radius * across.sqrt();
                [away * cosine, away * sine, height * (up - 0.5)]
            }
            // The largest of three even numbers is as often near 1 as a point of a ball is near its skin.
            Kind::Ball(radius) => {
                let away = across.max(along).max(up);
                times(key.any_way([For::Way, For::WayAround]), radius * away)
            }
            Kind::Pieces(pieces) => return pieces.begin(key, [across, along]),
        };
        let column = |axis: usize| {
            let row = self.place.rotation;
            [row[0][axis], row[1][axis], row[2][axis]]
        };
        Beginning {
            place: self.place.point(local),
            axes: [column(0), column(1), column(2)],
            way: None,
        }
    }
}

impl Pieces {
    /// Nothing but this place, when there is no piece.
    fn or_point(mut self, place: &Transform) -> Kind {
        let last = self.sums.last().copied().unwrap_or(0.0);
        if last.is_finite() && last > 0.0 {
            return Kind::Pieces(self);
        }
        self.corners = vec![[place.translation; 3]];
        self.ahead = vec![place.direction([0.0, 0.0, 1.0])];
        self.sums = vec![1.0];
        Kind::Pieces(self)
    }

    fn add(&mut self, corners: Turn, ahead: Vector, size: f32) {
        let before = self.sums.last().copied().unwrap_or(0.0);
        self.corners.push(corners);
        self.ahead.push(ahead);
        self.sums.push(before + size);
    }

    fn begin(&self, key: Key, [mut across, mut along]: [f32; 2]) -> Beginning {
        let last = self.sums.len() - 1;
        let wanted = key.share(For::PlaceOnShape) * self.sums[last];
        let piece = self.sums.partition_point(|sum| *sum <= wanted).min(last);
        if !self.is_flat {
            along = 0.0;
        } else if across + along > 1.0 {
            // The other half of the square, turned round, so that every point is as likely as the next.
            (across, along) = (1.0 - across, 1.0 - along);
        }
        let [a, b, c] = self.corners[piece];
        let ways = add(times(less(b, a), across), times(less(c, a), along));
        Beginning {
            place: add(a, ways),
            axes: axes(self.ahead[piece]),
            way: self
                .is_any_way
                .then(|| key.any_way([For::Way, For::WayAround])),
        }
    }
}

fn at<T: Copy, const N: usize>(all: &[T; N], number: u32) -> Option<T> {
    all.get(usize::try_from(number).ok()?).copied()
}

/// Whether an object is another one or hangs below it.
fn is_below(particles: &Particles, object: usize, above: usize) -> bool {
    let mut next = Some(object);
    while let Some(one) = next {
        if one == above {
            return true;
        }
        // What is above comes first in the list, so this ends.
        next = particles.objects[one].parent.filter(|parent| *parent < one);
    }
    false
}

/// The lines between a node and those below it: claim C29 of `specs/nif/particles.md`.
fn lines(node: usize, particles: &Particles, places: &[Transform]) -> Kind {
    let ahead = places[node].direction([0.0, 0.0, 1.0]);
    let mut pieces = Pieces {
        corners: Vec::new(),
        ahead: Vec::new(),
        sums: Vec::new(),
        is_flat: false,
        is_any_way: false,
    };
    for (number, object) in particles.objects.iter().enumerate() {
        let is_node = matches!(object.kind, ObjectKind::Node(_));
        let Some(parent) = object.parent.filter(|_| is_node && number != node) else {
            continue;
        };
        if is_below(particles, number, node) {
            let [from, to] = [parent, number].map(|one| places[one].translation);
            pieces.add([from, to, to], ahead, length(less(to, from)));
        }
    }
    pieces.or_point(&places[node])
}

/// Which way a mesh gives a particle: along an axis, any way, or along the normal, which is neither.
fn way_of(way: FirstWay, axis: Vector) -> (Option<Vector>, bool) {
    match way {
        FirstWay::Normal => (None, false),
        FirstWay::Random => (None, true),
        FirstWay::Axis => (Some(direction(axis).unwrap_or([0.0, 0.0, 1.0])), false),
    }
}

/// The points, edges or triangles of meshes: claim C30.
fn surfaces(
    meshes: &[usize],
    (axis, is_any_way): (Option<Vector>, bool),
    emission: Emission,
    particles: &Particles,
    places: &[Transform],
) -> Kind {
    let mut pieces = Pieces {
        corners: Vec::new(),
        ahead: Vec::new(),
        sums: Vec::new(),
        is_flat: emission == Emission::Faces,
        is_any_way,
    };
    for (number, object) in particles.objects.iter().enumerate() {
        let ObjectKind::Shape(Some(part)) = &object.kind else {
            continue;
        };
        if !meshes.iter().any(|mesh| is_below(particles, number, *mesh)) {
            continue;
        }
        let place = &places[number];
        let axis = axis.map(|axis| place.direction(axis));
        let point = |corner: u16| {
            let point = part.positions.get(usize::from(corner));
            place.point(point.copied().unwrap_or_default())
        };
        for triangle in &part.triangles {
            let [a, b, c] = triangle.map(point);
            let normal = cross(less(b, a), less(c, a));
            let ahead = axis.or_else(|| direction(normal));
            let ahead = ahead.unwrap_or([0.0, 0.0, 1.0]);
            let sides = [[a, b], [b, c], [c, a]];
            match emission {
                Emission::Vertices => {}
                Emission::FaceCentres => {
                    let middle = times(add(a, add(b, c)), 1.0 / 3.0);
                    pieces.add([middle; 3], ahead, 1.0);
                }
                Emission::EdgeCentres => {
                    for [from, to] in sides {
                        pieces.add([times(add(from, to), 0.5); 3], ahead, 1.0);
                    }
                }
                Emission::Faces => pieces.add([a, b, c], ahead, length(normal)),
                Emission::Edges => {
                    for [from, to] in sides {
                        pieces.add([from, to, to], ahead, length(less(to, from)));
                    }
                }
            }
        }
        if emission == Emission::Vertices {
            let normals = part.normals.as_deref().unwrap_or_default();
            for (corner, position) in part.positions.iter().enumerate() {
                let normal = normals.get(corner).and_then(|normal| direction(*normal));
                let ahead = axis.or_else(|| normal.map(|normal| place.direction(normal)));
                let ahead = ahead.unwrap_or([0.0, 0.0, 1.0]);
                pieces.add([place.point(*position); 3], ahead, 1.0);
            }
        }
    }
    let own = meshes
        .first()
        .map_or_else(Transform::default, |mesh| places[*mesh]);
    pieces.or_point(&own)
}
