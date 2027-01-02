// SPDX-License-Identifier: GPL-3.0-only
//! Models that are made here, with made-up paths.

use super::*;
use crate::block::{NiTriStripsData, names};
use crate::file::Block;
use crate::surface::ShaderFlag;

/// A quarter turn about Z: X goes to Y.
const QUARTER: [[f32; 3]; 3] = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

pub(crate) fn triangle() -> ModelPart {
    ModelPart {
        positions: vec![[0.0; 3], [8.0, 0.0, 0.0], [0.0, 8.0, 0.5]],
        triangles: vec![[0, 1, 2]],
        ..ModelPart::default()
    }
}

pub(crate) fn everything() -> ModelPart {
    ModelPart {
        transform: Transform {
            rotation: QUARTER,
            scale: 2.0,
            translation: [1.0, 2.0, 3.0],
        },
        normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
        uv: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
        colours: Some(vec![[1.0, 0.5, 0.25, 1.0]; 3]),
        textures: vec![
            "textures\\made\\up.dds".to_owned(),
            String::new(),
            "textures\\made\\up_g.dds".to_owned(),
        ],
        double_sided: true,
        alpha: Alpha {
            blend: true,
            test: Some(AlphaTest {
                function: 4,
                threshold: 128,
            }),
        },
        ..triangle()
    }
}

pub(crate) fn model(parts: &[ModelPart]) -> Model {
    Model {
        parts: parts.to_vec(),
        left_out: Vec::new(),
    }
}

/// The same parts as they come back from a file: with the surface that the writer gave them.
pub(crate) fn read_back(mut model: Model) -> Model {
    for part in &mut model.parts {
        part.surface = Some(part.whole_surface());
    }
    model
}

/// The file of one triangle: the node is block 0, the shader 1, the geometry 2 and the shape 3.
pub(crate) fn file() -> NifFile {
    model(&[triangle()]).to_file().unwrap()
}

pub(crate) fn shape(file: &mut NifFile) -> &mut NiTriShape {
    let Body::TriShape(shape) = &mut file.blocks[3].body else {
        panic!("the shape")
    };
    shape
}

/// Adds a block and gives the link to it.
pub(crate) fn add(file: &mut NifFile, kind: &[u8], body: Body) -> i32 {
    file.header.block_types.push(kind.to_vec());
    let type_index = u16::try_from(file.header.block_types.len() - 1).unwrap();
    file.blocks.push(Block { type_index, body });
    i32::try_from(file.blocks.len() - 1).unwrap()
}

pub(crate) fn node(at: [f32; 3], children: &[i32]) -> NiNode {
    let mut av = shape(&mut file()).av.clone();
    av.properties.clear();
    av.translation = at;
    NiNode {
        av,
        children: children.to_vec(),
        effects: Vec::new(),
    }
}

pub(crate) fn left_out(file: &NifFile) -> Vec<(String, Why)> {
    let model = Model::of(file).unwrap();
    model
        .left_out
        .into_iter()
        .map(|one| (one.kind, one.why))
        .collect()
}

fn said(file: &NifFile) -> String {
    Model::of(file).unwrap_err().to_string()
}

#[test]
fn a_model_comes_back_from_its_file_with_all_that_it_had() {
    let unlit = ModelPart {
        unlit: true,
        textures: vec!["textures\\made\\lamp.dds".to_owned()],
        ..triangle()
    };
    let made = model(&[everything(), triangle(), unlit]);
    let bytes = made.to_file().unwrap().write().unwrap();
    let made = read_back(made);
    assert_eq!(Model::read(&bytes).unwrap(), made);
    // The game ignores what follows the footer.
    assert_eq!(Model::read(&[&bytes[..], b"more"].concat()).unwrap(), made);

    let read = &made.parts[0];
    assert_eq!(read.texture(COLOUR_SLOT), Some("textures\\made\\up.dds"));
    assert_eq!((read.texture(NORMAL_SLOT), read.texture(9)), (None, None));
}

