// SPDX-License-Identifier: GPL-3.0-only
//! A file from solid shapes that were made in code, for tests and examples.

use super::read::Numbers;
use super::{Filter, Form, Joint, Material, SolidBody, SolidModel, SolidShape, UNITS};
use crate::block::{Body, NiNode, NiTriStripsData, names};
use crate::error::{NifError, Result};
use crate::file::NifFile;
use crate::io::{len16, len32, put_f32s, put_i32, put_i32s_counted, put_u16, put_u32};
use crate::model::write::{Blocks, av, data};
use crate::model::{ModelPart, Transform};

impl SolidModel {
    /// A file with these shapes: one node for each body, which a plain root holds. [`SolidModel::of`] gives the same
    /// for it, but for the last digit of a length: a file has them divided by [`UNITS`]. What is
    /// [left out](SolidModel::left_out) is not in it.
    ///
    /// The file is for tests. A hull is written without its planes and a mesh with an empty search tree, and nobody has
    /// tried such a file in the game.
    ///
    /// A mesh with a filter of its own is written as a packed one with one piece, and one without as strips. The
    /// lengths of the second are not divided (claim C34).
    ///
    /// # Errors
    /// [`NifError::Inconsistent`] when a body has no shape, or shapes with several scales, a shape that is no mesh has
    /// a filter of its own, a mesh has a triangle with a corner that is not there, or a mesh without a filter has more
    /// than 65,535 triangles, a joint names a body that is not there, or what has no line to turn about has one.
    pub fn to_file(&self) -> Result<NifFile> {
        let mut out = Blocks::default();
        let node = |av, children| NiNode {
            av,
            children,
            effects: Vec::new(),
        };
        let root = av(-1, false, &Transform::default());
        out.add(names::NODE, Body::Node(node(root, Vec::new())))?;
        let mut children = Vec::new();
        let mut made = Vec::new();
        for body in &self.bodies {
            let first = body.shapes.first();
            let scale = first.map_or(1.0, |shape| shape.place.scale);
            let place = Transform {
                scale,
                ..Transform::default()
            };
            let mut own = av(out.text(&body.node)?, body.hidden, &place);
            // The node, the block that joins the body to it, and the body.
            let object = i32::try_from(out.list.len() + 1);
            own.collision_object = object.map_err(|_| NifError::Inconsistent("blocks"))?;
            let target = out.add(names::NODE, Body::Node(node(own, Vec::new())))?;
            children.push(target);
            let mut block = Vec::new();
            put_i32(&mut block, target);
            put_u16(&mut block, body.flags);
            put_i32(&mut block, target + 2);
            out.add(b"bhkCollisionObject", Body::Opaque(block))?;
            let at = out.list.len();
            out.add(b"bhkRigidBody", Body::Opaque(Vec::new()))?;
            let shape = out.shapes(&body.shapes, scale)?;
            made.push(Made { at, shape, scale });
        }
        for (body, own) in self.bodies.iter().zip(&made) {
            let joints = body.joints.iter().map(|joint| out.joint(joint, &made));
            let joints = joints.collect::<Result<Vec<i32>>>()?;
            let block = fields(body, &Numbers::default(), own.shape, &joints)?;
            out.list[own.at].body = Body::Opaque(block);
        }
        if let Body::Node(root) = &mut out.list[0].body {
            root.children = children;
        }
        Ok(out.file(vec![0]))
    }
}

/// A body that waits for its joints.
struct Made {
    /// The number of its block.
    at: usize,
    shape: i32,
    /// The scale of the node that it hangs from.
    scale: f32,
}

fn put_filter(out: &mut Vec<u8>, filter: Filter) {
    out.extend_from_slice(&[filter.layer, filter.flags]);
    put_u16(out, filter.group);
}

/// The fields of a body (claim C3). What the reader does not take is 0.
pub(crate) fn fields(
    body: &SolidBody,
    numbers: &Numbers,
    shape: i32,
    joints: &[i32],
) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    put_i32(&mut out, shape);
    put_filter(&mut out, body.filter);
    out.resize(out.len() + 28, 0);
    put_filter(&mut out, body.filter);
    out.resize(out.len() + 12, 0);
    put_f32s(&mut out, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]); // no move and no turn
    out.resize(out.len() + 80, 0);
    put_f32s(&mut out, &numbers.middle);
    put_f32s(&mut out, &[0.0, body.mass]);
    put_f32s(&mut out, &numbers.slows);
    put_f32s(&mut out, &[numbers.friction, numbers.bounce]);
    out.resize(out.len() + 12, 0);
    out.extend_from_slice(&[body.motion, 0, 0, body.quality]);
    out.resize(out.len() + 12, 0);
    put_i32s_counted(&mut out, joints, "joints")?;
    put_u32(&mut out, body.wind.0);
    Ok(out)
}

