// SPDX-License-Identifier: GPL-3.0-only

//! The file of a piece: what is seen of it, and what one bumps into.

use std::collections::HashMap;

use nvdata_nif::figure::{self, Figure, FigurePart, Node};
use nvdata_nif::model::{Alpha, AlphaTest, Model, ModelPart, Tangents, Transform};
use nvdata_nif::solid::{Filter, Form, Material as Made, SolidBody, SolidModel, SolidShape};
use nvdata_nif::surface::{Material as Colours, ShaderFlag};
use nvdata_nif::{Body, NifFile};
use nvdev_materials::{Group, Through};

use super::pictures::Pictures;
use super::units::{UNITS, direction, to_plugin};
use crate::kit::{Bone, Material, Part, Piece, Skin, Solid, Surface, sine_and_cosine};

/// How many points and how many triangles a shape of a file can have.
const MOST: usize = 65_535;

/// The file with the near or the far parts of a piece. The solid shapes are in the one with the near ones.
///
/// # Panics
///
/// Panics when a part has a [problem](Part::problem).
pub(super) fn file(piece: &Piece, far: bool, bones: &[Bone], pictures: &mut Pictures) -> Vec<u8> {
    let parts = if far { &piece.far } else { &piece.near };
    let file = if parts.iter().any(|part| part.skin.is_some()) {
        figure(parts, bones, pictures).to_file()
    } else {
        let parts = joined(parts);
        let shapes = parts.iter().flat_map(|part| shapes(part, pictures));
        let model = Model {
            parts: shapes.map(|(shape, _)| shape).collect(),
            left_out: Vec::new(),
        };
        model.to_file()
    };
    let mut file = file.expect("the parts of a piece are sound");
    if !far && !piece.solid.is_empty() {
        let solid = solid(&piece.solid, made_of(piece));
        add(&mut file, solid.to_file().expect("the shapes are sound"));
    }
    file.write().expect("the file is sound")
}

/// Parts with one surface become one part, so that the card draws them at once. A film that fades stays apart from what is
/// solid.
fn joined(parts: &[Part]) -> Vec<Part> {
    let mut all: Vec<Part> = Vec::new();
    for part in parts {
        let same = |other: &&mut Part| other.surface == part.surface && fades(other) == fades(part);
        match all.iter_mut().find(same) {
            Some(other) => other.append(part),
            None => all.push(part.clone()),
        }
    }
    all
}

/// Whether one sees through a part at one of its points, as its tint says.
fn fades(part: &Part) -> bool {
    part.tint.iter().any(|tint| tint[3] < u8::MAX)
}

/// A part as shapes of a file, each with the numbers that its points have in the part.
fn shapes(part: &Part, pictures: &mut Pictures) -> Vec<(ModelPart, Vec<u32>)> {
    let [across, down] = tangents(part);
    let mut all = Vec::new();
    let mut rest = &part.triangles[..];
    while !rest.is_empty() {
        let mut numbers: HashMap<u32, u16> = HashMap::new();
        let mut points = Vec::new();
        let mut triangles = Vec::new();
        for three in rest.iter().take(MOST) {
            if points.len() + 3 > MOST {
                break;
            }
            triangles.push(three.map(|number| {
                *numbers.entry(number).or_insert_with(|| {
                    points.push(number);
                    u16::try_from(points.len() - 1).expect("there is room for three more")
                })
            }));
        }
        rest = &rest[triangles.len()..];
        let of = |list: &[[f32; 3]], turn: fn([f32; 3]) -> [f32; 3]| -> Vec<[f32; 3]> {
            points.iter().map(|n| turn(list[*n as usize])).collect()
        };
        let tint = (!part.tint.is_empty()).then(|| {
            let tints = points.iter().map(|n| part.tint[*n as usize]);
            tints
                .map(|tint| tint.map(|n| f32::from(n) / 255.0))
                .collect()
        });
        let shape = ModelPart {
            positions: of(&part.at, to_plugin),
            normals: Some(of(&part.normals, direction)),
            uv: Some(points.iter().map(|n| part.uv[*n as usize]).collect()),
            colours: tint,
            triangles,
            tangents: Some(Tangents {
                across: of(&across, direction),
                down: of(&down, direction),
            }),
            ..ModelPart::default()
        };
        all.push((dressed(shape, &part.surface, pictures), points));
    }
    all
}

