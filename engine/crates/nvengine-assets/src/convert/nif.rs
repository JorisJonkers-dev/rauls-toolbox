// SPDX-License-Identifier: GPL-3.0-only

//! Models from NIF files. `nvdata-nif` reads them.

use std::collections::BTreeSet;

use bevy::asset::RenderAssetUsages;
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::Vec3;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use nvdata_nif::NifFile;
use nvdata_nif::model::{self, Alpha, ModelError, ModelPart, Transform, Why};
use nvdata_nif::motion::{Motion, Movement};
use nvdata_nif::surface::{Changes, SurfaceMotion};
use nvengine_world::axes::{direction_to_bevy, to_bevy};

use super::segments::{self, SEGMENT};
use super::{ConvertCtx, Converter, material, skin};
use crate::material::{Material, Shading};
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
        let mut gaps = Gaps::default();
        let mut drafts = Vec::with_capacity(model.parts.len());
        for part in &model.parts {
            if is_seen(part) {
                drafts.push(draft(part)?);
            } else {
                gaps.add(WITHOUT_A_SHADER);
            }
        }
        if model.left_out.iter().any(|one| one.why == Why::Skin) {
            // That reader comes by everything again, and by the parts with a skin.
            let (standing, left_out) = skin::standing(&file, &mut gaps)?;
            drafts.extend(standing);
            gaps.left_out(&left_out);
        } else {
            gaps.left_out(&model.left_out);
        }
        // A model whose sequences do not read is there without them.
        if drafts.iter().any(|draft| waits(&draft.material))
            && let Ok(motion) = Motion::of(&file)
        {
            idle(&mut drafts, &motion);
        }
        Ok(Model::of(drafts, gaps))
    }
}

/// The name under which a shape without a shader is counted in the report, with a skin or without one.
pub(super) const WITHOUT_A_SHADER: &str = "a shape without a shader";

