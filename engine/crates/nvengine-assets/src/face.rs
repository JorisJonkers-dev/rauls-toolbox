// SPDX-License-Identifier: GPL-3.0-only

//! What the numbers of a face do to a model and to its skin.
//!
//! The claims are those of `specs/faces/face-files.md`.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::{Asset, RenderAssetUsages};
use bevy::image::{Image, ImageSampler};
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, VertexAttributeValues};
use bevy::reflect::TypePath;
use nvdata_face::egm::Shapes;
use nvdata_face::egt::Colours;
use nvengine_world::axes::to_bevy;
use wgpu_types::{Extent3d, TextureDimension, TextureFormat};

use crate::convert::EngineAsset;

/// The shapes that the corners of a model can take (`.egm`). Whoever clones it has the same numbers in memory.
#[derive(Asset, TypePath, Debug, Clone, Default)]
pub struct FaceShapes(pub(crate) Arc<Shapes>);

/// The colours that a skin can take (`.egt`). Whoever clones it has the same numbers in memory.
#[derive(Asset, TypePath, Debug, Clone, Default)]
pub struct FaceColours(pub(crate) Arc<Colours>);

impl EngineAsset for FaceShapes {
    type Kind = ();
    type Needs = ();

    /// None at all: the model keeps the shape of its file.
    fn placeholder((): ()) -> Self {
        Self::default()
    }
}

impl EngineAsset for FaceColours {
    type Kind = ();
    type Needs = ();

    /// None at all: the skin keeps the colours of its texture.
    fn placeholder((): ()) -> Self {
        Self::default()
    }
}

impl FaceShapes {
    /// Whether the file says something of so many corners. It can have more, for the expressions of the face.
    #[must_use]
    pub fn fits(&self, corners: usize) -> bool {
        (1..=self.0.vertices).contains(&corners)
    }

    /// The mesh with its corners where these numbers put them: claim C4. The light falls on it by its new shape. `None` when
    /// nothing moves, or when the file is not one for this mesh.
    #[must_use]
    pub fn on(&self, mesh: &Mesh, both_sides: &[f32], one_side: &[f32]) -> Option<Mesh> {
        let places = vectors(mesh, Mesh::ATTRIBUTE_POSITION.id)?;
        if !self.fits(places.len()) {
            return None;
        }
        let both = self.0.symmetric.iter().zip(both_sides);
        let modes = both.chain(self.0.asymmetric.iter().zip(one_side));
        let modes: Vec<_> = modes.filter(|(_, number)| **number != 0.0).collect();
        if modes.is_empty() {
            return None;
        }
        let mut moved: Vec<[f32; 3]> = places.to_vec();
        for (corner, place) in moved.iter_mut().enumerate() {
            let mut way = Vec3::ZERO;
            for (mode, number) in &modes {
                way += Vec3::from_array(mode.of(corner)?) * **number;
            }
            let new = Vec3::from_array(*place) + to_bevy(way.to_array());
            // Only a damaged file goes beyond all numbers.
            if new.is_finite() {
                *place = new.to_array();
            }
        }
        let mut new = mesh.clone();
        if let Some(normals) = vectors(mesh, Mesh::ATTRIBUTE_NORMAL.id) {
            let turned = turned(mesh, places, &moved, normals);
            new.insert_attribute(Mesh::ATTRIBUTE_NORMAL, turned);
        }
        new.insert_attribute(Mesh::ATTRIBUTE_POSITION, moved);
        // A mesh that no bone moves has no such box.
        let _ = new.generate_skinned_mesh_bounds();
        Some(new)
    }
}

