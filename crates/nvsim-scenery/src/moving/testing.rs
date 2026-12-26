// SPDX-License-Identifier: GPL-3.0-only

//! Models for the tests, made here with made-up names. A length is a unit of the plugin files, and up is Z.

use nvdata_nif::figure::{Figure, FigurePart, Node};
use nvdata_nif::model::{AlphaTest, LeftOut, ModelPart, Transform, Why};
use nvdata_nif::motion::Motion;
use nvdata_nif::solid::{
    Form, Joint, JointEnd, JointKind, Material, SolidBody, SolidModel, SolidShape,
};
use nvdata_nif::surface::{Shader, ShaderKind, Surface};

use super::{Answer, Facts, Marks, Record, what_moves};

pub const STONE: u32 = 0;
pub const CLOTH: u32 = 1;
pub const METAL: u32 = 5;
pub const WOOD: u32 = 9;

type Point = [f32; 3];

/// A model that is being made. Its root is a node without a name.
#[derive(Default)]
pub struct Made {
    pub figure: Figure,
    pub solid: SolidModel,
    pub motion: Motion,
}

impl Made {
    /// A part on a node of its own with the same name.
    pub fn part(mut self, name: &str, part: ModelPart) -> Self {
        if self.figure.nodes.is_empty() {
            self.figure.nodes.push(Node::default());
        }
        self.figure.nodes.push(Node {
            name: name.to_owned(),
            parent: Some(0),
            ..Node::default()
        });
        self.figure.parts.push(FigurePart {
            node: Some(self.figure.nodes.len() - 1),
            part,
            ..FigurePart::default()
        });
        self
    }

    /// A body in the form of a box that stays, on the node with this name.
    pub fn body(mut self, node: &str, material: u32, [min, max]: [Point; 2]) -> Self {
        let half = std::array::from_fn(|axis| (max[axis] - min[axis]) / 2.0);
        let translation = std::array::from_fn(|axis| f32::midpoint(min[axis], max[axis]));
        let shape = SolidShape {
            place: Transform {
                translation,
                ..Transform::default()
            },
            material: Material(material),
            filter: None,
            form: Form::Box { half, shell: 0.0 },
        };
        self.solid.bodies.push(SolidBody {
            node: node.to_owned(),
            motion: 7,
            shapes: vec![shape],
            ..SolidBody::default()
        });
        self
    }

    /// Changes the last body.
    pub fn but(mut self, change: impl FnOnce(&mut SolidBody)) -> Self {
        change(self.solid.bodies.last_mut().unwrap());
        self
    }

    /// The last body can be pushed.
    pub fn free(self) -> Self {
        self.but(|body| (body.motion, body.mass) = (3, 5.0))
    }

    /// The last body names a joint that holds it to another one at a point.
    pub fn joint(self, kind: JointKind, other: usize, point: Point, axis: Option<Point>) -> Self {
        let own = self.solid.bodies.len() - 1;
        let ends = [own, other].map(|body| Some(JointEnd { body, point }));
        self.but(|body| body.joints.push(Joint { kind, ends, axis }))
    }

    /// The figure has a block of this type that a reader left out as a movement.
    pub fn controller(mut self, kind: &str) -> Self {
        self.figure.left_out.push(LeftOut {
            block: 1,
            kind: kind.to_owned(),
            why: Why::Movement,
        });
        self
    }

    pub fn facts(&self) -> Facts {
        Facts::new(&self.figure, Some(&self.solid), Some(&self.motion))
    }

    /// The answer when nothing but the model says anything.
    pub fn answer(&self) -> Answer {
        self.named("made/up.nif")
    }

    pub fn named(&self, file: &str) -> Answer {
        self.marked(file, &Marks::default())
    }

    pub fn marked(&self, file: &str, marks: &Marks) -> Answer {
        what_moves(file, Record::Other, &self.facts(), marks)
    }
}

/// A part of flat pieces with four corners each, which are seen from one side.
pub fn cards(pieces: &[[Point; 4]]) -> ModelPart {
    let corners = 0..u16::try_from(pieces.len()).unwrap();
    let triangles = corners.flat_map(|piece| {
        let first = 4 * piece;
        [[first, first + 1, first + 2], [first, first + 2, first + 3]]
    });
    ModelPart {
        positions: pieces.concat(),
        triangles: triangles.collect(),
        ..ModelPart::default()
    }
}

/// A box with its six sides.
pub fn cuboid([[x, y, z], [far_x, far_y, far_z]]: [Point; 2]) -> ModelPart {
    let side = |a: Point, b: Point, c: Point, d: Point| [a, b, c, d];
    let level = |z| side([x, y, z], [far_x, y, z], [far_x, far_y, z], [x, far_y, z]);
    let front = |y| side([x, y, z], [far_x, y, z], [far_x, y, far_z], [x, y, far_z]);
    let end = |x| side([x, y, z], [x, far_y, z], [x, far_y, far_z], [x, y, far_z]);
    cards(&[
        level(z),
        level(far_z),
        front(y),
        front(far_y),
        end(x),
        end(far_x),
    ])
}

/// A flat card that stands along X, seen from both sides.
pub fn sheet([x, far_x]: [f32; 2], [z, far_z]: [f32; 2]) -> ModelPart {
    ModelPart {
        double_sided: true,
        ..cards(&[[
            [x, 0.0, z],
            [far_x, 0.0, z],
            [far_x, 0.0, far_z],
            [x, 0.0, far_z],
        ]])
    }
}

/// Two cards that cross each other, 60 wide and 80 high, with holes from their texture.
pub fn crossed_cards() -> ModelPart {
    let card = |x: f32, y: f32| [[-x, -y, 0.0], [x, y, 0.0], [x, y, 80.0], [-x, -y, 80.0]];
    cut_out(cards(&[card(30.0, 0.0), card(0.0, 30.0)]))
}

pub fn cut_out(mut part: ModelPart) -> ModelPart {
    part.alpha.test = Some(AlphaTest {
        function: 4,
        threshold: 128,
    });
    part
}

pub fn shaded(kind: ShaderKind, part: ModelPart) -> ModelPart {
    ModelPart {
        surface: Some(Surface {
            shader: Some(Shader {
                kind,
                ..Shader::default()
            }),
            ..Surface::default()
        }),
        ..part
    }
}