#[test]
fn a_part_that_is_mixed_and_cut_off_by_its_alpha_says_both_in_its_property() {
    let file = model(&[everything()]).to_file().unwrap();
    let property = file.blocks.iter().find_map(|block| match &block.body {
        Body::AlphaProperty(property) => Some((property.flags, property.threshold)),
        _ => None,
    });
    // Mixed (bit 0), the source by its alpha and what is behind by the rest (6 and 7 from bits 1 and 5), and cut off
    // (bit 9) by function 4 (from bit 10).
    assert_eq!(property, Some((0x12ed, 128)));
}

#[test]
fn the_place_of_a_part_is_that_of_the_nodes_above_it_and_its_own() {
    let mut file = model(&[everything()]).to_file().unwrap();
    let last = i32::try_from(file.blocks.len() - 1).unwrap();
    let mut inner = node([10.0, 0.0, 0.0], &[last]);
    inner.av.scale = 3.0;
    inner.av.rotation = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    let inner = add(&mut file, names::NODE, Body::Node(inner));
    let outer = add(
        &mut file,
        names::NODE,
        Body::Node(node([0.0, 0.0, 5.0], &[inner])),
    );
    file.roots = vec![outer];
    let part = &Model::of(&file).unwrap().parts[0];
    // The part turns X to Y, doubles and moves by (1, 2, 3). The node turns that once more, triples and moves on.
    assert_eq!(part.transform.point([1.0, 0.0, 0.0]), [-2.0, 3.0, 14.0]);
    assert_eq!(part.transform.point([0.0; 3]), [4.0, 3.0, 14.0]);
    assert_eq!(part.transform.direction([1.0, 0.0, 0.0]), [-1.0, 0.0, 0.0]);
    assert!((part.transform.scale - 6.0).abs() < f32::EPSILON);
}

#[test]
fn strips_and_segmented_shapes_give_triangles_like_any_shape() {
    let mut strips = file();
    let Body::TriShapeData(data) = strips.blocks[2].body.clone() else {
        panic!("the geometry")
    };
    let as_strips = NiTriStripsData {
        geometry: data.geometry,
        num_triangles: 1,
        strips: Some(vec![vec![0, 1, 2]]),
    };
    let data = add(
        &mut strips,
        names::TRI_STRIPS_DATA,
        Body::TriStripsData(as_strips),
    );
    shape(&mut strips).data = data;
    let whole = read_back(model(&[triangle()]));
    assert_eq!(Model::of(&strips).unwrap(), whole);

    let mut segmented = file();
    let bytes = segmented.blocks[3]
        .body
        .write(segmented.header.profile())
        .unwrap();
    // Two segments of which the second one has the triangle. An empty one begins nowhere.
    let table = |begins: u8, triangles: u8| {
        let mut table = vec![2, 0, 0, 0];
        table.extend_from_slice(&[0; 9]);
        table.extend_from_slice(&[0, begins, 0, 0, 0, triangles, 0, 0, 0]);
        table
    };
    let mut segments_of = |table: &[u8]| {
        let body = Body::Opaque([&bytes[..], table].concat());
        let link = add(&mut segmented, SEGMENTED_SHAPE, body);
        segmented.roots = vec![link];
        let mut model = Model::of(&segmented).unwrap();
        let segments = std::mem::take(&mut model.parts[0].segments);
        assert_eq!(model, whole);
        segments
    };
    assert_eq!(segments_of(&table(0, 1)), [0, 1]);
    // A table that does not cover the triangles, or not in their order, or that ends early, is none. So is one with
    // more segments than the sixteen cells of a block, for its numbers would not fit the bits the drawer has for them.
    let mut seventeen = vec![17, 0, 0, 0];
    seventeen.extend(std::iter::repeat_n(&[0; 9][..], 16).flatten());
    seventeen.extend_from_slice(&[0, 0, 0, 0, 0, 1, 0, 0, 0]);
    for damaged in [
        table(0, 2),
        table(3, 1),
        vec![2, 0, 0, 0],
        Vec::new(),
        seventeen,
    ] {
        assert_eq!(segments_of(&damaged), [0_u32; 0]);
    }
}

