// SPDX-License-Identifier: GPL-3.0-only

//! Models from NIF files. `nvdata-nif` reads them.

use bevy::asset::RenderAssetUsages;
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use nvdata_nif::NifFile;
use nvdata_nif::model::{self, Alpha, ModelError, ModelPart, Transform, Why};
use nvengine_world::axes::{direction_to_bevy, to_bevy};

use super::{ConvertCtx, Converter, material, skin};
use crate::model::{AlphaUse, Draft, Look, Model};
use crate::report::Gaps;

/// Reads `.nif` files.
///
/// The place of each part is worked into its vertices, because nothing moves within a model. A part with
/// a skin comes after the others, in the pose of the file.
#[derive(Debug, Clone, Copy)]
pub struct NifConverter;

impl Converter for NifConverter {
    const EXTENSION: &'static str = "nif";
    type Out = Model;

    fn convert(bytes: &[u8], _: &ConvertCtx<()>) -> Result<Model, String> {
        let read = || {
            let file = NifFile::read_ignoring_trailing_bytes(bytes)?;
            let model = model::Model::of(&file)?;
            Ok((file, model))
        };
        let (file, model) = read().map_err(|error: ModelError| error.to_string())?;
        let mut drafts = model
            .parts
            .iter()
            .map(draft)
            .collect::<Result<Vec<_>, _>>()?;
        let mut gaps = Gaps::default();
        if model.left_out.iter().any(|one| one.why == Why::Skin) {
            // That reader comes by everything again, and by the parts with a skin.
            let (standing, left_out) = skin::standing(&file)?;
            drafts.extend(standing);
            gaps.left_out(&left_out);
        } else {
            gaps.left_out(&model.left_out);
        }
        Ok(Model::of(drafts, gaps))
    }
}

pub(super) fn draft(part: &ModelPart) -> Result<Draft, String> {
    let transform = &part.transform;
    let place = |v: &[f32; 3]| to_bevy(transform.point(*v));
    let places: Vec<Vec3> = part.positions.iter().map(place).collect();
    if !places.iter().all(|place| place.is_finite()) {
        return Err("a vertex is too far away".to_owned());
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, places);

    let mirrored = is_mirrored(transform);
    let corners = part.triangles.iter().flat_map(|&[a, b, c]| {
        // In a mirror the corners go round the other way.
        if mirrored { [a, c, b] } else { [a, b, c] }
    });
    mesh.insert_indices(Indices::U16(corners.collect()));

    let mut tangents = None;
    if let Some(normals) = &part.normals {
        let side = if transform.scale < 0.0 { -1.0 } else { 1.0 };
        let turned = |v: &[f32; 3]| direction_to_bevy(transform.direction(*v)) * side;
        // A vertex without a direction gets one, because the light needs it.
        let normal = |v: &[f32; 3]| turned(v).normalize_or(Vec3::Y);
        let normals: Vec<Vec3> = normals.iter().map(normal).collect();
        tangents = part.tangents.as_ref().map(|both| {
            let both = both.across.iter().zip(&both.down);
            let all = normals.iter().zip(both).map(|(normal, (across, down))| {
                let across = turned(across).normalize_or(normal.any_orthonormal_vector());
                let left = normal.cross(across).dot(turned(down)) < 0.0;
                across.extend(if left { -1.0 } else { 1.0 }).to_array()
            });
            all.collect()
        });
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    } else {
        mesh.compute_normals();
    }
    if let Some(uv) = &part.uv {
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv.clone());
    }
    let material = material(part);
    if let Some(colours) = &part.colours {
        let has_alpha = material.vertices.is_none_or(|vertices| vertices.alpha);
        // `[hypothesis]`: they are stored like the colours of a texture. Their alpha is 1 where it does not count.
        let linear = |&[r, g, b, a]: &[f32; 4]| {
            let a = if has_alpha { a } else { 1.0 };
            LinearRgba::from(Srgba::new(r, g, b, a)).to_f32_array()
        };
        let colours: Vec<[f32; 4]> = colours.iter().map(linear).collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
    }
    Ok(Draft {
        mesh,
        tangents,
        material,
        look: Look {
            unlit: part.unlit,
            double_sided: part.double_sided,
            alpha: alpha_use(part.alpha),
        },
    })
}

/// Whether left and right change places.
pub(super) fn is_mirrored(transform: &Transform) -> bool {
    let [a, b, c] = transform.rotation.map(Vec3::from_array);
    a.cross(b).dot(c) * transform.scale < 0.0
}