/// The directions of the corners after they moved: each turns as much as the surface around it did. So what the file says about
/// edges stays.
fn turned(
    mesh: &Mesh,
    before: &[[f32; 3]],
    after: &[[f32; 3]],
    normals: &[[f32; 3]],
) -> Vec<[f32; 3]> {
    // Where a texture has a seam, several corners are at one place. The surface goes on there.
    let mut first = HashMap::new();
    let numbers = before.iter().enumerate();
    let one: Vec<usize> = numbers
        .map(|(corner, place)| *first.entry(place.map(f32::to_bits)).or_insert(corner))
        .collect();
    let indices: Vec<usize> = mesh.indices().into_iter().flat_map(Indices::iter).collect();
    let surface = |places: &[[f32; 3]]| {
        let mut sums = vec![Vec3::ZERO; places.len()];
        for corners in indices.as_chunks::<3>().0 {
            let at = |corner: usize| places.get(corners[corner]).copied().map(Vec3::from_array);
            let (Some(a), Some(b), Some(c)) = (at(0), at(1), at(2)) else {
                continue;
            };
            for corner in corners {
                sums[one[*corner]] += (b - a).cross(c - a);
            }
        }
        sums
    };
    let (old, new) = (surface(before), surface(after));
    let turn = |(corner, normal): (usize, &[f32; 3])| {
        let of = |sums: &[Vec3]| sums[one[corner]].normalize_or_zero();
        let normal = Vec3::from_array(*normal);
        (normal + of(&new) - of(&old))
            .normalize_or(normal)
            .to_array()
    };
    normals.iter().enumerate().map(turn).collect()
}

fn vectors(mesh: &Mesh, name: bevy::mesh::MeshVertexAttributeId) -> Option<&[[f32; 3]]> {
    match mesh.attribute(name)? {
        VertexAttributeValues::Float32x3(values) => Some(values),
        _ => None,
    }
}

impl FaceColours {
    /// How far [`FaceColours::picture`] goes: a pixel of 1 is this much of a full colour, and one of -1 as much less.
    pub const REACH: f32 = 0.5;