/// The shape with its pictures and with what its material does with light.
fn dressed(mut shape: ModelPart, surface: &Surface, pictures: &mut Pictures) -> ModelPart {
    let facts = surface.kind.facts();
    shape.textures = pictures.of(surface).to_vec();
    shape.unlit = surface.glows;
    if surface.glows {
        // A shape without light has one picture.
        shape.textures.truncate(1);
    }
    shape.double_sided = facts.group == Group::Cloth
        || facts.through == Through::Holes
        || surface.kind == Material::Glass;
    let fades = shape.colours.iter().flatten().any(|tint| tint[3] < 1.0);
    shape.alpha = match facts.through {
        // A film on something else, such as sand on a street.
        Through::No if fades => Alpha {
            blend: true,
            test: None,
        },
        Through::No => Alpha::default(),
        Through::Holes => Alpha {
            blend: false,
            // Greater than a half.
            test: Some(AlphaTest {
                function: 4,
                threshold: 128,
            }),
        },
        Through::Mixed => Alpha {
            blend: true,
            test: None,
        },
    };
    let mut whole = shape.whole_surface();
    if let Some(shader) = whole.shader.as_mut() {
        let mut flags = shader.flags;
        if !surface.glows {
            flags = flags.with(ShaderFlag::SPECULAR);
            if fades || facts.group == Group::Layers {
                flags = flags.with(ShaderFlag::DECAL);
            }
        }
        if fades {
            // Without it a corner is as solid as the picture, also in a shape without light.
            flags = flags.with(ShaderFlag::VERTEX_ALPHA);
        }
        shader.flags = flags;
    }
    whole.material = Some(Colours {
        glossiness: sharpness(surface.kind),
        ..Colours::default()
    });
    shape.surface = Some(whole);
    shape
}

/// How sharp the spot of a light is on a material. How strong it is says the alpha of the bumps.
const fn sharpness(kind: Material) -> f32 {
    match kind {
        Material::Glass => 90.0,
        Material::Steel | Material::CarPaint | Material::WallTiles => 45.0,
        Material::PaintedMetal | Material::Galvanised | Material::CheckedFloor => 30.0,
        Material::Leather | Material::Rubber | Material::WoodenFloor => 20.0,
        _ => 10.0,
    }
}

/// Where the picture goes on to the right and down at each point.
fn tangents(part: &Part) -> [Vec<[f32; 3]>; 2] {
    let mut both = [(); 2].map(|()| vec![[0.0_f32; 3]; part.at.len()]);
    for three in &part.triangles {
        let [a, b, c] = three.map(|n| n as usize);
        let way = |to: usize| [0, 1, 2].map(|n| part.at[to][n] - part.at[a][n]);
        let turn = |to: usize| [0, 1].map(|n| part.uv[to][n] - part.uv[a][n]);
        let ([one, two], [[u1, v1], [u2, v2]]) = ([way(b), way(c)], [turn(b), turn(c)]);
        let sign = if u1 * v2 < u2 * v1 { -1.0 } else { 1.0 };
        for number in [a, b, c] {
            for n in 0..3 {
                both[0][number][n] += (one[n] * v2 - two[n] * v1) * sign;
                both[1][number][n] += (two[n] * u1 - one[n] * u2) * sign;
            }
        }
    }
    let [right, below] = &mut both;
    for ((across, down), normal) in right.iter_mut().zip(below).zip(&part.normals) {
        *across = beside(*across, *normal, [1.0, 0.0, 0.0]);
        *down = beside(*down, *normal, [0.0, -1.0, 0.0]);
    }
    both
}

