// SPDX-License-Identifier: GPL-3.0-only

//! Models with a skin from NIF files: with the bones that move their corners, or standing in the pose of
//! the file.

use std::collections::HashSet;

use nvdata_nif::NifFile;
use nvdata_nif::figure::{BodyPart, Figure, FigurePart};
use nvdata_nif::model::{LeftOut, ModelPart, Transform};

use super::nif::{WITHOUT_A_SHADER, draft, is_mirrored, is_seen};
use super::{ConvertCtx, Converter};
use crate::figure::{MAX_BONES, MAX_NAME, Node, SkinBone, SkinnedModel, matrix, weigh};
use crate::model::Draft;
use crate::report::Gaps;

/// The most parts of a model with a skin.
const MAX_PARTS: usize = 256;

/// The most bones of one part. Bevy has room for so many on a graphics card that has no storage buffers.
const MAX_PART_BONES: usize = 256;

/// The most corners of a model with a skin. Each takes at most 72 bytes, so all of them take at most
/// 38 MB in the memory of the engine, and as much on the graphics card. `[hypothesis]` no body of a mod
/// comes near it.
const MAX_CORNERS: usize = 1 << 19;

/// The most triangles, of 6 bytes each.
const MAX_TRIANGLES: usize = 1 << 20;

/// Reads the parts of a `.nif` file with the bones that move them.
#[derive(Debug, Clone, Copy)]
pub struct SkinConverter;

impl Converter for SkinConverter {
    const EXTENSION: &'static str = "nif";
    type Out = SkinnedModel;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<SkinnedModel, String> {
        let mut figure = Figure::read(bytes).map_err(|error| error.to_string())?;
        figure
            .parts
            .retain_mut(|part| !part.hidden && is_whole_body(part));
        check(&figure)?;
        let rest = figure.places(|_, node| node.transform);
        // `check` made sure that no number is too large.
        let number = |node| u16::try_from(node).unwrap_or(u16::MAX);
        let nodes = figure.nodes.into_iter().map(|node| Node {
            name: node.name,
            parent: node.parent.map(number),
            place: matrix(&node.transform),
        });
        let mut gaps = Gaps::default();
        gaps.left_out(&figure.left_out);
        let mut model = SkinnedModel {
            nodes: nodes.collect(),
            gaps,
            hangs_from: figure.hangs_from,
            ..SkinnedModel::default()
        };
        for mut part in figure.parts {
            // As in `standing`: a part without a shader is not drawn and is counted under the same name.
            if !is_seen(&part.part) {
                model.gaps.add(WITHOUT_A_SHADER);
                continue;
            }
            model.names.push(std::mem::take(&mut part.name));
            let moved = Moved::of(part, &rest);
            // The bones have the place of the part, so its corners stay in its own space.
            let mut draft = draft(&moved.part)?;
            let (bones, weights) = moved.corners.into_iter().unzip();
            weigh(&mut draft.mesh, bones, weights);
            model.drafts.push(draft);
            let bones = moved.bones.iter().map(|bone| SkinBone {
                node: bone.node.map(number),
                bind: matrix(&bone.bind),
                of_skin: bone.of_skin,
            });
            model.bones.push(bones.collect());
        }
        Ok(model)
    }
}

/// The parts with a skin of a file, in the pose of the file, and what the reader of skins left out.
/// A part without a shader is not drawn either, and is counted in the gaps under the same name as
/// the parts without a skin that `NifConverter` leaves out: claim C53 of `specs/nif/surfaces.md`.
pub(super) fn standing(
    file: &NifFile,
    gaps: &mut Gaps,
) -> Result<(Vec<Draft>, Vec<LeftOut>), String> {
    let figure = Figure::of(file).map_err(|error| error.to_string())?;
    let rest = figure.places(|_, node| node.transform);
    let mut drafts = Vec::new();
    for mut part in figure.parts {
        let is_shown = part.skin.is_some() && !part.hidden && is_whole_body(&mut part);
        if !is_shown {
            continue;
        }
        if !is_seen(&part.part) {
            gaps.add(WITHOUT_A_SHADER);
            continue;
        }
        drafts.push(draft(&Moved::of(part, &rest).stand())?);
    }
    Ok((drafts, figure.left_out))
}

