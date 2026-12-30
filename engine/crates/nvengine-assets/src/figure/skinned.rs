// SPDX-License-Identifier: GPL-3.0-only

//! Models that the bones of a skeleton move, and how one is put on a skeleton.

use std::time::Duration;

use bevy::asset::Asset;
use bevy::ecs::system::SystemParamItem;
use bevy::math::{Affine3A, Mat4};
use bevy::mesh::{Mesh, VertexAttributeValues};
use bevy::reflect::TypePath;
use nvengine_world::Taking;

use super::names::Found;
use super::place::is_whole;
use super::{Doubts, Place, Skeleton};
use crate::convert::EngineAsset;
use crate::model::{Draft, ModelParts, Part};
use crate::report::Gaps;

/// A model that the bones of a skeleton move: a body, a piece of clothes, hair.
///
/// The mesh of each part has the four bones and the weights of each corner in
/// `Mesh::ATTRIBUTE_JOINT_INDEX` and `Mesh::ATTRIBUTE_JOINT_WEIGHT`. Such a mesh can only be drawn with
/// the bones of a [`PartFit`]. The same file as a [`Model`](crate::Model) stands in its own pose and
/// needs none.
///
/// A part of the file without a skin is here too. It hangs from one bone.
#[derive(Asset, TypePath, Debug, Default)]
pub struct SkinnedModel {
    /// The parts, in the order of the file.
    pub parts: Vec<Part>,
    /// The name of each part.
    pub names: Vec<String>,
    pub(crate) drafts: Vec<Draft>,
    /// What of the file is not shown.
    pub(crate) gaps: Gaps,
    /// The nodes of the file. Each comes after the one above it.
    pub(crate) nodes: Vec<Node>,
    /// The bones of each part, in the order in which its corners count them.
    pub(crate) bones: Vec<Vec<SkinBone>>,
    /// The bone from which the file says that it hangs.
    pub(crate) hangs_from: Option<String>,
}

/// A node of the file of a model.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Node {
    pub name: String,
    pub parent: Option<u16>,
    /// Where it is in the pose of the file, beside the node above it.
    pub place: Affine3A,
}

/// A bone of a part, as the file of the model has it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkinBone {
    /// The number of its node, or nothing for the root of the file.
    pub node: Option<u16>,
    /// From the space of the part to that of the bone.
    pub bind: Affine3A,
    /// Whether a skin names it. Otherwise the part only hangs from it.
    pub of_skin: bool,
}

/// How a model is put on a skeleton. The two are made for each other by the names of the bones, so
/// this is worked out once for each pair and not in every frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fit {
    /// One for each of [`SkinnedModel::parts`].
    pub parts: Vec<PartFit>,
    /// The bones of the model that do not fit.
    pub doubts: Doubts,
}

/// The bones of one part. A corner counts them by their place in these two lists, which are as long as
/// each other.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PartFit {
    /// The numbers of the bones in the skeleton.
    pub bones: Vec<u16>,
    /// From the space of the mesh to that of the bone: what Bevy calls the inverse of the bind pose.
    pub binds: Vec<Mat4>,
}