/// The direction without what goes along the normal, one long, or another one when nothing is left.
fn beside(way: [f32; 3], normal: [f32; 3], or: [f32; 3]) -> [f32; 3] {
    let along: f32 = (0..3).map(|n| way[n] * normal[n]).sum();
    let flat = [0, 1, 2].map(|n| way[n] - normal[n] * along);
    let long = flat.iter().map(|n| n * n).sum::<f32>().sqrt();
    if long > 1e-9 {
        flat.map(|n| n / long)
    } else {
        or
    }
}

/// The same for what bones move.
fn figure(parts: &[Part], bones: &[Bone], pictures: &mut Pictures) -> Figure {
    let nodes = bones.iter().map(|bone| {
        let above = bone.on.map(usize::from);
        let from = above.map_or([0.0; 3], |above| bones[above].at);
        Node {
            name: bone.name.to_owned(),
            parent: above,
            transform: moved([0, 1, 2].map(|n| bone.at[n] - from[n])),
            hidden: false,
        }
    });
    let mut all = Vec::new();
    for part in parts {
        for (shape, points) in shapes(part, pictures) {
            all.push(FigurePart {
                node: Some(0),
                part: shape,
                skin: part.skin.as_ref().map(|skin| bound(skin, bones, &points)),
                ..FigurePart::default()
            });
        }
    }
    Figure {
        nodes: nodes.collect(),
        parts: all,
        ..Figure::default()
    }
}

fn moved(by: [f32; 3]) -> Transform {
    Transform {
        translation: to_plugin(by),
        ..Transform::default()
    }
}

/// The skin of a shape with these points of a part.
fn bound(skin: &Skin, bones: &[Bone], points: &[u32]) -> figure::Skin {
    let own = skin.bones.iter().zip(0_u8..).filter_map(|(name, number)| {
        let node = bones.iter().position(|bone| bone.name == *name);
        let node = node.unwrap_or_else(|| panic!("no body has the bone {name}"));
        let of = |point: u32| -> f32 {
            let four = skin.weights[point as usize].iter();
            four.filter(|(bone, _)| *bone == number)
                .map(|(_, weight)| weight)
                .sum()
        };
        let weights = (0_u16..).zip(points).map(|(n, point)| (n, of(*point)));
        let weights: Vec<_> = weights.filter(|(_, weight)| *weight > 0.0).collect();
        (!weights.is_empty()).then(|| figure::Bone {
            node,
            transform: moved(bones[node].at.map(|n| -n)),
            weights,
            ..figure::Bone::default()
        })
    });
    figure::Skin {
        root: Some(0),
        bones: own.collect(),
        ..figure::Skin::default()
    }
}

/// What one hears and leaves behind on a piece, by the material of its first part: the numbers of
/// [`nvdata_nif::solid::Material`].
fn made_of(piece: &Piece) -> Made {
    use Material as M;
    Made(match piece.near.first().map(|part| part.surface.kind) {
        Some(
            M::Brick
            | M::Stucco
            | M::Plaster
            | M::WallTiles
            | M::Concrete
            | M::Slabs
            | M::Kerb
            | M::Asphalt,
        ) => 0,
        Some(M::Denim | M::Cotton | M::Wool | M::Canvas | M::Leather) => 1,
        Some(M::DryEarth | M::Gravel) => 2,
        Some(M::Glass) => 3,
        Some(M::CarPaint | M::PaintedMetal | M::Rust | M::Steel | M::Galvanised) => 5,
        Some(M::CorrugatedMetal) => 17,
        Some(M::Sand) => 18,
        // Wood.
        _ => 9,
    })
}