    /// How much stronger or weaker these numbers make the colours of the skin: the sum of claim C6, and how it counts is claim
    /// C24 of `specs/actors/looks-of-a-person.md`. It is laid over the skin as its
    /// own texture is. `None` when nothing changes.
    #[must_use]
    pub fn picture(&self, both_sides: &[f32], one_side: &[f32]) -> Option<Image> {
        let Colours { rows, columns, .. } = *self.0;
        let both = self.0.symmetric.iter().zip(both_sides);
        let modes = both.chain(self.0.asymmetric.iter().zip(one_side));
        let modes: Vec<_> = modes.filter(|(_, number)| **number != 0.0).collect();
        if modes.is_empty() || rows * columns == 0 {
            return None;
        }
        let mut sums = vec![[0.0_f32; 3]; rows * columns];
        for (mode, number) in modes {
            let steps = mode.red.iter().zip(&mode.green).zip(&mode.blue);
            let one = mode.scale * number;
            for (sum, ((red, green), blue)) in sums.iter_mut().zip(steps) {
                for (sum, step) in sum.iter_mut().zip([red, green, blue]) {
                    *sum += one * f32::from(*step);
                }
            }
        }
        // A number that is none becomes 0.
        #[allow(clippy::cast_possible_truncation)]
        let byte = |sum: f32| (sum / (255.0 * Self::REACH) * 127.0).round() as i8;
        let pixel = |[red, green, blue]: [f32; 3]| {
            [byte(red), byte(green), byte(blue), 127].map(i8::cast_unsigned)
        };
        let bytes = sums.into_iter().flat_map(pixel).collect();
        let pixels = |side| u32::try_from(side).ok();
        let mut image = Image::new(
            Extent3d {
                width: pixels(columns)?,
                height: pixels(rows)?,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            bytes,
            TextureFormat::Rgba8Snorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.sampler = ImageSampler::linear();
        Some(image)
    }
}

#[cfg(test)]
mod tests {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    use nvdata_face::Moves;
    use nvdata_face::egt::Shade;

    use super::*;

    /// A square that lies flat, of two triangles with a seam between them: six corners at four places.
    fn square() -> Mesh {
        let [a, b, c, d] = [
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, -1.0],
            [0.0, 0.0, -1.0],
        ];
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![a, b, c, a, c, d])
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 6])
        .with_inserted_indices(Indices::U16((0..6).collect()))
    }

    /// Shapes whose second mode for both sides lifts the corner in the middle of the seam by 70 steps of a half, and whose
    /// only other one moves the first corner to the right.
    fn shapes() -> FaceShapes {
        let still = Moves {
            scale: 1.0,
            steps: vec![[0; 3]; 7],
        };
        let mut lifts = Moves {
            scale: 0.5,
            steps: vec![[0; 3]; 7],
        };
        lifts.steps[2] = [0, 0, 70];
        lifts.steps[4] = [0, 0, 70];
        let mut right = still.clone();
        right.steps[0] = [7, 0, 0];
        let shapes = Shapes {
            vertices: 7,
            symmetric: vec![still, lifts],
            asymmetric: vec![right],
            ..Shapes::default()
        };
        FaceShapes(Arc::new(shapes))
    }

    fn places(mesh: &Mesh) -> Vec<Vec3> {
        let places = vectors(mesh, Mesh::ATTRIBUTE_POSITION.id).unwrap();
        places.iter().copied().map(Vec3::from_array).collect()
    }

    #[test]
    fn a_face_of_zeros_is_the_head_of_the_file_and_one_number_moves_what_its_shape_names() {
        let (plain, shapes) = (square(), shapes());
        assert!(shapes.on(&plain, &[0.0; 50], &[0.0; 30]).is_none());
        assert!(shapes.on(&plain, &[], &[]).is_none());
        let moved = shapes.on(&plain, &[0.0, 2.0], &[]).unwrap();
        // Two times 70 halves of a unit, of which 70 are a metre, and up in the file is up here.
        let up = to_bevy([0.0, 0.0, 70.0]);
        for (corner, (new, old)) in places(&moved).iter().zip(places(&plain)).enumerate() {
            let way = if [2, 4].contains(&corner) {
                up
            } else {
                Vec3::ZERO
            };
            assert!(new.distance(old + way) < 1e-5, "{corner}: {new}");
        }
        let moved = shapes.on(&plain, &[0.0; 2], &[-1.0]).unwrap();
        let way = places(&moved)[0] - places(&plain)[0];
        assert!(way.distance(to_bevy([-7.0, 0.0, 0.0])) < 1e-5, "{way}");
    }

    #[test]
    fn the_light_follows_the_new_shape_and_a_seam_stays_closed() {
        let moved = shapes().on(&square(), &[0.0, 1.0], &[]).unwrap();
        let normals = vectors(&moved, Mesh::ATTRIBUTE_NORMAL.id).unwrap();
        assert_eq!(normals[2], normals[4]);
        for normal in normals {
            let normal = Vec3::from_array(*normal);
            assert!(
                (normal.length() - 1.0).abs() < 1e-5 && normal.y > 0.5,
                "{normal}"
            );
        }
        // The far right corner went up, so the surface leans to the near left there.
        assert!(
            normals[2][0] < -0.1 && normals[2][2] > 0.1,
            "{:?}",
            normals[2]
        );
    }

    #[test]
    fn a_file_for_another_head_changes_nothing() {
        let mut shapes = shapes();
        Arc::make_mut(&mut shapes.0).vertices = 5;
        assert!(shapes.on(&square(), &[0.0, 1.0], &[]).is_none());
        let none = FaceShapes::placeholder(());
        assert!(none.on(&square(), &[1.0; 50], &[]).is_none());
    }

    #[test]
    fn a_skin_gets_the_steps_of_its_colour() {
        let shade = |scale, red: [i8; 2], blue: [i8; 2]| Shade {
            scale,
            red: red.to_vec(),
            green: vec![0; 2],
            blue: blue.to_vec(),
        };
        let colours = Colours {
            rows: 1,
            columns: 2,
            symmetric: vec![shade(0.5, [100, -20], [0, 0]), shade(1.0, [0, 0], [127, 1])],
            ..Colours::default()
        };
        let colours = FaceColours(Arc::new(colours));
        assert!(colours.picture(&[0.0; 50], &[]).is_none());
        assert!(FaceColours::placeholder(()).picture(&[1.0], &[]).is_none());
        let picture = colours.picture(&[1.0, 4.0], &[3.0]).unwrap();
        let steps: Vec<i8> = picture
            .data
            .unwrap()
            .iter()
            .map(|byte| byte.cast_signed())
            .collect();
        // 50 of 255 is 0.392 of the reach. What goes beyond it stays at its end.
        assert_eq!(steps, [50, 0, 127, 127, -10, 0, 4, 127]);
    }
}