/// A place or a way in the unit of the physics.
pub(crate) fn small(length: [f32; 3]) -> [f32; 3] {
    length.map(|n| n / UNITS)
}

fn convex(material: Material, radius: f32) -> Vec<u8> {
    let mut out = Vec::new();
    put_u32(&mut out, material.0);
    put_f32s(&mut out, &[radius / UNITS]);
    out
}

fn put_wide(out: &mut Vec<u8>, point: [f32; 3], last: f32) {
    put_f32s(out, &small(point));
    put_f32s(out, &[last]);
}

impl Blocks {
    /// A joint in the newer order of its fields, with zeros for what the reader does not take.
    fn joint(&mut self, joint: &Joint, bodies: &[Made]) -> Result<i32> {
        let layout = joint.kind.layout(false);
        let mut out = Vec::new();
        let mut vectors = vec![[0.0; 3]; layout.vectors];
        put_u32(&mut out, 2);
        for (end, at) in joint.ends.iter().zip(layout.points) {
            let Some(end) = end else {
                put_i32(&mut out, -1);
                continue;
            };
            let there = bodies.get(end.body);
            let body = there.ok_or(NifError::Inconsistent(
                "a joint of a body that is not there",
            ))?;
            put_i32(&mut out, i32::try_from(body.at).unwrap_or(-1));
            vectors[at] = small(end.point.map(|n| n / body.scale));
        }
        put_u32(&mut out, 1); // when it is worked out
        if let Some(axis) = joint.axis {
            let axes = layout
                .axes
                .filter(|_| joint.ends.iter().any(Option::is_some));
            for at in axes.ok_or(NifError::Inconsistent(
                "a joint with a line that it cannot have",
            ))? {
                vectors[at] = axis;
            }
        }
        for vector in vectors {
            put_f32s(&mut out, &vector);
            put_f32s(&mut out, &[0.0]);
        }
        out.resize(
            out.len() + 4 * layout.numbers + usize::from(layout.motor),
            0,
        );
        self.add(joint.kind.block().as_bytes(), Body::Opaque(out))
    }

    pub(crate) fn shapes(&mut self, shapes: &[SolidShape], scale: f32) -> Result<i32> {
        let mut links = Vec::new();
        for shape in shapes {
            if shape.place.scale.to_bits() != scale.to_bits() {
                return Err(NifError::Inconsistent("a body with several scales"));
            }
            links.push(self.solid(shape)?);
        }
        let first = shapes.first();
        let material = first.ok_or(NifError::Inconsistent("a body without a shape"))?;
        if let [one] = links[..] {
            return Ok(one);
        }
        let mut list = Vec::new();
        put_i32s_counted(&mut list, &links, "shapes")?;
        put_u32(&mut list, material.material.0);
        list.resize(list.len() + 24, 0);
        put_u32(&mut list, 0); // filters
        self.add(b"bhkListShape", Body::Opaque(list))
    }

    /// A shape, in one that turns and moves it when it does not stand at the origin.
    fn solid(&mut self, shape: &SolidShape) -> Result<i32> {
        let mesh = matches!(shape.form, Form::Mesh { .. });
        if shape.filter.is_some() && !mesh {
            return Err(NifError::Inconsistent(
                "a filter for a shape that is no mesh",
            ));
        }
        let form = self.form(shape)?;
        let place = Transform {
            scale: 1.0,
            ..shape.place
        };
        if place == Transform::default() {
            return Ok(form);
        }
        let mut block = Vec::new();
        put_i32(&mut block, form);
        block.extend(convex(shape.material, 0.0));
        block.resize(block.len() + 8, 0);
        for axis in 0..3 {
            put_f32s(&mut block, &place.rotation.map(|row| row[axis]));
            put_f32s(&mut block, &[0.0]);
        }
        let translation = place.translation.map(|n| n / shape.place.scale);
        put_wide(&mut block, translation, 1.0);
        let kind: &[u8] = if mesh {
            b"bhkTransformShape"
        } else {
            b"bhkConvexTransformShape"
        };
        self.add(kind, Body::Opaque(block))
    }