impl SkinnedModel {
    /// Puts the model on a skeleton.
    ///
    /// Bones are found by [`Skeleton::find`]. Where the skeleton does not have a bone, what the bone
    /// moves goes with the nearest bone above it in the file of the model that the skeleton has, as if
    /// it were fastened to it in the pose of the file. When there is none, the first bone of the
    /// skeleton stands for the root of the file. So a model with none of its bones in the skeleton
    /// keeps the pose of its file and goes with the first bone as a whole.
    ///
    /// A part without a skin that has no bone of the skeleton above it hangs from the one that its file
    /// [says](nvdata_nif::figure::Figure::hangs_from), and then its places count from that bone. For a
    /// model that is worn on the head, `head` is the bone of the head. Its places count from that bone too,
    /// but it is turned as the figure is at rest and not as the bone, unless its file has turned it like the
    /// bone already. `[observed]`, claim C13 of `specs/actors/looks-of-a-person.md`.
    #[must_use]
    pub fn fit(&self, skeleton: &Skeleton, head: Option<&str>) -> Fit {
        let hook = self.hook(skeleton, head);
        let mut doubts = Doubts::default();
        let mut carried: Vec<Carried> = Vec::with_capacity(self.nodes.len());
        for node in &self.nodes {
            let above = node
                .parent
                .and_then(|above| carried.get(usize::from(above)));
            let one = match (skeleton.find(&node.name), above) {
                (Some(found), _) => Carried {
                    found: Some(found),
                    bone: Some(found.bone),
                    beside: Affine3A::IDENTITY,
                },
                (None, Some(above)) => Carried {
                    found: None,
                    bone: above.bone,
                    beside: above.beside * node.place,
                },
                (None, None) => Carried {
                    found: None,
                    bone: None,
                    beside: node.place,
                },
            };
            carried.push(one);
        }
        let parts = self.bones.iter().map(|bones| {
            let mut fit = PartFit::default();
            for bone in bones {
                let node = bone.node.map(usize::from);
                let node = node.and_then(|node| Some((self.nodes.get(node)?, carried.get(node)?)));
                let found = node.is_some_and(|(_, carried)| carried.bone.is_some());
                if let Some(hook) = hook.as_ref().filter(|_| !bone.of_skin && !found) {
                    let place = node.map_or(Affine3A::IDENTITY, |(_, carried)| carried.beside);
                    let bind = Some(hook.on(place * bone.bind)).filter(is_whole);
                    fit.bones.push(hook.bone);
                    fit.binds.push(bind.unwrap_or(Affine3A::IDENTITY).into());
                    continue;
                }
                let (number, bind) = node.map_or((None, bone.bind), |(node, carried)| {
                    // What only hangs from a node goes with the one above it, and nothing is wrong then.
                    if bone.of_skin || carried.found.is_some() || carried.bone.is_none() {
                        doubts.note(&node.name, carried.found);
                    }
                    (carried.bone, carried.beside * bone.bind)
                });
                fit.bones.push(number.unwrap_or(0));
                // Only a damaged file has numbers that together are too large.
                let bind = Some(bind).filter(is_whole);
                fit.binds.push(bind.unwrap_or(Affine3A::IDENTITY).into());
            }
            fit
        });
        let parts = parts.collect();
        if skeleton.stands_in() {
            // It has no names. The report has its file already.
            doubts = Doubts::default();
        }
        Fit { parts, doubts }
    }

    /// What parts hang from that have no bone of the skeleton, when the file or whoever asks names one.
    fn hook(&self, skeleton: &Skeleton, head: Option<&str>) -> Option<Hook> {
        let find = |name: &str| skeleton.find(name);
        let of_file = self.hangs_from.as_deref().and_then(find);
        let bone = of_file.or_else(|| head.and_then(find))?.bone;
        if head.is_none() {
            return Some(Hook {
                bone,
                turn: Affine3A::IDENTITY,
            });
        }
        let places = skeleton.places(&skeleton.rest());
        let there = places.get(usize::from(bone))?.affine();
        let turn = there.inverse() * Affine3A::from_translation(there.translation.into());
        Some(Hook { bone, turn })
    }
}

/// Where the parts of a model are fastened that name no bone of the skeleton.
struct Hook {
    bone: u16,
    /// From the space of the file to that of the bone.
    turn: Affine3A,
}

impl Hook {
    /// From the space of a part to that of the bone, for its way to the space of the file.
    fn on(&self, way: Affine3A) -> Affine3A {
        let (turn, own) = (self.turn.matrix3, way.matrix3);
        let axes = [
            (turn.x_axis, own.x_axis),
            (turn.y_axis, own.y_axis),
            (turn.z_axis, own.z_axis),
        ];
        // Within eight degrees.
        let is_turned = axes
            .iter()
            .all(|(one, other)| one.normalize_or_zero().dot(other.normalize_or_zero()) > 0.99);
        if is_turned { way } else { self.turn * way }
    }
}

/// Which bone of the skeleton a node of the model goes with.
struct Carried {
    /// Its own bone, when the skeleton has it.
    found: Option<Found>,
    /// Its own, or that of a node above it.
    bone: Option<u16>,
    /// Its place beside that bone, or in the file when there is none.
    beside: Affine3A,
}

impl PartFit {
    /// What a corner is multiplied with for each bone of the part, for the places of the skeleton's bones
    /// that [`Skeleton::places`] gives. A corner is where the four products lead, each times its weight.
    pub fn matrices<'a>(&'a self, places: &'a [Place]) -> impl Iterator<Item = Mat4> + 'a {
        self.bones.iter().zip(&self.binds).map(|(bone, bind)| {
            let place = places.get(usize::from(*bone)).copied();
            Mat4::from(place.unwrap_or_default().affine()) * *bind
        })
    }
}