#[test]
fn a_segmented_mesh_with_a_broken_triangle_is_undivided() {
    // A file whose only root is a segmented shape of these squares, with a table of two segments of two triangles
    // each, covering the four triangles as they are written.
    let segmented = |part: ModelPart| {
        let mut file = model(&[part]).to_file().unwrap();
        let mut bytes = file.blocks[3].body.write(file.header.profile()).unwrap();
        bytes.extend_from_slice(&[2, 0, 0, 0]);
        for (begins, triangles) in [(0_u32, 2_u32), (6, 2)] {
            bytes.push(0);
            bytes.extend_from_slice(&begins.to_le_bytes());
            bytes.extend_from_slice(&triangles.to_le_bytes());
        }
        let link = add(&mut file, SEGMENTED_SHAPE, Body::Opaque(bytes));
        file.roots = vec![link];
        file
    };
    // Without a broken corner the table fits the triangles and the part is divided.
    let read = Model::of(&segmented(squares())).unwrap();
    assert_eq!(read.parts[0].segments, [2, 2]);

    // Mend takes out the last triangle, whose corner is no number. The numbers of the table count the triangles as
    // they were written, so they no longer fit the three that are left, and the part is undivided.
    let mut broken = squares();
    broken.positions[5][2] = f32::NAN;
    let file = segmented(broken);
    let read = Model::of(&file).unwrap();
    assert_eq!(read.parts[0].triangles, [[0, 2, 1], [1, 2, 3], [2, 4, 3]]);
    assert_eq!(read.parts[0].segments, [0_u32; 0]);
    assert_eq!(
        left_out(&file),
        [("NiTriShapeData".to_owned(), Why::Broken(1))]
    );
}

#[test]
fn what_is_not_known_is_named_and_the_rest_is_there() {
    let mut file = file();
    let mut opaque = |kind: &[u8]| add(&mut file, kind, Body::Opaque(vec![1, 2, 3]));
    let (particles, collision, controller, property, skin) = (
        opaque(b"NiParticleSystem"),
        opaque(b"bhkCollisionObject"),
        opaque(b"NiTransformController"),
        opaque(b"MadeUpProperty"),
        opaque(b"NiSkinInstance"),
    );
    let mut skinned = shape(&mut file).clone();
    skinned.skin_instance = skin;
    let skinned = add(&mut file, names::TRI_SHAPE, Body::TriShape(skinned));
    let mut empty = shape(&mut file).clone();
    empty.data = -1;
    let empty = add(&mut file, names::TRI_SHAPE, Body::TriShape(empty));
    let mut hidden = node([0.0; 3], &[particles]);
    hidden.av.flags |= 1;
    let hidden = add(&mut file, names::NODE, Body::Node(hidden));
    let mut root = node([0.0; 3], &[particles, 3, -1, skinned, empty, hidden]);
    root.av.collision_object = collision;
    root.av.properties = vec![property];
    let root = add(&mut file, names::NODE, Body::Node(root));
    file.roots = vec![root];
    let shape = shape(&mut file);
    shape.av.net.controller = controller;
    shape.av.properties.push(property);

    let rest = read_back(model(&[triangle()]));
    assert_eq!(Model::of(&file).unwrap().parts, rest.parts);
    let named = [
        ("bhkCollisionObject", Why::Physics),
        ("MadeUpProperty", Why::Property),
        ("NiParticleSystem", Why::Unknown),
        ("NiTransformController", Why::Movement),
        ("NiTriShape", Why::Skin),
        ("NiTriShape", Why::Empty),
        ("NiNode", Why::Hidden),
    ];
    assert_eq!(
        left_out(&file),
        named.map(|(kind, why)| (kind.to_owned(), why))
    );
}