/// Takes off what closes a body where a limb came off, and says whether anything is left. Nobody has lost a limb yet.
/// Which numbers of a body part stand for it is claim C13 of `specs/nif/skins-and-animations.md`, and that it is not seen
/// on a whole body is claim C18 of `specs/actors/looks-of-a-person.md`.
fn is_whole_body(part: &mut FigurePart) -> bool {
    let pieces = part.skin.iter().flat_map(|skin| &skin.partitions);
    let closes = |body: BodyPart| matches!(body.number, 100..=113 | 200..=213);
    let mut caps = HashSet::new();
    for piece in pieces.filter(|piece| piece.body_part.is_some_and(closes)) {
        for triangle in &piece.triangles {
            // The reader made sure that each corner is there. The two lists can begin a triangle at another corner.
            let mut corners = triangle.map(|corner| piece.vertices[usize::from(corner)]);
            corners.sort_unstable();
            caps.insert(corners);
        }
    }
    if caps.is_empty() {
        return true;
    }
    part.part.triangles.retain(|triangle| {
        let mut corners = *triangle;
        corners.sort_unstable();
        !caps.contains(&corners)
    });
    !part.part.triangles.is_empty()
}

/// Whether the figure is one that the engine has room for.
fn check(figure: &Figure) -> Result<(), String> {
    let refuse = |what: &str, most: usize| Err(format!("the model has more than {most} {what}"));
    if figure.nodes.len() > MAX_BONES {
        return refuse("nodes", MAX_BONES);
    }
    if figure.nodes.iter().any(|node| node.name.len() > MAX_NAME) {
        return refuse("bytes in the name of a node", MAX_NAME);
    }
    if figure.parts.len() > MAX_PARTS {
        return refuse("parts", MAX_PARTS);
    }
    let bones = |part: &FigurePart| part.skin.as_ref().map_or(0, |skin| skin.bones.len());
    if figure.parts.iter().any(|part| bones(part) > MAX_PART_BONES) {
        return refuse("bones in one part", MAX_PART_BONES);
    }
    let sum = |count: fn(&ModelPart) -> usize| -> usize {
        figure.parts.iter().map(|part| count(&part.part)).sum()
    };
    if sum(|part| part.positions.len()) > MAX_CORNERS {
        return refuse("corners", MAX_CORNERS);
    }
    if sum(|part| part.triangles.len()) > MAX_TRIANGLES {
        return refuse("triangles", MAX_TRIANGLES);
    }
    Ok(())
}

/// The bones of a corner and their weights, the heaviest first. The weights make 1 together.
type Corner = ([u16; 4], [f32; 4]);

/// A corner that goes with the first bone alone.
const FIRST: Corner = ([0; 4], [1.0, 0.0, 0.0, 0.0]);

/// A part and what moves it.
struct Moved {
    /// The part in its own space, seen from the right side when the bones are in the pose of the file.
    part: ModelPart,
    bones: Vec<Moving>,
    corners: Vec<Corner>,
}

/// A bone of a part.
struct Moving {
    node: Option<usize>,
    /// From the space of the part to that of the bone.
    bind: Transform,
    /// From the space of the part to that of the figure, in the pose of the file.
    way: Transform,
    of_skin: bool,
}

