// SPDX-License-Identifier: GPL-3.0-only

//! Skeletons from NIF files: the nodes of a file are its bones.

use nvdata_nif::NifFile;
use nvdata_nif::figure::Figure;
use nvdata_nif::joints::JointedBones;

use super::{ConvertCtx, Converter};
use crate::figure::{Bone, Place, Skeleton};

/// Reads the skeleton of a `.nif` file.
#[derive(Debug, Clone, Copy)]
pub struct SkeletonConverter;

impl Converter for SkeletonConverter {
    const EXTENSION: &'static str = "nif";
    type Out = Skeleton;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Skeleton, String> {
        let file =
            NifFile::read_ignoring_trailing_bytes(bytes).map_err(|error| error.to_string())?;
        let figure = Figure::of(&file).map_err(|error| error.to_string())?;
        // The simulation has the same ones for a fall: `nvsim-game`, `src/models.rs`.
        let bodies = JointedBones::of(&file).map(|bodies| bodies.or_one_for_all(&figure));
        // Only a file with too many bones has a number that is too large.
        let number = |parent| u16::try_from(parent).unwrap_or(u16::MAX);
        let bones = figure.nodes.into_iter().map(|node| Bone {
            rest: Place::of(&node.transform),
            parent: node.parent.map(number),
            name: node.name,
        });
        let mut skeleton = Skeleton::new(bones.collect())?;
        match bodies {
            Ok(bodies) if !bodies.bones.is_empty() => skeleton.has_bodies(bodies),
            Ok(_) => {}
            // The bones are as good as before. Whoever has them only cannot fall down.
            Err(error) => tracing::warn!(%error, "the bodies of a skeleton cannot be read"),
        }
        Ok(skeleton)
    }
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3;
    use nvdata_nif::figure::Node;
    use nvdata_nif::model::Transform;
    use nvengine_world::axes::to_bevy;

    use super::*;

    fn convert(nodes: Vec<Node>) -> Result<Skeleton, String> {
        let figure = Figure {
            nodes,
            ..Figure::default()
        };
        let bytes = figure.to_file().unwrap().write().unwrap();
        SkeletonConverter::convert(&bytes, &ConvertCtx::new(()))
    }

    fn node(name: &str, parent: Option<usize>, transform: Transform) -> Node {
        Node {
            name: name.to_owned(),
            parent,
            transform,
            hidden: false,
        }
    }

    #[test]
    fn the_bones_stand_where_the_reader_puts_them_in_the_axes_and_the_unit_of_the_engine() {
        let turned = Transform {
            rotation: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 2.0,
            translation: [0.0, 0.0, 70.0],
        };
        let along = Transform {
            translation: [35.0, 0.0, 0.0],
            ..Transform::default()
        };
        let nodes = vec![
            node("Made Hip", None, turned),
            node("Made Knee", Some(0), along),
            node("Made Foot", Some(1), along),
        ];
        let figure = Figure {
            nodes: nodes.clone(),
            ..Figure::default()
        };
        let skeleton = convert(nodes).unwrap();
        let places = skeleton.places(&skeleton.rest());
        let expected = figure.places(|_, node| node.transform);
        for (place, expected) in places.iter().zip(&expected) {
            let expected = to_bevy(expected.translation);
            assert!(place.translation.distance(expected) < 1e-6, "{place:?}");
        }
        // Worked out by hand: a metre up, and twice a metre along Y of the file, which is -Z here.
        let foot = places[2].translation;
        assert!(foot.distance(Vec3::new(0.0, 1.0, -2.0)) < 1e-6, "{foot}");
        assert_eq!(skeleton.find("made foot").unwrap().bone, 2);
        assert!(!skeleton.stands_in());
    }

    #[test]
    fn a_file_without_bones_and_one_that_is_damaged_are_refused() {
        assert_eq!(convert(Vec::new()).unwrap_err(), "the file has no bones");
        let nodes = vec![node("", None, Transform::default()); 2000];
        assert!(convert(nodes).unwrap_err().contains("1024 bones"));
        let damaged = SkeletonConverter::convert(b"made up", &ConvertCtx::new(()));
        assert!(damaged.unwrap_err().contains("Gamebryo"));
    }
}