#[test]
fn a_symbol_for_the_editor_is_hidden_when_the_file_says_that_it_has_some() {
    let marked = |name: &str, flags: u32| {
        let mut file = file();
        let mut number = |text: &str| {
            file.header.strings.push(text.as_bytes().to_vec());
            i32::try_from(file.header.strings.len() - 1).unwrap()
        };
        let (name, own) = (number(name), number("BSX"));
        let mut symbol = shape(&mut file).clone();
        symbol.av.net.name = name;
        let symbol = add(&mut file, names::TRI_SHAPE, Body::TriShape(symbol));
        let bytes = [own.to_le_bytes(), flags.to_le_bytes()].concat();
        add(&mut file, b"BSXFlags", Body::Opaque(bytes));
        let root = add(
            &mut file,
            names::NODE,
            Body::Node(node([0.0; 3], &[3, symbol])),
        );
        file.roots = vec![root];
        let figure = crate::figure::Figure::of(&file).unwrap();
        let hidden = figure.parts.iter().filter(|part| part.hidden).count();
        let model = Model::of(&file).unwrap();
        assert_eq!(model.parts.len() + hidden, 2, "{name}");
        (model.parts.len(), left_out(&file))
    };
    let hidden = vec![("NiTriShape".to_owned(), Why::Hidden)];
    for name in ["EditorMarker", "editormarker:0"] {
        assert_eq!(marked(name, 0x21), (1, hidden.clone()), "{name}");
        assert_eq!(marked(name, 0x01), (2, Vec::new()), "{name}");
    }
    for name in ["Editor", "TheEditorMarker", ""] {
        assert_eq!(marked(name, 0x21), (2, Vec::new()), "{name}");
    }
}

#[test]
fn colours_count_without_a_flag_of_the_shader() {
    let mut file = file();
    let Body::TriShapeData(data) = &mut file.blocks[2].body else {
        panic!("the geometry")
    };
    data.geometry.vertex_colors = Some(vec![[0.5; 4]; 3]);
    let part = Model::of(&file).unwrap().parts.remove(0);
    assert_eq!(part.colours, Some(vec![[0.5; 4]; 3]));
    let shader = part.surface.unwrap().shader.unwrap();
    assert!(!shader.flags.has(ShaderFlag::VERTEX_COLOURS));
}

#[test]
fn a_tree_that_goes_in_a_circle_is_refused() {
    let mut file = file();
    let itself = i32::try_from(file.blocks.len()).unwrap();
    file.roots = vec![add(
        &mut file,
        names::NODE,
        Body::Node(node([0.0; 3], &[itself])),
    )];
    assert_eq!(said(&file), "block 4 is in the tree twice");
}

#[test]
fn a_block_that_does_not_say_what_it_should_is_named() {
    type Damage = fn(&mut NifFile);
    let damages: [(Damage, &str); 9] = [
        (
            |file| file.roots = vec![9],
            "block 0 names a block that is not there",
        ),
        (
            |file| file.roots = vec![-2],
            "block 0 names a block that is not there",
        ),
        (
            |file| shape(file).data = 1,
            "block 3 names no geometry as its data",
        ),
        (
            |file| shape(file).av.scale = f32::INFINITY,
            "block 3 has a place that is no number",
        ),
        (
            |file| shape(file).av.properties = vec![1; 65],
            "block 3 has more properties than are read",
        ),
        (
            |file| file.blocks[0].body = Body::Opaque(vec![0; 20]),
            "block 0 does not have the fields of its type",
        ),
        (
            |file| file.blocks[1].body = Body::Opaque(vec![0; 20]),
            "block 1 does not have the fields of its type",
        ),
        (
            |file| {
                let Body::Opaque(shader) = &mut file.blocks[1].body else {
                    panic!("the shader")
                };
                shader[34..38].copy_from_slice(&2_i32.to_le_bytes());
            },
            "block 2 is no set of textures",
        ),
        (
            |file| {
                let Body::TriShapeData(data) = &mut file.blocks[2].body else {
                    panic!("the geometry")
                };
                data.triangles.as_mut().unwrap()[0][1] = 3;
            },
            "block 2 has a triangle with a vertex that is not there",
        ),
    ];
    for (damage, expected) in damages {
        let mut file = file();
        damage(&mut file);
        assert_eq!(said(&file), expected);
    }
}

/// Two squares side by side with two corners in common, and all that a corner can have.
fn squares() -> ModelPart {
    let places = [0.0_f32, 8.0, 16.0].map(|x| [[x, 0.0, 0.0], [x, 8.0, 0.0]]);
    let positions = places.concat();
    let of_each = |z: f32| positions.iter().map(|[x, y, _]| [*x, *y, z]).collect();
    ModelPart {
        normals: Some(vec![[0.0, 0.0, 1.0]; 6]),
        uv: Some(positions.iter().map(|[x, y, _]| [*x, *y]).collect()),
        colours: Some(vec![[0.5; 4]; 6]),
        tangents: Some(Tangents {
            across: of_each(1.0),
            down: of_each(2.0),
        }),
        triangles: vec![[0, 2, 1], [1, 2, 3], [2, 4, 3], [3, 4, 5]],
        positions,
        ..ModelPart::default()
    }
}

