// SPDX-License-Identifier: GPL-3.0-only

//! The segments of a shape, as each corner of its mesh has them.

use bevy::mesh::{MeshVertexAttribute, VertexFormat};
use nvdata_nif::model::ModelPart;

/// The number of the segment to which a corner belongs, on a mesh whose shape has a table of segments. Whoever draws far things
/// leaves out those of a cell with it.
pub const SEGMENT: MeshVertexAttribute =
    MeshVertexAttribute::new("Segment", 0x5EED_0772, VertexFormat::Uint32);

/// The segment of each corner. Nothing for a shape without a table, and for one with a corner in two segments: a block of the
/// games has none, because no two things in it share a corner.
pub(super) fn of_corners(part: &ModelPart) -> Option<Vec<u32>> {
    if part.segments.is_empty() {
        return None;
    }
    let mut corners = vec![None; part.positions.len()];
    let mut triangles = part.triangles.iter();
    for (segment, count) in (0..).zip(&part.segments) {
        let count = usize::try_from(*count).ok()?;
        for corner in triangles.by_ref().take(count).flatten() {
            let corner = corners.get_mut(usize::from(*corner))?;
            if *corner.get_or_insert(segment) != segment {
                return None;
            }
        }
    }
    // One that no triangle has is not drawn.
    Some(corners.into_iter().map(Option::unwrap_or_default).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(triangles: &[[u16; 3]], segments: &[u32]) -> ModelPart {
        ModelPart {
            positions: vec![[0.0; 3]; 7],
            triangles: triangles.to_vec(),
            segments: segments.to_vec(),
            ..ModelPart::default()
        }
    }

    #[test]
    fn each_corner_has_the_segment_of_its_triangles() {
        let two = [[0, 1, 2], [3, 4, 5]];
        let segments = of_corners(&part(&two, &[0, 1, 0, 1]));
        assert_eq!(segments, Some(vec![1, 1, 1, 3, 3, 3, 0]));
        assert_eq!(of_corners(&part(&two, &[])), None);
        let shared = [[0, 1, 2], [2, 4, 5]];
        assert_eq!(of_corners(&part(&shared, &[1, 1])), None);
        assert!(of_corners(&part(&shared, &[2])).is_some());
        assert_eq!(of_corners(&part(&[[0, 1, 9]], &[1])), None);
    }
}