/// One body that stands still.
fn solid(solids: &[Solid], material: Made) -> SolidModel {
    let shapes = solids.iter().map(|solid| {
        let (place, form) = match solid {
            Solid::Box { centre, half, yaw } => {
                let [sine, cosine] = sine_and_cosine(*yaw);
                let place = Transform {
                    rotation: [[cosine, -sine, 0.0], [sine, cosine, 0.0], [0.0, 0.0, 1.0]],
                    ..moved(*centre)
                };
                let [x, y, z] = half.map(|n| n * UNITS);
                let half = [x, z, y];
                (place, Form::Box { half, shell: 0.0 })
            }
            Solid::Hull(points) => {
                let points = points.iter().map(|point| to_plugin(*point)).collect();
                (Transform::default(), Form::Hull { points, shell: 0.0 })
            }
            Solid::Mesh(points, triangles) => {
                let number = |n: u32| u16::try_from(n).expect("a solid mesh is small");
                let form = Form::Mesh {
                    points: points.iter().map(|point| to_plugin(*point)).collect(),
                    triangles: triangles.iter().map(|three| three.map(number)).collect(),
                    shell: 0.0,
                };
                (Transform::default(), form)
            }
        };
        SolidShape {
            place,
            material,
            filter: None,
            form,
        }
    });
    let body = SolidBody {
        node: "Town".to_owned(),
        // What never moves.
        filter: Filter {
            layer: 1,
            ..Filter::default()
        },
        flags: 1,
        motion: 7,
        quality: 1,
        shapes: shapes.collect(),
        ..SolidBody::default()
    };
    SolidModel {
        bodies: vec![body],
        ..SolidModel::default()
    }
}

/// Puts the blocks of the solid file behind those of the first, as another root. A block names others by their number in the
/// file, so those numbers move with them.
fn add(file: &mut NifFile, other: NifFile) {
    let count = |len: usize| i32::try_from(len).expect("a small file");
    let blocks = count(file.blocks.len());
    let strings = count(file.header.strings.len());
    let types = u16::try_from(file.header.block_types.len()).expect("few types");
    for mut block in other.blocks {
        let name = &other.header.block_types[usize::from(block.type_index)];
        match &mut block.body {
            Body::Node(node) => {
                let children = node.children.iter_mut();
                let links = children.chain([&mut node.av.collision_object]);
                links
                    .filter(|link| **link >= 0)
                    .for_each(|link| *link += blocks);
                if node.av.net.name >= 0 {
                    node.av.net.name += strings;
                }
            }
            Body::Opaque(bytes) => {
                for at in links_in(name, bytes) {
                    let link = bytes[at..at + 4].try_into().expect("four bytes");
                    let link = i32::from_le_bytes(link) + blocks;
                    bytes[at..at + 4].copy_from_slice(&link.to_le_bytes());
                }
            }
            // The points of a mesh name no other block.
            _ => {}
        }
        block.type_index += types;
        file.blocks.push(block);
    }
    file.header.block_types.extend(other.header.block_types);
    file.header.strings.extend(other.header.strings);
    let roots = other.roots.iter().map(|root| root + blocks);
    file.roots.extend(roots);
}

/// Where the numbers of other blocks stand in a block of [`solid`].
fn links_in(name: &[u8], bytes: &[u8]) -> Vec<usize> {
    let counted = |at: usize| {
        let count = bytes[at..at + 4].try_into().expect("four bytes");
        let count = usize::try_from(u32::from_le_bytes(count)).expect("few shapes");
        (1..=count).map(|place| at + place * 4).collect()
    };
    match name {
        // The node, then two bytes of flags, and the body.
        b"bhkCollisionObject" => vec![0, 6],
        b"bhkRigidBody" | b"bhkConvexTransformShape" | b"bhkTransformShape" => vec![0],
        b"bhkListShape" => counted(0),
        // The material, the shell, 20 bytes, a number and 16 more, and then the list.
        b"bhkNiTriStripsShape" => counted(48),
        b"bhkBoxShape" | b"bhkConvexVerticesShape" => Vec::new(),
        _ => panic!(
            "no solid block has the type {}",
            String::from_utf8_lossy(name)
        ),
    }
}

#[cfg(test)]
mod tests {
    use nvdata_nif::model::Why;