/// What is read of the squares, in which this damage was done, and what is told of it.
fn damaged(damage: impl Fn(&mut ModelPart)) -> (Option<ModelPart>, Vec<(String, Why)>) {
    let mut part = squares();
    damage(&mut part);
    let file = model(&[part]).to_file().unwrap();
    let mut read = Model::of(&file).unwrap();
    (read.parts.pop(), left_out(&file))
}

#[test]
fn a_triangle_with_a_broken_corner_is_left_out_and_the_others_stay() {
    let of_data = |why| vec![("NiTriShapeData".to_owned(), why)];
    let damages: [fn(&mut ModelPart, f32); 3] = [
        |part, none| part.positions[5][2] = none,
        |part, none| part.normals.as_mut().unwrap()[5][0] = none,
        |part, none| part.uv.as_mut().unwrap()[5][1] = none,
    ];
    for (damage, none) in damages.iter().zip([f32::NAN, f32::INFINITY, f32::NAN]) {
        let (part, told) = damaged(|part| damage(part, none));
        let mut expected = squares();
        assert_eq!(expected.triangles.pop(), Some([3, 4, 5]));
        // The corner is now where a sound one is, with all that this one has, so the numbers of the others hold.
        expected.positions[5] = [0.0; 3];
        expected.uv.as_mut().unwrap()[5] = [0.0; 2];
        let tangents = expected.tangents.as_mut().unwrap();
        (tangents.across[5], tangents.down[5]) = ([0.0, 0.0, 1.0], [0.0, 0.0, 2.0]);
        let part = part.unwrap();
        expected.surface.clone_from(&part.surface);
        assert_eq!((part, told), (expected, of_data(Why::Broken(1))));
    }

    // Two triangles have the corner in common, and the limits are those of what is left.
    let (part, told) = damaged(|part| part.positions[4] = [f32::NAN, 1.0e9, 0.0]);
    let part = part.unwrap();
    assert_eq!(part.triangles, [[0, 2, 1], [1, 2, 3]]);
    assert_eq!(told, of_data(Why::Broken(2)));
    let far = part.positions.iter().flatten().copied().fold(0.0, f32::max);
    assert_eq!((far, part.positions.len()), (16.0, 6));
}

#[test]
fn a_part_with_a_broken_corner_in_every_triangle_is_left_out() {
    let (part, told) = damaged(|part| {
        part.positions[2][0] = f32::NAN;
        part.positions[3][1] = f32::NAN;
    });
    assert_eq!(part, None);
    let kinds = [
        ("NiTriShapeData", Why::Broken(4)),
        ("NiTriShape", Why::Empty),
    ];
    assert_eq!(told, kinds.map(|(kind, why)| (kind.to_owned(), why)));
}

#[test]
fn a_broken_corner_of_no_triangle_is_not_told_and_does_not_count_for_the_limits() {
    let (part, told) = damaged(|part| {
        part.triangles.pop();
        part.positions[5] = [f32::INFINITY; 3];
    });
    let part = part.unwrap();
    assert_eq!((part.triangles.len(), told), (3, Vec::new()));
    assert_eq!(part.positions[5], [0.0; 3]);
}

#[test]
fn a_colour_that_is_no_number_is_as_if_there_were_none_and_costs_no_triangle() {
    let of_data = vec![("NiTriShapeData".to_owned(), Why::Damaged)];
    let (part, told) = damaged(|part| {
        let colours = part.colours.as_mut().unwrap();
        colours[1] = [0.5, f32::NAN, 0.5, f32::INFINITY];
        colours[5] = [f32::NAN; 4];
    });
    let part = part.unwrap();
    assert_eq!((part.triangles.len(), told), (4, of_data.clone()));
    let mut colours = vec![[0.5; 4]; 6];
    (colours[1], colours[5]) = ([0.5, 1.0, 0.5, 1.0], [1.0; 4]);
    assert_eq!(part.colours, Some(colours));

    // The directions of a texture alone cost no triangle either: the part has none of them then.
    let (part, told) = damaged(|part| part.tangents.as_mut().unwrap().down[0][0] = f32::NAN);
    let part = part.unwrap();
    assert_eq!((part.triangles.len(), told), (4, of_data));
    assert_eq!(part.tangents, None);
}