/// A part with both a test and a mixture is cut, because then it does not matter in which order
/// things are drawn.
fn alpha_use(alpha: Alpha) -> AlphaUse {
    /// The comparisons "greater" and "greater or equal": `[documented]`, claim M8 of `nvdata-nif`.
    const GREATER: [u8; 2] = [4, 6];
    match alpha.test {
        Some(test) if GREATER.contains(&test.function) => {
            AlphaUse::Cut(f32::from(test.threshold) / 255.0)
        }
        _ if alpha.blend => AlphaUse::Blend,
        _ => AlphaUse::Opaque,
    }
}

#[cfg(test)]
mod tests {
    use bevy::mesh::VertexAttributeValues;
    use nvdata_nif::model::{AlphaTest, Tangents};
    use nvdata_nif::surface::{Shader, ShaderFlag, Surface};

    use super::*;
    use crate::material::TextureRole;

    /// A triangle that lies flat in the file, with its front up, a metre along each side.
    fn flat() -> ModelPart {
        ModelPart {
            positions: vec![[0.0; 3], [70.0, 0.0, 0.0], [0.0, 70.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            ..ModelPart::default()
        }
    }

    fn convert(part: ModelPart) -> Draft {
        let model = model::Model {
            parts: vec![part],
            left_out: Vec::new(),
        };
        let bytes = model.to_file().unwrap().write().unwrap();
        let mut model = NifConverter::convert(&bytes, &ConvertCtx::new(())).unwrap();
        model.take_drafts().remove(0)
    }

    fn vectors(draft: &Draft, attribute: bevy::mesh::MeshVertexAttribute) -> Vec<Vec3> {
        match draft.mesh.attribute(attribute) {
            Some(VertexAttributeValues::Float32x3(values)) => {
                values.iter().copied().map(Vec3::from_array).collect()
            }
            other => panic!("{other:?}"),
        }
    }

    fn places(draft: &Draft) -> Vec<Vec3> {
        vectors(draft, Mesh::ATTRIBUTE_POSITION)
    }

    fn normals(draft: &Draft) -> Vec<Vec3> {
        vectors(draft, Mesh::ATTRIBUTE_NORMAL)
    }

    /// The side from which the first triangle is seen, by the way its corners go round.
    fn front(draft: &Draft) -> Vec3 {
        let places = places(draft);
        let corners: Vec<usize> = draft.mesh.indices().unwrap().iter().take(3).collect();
        let [a, b, c] = [0, 1, 2].map(|at| places[corners[at]]);
        (b - a).cross(c - a).normalize()
    }

    #[test]
    fn a_part_has_the_axes_and_the_unit_of_the_engine() {
        let draft = convert(ModelPart {
            normals: Some(vec![[0.0, 0.0, 2.0]; 3]),
            ..flat()
        });
        assert_eq!(places(&draft), [Vec3::ZERO, Vec3::X, Vec3::NEG_Z]);
        assert_eq!(normals(&draft), [Vec3::Y; 3]);
        assert_eq!(front(&draft), Vec3::Y);
    }

    #[test]
    fn the_place_of_a_part_in_its_model_is_in_its_vertices() {
        let draft = convert(ModelPart {
            transform: Transform {
                // A quarter turn about the axis that is up.
                rotation: [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                scale: 2.0,
                translation: [0.0, 0.0, 70.0],
            },
            ..flat()
        });
        let up = Vec3::Y;
        assert_eq!(
            places(&draft),
            [up, up + Vec3::NEG_Z * 2.0, up + Vec3::NEG_X * 2.0]
        );
        assert_eq!(front(&draft), Vec3::Y);
    }

    #[test]
    fn a_part_in_a_mirror_keeps_its_front_outside() {
        let up = Some(vec![[0.0, 0.0, 1.0]; 3]);
        for (rotation, scale) in [
            ([[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], 1.0),
            ([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]], 1.0),
            ([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], -1.0),
        ] {
            let draft = convert(ModelPart {
                transform: Transform {
                    rotation,
                    scale,
                    ..Transform::default()
                },
                normals: up.clone(),
                ..flat()
            });
            assert_eq!(front(&draft), normals(&draft)[0], "{rotation:?} {scale}");
        }
    }

    /// The texture lies on the triangle with its first number along X and its second one against Y.
    fn with_tangents() -> ModelPart {
        ModelPart {
            normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
            tangents: Some(Tangents {
                across: vec![[2.0, 0.0, 0.0]; 3],
                down: vec![[0.0, -1.0, 0.0]; 3],
            }),
            ..flat()
        }
    }

    #[test]
    fn the_way_of_a_texture_keeps_its_hand_also_in_a_mirror() {
        // Up is Y and north is the negative Z, so along X and against north is left-handed.
        let plain = convert(with_tangents()).tangents.unwrap();
        assert_eq!(plain, [[1.0, 0.0, 0.0, -1.0]; 3]);
        let mut mirrored = Transform::default().rotation;
        mirrored[0][0] = -1.0;
        // X changes sides, or all three by the scale: the texture runs the other way, and so does its hand.
        for (rotation, scale) in [(mirrored, 1.0), (Transform::default().rotation, -1.0)] {
            let mut part = with_tangents();
            (part.transform.rotation, part.transform.scale) = (rotation, scale);
            let tangents = convert(part).tangents.unwrap();
            assert_eq!(tangents, [[-1.0, 0.0, 0.0, 1.0]; 3], "{scale}");
        }
        // One without a direction gets some at a right angle to the normal.
        let mut none = with_tangents();
        none.tangents.as_mut().unwrap().across = vec![[0.0; 3]; 3];
        let [x, y, z, _] = convert(none).tangents.unwrap()[0];
        assert!(y.abs() < 1e-6 && (x * x + z * z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn directions_that_are_missing_are_made() {
        assert_eq!(normals(&convert(flat())), [Vec3::Y; 3]);
        let none = convert(ModelPart {
            normals: Some(vec![[0.0; 3]; 3]),
            ..flat()
        });
        assert_eq!(normals(&none), [Vec3::Y; 3]);
    }

    #[test]
    fn texture_places_colours_and_the_path_are_handed_on() {
        let uv = vec![[0.0, 0.0], [2.0, 0.0], [0.0, 1.0]];
        let draft = convert(ModelPart {
            uv: Some(uv.clone()),
            colours: Some(vec![[1.0, 0.0, 0.5, 0.25]; 3]),
            textures: vec!["Textures\\Made\\Up.dds".to_owned()],
            double_sided: true,
            ..flat()
        });
        let Some(VertexAttributeValues::Float32x2(places)) =
            draft.mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("places in the texture")
        };
        assert_eq!(*places, uv);
        let Some(VertexAttributeValues::Float32x4(colours)) =
            draft.mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("colours")
        };
        let [red, green, blue, alpha] = colours[0];
        assert_eq!(
            [red, green, alpha].map(f32::to_bits),
            [1.0, 0.0, 1.0].map(f32::to_bits)
        );
        assert!((blue - 0.214).abs() < 0.001, "{blue}");
        let colour = draft.material.texture(TextureRole::Colour).unwrap();
        assert_eq!(colour.path, "Textures\\Made\\Up.dds");
        assert!(draft.look.double_sided && !draft.look.unlit);
    }

    #[test]
    fn the_alpha_of_the_corners_counts_with_its_flag_alone() {
        for (flag, expected) in [(None, 1.0_f32), (Some(ShaderFlag::VERTEX_ALPHA), 0.25)] {
            let shader = Shader::default();
            let flags = flag.map_or(shader.flags, |flag| shader.flags.with(flag));
            let draft = convert(ModelPart {
                colours: Some(vec![[1.0, 1.0, 1.0, 0.25]; 3]),
                surface: Some(Surface {
                    shader: Some(Shader { flags, ..shader }),
                    ..Surface::default()
                }),
                ..flat()
            });
            let Some(VertexAttributeValues::Float32x4(colours)) =
                draft.mesh.attribute(Mesh::ATTRIBUTE_COLOR)
            else {
                panic!("colours")
            };
            assert_eq!(colours[0][3].to_bits(), expected.to_bits(), "{flag:?}");
        }
    }

    #[test]
    fn alpha_is_cut_where_it_is_tested_and_mixed_where_it_is_not() {
        let test = |function| {
            Some(AlphaTest {
                function,
                threshold: 51,
            })
        };
        for (blend, test, expected) in [
            (false, None, AlphaUse::Opaque),
            (true, None, AlphaUse::Blend),
            (true, test(4), AlphaUse::Cut(0.2)),
            (false, test(6), AlphaUse::Cut(0.2)),
            // It draws everything.
            (true, test(0), AlphaUse::Blend),
        ] {
            assert_eq!(alpha_use(Alpha { blend, test }), expected);
        }
    }

    #[test]
    fn what_is_no_model_and_a_vertex_beyond_all_numbers_are_refused() {
        let refused =
            |bytes: &[u8]| NifConverter::convert(bytes, &ConvertCtx::new(())).unwrap_err();
        assert!(refused(b"made up").contains("Gamebryo"));
        let mut far = flat();
        far.positions[1][0] = f32::MAX;
        far.transform.scale = 70.0;
        let error = draft(&far).unwrap_err();
        assert_eq!(error, "a vertex is too far away");
    }
}