    use super::*;
    use crate::kit::{Bodies, Name, State};
    use crate::write::Tubes;

    fn wall() -> Piece {
        let boards = Surface::new(Material::PaintedBoards, State::Worn);
        let mut near = Part::new(boards);
        near.block([0.6, 1.0, 0.1], [0.6, 1.0, 0.1], 0.01);
        near.tinted(|[_, y, _]| {
            if y < 0.1 {
                [120, 110, 100, 255]
            } else {
                [255; 4]
            }
        });
        let mut more = Part::new(boards);
        more.block([0.6, 2.2, 0.1], [0.6, 0.1, 0.1], 0.0);
        let mut pane = Part::new(Surface::new(Material::Glass, State::Worn));
        pane.flat(&[[0.9, 1.0, -0.01], [0.3, 1.0, -0.01], [0.3, 2.0, -0.01]]);
        let corners = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        Piece {
            near: vec![near, more, pane],
            solid: vec![
                Solid::Box {
                    centre: [0.6, 1.0, 0.1],
                    half: [0.6, 1.0, 0.1],
                    yaw: 0.5,
                },
                Solid::Hull(corners.clone()),
                Solid::Mesh(corners, vec![[0, 1, 2], [0, 2, 3]]),
            ],
            ..Piece::new(Name::new("houses", "wall_1", State::Worn))
        }
    }

    #[test]
    fn a_file_has_what_is_seen_and_what_holds() {
        let bytes = file(&wall(), false, &[], &mut Pictures::default());
        let seen = Model::read(&bytes).unwrap();
        assert!(seen.left_out.iter().all(|out| out.why == Why::Physics));
        // Two parts with one surface are one shape.
        let [boards, pane] = &seen.parts[..] else {
            panic!("{} shapes", seen.parts.len());
        };
        assert!(boards.triangles.len() > 24);
        assert!(boards.colours.is_some() && boards.tangents.is_some());
        assert!(boards.texture(1).unwrap().ends_with("_n.dds"));
        assert!(pane.alpha.blend && pane.double_sided);
        let highest = boards.positions.iter().map(|at| at[2]).fold(0.0, f32::max);
        assert!((highest - 2.3 * UNITS).abs() < 0.01);

        let holds = SolidModel::read(&bytes).unwrap();
        assert_eq!(holds.left_out, []);
        let [body] = &holds.bodies[..] else {
            panic!("{} bodies", holds.bodies.len());
        };
        let [first, second, third] = &body.shapes[..] else {
            panic!("{} shapes", body.shapes.len());
        };
        assert!(matches!(first.form, Form::Box { .. }));
        assert!(matches!(&second.form, Form::Hull { points, .. } if points.len() == 4));
        assert!(matches!(&third.form, Form::Mesh { triangles, .. } if triangles.len() == 2));
        assert!((first.place.rotation[0][0] - 0.5_f32.cos()).abs() < 1e-4);
    }

    #[test]
    fn a_film_that_fades_is_mixed_and_what_is_solid_stays_hard() {
        let sand = Surface::new(Material::Sand, State::Kept);
        let sheet = |at: f32, edge: u8| {
            let mut part = Part::new(sand);
            part.flat(&[[0.0, at, 0.0], [1.0, at, 0.0], [1.0, at, -1.0]]);
            part.tint = vec![[255; 4], [200, 190, 180, 255], [255, 255, 255, edge]];
            part
        };
        let piece = Piece {
            near: vec![sheet(0.0, 255), sheet(0.1, 0), sheet(0.2, 255)],
            ..Piece::new(Name::new("streets", "sand_1", State::Kept))
        };
        let bytes = file(&piece, false, &[], &mut Pictures::default());
        let seen = Model::read(&bytes).unwrap();
        let [hard, film] = &seen.parts[..] else {
            panic!("{} shapes", seen.parts.len());
        };
        let has = |part: &ModelPart, flag| {
            let shader = part.surface.as_ref().unwrap().shader.as_ref().unwrap();
            shader.flags.has(flag)
        };
        assert_eq!(hard.triangles.len(), 2);
        assert_eq!(hard.alpha, Alpha::default());
        assert!(!has(hard, ShaderFlag::DECAL) && !has(hard, ShaderFlag::VERTEX_ALPHA));
        assert!(film.alpha.blend && film.alpha.test.is_none());
        assert!(has(film, ShaderFlag::DECAL) && has(film, ShaderFlag::VERTEX_ALPHA));
    }