impl Moved {
    /// `[hypothesis]`: that the bones alone say where a corner of a skin is, and not the place of the part
    /// in the tree, is claim C6 of `specs/nif/skins-and-animations.md`.
    fn of(part: FigurePart, rest: &[Transform]) -> Self {
        let FigurePart {
            node, part, skin, ..
        } = part;
        let moving = |node: Option<usize>, bind: Transform, of_skin| {
            let place = node.and_then(|node| rest.get(node)).copied();
            Moving {
                node,
                way: place.unwrap_or_default().after(&bind),
                bind,
                of_skin,
            }
        };
        let skin = skin.filter(|skin| !skin.bones.is_empty());
        let (bones, corners): (Vec<_>, Vec<_>) = if let Some(skin) = skin {
            let corners = skin.influences(part.positions.len());
            let bones = skin.bones.iter();
            (
                bones
                    .map(|bone| moving(Some(bone.node), bone.transform, true))
                    .collect(),
                corners.iter().map(|corner| four(corner)).collect(),
            )
        } else {
            let bone = moving(node, part.transform, false);
            (vec![bone], vec![FIRST; part.positions.len()])
        };
        let mut part = ModelPart {
            transform: Transform::default(),
            ..part
        };
        let mirrored: Vec<bool> = bones.iter().map(|bone| is_mirrored(&bone.way)).collect();
        // The first bone of a corner is its heaviest. A bone that moves no corner says nothing.
        if corners
            .iter()
            .all(|(bones, _)| mirrored[usize::from(bones[0])])
        {
            // In a mirror the corners go round the other way.
            for [_, b, c] in &mut part.triangles {
                std::mem::swap(b, c);
            }
        }
        Self {
            part,
            bones,
            corners,
        }
    }

    /// The part with its corners where the bones put them.
    fn stand(self) -> ModelPart {
        let Self {
            mut part,
            bones,
            corners,
        } = self;
        let ways = |corner: &Corner| {
            let (numbers, weights) = *corner;
            let bones = &bones;
            (0..4).map(move |at| (&bones[usize::from(numbers[at])].way, weights[at]))
        };
        let sum = |values: &mut dyn Iterator<Item = ([f32; 3], f32)>| {
            values.fold([0.0; 3], |sum: [f32; 3], (value, weight)| {
                std::array::from_fn(|axis| sum[axis] + value[axis] * weight)
            })
        };
        for (position, corner) in part.positions.iter_mut().zip(&corners) {
            let from = *position;
            *position = sum(&mut ways(corner).map(|(way, weight)| (way.point(from), weight)));
        }
        let turn = |directions: &mut [[f32; 3]]| {
            for (direction, corner) in directions.iter_mut().zip(&corners) {
                let from = *direction;
                *direction = sum(&mut ways(corner)
                    .map(|(way, weight)| (way.direction(from), weight * way.scale.signum())));
            }
        };
        if let Some(normals) = &mut part.normals {
            turn(normals);
        }
        if let Some(both) = &mut part.tangents {
            turn(&mut both.across);
            turn(&mut both.down);
        }
        part
    }
}

