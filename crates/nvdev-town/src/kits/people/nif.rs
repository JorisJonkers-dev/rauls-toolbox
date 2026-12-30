// SPDX-License-Identifier: GPL-3.0-only

//! The files of people: a skeleton, models that hang on it, and movements, in the units and with the axes of a plugin.

use nvdata_nif::figure::{self, Figure, FigurePart, Node};
use nvdata_nif::model::{Alpha, AlphaTest, ModelPart, Tangents, Transform};
use nvdata_nif::motion::{
    Channel, Curve, Key, Motion, Movement, Repeat, Rotation, Sequence, Target, Track,
    TransformTrack, Turning,
};
use nvdata_nif::surface::{Material, ShaderFlag};

use super::bones::{self, BONES, HEAD, HIP};
use super::cast::Picture;
use super::maths::{Quat, V3, add, long, sub};
use super::pose::Stance;
use super::sheet::directions;
use crate::kit::Part;

/// How many units a metre has: claim C5 of `specs/records/placed-reference.md`.
pub const UNITS: f32 = 70.0;

/// The engine turns the head about a node with this name. It stands before our own bone, at the same joint, so that our bones
/// keep their names.
pub const TURNS_THE_HEAD: &str = "Bip01 Head";

/// A direction with the axes of a plugin: X to the east, Y to the north, Z upwards.
pub const fn direction([x, y, z]: V3) -> V3 {
    [x, -z, y]
}

/// A place in the units of a plugin.
pub fn to_plugin(at: V3) -> V3 {
    direction(at).map(|n| n * UNITS)
}

/// A turn as a file has it: w first.
const fn turn(Quat([x, y, z, w]): Quat) -> [f32; 4] {
    [w, x, -z, y]
}

fn moved(by: V3) -> Transform {
    Transform {
        translation: to_plugin(by),
        ..Transform::default()
    }
}

/// The nodes of the bones, and which one each bone is.
fn tree(joints: &[V3; BONES]) -> (Vec<Node>, [usize; BONES]) {
    let mut nodes: Vec<Node> = Vec::with_capacity(BONES + 1);
    let mut numbers = [0; BONES];
    let parents = bones::parents();
    for (bone, name) in bones::names().into_iter().enumerate() {
        let above = (bone > 0).then(|| numbers[parents[bone]]);
        let from = if bone > 0 {
            joints[parents[bone]]
        } else {
            [0.0; 3]
        };
        let mut node = Node {
            name: name.to_owned(),
            parent: above,
            transform: moved(sub(joints[bone], from)),
            hidden: false,
        };
        if bone == HEAD {
            nodes.push(Node {
                name: TURNS_THE_HEAD.to_owned(),
                ..node.clone()
            });
            node.parent = Some(nodes.len() - 1);
            node.transform = Transform::default();
        }
        numbers[bone] = nodes.len();
        nodes.push(node);
    }
    (nodes, numbers)
}

/// One shape of a model.
pub struct Shape<'a> {
    /// Its name, by which the engine tells the two shapes of a hair apart.
    pub name: &'a str,
    /// What is drawn.
    pub part: &'a Part,
    /// What it is, for what it does with light.
    pub is: Picture,
    /// Its colours and its bumps. The second one can be empty.
    pub textures: [String; 2],
}

/// The bytes of a skeleton.
pub fn skeleton(joints: &[V3; BONES]) -> Vec<u8> {
    let (nodes, _) = tree(joints);
    written(&Figure {
        nodes,
        ..Figure::default()
    })
}

/// The bytes of a model with these shapes.
pub fn model(joints: &[V3; BONES], shapes: &[Shape]) -> Vec<u8> {
    let (nodes, numbers) = tree(joints);
    let parts = shapes.iter().map(|shape| FigurePart {
        name: shape.name.to_owned(),
        node: Some(0),
        part: drawn(shape),
        skin: bound(shape.part, joints, &numbers),
        hidden: false,
    });
    written(&Figure {
        parts: parts.collect(),
        nodes,
        ..Figure::default()
    })
}

fn written(figure: &Figure) -> Vec<u8> {
    let bytes = figure.to_file().and_then(|file| file.write());
    bytes.expect("a person is made of parts that a file can hold")
}