    #[test]
    fn a_sheet_that_glows_fades_where_its_corners_say_so() {
        let mut light = Part::new(Surface::new(Material::Glass, State::Kept).glows());
        light.flat(&[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
        light.tint = vec![[255, 255, 255, 25], [255, 255, 255, 25], [255, 255, 255, 6]];
        let piece = Piece {
            near: vec![light],
            ..Piece::new(Name::new("houses", "daylight_1", State::Kept))
        };
        let bytes = file(&piece, false, &[], &mut Pictures::default());
        let seen = Model::read(&bytes).unwrap();
        let [sheet] = &seen.parts[..] else {
            panic!("{} shapes", seen.parts.len());
        };
        assert!(sheet.unlit && sheet.alpha.blend);
        let flags = &sheet
            .surface
            .as_ref()
            .unwrap()
            .shader
            .as_ref()
            .unwrap()
            .flags;
        assert!(flags.has(ShaderFlag::VERTEX_ALPHA));
        assert!(!flags.has(ShaderFlag::SPECULAR) && !flags.has(ShaderFlag::DECAL));
    }

    #[test]
    fn the_picture_goes_on_to_the_right_and_down_at_each_point() {
        let mut part = Part::new(Surface::new(Material::Brick, State::Kept));
        // It looks to the north, so its right side is in the west.
        part.flat(&[
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ]);
        let [across, down] = tangents(&part);
        for (found, expected) in [
            (part.normals[0], [0.0, 0.0, -1.0]),
            (across[0], [-1.0, 0.0, 0.0]),
            (down[0], [0.0, -1.0, 0.0]),
        ] {
            let far: f32 = (0..3).map(|n| (found[n] - expected[n]).abs()).sum();
            assert!(far < 1e-5, "{found:?} and not {expected:?}");
        }
    }

    #[test]
    fn a_large_part_becomes_several_shapes() {
        let mut part = Part::new(Surface::new(Material::Sand, State::Kept));
        for number in 0..30_000_u16 {
            let x = f32::from(number) * 0.01;
            part.flat(&[[x, 0.0, 0.0], [x + 0.01, 0.0, -1.0], [x, 0.0, -1.0]]);
        }
        let shapes = shapes(&part, &mut Pictures::default());
        assert_eq!(shapes.len(), 2);
        let triangles = shapes.iter().map(|(shape, _)| shape.triangles.len());
        assert_eq!(triangles.sum::<usize>(), 30_000);
        assert!(
            shapes
                .iter()
                .all(|(shape, _)| shape.positions.len() <= MOST)
        );
    }

    #[test]
    fn a_body_keeps_its_bones_and_their_weights() {
        let body = Tubes.body(false, 0.5);
        let count = body.surface.triangles.len();
        let points = body.surface.at.len();
        let piece = Piece {
            near: vec![body.surface],
            ..Piece::new(Name::new("people", "body_man", State::Kept))
        };
        let bytes = file(&piece, false, &body.bones, &mut Pictures::default());
        let figure = Figure::read(&bytes).unwrap();
        assert_eq!(figure.nodes.len(), body.bones.len());
        let [part] = &figure.parts[..] else {
            panic!("{} parts", figure.parts.len());
        };
        assert_eq!(part.part.triangles.len(), count);
        let weights = part.skin.as_ref().unwrap().influences(points);
        assert!(weights.iter().all(|all| {
            let sum: f32 = all.iter().map(|(_, weight)| weight).sum();
            (sum - 1.0).abs() < 1e-3
        }));
    }
}