/// Gives a mesh the bones and the weights of its corners.
pub(crate) fn weigh(mesh: &mut Mesh, bones: Vec<[u16; 4]>, weights: Vec<[f32; 4]>) {
    let bones = VertexAttributeValues::Uint16x4(bones);
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, bones);
    mesh.insert_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, weights);
    // A box around what each bone moves, so that a backend can leave out who is not seen. A mesh without
    // a corner has none.
    let _ = mesh.generate_skinned_mesh_bounds();
}

impl EngineAsset for SkinnedModel {
    type Kind = ();
    type Needs = ModelParts<'static>;

    /// The cube of a [`Model`](crate::Model), on the first bone.
    fn placeholder((): ()) -> Self {
        let mut cube = Draft::cube();
        let corners = cube.mesh.count_vertices();
        weigh(
            &mut cube.mesh,
            vec![[0; 4]; corners],
            vec![[1.0, 0.0, 0.0, 0.0]; corners],
        );
        let bone = SkinBone {
            node: None,
            bind: Affine3A::IDENTITY,
            of_skin: false,
        };
        Self {
            names: vec![String::new()],
            drafts: vec![cube],
            bones: vec![vec![bone]],
            ..Self::default()
        }
    }

    fn later(&self) -> Duration {
        self.drafts.first().map_or_default(Draft::later)
    }

    fn complete_in_parts(
        &mut self,
        needs: &mut SystemParamItem<'_, '_, Self::Needs>,
        frame: &Taking,
    ) -> bool {
        needs.make(&mut self.drafts, &mut self.parts, &mut self.gaps, frame)
    }