    fn form(&mut self, shape: &SolidShape) -> Result<i32> {
        let material = shape.material;
        match &shape.form {
            Form::Ball { radius } => {
                let block = convex(material, *radius);
                self.add(b"bhkSphereShape", Body::Opaque(block))
            }
            Form::Box { half, shell } => {
                let mut block = convex(material, *shell);
                block.resize(block.len() + 8, 0);
                put_wide(&mut block, *half, 0.0);
                self.add(b"bhkBoxShape", Body::Opaque(block))
            }
            Form::Capsule { ends, radius } => {
                let mut block = convex(material, *radius);
                block.resize(block.len() + 8, 0);
                for end in ends {
                    put_wide(&mut block, *end, radius / UNITS);
                }
                self.add(b"bhkCapsuleShape", Body::Opaque(block))
            }
            Form::Hull { points, shell } => {
                let mut block = convex(material, *shell);
                block.resize(block.len() + 24, 0);
                put_u32(&mut block, len32(points.len(), "points")?);
                for point in points {
                    put_wide(&mut block, *point, 0.0);
                }
                put_u32(&mut block, 0); // planes
                self.add(b"bhkConvexVerticesShape", Body::Opaque(block))
            }
            Form::Mesh {
                points,
                triangles,
                shell,
            } => {
                let mut corners = triangles.as_flattened().iter();
                if corners.any(|corner| usize::from(*corner) >= points.len()) {
                    return Err(NifError::Inconsistent("a corner that is not there"));
                }
                match shape.filter {
                    Some(filter) => self.packed(material, filter, points, triangles, *shell),
                    None => self.strips(material, points, triangles, *shell),
                }
            }
        }
    }

    /// Claims C24, C26, C28 and C29.
    fn packed(
        &mut self,
        material: Material,
        filter: Filter,
        points: &[[f32; 3]],
        triangles: &[[u16; 3]],
        shell: f32,
    ) -> Result<i32> {
        let mut block = Vec::new();
        put_u32(&mut block, len32(triangles.len(), "triangles")?);
        for triangle in triangles {
            for number in triangle {
                put_u16(&mut block, *number);
            }
            put_u16(&mut block, 0);
        }
        let count = len32(points.len(), "points")?;
        put_u32(&mut block, count);
        block.push(0); // not packed any further
        for point in points {
            put_f32s(&mut block, &small(*point));
        }
        put_u16(&mut block, 1);
        put_filter(&mut block, filter);
        put_u32(&mut block, count);
        put_u32(&mut block, material.0);
        let data = self.add(b"hkPackedNiTriStripsData", Body::Opaque(block))?;

        let mut block = vec![0; 8];
        let radius = shell / UNITS;
        put_f32s(&mut block, &[radius, 0.0, 1.0, 1.0, 1.0, 0.0]);
        put_f32s(&mut block, &[radius, 1.0, 1.0, 1.0, 0.0]);
        put_i32(&mut block, data);
        let shape = self.add(b"bhkPackedNiTriStripsShape", Body::Opaque(block))?;

        let mut block = Vec::new();
        put_i32(&mut block, shape);
        block.resize(block.len() + 12, 0);
        put_f32s(&mut block, &[1.0]);
        put_u32(&mut block, 0); // the length of the tree
        block.resize(block.len() + 16, 0);
        self.add(b"bhkMoppBvTreeShape", Body::Opaque(block))
    }

    /// Claim C33. Each triangle is a strip of its own.
    fn strips(
        &mut self,
        material: Material,
        points: &[[f32; 3]],
        triangles: &[[u16; 3]],
        shell: f32,
    ) -> Result<i32> {
        let part = ModelPart {
            positions: points.to_vec(),
            ..ModelPart::default()
        };
        let mesh = NiTriStripsData {
            geometry: data(&part)?.geometry,
            num_triangles: len16(triangles.len(), "triangles")?,
            strips: Some(triangles.iter().map(|corners| corners.to_vec()).collect()),
        };
        let mesh = self.add(names::TRI_STRIPS_DATA, Body::TriStripsData(mesh))?;
        let mut block = convex(material, shell);
        block.resize(block.len() + 20, 0);
        put_u32(&mut block, 1);
        put_f32s(&mut block, &[1.0, 1.0, 1.0, 0.0]);
        put_i32s_counted(&mut block, &[mesh], "meshes")?;
        put_u32(&mut block, 0); // filters
        self.add(b"bhkNiTriStripsShape", Body::Opaque(block))
    }
}