/// The four bones of a corner that count most. The weights of the file make 1 or nearly so, and without
/// the bones that are left out they are made to. A corner that no bone moves goes with the first one.
fn four(bones: &[(usize, f32)]) -> Corner {
    let mut bones: Vec<_> = bones.iter().filter(|bone| bone.1 > 0.0).collect();
    bones.sort_by(|a, b| b.1.total_cmp(&a.1));
    bones.truncate(4);
    let sum: f64 = bones.iter().map(|bone| f64::from(bone.1)).sum();
    if bones.is_empty() {
        return FIRST;
    }
    let mut corner = ([0; 4], [0.0; 4]);
    for (at, (bone, weight)) in bones.into_iter().enumerate() {
        // Only a damaged file has a number that is too large.
        corner.0[at] = u16::try_from(*bone).unwrap_or(0);
        #[allow(clippy::cast_possible_truncation)] // from 0 to 1
        let share = (f64::from(*weight) / sum) as f32;
        corner.1[at] = share;
    }
    corner
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;
    use bevy::mesh::{Mesh, VertexAttributeValues};
    use nvdata_nif::figure::Partition;
    use nvdata_nif::model::{Tangents, Why};
    use nvdata_nif::surface::{self, Billboard, BillboardKind, Surface};
    use nvengine_world::axes::to_bevy;

    use super::*;
    use crate::NifConverter;
    use crate::convert::EngineAsset as _;
    use crate::figure::made::{self, arm};
    use crate::figure::{Bone, Place, Skeleton};
    use crate::{Feature, Material};

    fn skinned(figure: &Figure) -> SkinnedModel {
        let ctx = ConvertCtx::new(());
        SkinConverter::convert(&made::file(figure), &ctx).unwrap()
    }

    fn refused(figure: &Figure) -> String {
        let ctx = ConvertCtx::new(());
        SkinConverter::convert(&made::file(figure), &ctx).unwrap_err()
    }

    fn still(figure: &Figure) -> Vec<Draft> {
        let ctx = ConvertCtx::new(());
        let model = NifConverter::convert(&made::file(figure), &ctx);
        model.unwrap().take_drafts()
    }

    fn vectors(mesh: &Mesh, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(values)) => {
                values.iter().copied().map(Vec3::from_array).collect()
            }
            other => panic!("{other:?}"),
        }
    }

    fn places(mesh: &Mesh) -> Vec<Vec3> {
        vectors(mesh, Mesh::ATTRIBUTE_POSITION)
    }

    fn weights(mesh: &Mesh) -> Vec<Corner> {
        let Some(VertexAttributeValues::Uint16x4(bones)) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX)
        else {
            panic!("bones")
        };
        let Some(VertexAttributeValues::Float32x4(weights)) =
            mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT)
        else {
            panic!("weights")
        };
        bones.iter().copied().zip(weights.iter().copied()).collect()
    }

    /// The skeleton of the same file.
    fn own_skeleton(figure: &Figure) -> Skeleton {
        let number = |node| u16::try_from(node).unwrap();
        let bones = figure.nodes.iter().map(|node| Bone {
            name: node.name.clone(),
            parent: node.parent.map(number),
            rest: Place::of(&node.transform),
        });
        Skeleton::new(bones.collect()).unwrap()
    }

    /// Where a graphics card puts the corners of the first part at rest.
    fn drawn(figure: &Figure) -> Vec<Vec3> {
        let (model, skeleton) = (skinned(figure), own_skeleton(figure));
        let fit = model.fit(&skeleton, None);
        assert!(fit.doubts.is_empty(), "{}", fit.doubts);
        let bones = skeleton.places(&skeleton.rest());
        let bones: Vec<_> = fit.parts[0].matrices(&bones).collect();
        let mesh = &model.drafts[0].mesh;
        let corners = places(mesh).into_iter().zip(weights(mesh));
        let put = |(place, (numbers, weights)): (Vec3, Corner)| {
            let parts = numbers.into_iter().zip(weights);
            parts
                .map(|(bone, weight)| bones[usize::from(bone)].transform_point3(place) * weight)
                .sum()
        };
        corners.map(put).collect()
    }

    fn near(a: &[Vec3], b: &[Vec3]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.distance(*b) < 1e-5)
    }

    #[test]
    fn a_part_has_the_bones_and_the_weights_of_its_corners_and_stays_in_its_own_space() {
        let model = skinned(&arm());
        let [draft] = &model.drafts[..] else {
            panic!("one part")
        };
        let expected = made::triangle().positions.into_iter().map(to_bevy);
        assert_eq!(places(&draft.mesh), expected.collect::<Vec<_>>());
        let both = ([0, 1, 0, 0], [0.5, 0.5, 0.0, 0.0]);
        let elbow = ([1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(weights(&draft.mesh), [FIRST, elbow, both]);
        assert!(draft.mesh.skinned_mesh_bounds().is_some());
        assert_eq!(model.bones[0].len(), 2);
    }

    #[test]
    fn a_part_below_a_node_that_turns_rests_and_the_node_is_counted() {
        // A file with a node that turns with the camera above a part, written as a model and read as
        // a figure, as a model with a skeleton is read: the node is left out and counted, and the
        // part below it rests. No turning reaches its material, so nothing counts it as drawn.
        let part = ModelPart {
            billboard: Some(Billboard {
                kind: BillboardKind::Node(0),
                place: Transform::default(),
                part: Transform::default(),
            }),
            ..made::triangle()
        };
        let model = nvdata_nif::model::Model {
            parts: vec![part],
            left_out: Vec::new(),
        };
        let bytes = model.to_file().unwrap().write().unwrap();
        let file = NifFile::read_ignoring_trailing_bytes(&bytes).unwrap();
        let figure = Figure::of(&file).unwrap();
        assert!(
            figure.left_out.iter().any(|one| one.why == Why::Movement),
            "{:?}",
            figure.left_out
        );
        let [part] = &figure.parts[..] else {
            panic!("one part")
        };
        assert!(part.part.billboard.is_none());
        let material = Material::of(&part.part);
        assert!(material.facing.is_none());
        assert!(!material.features().has(Feature::Facing));
    }

    #[test]
    fn a_part_without_a_shader_is_not_there_and_the_report_counts_it() {
        let mut figure = arm();
        let mut bare = figure.parts[0].clone();
        bare.name = "Made Hull".to_owned();
        bare.part.surface = Some(Surface::default());
        let mut hidden = bare.clone();
        hidden.hidden = true;
        figure.parts.extend([bare, hidden]);

        let mut expected = Gaps::default();
        expected.add("a shape without a shader");
        let worn = skinned(&figure);
        assert_eq!(
            (worn.drafts.len(), &worn.names[..]),
            (1, &[String::new()][..])
        );
        assert_eq!(worn.gaps(), Some(&expected));

        let ctx = ConvertCtx::new(());
        let mut stands = NifConverter::convert(&made::file(&figure), &ctx).unwrap();
        assert_eq!(stands.gaps(), Some(&expected));
        assert_eq!(stands.take_drafts().len(), 1);
    }

    #[test]
    fn the_file_shown_as_a_model_stands_as_its_bones_do() {
        // Its elbow is bent since it was bound: a quarter turn about Y, so that X goes down.
        let mut figure = arm();
        figure.nodes[2].transform.rotation = [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]];
        figure.parts[0].part.normals = Some(vec![[0.0, 0.0, 3.0]; 3]);
        figure.parts[0].part.tangents = Some(Tangents {
            across: vec![[0.0, 2.0, 0.0]; 3],
            down: vec![[0.0, 0.0, 1.0]; 3],
        });
        let [draft] = &still(&figure)[..] else {
            panic!("one part")
        };
        // Worked out by hand. The shoulder stays, the hand hangs below the elbow, and the third corner is
        // in the middle between a metre above the elbow and a metre beyond it.
        let expected = [Vec3::Y, Vec3::X, Vec3::new(1.5, 1.5, 0.0)];
        assert!(
            near(&places(&draft.mesh), &expected),
            "{:?}",
            places(&draft.mesh)
        );
        let normals = vectors(&draft.mesh, Mesh::ATTRIBUTE_NORMAL);
        let between = Vec3::new(1.0, 1.0, 0.0).normalize();
        assert!(near(&normals, &[Vec3::Y, Vec3::X, between]), "{normals:?}");
        // The axis of the turn is the way of the texture, so that stays.
        let ways = draft.tangents.as_ref().unwrap().iter();
        let ways: Vec<_> = ways.map(|way| Vec3::from_slice(&way[..3])).collect();
        assert!(near(&ways, &[Vec3::NEG_Z; 3]), "{ways:?}");
        // Bones on the graphics card are for a skeleton only.
        assert!(draft.mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX).is_none());
        // On its own skeleton at rest it is the same.
        assert!(near(&drawn(&figure), &expected));
    }

    #[test]
    fn a_model_has_its_other_parts_first_and_none_that_is_hidden() {
        let mut figure = arm();
        let mut other = figure.parts[0].clone();
        other.skin = None;
        other.part.double_sided = true;
        let mut hidden = figure.parts[0].clone();
        hidden.hidden = true;
        figure.parts.extend([other, hidden]);
        let others = |drafts: &[Draft]| -> Vec<bool> {
            drafts.iter().map(|part| part.look.double_sided).collect()
        };
        assert_eq!(others(&still(&figure)), [true, false]);
        assert_eq!(others(&skinned(&figure).drafts), [false, true]);
    }

    #[test]
    fn a_skinned_shape_without_a_shader_is_not_there_and_the_report_counts_it() {
        let mut figure = arm();
        let mut blind = figure.parts[0].clone();
        blind.part.surface = Some(Surface {
            shader: None,
            material: Some(surface::Material::default()),
            ..Surface::default()
        });
        figure.parts.push(blind);
        let ctx = ConvertCtx::new(());
        let bytes = made::file(&figure);
        let mut expected = Gaps::default();
        expected.add(WITHOUT_A_SHADER);
        let mut model = NifConverter::convert(&bytes, &ctx).unwrap();
        assert_eq!(model.gaps(), Some(&expected));
        assert_eq!(model.take_drafts().len(), 1);
        let model = SkinConverter::convert(&bytes, &ctx).unwrap();
        assert_eq!(model.gaps(), Some(&expected));
        assert_eq!(model.drafts.len(), 1);
        assert_eq!(model.names.len(), 1);
        assert_eq!(model.bones.len(), 1);
    }

    #[test]
    fn what_closes_a_body_where_a_limb_came_off_is_not_seen_on_a_whole_one() {
        let mut figure = arm();
        let part = &mut figure.parts[0];
        // A second triangle with the same corners looks to the other side.
        part.part.triangles = vec![[0, 1, 2]];
        part.part.positions.push([0.0; 3]);
        part.part.triangles.push([1, 3, 2]);
        let piece = |number, vertices| Partition {
            body_part: Some(BodyPart { flags: 1, number }),
            bones: vec![0],
            vertices,
            weights_per_vertex: 1,
            weights: vec![1.0; 3],
            weight_bones: vec![0; 3],
            triangles: vec![[1, 2, 0]],
        };
        let arm = |numbers: [u16; 2]| {
            let mut figure = figure.clone();
            let skin = figure.parts[0].skin.as_mut().unwrap();
            skin.partitions = vec![
                piece(numbers[0], vec![0, 1, 2]),
                piece(numbers[1], vec![1, 3, 2]),
            ];
            figure
        };
        let shown = |figure: &Figure| -> Vec<Vec<usize>> {
            let of = |drafts: &[Draft]| -> Vec<Vec<usize>> {
                let corners = drafts
                    .iter()
                    .map(|draft| draft.mesh.indices().unwrap().iter());
                corners.map(Iterator::collect).collect()
            };
            assert_eq!(of(&skinned(figure).drafts), of(&still(figure)));
            of(&skinned(figure).drafts)
        };
        // An arm, and the section of the torso beside it.
        assert_eq!(shown(&arm([3, 3000])), [[0, 1, 2, 1, 3, 2]]);
        assert_eq!(shown(&arm([3, 103])), [[0, 1, 2]]);
        assert_eq!(shown(&arm([213, 3])), [[1, 3, 2]]);
        assert_eq!(shown(&arm([100, 200])), [[]; 0] as [[usize; 0]; 0]);
    }

    #[test]
    fn a_part_without_a_skin_hangs_from_its_node() {
        let mut figure = arm();
        figure.parts[0].skin = None;
        figure.parts[0].node = Some(2);
        figure.parts[0].part.transform = made::by([0.0, 0.0, -70.0]);
        let still = places(&still(&figure)[0].mesh);
        assert!(near(&drawn(&figure), &still));
        // A metre to the right of where it is in its own space.
        assert!(near(&still[..1], &[Vec3::new(1.0, 1.0, 0.0)]), "{still:?}");
        let model = skinned(&figure);
        assert!(
            weights(&model.drafts[0].mesh)
                .iter()
                .all(|corner| *corner == FIRST)
        );
    }

    #[test]
    fn a_part_that_its_bones_mirror_keeps_its_front_outside() {
        let corners = |mesh: &Mesh| -> Vec<usize> { mesh.indices().unwrap().iter().collect() };
        let mut figure = arm();
        assert_eq!(corners(&skinned(&figure).drafts[0].mesh), [0, 1, 2]);
        figure.nodes[0].transform.scale = -1.0;
        // One that is no mirror and moves nothing.
        figure
            .nodes
            .push(made::node("Made Tail", None, Transform::default()));
        let tail = nvdata_nif::figure::Bone {
            node: 3,
            ..nvdata_nif::figure::Bone::default()
        };
        figure.parts[0].skin.as_mut().unwrap().bones.push(tail);
        assert_eq!(corners(&skinned(&figure).drafts[0].mesh), [0, 2, 1]);
        assert_eq!(corners(&still(&figure)[0].mesh), [0, 2, 1]);
        assert!(near(&drawn(&figure), &places(&still(&figure)[0].mesh)));
    }

    #[test]
    fn the_four_bones_that_count_most_share_the_whole_weight() {
        let (bones, weights) = four(&[(9, 0.1), (3, 0.3), (5, 0.05), (4, 0.2), (7, 0.2)]);
        assert_eq!(bones, [3, 4, 7, 9]);
        for (weight, expected) in weights.into_iter().zip([0.375, 0.25, 0.25, 0.125]) {
            assert!((weight - expected).abs() < 1e-6, "{weights:?}");
        }
        let huge = four(&[(1, f32::MAX), (2, f32::MAX)]);
        assert_eq!(huge, ([1, 2, 0, 0], [0.5, 0.5, 0.0, 0.0]));
        // A corner that nothing moves, or only something below nothing, goes with the first bone.
        assert_eq!(four(&[]), FIRST);
        assert_eq!(four(&[(2, -1.0)]), FIRST);
    }

    #[test]
    fn what_is_damaged_or_larger_than_the_engine_has_room_for_is_refused() {
        let ctx = ConvertCtx::new(());
        let damaged = SkinConverter::convert(b"made up", &ctx).unwrap_err();
        assert!(damaged.contains("Gamebryo"), "{damaged}");

        let mut figure = arm();
        let more = made::node("", None, Transform::default());
        figure.nodes.resize(MAX_BONES + 1, more);
        assert_eq!(refused(&figure), "the model has more than 1024 nodes");

        let mut figure = arm();
        figure.nodes[0].name = "a".repeat(MAX_NAME + 1);
        assert!(refused(&figure).contains("256 bytes in the name"));

        let mut figure = arm();
        figure.parts[0]
            .skin
            .as_mut()
            .unwrap()
            .bones
            .resize_with(MAX_PART_BONES + 1, nvdata_nif::figure::Bone::default);
        assert!(refused(&figure).contains("256 bones in one part"));

        let mut figure = arm();
        let part = FigurePart {
            skin: None,
            ..figure.parts[0].clone()
        };
        figure.parts.resize(MAX_PARTS + 1, part);
        assert!(refused(&figure).contains("256 parts"));
    }

    #[test]
    fn corners_and_triangles_have_a_limit() {
        // Counted without a file, which would be of the size of the limit.
        let part = |corners, triangles| FigurePart {
            part: ModelPart {
                positions: vec![[0.0; 3]; corners],
                triangles: vec![[0; 3]; triangles],
                ..ModelPart::default()
            },
            ..FigurePart::default()
        };
        let check = |parts| {
            super::check(&Figure {
                parts,
                ..Figure::default()
            })
        };
        let half = || part(MAX_CORNERS / 2, MAX_TRIANGLES / 2);
        assert!(check(vec![half(), half()]).is_ok());
        let corner = check(vec![half(), half(), part(1, 0)]).unwrap_err();
        assert!(corner.contains("524288 corners"), "{corner}");
        let triangle = check(vec![half(), half(), part(0, 1)]).unwrap_err();
        assert!(triangle.contains("1048576 triangles"), "{triangle}");
    }
}