#[test]
fn a_path_that_is_too_long_is_refused_and_a_zero_ends_one() {
    let with = |path: String| {
        let part = ModelPart {
            textures: vec![path],
            ..triangle()
        };
        Model::of(&model(&[part]).to_file().unwrap())
    };
    assert_eq!(
        with("a".repeat(513)).unwrap_err().to_string(),
        "block 1 has no texture paths where they should be"
    );
    let read = with("made.dds\0".to_owned()).unwrap();
    assert_eq!(read.parts[0].textures, ["made.dds"]);
}

#[test]
fn a_small_file_cannot_ask_for_any_amount_of_memory() {
    // Every shape names the same geometry of 60,000 vertices.
    let large = ModelPart {
        positions: vec![[1.0; 3]; 60_000],
        ..triangle()
    };
    let mut file = model(&[large]).to_file().unwrap();
    let copy = Body::TriShape(shape(&mut file).clone());
    let shapes: Vec<_> = (0..40)
        .map(|_| add(&mut file, names::TRI_SHAPE, copy.clone()))
        .collect();
    file.roots = vec![add(
        &mut file,
        names::NODE,
        Body::Node(node([0.0; 3], &shapes)),
    )];
    assert_eq!(
        said(&file),
        "block 38 gives the model more geometry than is read"
    );
}

#[test]
fn a_file_of_a_later_game_is_told() {
    let mut file = file();
    file.header.bethesda.as_mut().unwrap().0 = 83;
    assert_eq!(Model::of(&file), Err(ModelError::LaterGame(83)));
    assert!(said(&file).contains("a later game"));
}

#[test]
fn a_model_that_does_not_fit_a_file_is_refused() {
    let unlit = ModelPart {
        unlit: true,
        ..triangle()
    };
    let large = ModelPart {
        positions: vec![[0.0; 3]; 70_000],
        ..triangle()
    };
    let short = ModelPart {
        normals: Some(vec![[0.0; 3]; 2]),
        ..triangle()
    };
    for part in [unlit, large] {
        assert!(matches!(
            model(&[part]).to_file(),
            Err(NifError::Inconsistent(_))
        ));
    }
    assert!(model(&[short]).to_file().unwrap().write().is_err());
}

/// The empty name of a block is one too: a file made in code can have a number without a type.
#[test]
fn a_type_without_a_name_is_left_out() {
    let mut file = file();
    file.blocks[0].type_index = 99;
    assert_eq!(left_out(&file), [(String::new(), Why::Unknown)]);
}

#[test]
fn a_damaged_file_never_stops_the_program_and_gives_only_what_can_be_drawn() {
    let whole = model(&[everything()]).to_file().unwrap().write().unwrap();
    for at in 0..whole.len() {
        for bit in 0..8 {
            let mut damaged = whole.clone();
            damaged[at] ^= 1 << bit;
            let Ok(model) = Model::read(&damaged) else {
                continue;
            };
            for part in model.parts {
                let corners = part.triangles.as_flattened().iter();
                let last = corners.copied().max().map_or(0, usize::from);
                assert!(last < part.positions.len(), "bit {bit} of byte {at}");
            }
        }
        assert!(Model::read(&whole[..at]).is_err());
    }
}

/// A shape that is made in code has no property of its own yet: every link is -1, which the reader takes for none.
#[test]
fn a_shape_has_no_property_of_its_own() {
    let shape = write::shape_of(write::av(0, false, &Transform::default()), 1, -1);
    assert_eq!(shape.active_material, -1);
    assert_eq!(shape.shader_property, -1);
    assert_eq!(shape.alpha_property, -1);
}