fn drawn(shape: &Shape) -> ModelPart {
    let part = shape.part;
    let [across, down] = directions(part);
    let of = |all: &[V3], to: fn(V3) -> V3| all.iter().map(|one| to(*one)).collect::<Vec<_>>();
    let short = |n: u32| u16::try_from(n).expect("a part has fewer points than 2^16");
    let colours = part
        .tint
        .iter()
        .map(|tint| tint.map(|n| f32::from(n) / 255.0));
    let hair = matches!(shape.is, Picture::Straight | Picture::Curled);
    let fades = hair || shape.is == Picture::Lashes;
    let mut drawn = ModelPart {
        positions: of(&part.at, to_plugin),
        normals: Some(of(&part.normals, direction)),
        uv: Some(part.uv.clone()),
        colours: (!part.tint.is_empty()).then(|| colours.collect()),
        triangles: part
            .triangles
            .iter()
            .map(|three| three.map(short))
            .collect(),
        textures: shape
            .textures
            .iter()
            .filter(|path| !path.is_empty())
            .cloned()
            .collect(),
        double_sided: fades,
        // The layers of a hair come from the skull outwards, so each is mixed with what lies below it.
        alpha: if fades {
            Alpha {
                blend: true,
                test: Some(AlphaTest {
                    function: 4,
                    threshold: 24,
                }),
            }
        } else {
            Alpha::default()
        },
        tangents: Some(Tangents {
            across: of(&across, direction),
            down: of(&down, direction),
        }),
        ..ModelPart::default()
    };
    let mut surface = drawn.whole_surface();
    if let Some(shader) = &mut surface.shader {
        shader.flags = shader.flags.with(ShaderFlag::SPECULAR);
        if hair {
            shader.flags = shader.flags.with(ShaderFlag::VERTEX_ALPHA);
        }
    }
    surface.material = Some(Material {
        glossiness: match shape.is {
            Picture::Eyes(_) => 120.0,
            Picture::Teeth | Picture::Tongue => 60.0,
            Picture::Straight | Picture::Curled => 30.0,
            _ => 18.0,
        },
        ..Material::default()
    });
    drawn.surface = Some(surface);
    drawn
}

/// What moves the points of a part.
fn bound(part: &Part, joints: &[V3; BONES], numbers: &[usize; BONES]) -> Option<figure::Skin> {
    let skin = part.skin.as_ref()?;
    let bones = (0..BONES).filter_map(|bone| {
        let own = |four: &[(u8, f32); 4]| -> f32 {
            let mine = four.iter().filter(|(other, _)| usize::from(*other) == bone);
            mine.map(|(_, weight)| weight).sum()
        };
        let weights = (0_u16..)
            .zip(&skin.weights)
            .map(|(point, four)| (point, own(four)));
        let weights: Vec<(u16, f32)> = weights.filter(|(_, weight)| *weight > 0.0).collect();
        if weights.is_empty() {
            return None;
        }
        // The ball around what it moves, in the space of the bone.
        let points = || {
            weights
                .iter()
                .map(|(point, _)| sub(part.at[usize::from(*point)], joints[bone]))
        };
        #[allow(clippy::cast_precision_loss, reason = "a part has few points")]
        let share = 1.0 / weights.len() as f32;
        let centre = points().fold([0.0; 3], add).map(|n| n * share);
        let radius = points().map(|at| long(sub(at, centre))).fold(0.0, f32::max);
        Some(figure::Bone {
            node: numbers[bone],
            transform: moved(joints[bone].map(|n| -n)),
            centre: to_plugin(centre),
            radius: radius * UNITS,
            weights,
        })
    });
    Some(figure::Skin {
        root: Some(0),
        bones: bones.collect(),
        ..figure::Skin::default()
    })
}

/// The bytes of a movement that repeats: it takes so many seconds and goes so many metres ahead. `stance` says how the person
/// is at each part of it, from 0 to 1.
pub fn movement(
    joints: &[V3; BONES],
    keys: u8,
    seconds: f32,
    metres: f32,
    stance: impl Fn(f32) -> Stance,
) -> Vec<u8> {
    let poses: Vec<_> = (0..=keys)
        .map(|key| {
            let share = f32::from(key) / f32::from(keys);
            // The last key is the first one again.
            let (pose, hip) = stance(share.fract()).pose(joints);
            (share, pose, hip)
        })
        .collect();
    let parents = bones::parents();
    let tracks = bones::names()
        .into_iter()
        .enumerate()
        .skip(1)
        .map(|(bone, name)| {
            let turns = poses.iter().map(|(share, pose, _)| Key {
                time: share * seconds,
                value: turn(pose[bone]),
            });
            let rest = sub(joints[bone], joints[parents[bone]]);
            let ways = poses.iter().map(|(share, _, hip)| Key {
                time: share * seconds,
                value: to_plugin(add(add(rest, *hip), [0.0, 0.0, -metres * share])),
            });
            Track {
                target: Target {
                    node: name.to_owned(),
                    ..Target::default()
                },
                movement: Some(Movement::Transform(TransformTrack {
                    translation: Channel {
                        rest: None,
                        curve: (bone == HIP).then(|| Curve::Linear(ways.collect())),
                    },
                    rotation: Rotation {
                        rest: None,
                        curve: Some(Turning::Linear(turns.collect())),
                    },
                    ..TransformTrack::default()
                })),
                ..Track::default()
            }
        });
    let motion = Motion {
        sequences: vec![Sequence {
            frequency: 1.0,
            repeat: Repeat::Loop,
            stop: seconds,
            accumulation_root: bones::names()[HIP].to_owned(),
            tracks: tracks.collect(),
            ..Sequence::default()
        }],
        ..Motion::default()
    };
    let bytes = motion.to_file().and_then(|file| file.write());
    bytes.expect("a movement is made of keys that a file can hold")
}