    fn gaps(&self) -> Option<&Gaps> {
        Some(&self.gaps)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use bevy::math::{Quat, Vec3};

    use super::*;
    use crate::figure::Bone;

    fn up(metres: f32) -> Affine3A {
        Affine3A::from_translation(Vec3::Y * metres)
    }

    fn node(name: &str, parent: Option<u16>) -> Node {
        Node {
            name: name.to_owned(),
            parent,
            place: up(1.0),
        }
    }

    fn bone(node: u16, of_skin: bool) -> SkinBone {
        SkinBone {
            node: Some(node),
            bind: Affine3A::IDENTITY,
            of_skin,
        }
    }

    /// A model with one part that these bones move.
    fn model(nodes: Vec<Node>, bones: Vec<SkinBone>) -> SkinnedModel {
        SkinnedModel {
            nodes,
            bones: vec![bones],
            ..SkinnedModel::default()
        }
    }

    /// Bones that stand ten metres above each other, so that nobody takes them for those of a model.
    fn skeleton(names: &[&str]) -> Skeleton {
        let bones = (0..).zip(names).map(|(number, name): (u16, _)| Bone {
            name: (*name).to_owned(),
            parent: number.checked_sub(1),
            rest: Place {
                translation: Vec3::Y * 10.0,
                ..Place::default()
            },
        });
        Skeleton::new(bones.collect()).unwrap()
    }

    /// How high the origin of each bone's part ends up in the pose of the skeleton.
    fn heights(fit: &Fit, skeleton: &Skeleton) -> Vec<f32> {
        let places = skeleton.places(&skeleton.rest());
        let matrices = fit.parts[0].matrices(&places);
        matrices.map(|matrix| matrix.w_axis.y).collect()
    }

    #[test]
    fn a_bone_that_the_skeleton_has_goes_with_it_and_one_that_it_does_not_have_with_the_one_above()
    {
        let nodes = vec![
            node("Scene", None),
            node("Hip", Some(0)),
            node("Bulge", Some(1)),
            node("Bump", Some(2)),
        ];
        let bones = (0..4).map(|node| bone(node, true)).collect();
        let model = model(nodes, bones);
        let skeleton = skeleton(&["Root", "Hip"]);
        let fit = model.fit(&skeleton, None);
        assert_eq!(fit.parts[0].bones, [0, 1, 1, 1]);
        // The scene stands for the root, so it is a metre above the ten of the first bone.
        assert_eq!(heights(&fit, &skeleton), [11.0, 20.0, 21.0, 22.0]);
        let missing: Vec<_> = fit.doubts.missing.iter().map(String::as_str).collect();
        assert_eq!(missing, ["Bulge", "Bump", "Scene"]);
        assert!(fit.doubts.twice.is_empty() && fit.doubts.other_case.is_empty());
    }

    #[test]
    fn a_name_that_is_there_twice_or_in_another_case_is_used_and_told() {
        let model = model(
            vec![node("Hand", None), node("NECK", None)],
            vec![bone(0, true), bone(1, true)],
        );
        let fit = model.fit(&skeleton(&["Hand", "Neck", "Hand"]), None);
        assert_eq!(fit.parts[0].bones, [0, 1]);
        assert!(fit.doubts.twice.contains("Hand") && fit.doubts.other_case.contains("NECK"));
        assert!(fit.doubts.missing.is_empty());
    }

    #[test]
    fn a_part_that_hangs_from_a_node_of_its_own_goes_with_the_bone_above_and_only_one_without_any_is_told()
     {
        let nodes = || vec![node("Hip", None), node("Lamp", Some(0))];
        let lamp = model(nodes(), vec![bone(1, false)]);
        let known = skeleton(&["Hip"]);
        let fit = lamp.fit(&known, None);
        assert_eq!(heights(&fit, &known), [11.0]);
        assert!(fit.doubts.is_empty());
        let fit = lamp.fit(&skeleton(&["Tail"]), None);
        assert!(fit.doubts.missing.contains("Lamp"));
    }

    /// A head whose bone lies on its side and has a ring of a metre to its own right.
    #[test]
    fn what_has_no_bone_hangs_from_the_one_that_its_file_names_or_from_the_head_as_the_figure_stands()
     {
        let lying = Quat::from_rotation_z(FRAC_PI_2);
        let head = Bone {
            name: "Head".to_owned(),
            parent: None,
            rest: Place {
                translation: Vec3::Y * 10.0,
                rotation: lying,
                ..Place::default()
            },
        };
        let skeleton = Skeleton::new(vec![head]).unwrap();
        let places = skeleton.places(&skeleton.rest());
        // Its root is a metre above the origin of the file.
        let mut ring = model(vec![node("Ring", None)], vec![bone(0, false)]);
        let right = |ring: &SkinnedModel, on_head: Option<&str>| {
            let fit = ring.fit(&skeleton, on_head);
            assert_eq!(fit.parts[0].bones, [0]);
            let matrix = fit.parts[0].matrices(&places).next().unwrap();
            (matrix.transform_point3(Vec3::X), fit.doubts.is_empty())
        };
        let is = |(place, is_sure): (Vec3, bool), there: Vec3, sure: bool| {
            assert!(place.distance(there) < 1e-5 && is_sure == sure, "{place}");
        };
        is(right(&ring, None), Vec3::new(-1.0, 11.0, 0.0), false);
        is(right(&ring, Some("Head")), Vec3::new(1.0, 11.0, 0.0), true);
        is(
            right(&ring, Some("Tail")),
            Vec3::new(-1.0, 11.0, 0.0),
            false,
        );
        ring.hangs_from = Some("Head".to_owned());
        is(right(&ring, None), Vec3::new(-1.0, 11.0, 0.0), true);
        is(right(&ring, Some("Tail")), Vec3::new(1.0, 11.0, 0.0), true);
        // A bone of a skin goes on being one.
        ring.bones[0][0].of_skin = true;
        is(
            right(&ring, Some("Head")),
            Vec3::new(-1.0, 11.0, 0.0),
            false,
        );
        // This file has the turn of the bone at its root, so the ring is not turned a second time.
        ring.bones[0][0].of_skin = false;
        ring.nodes[0].place = Affine3A::from_quat(lying.inverse());
        is(right(&ring, Some("Head")), Vec3::new(1.0, 10.0, 0.0), true);
    }

    #[test]
    fn without_a_skeleton_a_model_stands_in_the_pose_of_its_file_and_only_the_skeleton_is_told() {
        let model = model(
            vec![node("Hip", None), node("Knee", Some(0))],
            vec![bone(0, true), bone(1, true)],
        );
        let skeleton = Skeleton::placeholder(());
        let fit = model.fit(&skeleton, None);
        assert_eq!(heights(&fit, &skeleton), [1.0, 2.0]);
        assert!(fit.doubts.is_empty());
    }

    #[test]
    fn numbers_that_together_are_none_do_not_reach_a_backend() {
        // A bone that is far away and a matrix that is large are more together than a number can be.
        for size in [1e18, 1e30] {
            let mut nodes = vec![node("a", None), node("b", Some(0))];
            for node in &mut nodes {
                node.place = Affine3A::from_scale(Vec3::splat(size));
            }
            let fit = model(nodes, vec![bone(1, true)]).fit(&skeleton(&["Root"]), None);
            assert_eq!(fit.parts[0].binds, [Mat4::IDENTITY]);
        }
    }
}