/// Whether a shape has a shader. One without any has no texture either, and would be white: claim C53.
pub(super) fn is_seen(part: &ModelPart) -> bool {
    let surface = part.surface.as_ref();
    surface.is_none_or(|surface| surface.shader.is_some())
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
    if let Some(segments) = segments::of_corners(part) {
        mesh.insert_attribute(SEGMENT, segments);
    }
    let material = material(part);
    // What the corners of a hair store are no colours: claim C26 of `specs/actors/looks-of-a-person.md`.
    let colours = part.colours.as_ref();
    if let Some(colours) = colours.filter(|_| material.shading != Shading::Hair) {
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

/// Gives the parts whose alpha waits for a sequence the one that they have in the special idle. A part has no name here, so all of
/// them get it or none.
fn idle(drafts: &mut [Draft], motion: &Motion) {
    let mut waiting: Vec<_> = drafts.iter_mut().collect();
    waiting.retain(|draft| waits(&draft.material));
    if let Some((alpha, parts)) = kept_alpha(motion)
        && parts == waiting.len()
    {
        for draft in waiting {
            draft.material.alpha = alpha;
        }
    }
}

/// Whether a sequence of the file gives this material its alpha.
fn waits(material: &Material) -> bool {
    let waits =
        |one: &SurfaceMotion| one.changes == Changes::Alpha && one.timing.is_of_a_sequence();
    material.motions.iter().any(waits)
}

/// The alpha that the special idle of a file gives to its parts, and to how many, when it is one and the same for all of them and
/// all the time.
/// That sequence always runs, and no sequence is played on a surface here yet. A lit window of New Vegas has an alpha of 0 in its
/// material, one sequence that switches it on, one that switches it off, and a special idle in which it is on: claim C52 of
/// `specs/nif/surfaces.md`, a `[hypothesis]`.
fn kept_alpha(motion: &Motion) -> Option<(f32, usize)> {
    let idles = motion.sequences.iter();
    let idles = idles.filter(|one| one.name.eq_ignore_ascii_case("SpecialIdle"));
    let mut kept = None;
    let mut parts = BTreeSet::new();
    for sequence in idles {
        let tracks = sequence.tracks.iter();
        for track in tracks.filter(|track| track.target.controller == "NiAlphaController") {
            let Some(Movement::Number(numbers)) = &track.movement else {
                return None;
            };
            parts.insert(&track.target.node);
            for step in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let time = sequence.start + step * (sequence.stop - sequence.start);
                let [alpha] = numbers.at(time)?;
                if (*kept.get_or_insert(alpha) - alpha).abs() > 1e-3 {
                    return None;
                }
            }
        }
    }
    kept.map(|alpha| (alpha.clamp(0.0, 1.0), parts.len()))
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
    use nvdata_nif::motion::{Channel, Curve, Key, Sequence, Target, Track};
    use nvdata_nif::surface::{self, Edges, Shader, ShaderFlag, ShaderKind, Surface, Timing};

    use super::*;
    use crate::convert::EngineAsset as _;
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
    fn the_alpha_of_the_corners_counts_with_its_flag_alone_but_in_the_sky() {
        let plain = Shader::default().kind;
        let sky = ShaderKind::Sky(Edges(0), 3);
        for (kind, flag, expected) in [
            (&plain, None, 1.0_f32),
            (&plain, Some(ShaderFlag::VERTEX_ALPHA), 0.25),
            (&sky, None, 0.25),
        ] {
            let shader = Shader {
                kind: *kind,
                ..Shader::default()
            };
            let flags = flag.map_or(shader.flags, |flag| shader.flags.with(flag));
            let draft = convert(ModelPart {
                colours: Some(vec![[1.0, 1.0, 1.0, 0.25]; 3]),
                unlit: !kind.is_lit(),
                textures: vec!["textures/made/up.dds".to_owned()],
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
            assert_eq!(
                colours[0][3].to_bits(),
                expected.to_bits(),
                "{kind:?} {flag:?}"
            );
        }
    }

    #[test]
    fn a_special_idle_that_keeps_an_alpha_gives_it_to_the_parts_that_wait_for_it() {
        let part = |flags| ModelPart {
            surface: Some(Surface {
                shader: Some(Shader::default()),
                material: Some(surface::Material {
                    alpha: 0.0,
                    ..surface::Material::default()
                }),
                motions: vec![SurfaceMotion {
                    changes: Changes::Alpha,
                    timing: Timing {
                        flags,
                        ..Timing::default()
                    },
                    movement: None,
                    pictures: Vec::new(),
                }],
                ..Surface::default()
            }),
            ..flat()
        };
        // It is active, and with bit 5 a sequence moves it.
        let (by_itself, waiting) = (1 << 3, 1 << 3 | 1 << 5);
        let sequence = |name: &str, alphas: [f32; 2]| Sequence {
            name: name.to_owned(),
            stop: 1.0,
            tracks: vec![Track {
                target: Target {
                    controller: "NiAlphaController".to_owned(),
                    ..Target::default()
                },
                priority: 0,
                movement: Some(Movement::Number(Channel {
                    rest: None,
                    curve: Some(Curve::Linear(
                        [0.0, 1.0]
                            .into_iter()
                            .zip(alphas)
                            .map(|(time, alpha)| Key {
                                time,
                                value: [alpha],
                            })
                            .collect(),
                    )),
                })),
            }],
            ..Sequence::default()
        };
        let (off, on) = (
            sequence("Made", [0.0; 2]),
            sequence("specialidle", [0.75; 2]),
        );
        let (moves, other) = (
            sequence("SpecialIdle", [0.75, 0.0]),
            sequence("SpecialIdle", [0.5; 2]),
        );
        for (flags, count, sequences, expected) in [
            (waiting, 1, vec![off.clone(), on.clone()], 0.75_f32),
            (by_itself, 1, vec![off.clone(), on.clone()], 0.0),
            // The sequence does not say which of the two it means.
            (waiting, 2, vec![on.clone()], 0.0),
            (waiting, 1, vec![off], 0.0),
            (waiting, 1, vec![moves], 0.0),
            // They do not agree.
            (waiting, 1, vec![on, other], 0.0),
        ] {
            let mut drafts: Vec<_> = (0..count).map(|_| convert(part(flags))).collect();
            let motion = Motion {
                sequences,
                ..Motion::default()
            };
            idle(&mut drafts, &motion);
            for draft in drafts {
                let alpha = draft.material.alpha;
                assert_eq!(alpha.to_bits(), expected.to_bits(), "{flags} {count}");
            }
        }
    }

    #[test]
    fn a_shape_without_a_shader_is_not_there_and_the_report_counts_it() {
        let with = |shader| ModelPart {
            surface: Some(Surface {
                shader,
                material: Some(surface::Material::default()),
                ..Surface::default()
            }),
            ..flat()
        };
        let model = model::Model {
            parts: vec![with(None), with(Some(Shader::default())), with(None)],
            left_out: Vec::new(),
        };
        let bytes = model.to_file().unwrap().write().unwrap();
        let mut model = NifConverter::convert(&bytes, &ConvertCtx::new(())).unwrap();
        let mut expected = Gaps::default();
        (0..2).for_each(|_| expected.add("a shape without a shader"));
        assert_eq!(model.gaps(), Some(&expected));
        assert_eq!(model.take_drafts().len(), 1);
    }

    #[test]
    fn what_the_corners_of_a_hair_store_is_no_colour() {
        let hair = Surface {
            shader: Some(Shader {
                kind: ShaderKind::Hair,
                ..Shader::default()
            }),
            ..Surface::default()
        };
        let part = ModelPart {
            colours: Some(vec![[0.1, 1.0, 1.0, 1.0]; 3]),
            surface: Some(hair),
            ..flat()
        };
        let hair = draft(&part).unwrap();
        assert!(hair.mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_none());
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
