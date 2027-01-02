// SPDX-License-Identifier: GPL-3.0-only
//! Surfaces that are made here, with made-up paths and numbers.

mod shown;

use super::*;
use crate::block::Body;
use crate::figure::Figure;
use crate::file::NifFile;
use crate::model::tests::{add, file, left_out, model, node, read_back, triangle};
use crate::model::write::NEWEST;
use crate::model::{LeftOut, Model, ModelPart, Tangents, Why};
use crate::motion::{Channel, Curve, Key, Movement, Repeat, Value};

const PATH: &str = "textures\\made\\up.dds";

fn lighting() -> Lighting {
    Lighting {
        edges: Edges(1),
        refraction_strength: 0.25,
        refraction_period: 12,
        parallax_passes: 8.0,
        parallax_scale: 2.0,
    }
}

fn numbers(from: f32, to: f32) -> Movement {
    let key = |time, value| Key {
        time,
        value: [value],
    };
    Movement::Number(Channel {
        rest: Some([from]),
        curve: Some(Curve::Linear(vec![key(0.0, from), key(4.0, to)])),
    })
}

fn colours() -> Movement {
    let key = |time, value| Key { time, value };
    let keys = vec![key(0.0, [0.0; 3]), key(2.0, [1.0, 0.5, 0.25])];
    Movement::Point(Channel {
        rest: None,
        curve: Some(Curve::Step(keys)),
    })
}

/// Every change, in the order in which they are read.
fn motions() -> Vec<SurfaceMotion> {
    let timing = Timing {
        flags: 1 << 3 | 1 << 1,
        frequency: 2.0,
        phase: 0.5,
        start: Some(0.0),
        stop: Some(4.0),
    };
    let texture = |change| Changes::Texture {
        of_shader: true,
        slot: 2,
        change,
    };
    let of_shader = TextureChange::ALL.map(texture).into_iter();
    let of_shader = of_shader.chain([Changes::RefractionStrength, Changes::RefractionPeriod]);
    let of_material = MaterialColour::ALL.map(Changes::Colour).into_iter();
    let of_material = of_material.chain([Changes::Alpha, Changes::GlowScale]);
    let all = of_shader.chain(of_material);
    let all = all.chain([Changes::AlphaThreshold]).map(|changes| {
        let colour = matches!(changes, Changes::Colour(_));
        SurfaceMotion {
            changes,
            timing,
            movement: Some(if colour { colours() } else { numbers(0.0, 1.0) }),
            pictures: Vec::new(),
        }
    });
    let bare = SurfaceMotion {
        changes: Changes::AlphaThreshold,
        timing: Timing::default(),
        movement: None,
        pictures: Vec::new(),
    };
    all.chain([bare]).collect()
}

fn surface(kind: ShaderKind) -> Surface {
    Surface {
        shader: Some(Shader {
            shade: 0,
            number: 29,
            flags: ShaderFlags {
                first: 0x8000_0481,
                second: 0x0000_0121,
            },
            environment_scale: 0.75,
            kind,
        }),
        material: Some(Material {
            ambient_and_diffuse: None,
            specular: [0.5, 0.25, 0.125],
            glow: [0.0, 1.0, 0.5],
            glossiness: 25.0,
            alpha: 0.5,
            glow_scale: 3.0,
        }),
        alpha: Some(AlphaRule {
            flags: 0x32ed,
            threshold: 77,
        }),
        stencil: Some(Stencil {
            flags: 0x4c01,
            reference: 5,
            mask: 0xff,
        }),
        vertex_colours: Some(VertexColours { flags: 0x18 }),
        depth: Some(Depth { flags: 0x0d }),
        specular: Some(1),
        wireframe: Some(0),
        dither: Some(1),
        shade: Some(0),
        motions: motions(),
    }
}

/// A triangle with this surface, and all that a file can say of its vertices.
fn part(surface: Surface) -> ModelPart {
    let textures = match surface.shader.as_ref().unwrap().kind.textures() {
        Textures::Set => (0..6)
            .map(|slot| format!("textures\\made\\{slot}.dds"))
            .collect(),
        Textures::One => vec![PATH.to_owned()],
        Textures::None => Vec::new(),
    };
    let short = surface.short();
    ModelPart {
        normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
        uv: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
        colours: Some(vec![[1.0, 0.5, 0.25, 0.5]; 3]),
        tangents: Some(Tangents {
            across: vec![[1.0, 0.0, 0.0]; 3],
            down: vec![[0.0, -1.0, 0.0]; 3],
        }),
        textures,
        unlit: short.unlit,
        double_sided: short.double_sided,
        alpha: short.alpha,
        surface: Some(surface),
        ..triangle()
    }
}

fn kinds() -> [ShaderKind; 12] {
    let fade = Fade {
        start: 0.9,
        stop: 0.1,
        start_alpha: 0.8,
        stop_alpha: 0.2,
    };
    [
        ShaderKind::Lighting(lighting()),
        ShaderKind::Lighting30(lighting()),
        ShaderKind::NoLighting(Edges(2), fade),
        ShaderKind::Sky(Edges(0), 3),
        ShaderKind::Tile(Edges(1)),
        ShaderKind::TallGrass,
        ShaderKind::Water,
        ShaderKind::Hair,
        ShaderKind::DistantLod,
        ShaderKind::DistantTree,
        ShaderKind::VolumetricFog,
        ShaderKind::Plain,
    ]
}

/// The bytes of the first block of a type.
fn bytes<'a>(file: &'a mut NifFile, kind: &str) -> &'a mut Vec<u8> {
    let types = &file.header.block_types;
    let index = types.iter().position(|one| one == kind.as_bytes()).unwrap();
    let mut blocks = file.blocks.iter_mut();
    let block = blocks.find(|block| usize::from(block.type_index) == index);
    match &mut block.unwrap().body {
        Body::Opaque(bytes) => bytes,
        _ => panic!("a block that the container knows"),
    }
}

/// Gives a file an older stream. Its root becomes the shape itself, because a node has other fields there.
fn make_old(file: &mut NifFile, stream: u32) {
    file.header.bethesda.as_mut().unwrap().0 = stream;
    file.roots = vec![i32::try_from(file.blocks.len() - 1).unwrap()];
}

fn whole() -> NifFile {
    let part = part(surface(ShaderKind::Lighting(lighting())));
    model(&[part]).to_file().unwrap()
}

fn read(file: &NifFile) -> Surface {
    let mut model = Model::of(file).unwrap();
    model.parts.remove(0).surface.unwrap()
}

#[test]
fn every_kind_of_block_comes_back_from_its_file_with_every_field() {
    let made = model(&kinds().map(|kind| part(surface(kind))));
    let bytes = made.to_file().unwrap().write().unwrap();
    let read = Model::read(&bytes).unwrap();
    for (read, made) in read.parts.iter().zip(&made.parts) {
        assert_eq!(read, made);
    }
    assert_eq!(read.left_out, []);
    let unlit: Vec<_> = read.parts.iter().map(|part| part.unlit).collect();
    let expected =
        kinds().map(|kind| matches!(kind, ShaderKind::NoLighting(..) | ShaderKind::Sky(..)));
    assert_eq!(unlit, expected);
}

#[test]
fn a_surface_names_its_blocks_for_one_who_counts_them() {
    let all = [
        "SkyShaderProperty",
        "NiMaterialProperty",
        "NiAlphaProperty",
        "NiStencilProperty",
        "NiVertexColorProperty",
        "NiZBufferProperty",
        "NiSpecularProperty",
        "NiWireframeProperty",
        "NiDitherProperty",
        "NiShadeProperty",
    ];
    assert_eq!(surface(ShaderKind::Sky(Edges(0), 3)).blocks(), all);
    assert_eq!(Surface::default().blocks(), [] as [&str; 0]);
}

#[test]
fn an_older_file_lacks_fields_and_that_is_no_damage() {
    let end = |stream: u32| match stream {
        0..=14 => 38,
        15..=24 => 46,
        _ => 54,
    };
    for stream in [14, 21, 24, 25, 34] {
        let mut file = whole();
        make_old(&mut file, stream);
        bytes(&mut file, "BSShaderPPLightingProperty").truncate(end(stream));
        let ShaderKind::Lighting(read) = read(&file).shader.unwrap().kind else {
            panic!("the type")
        };
        let mut expected = lighting();
        if stream <= 24 {
            expected.parallax_passes = 4.0;
            expected.parallax_scale = 1.0;
        }
        if stream <= 14 {
            expected.refraction_strength = 0.0;
            expected.refraction_period = 0;
        }
        assert_eq!(read, expected, "stream {stream}");
        assert_eq!(left_out(&file), [], "stream {stream}");
    }
    // The container reads the two old colours of a material, and gives them here.
    let mut file = whole();
    make_old(&mut file, 25);
    let old = read(&file).material.unwrap();
    assert_eq!(old.ambient_and_diffuse, Some([[1.0; 3]; 2]));
    let made = part(Surface {
        material: Some(old),
        ..surface(ShaderKind::Hair)
    });
    assert!(model(&[made]).to_file().is_err());
}

#[test]
fn a_damaged_property_is_named_and_costs_nothing_but_what_does_not_read() {
    let damaged = |kind: &str| [(kind.to_owned(), Why::Damaged)];
    let shader = "BSShaderPPLightingProperty";
    // Too short, too long, and with a number that is none.
    for (from, change) in [
        (50, None),
        (54, Some(0)),
        (50, Some(f32::NAN.to_bits())),
        (50, Some(f32::MAX.to_bits())),
    ] {
        let mut file = whole();
        let block = bytes(&mut file, shader);
        block.truncate(from);
        block.extend(change.map(u32::to_le_bytes).into_iter().flatten());
        let read = read(&file).shader.unwrap();
        let scale = if from == 54 { 2.0 } else { 1.0 };
        let expected = Lighting {
            parallax_scale: scale,
            ..lighting()
        };
        assert_eq!(read.kind, ShaderKind::Lighting(expected));
        assert_eq!(left_out(&file), damaged(shader));
    }
    // A property without a single field is what is usual.
    let mut file = whole();
    bytes(&mut file, "NiStencilProperty").clear();
    assert_eq!(read(&file).stencil, Some(Stencil::default()));
    assert_eq!(left_out(&file), damaged("NiStencilProperty"));
    // Colours of the vertices for a purpose without a meaning, and a factor of the mixture that is none.
    let mut odd = part(surface(ShaderKind::Water));
    let made = odd.surface.as_mut().unwrap();
    made.vertex_colours = Some(VertexColours { flags: 0x38 });
    made.alpha.as_mut().unwrap().flags |= 0x1e;
    let file = model(&[odd]).to_file().unwrap();
    let both = ["NiVertexColorProperty", "NiAlphaProperty"];
    assert_eq!(
        left_out(&file),
        both.map(|kind| (kind.to_owned(), Why::Damaged))
    );
    // A sky whose path is too long has none.
    let mut sky = model(&[part(surface(ShaderKind::Sky(Edges(0), 3)))]);
    sky.parts[0].textures = vec!["a".repeat(513)];
    let file = sky.to_file().unwrap();
    assert_eq!(Model::of(&file).unwrap().parts[0].textures, [""]);
    assert_eq!(left_out(&file), damaged("SkyShaderProperty"));
    // A material with a number that is none.
    let mut file = whole();
    for block in &mut file.blocks {
        if let Body::MaterialProperty(material) = &mut block.body {
            (material.glossiness, material.emissive[1]) = (f32::INFINITY, f32::NAN);
        }
    }
    let read = read(&file).material.unwrap();
    assert_eq!((read.glossiness, read.glow), (10.0, [0.0, 0.0, 0.5]));
    assert_eq!(left_out(&file), damaged("NiMaterialProperty"));
}

#[test]
fn of_two_properties_of_one_kind_the_last_counts_and_the_other_is_named() {
    let mut file = whole();
    let water = part(Surface {
        motions: Vec::new(),
        ..surface(ShaderKind::Water)
    });
    let mut water = model(&[water]).to_file().unwrap();
    let last = std::mem::take(bytes(&mut water, "WaterShaderProperty"));
    let last = add(&mut file, b"WaterShaderProperty", Body::Opaque(last));
    for block in &mut file.blocks {
        if let Body::TriShape(shape) = &mut block.body {
            shape.av.properties.push(last);
        }
    }
    let part = Model::of(&file).unwrap().parts.remove(0);
    assert_eq!(part.textures, [] as [&str; 0]);
    let shader = part.surface.unwrap().shader.unwrap();
    assert_eq!(shader.kind, ShaderKind::Water);
    let first = ("BSShaderPPLightingProperty".to_owned(), Why::Property);
    assert_eq!(left_out(&file), [first]);
}

#[test]
fn a_texture_behind_the_sixth_is_named() {
    let mut file = whole();
    let set = bytes(&mut file, "BSShaderTextureSet");
    set[0] = 7;
    set.extend([0; 4]);
    assert_eq!(left_out(&file), []);
    let set = bytes(&mut file, "BSShaderTextureSet");
    set.truncate(set.len() - 4);
    set.extend([1, 0, 0, 0, b'a']);
    assert_eq!(
        left_out(&file),
        [("BSShaderTextureSet".to_owned(), Why::Damaged)]
    );
}

#[test]
fn a_controller_that_does_not_read_is_named_and_the_others_are_there() {
    let named = |file: &NifFile, kind: &str, why| {
        assert_eq!(left_out(file), [(kind.to_owned(), why)]);
        read(file).motions.len()
    };
    let all = motions().len();
    let texture = "NiTextureTransformController";
    // The way in which a texture changes has no number 5.
    let mut file = whole();
    let last = bytes(&mut file, texture).len() - 4;
    bytes(&mut file, texture)[last] = 5;
    assert_eq!(named(&file, texture, Why::Damaged), all - 1);
    // One that is cut in the middle of what all controllers have ends the way. The chain is written from its end, so
    // the first block of a type is the last one of a chain.
    let mut file = whole();
    bytes(&mut file, "BSRefractionFirePeriodController").truncate(9);
    let kind = "BSRefractionFirePeriodController";
    assert_eq!(named(&file, kind, Why::Damaged), all - 1);
    // One whose end is no number.
    let mut file = whole();
    bytes(&mut file, kind)[18..22].copy_from_slice(&f32::NAN.to_le_bytes());
    assert_eq!(named(&file, kind, Why::Damaged), all);
    // A controller at a property that it does not change, and one of a kind that is not known.
    let mut file = whole();
    file.header.block_types.iter_mut().for_each(|kind| {
        if kind == b"NiAlphaController" {
            *kind = b"MadeUpController".to_vec();
        }
    });
    assert_eq!(named(&file, "MadeUpController", Why::Movement), all - 1);
    let figure = Figure::of(&file).unwrap();
    assert_eq!(figure.left_out, Model::of(&file).unwrap().left_out);
    // A curve that a sequence gives, and one that does not read.
    for (kind, why) in [
        ("NiBlendFloatInterpolator", Why::Movement),
        ("MadeUpInterpolator", Why::Unknown),
    ] {
        let one = SurfaceMotion {
            movement: Some(numbers(0.0, 1.0)),
            pictures: Vec::new(),
            ..motions().remove(0)
        };
        let mut made = part(surface(ShaderKind::Water));
        made.surface.as_mut().unwrap().motions = vec![one];
        let mut file = model(&[made]).to_file().unwrap();
        let types = &mut file.header.block_types;
        let at = types.iter().position(|one| one == b"NiFloatInterpolator");
        types[at.unwrap()] = kind.as_bytes().to_vec();
        assert_eq!(named(&file, kind, why), 1);
        assert_eq!(read(&file).motions[0].movement, None);
    }
    let mut file = whole();
    bytes(&mut file, "NiPosData")[4] = 9;
    assert_eq!(named(&file, "NiPosData", Why::Damaged), all);
}

#[test]
fn a_chain_of_controllers_that_leads_nowhere_ends() {
    let with = |change: fn(&mut Vec<u8>)| {
        let mut file = whole();
        change(bytes(&mut file, "BSRefractionFirePeriodController"));
        file
    };
    // In a circle: the last of the chain names itself.
    let mut file = whole();
    let kind = b"BSRefractionFirePeriodController";
    let types = &file.header.block_types;
    let index = types.iter().position(|one| one == kind).unwrap();
    let mut blocks = file.blocks.iter();
    let own = blocks.position(|block| usize::from(block.type_index) == index);
    let own = i32::try_from(own.unwrap()).unwrap();
    bytes(&mut file, "BSRefractionFirePeriodController")[..4].copy_from_slice(&own.to_le_bytes());
    let last = ("BSRefractionFirePeriodController".to_owned(), Why::Damaged);
    assert_eq!(left_out(&file), std::slice::from_ref(&last));
    assert_eq!(read(&file).motions, motions());
    // To a block that is not there, and to one that is no controller.
    for file in [
        with(|bytes| bytes[..4].copy_from_slice(&900_i32.to_le_bytes())),
        with(|bytes| bytes[..4].copy_from_slice(&0_i32.to_le_bytes())),
    ] {
        assert_eq!(left_out(&file), std::slice::from_ref(&last));
        assert_eq!(read(&file).motions.len(), motions().len());
    }
}

#[test]
fn a_curve_that_many_shapes_name_is_not_read_without_an_end() {
    let keys = (0_u16..60_000).map(|time| Key {
        time: f32::from(time),
        value: [1.0],
    });
    let mut large = part(surface(ShaderKind::Water));
    large.surface.as_mut().unwrap().motions = vec![SurfaceMotion {
        changes: Changes::Alpha,
        timing: Timing::default(),
        movement: Some(Movement::Number(Channel {
            rest: None,
            curve: Some(Curve::Linear(keys.collect())),
        })),
        pictures: Vec::new(),
    }];
    let mut file = model(&[large]).to_file().unwrap();
    let shape = i32::try_from(file.blocks.len() - 1).unwrap();
    let copy = file.blocks[file.blocks.len() - 1].body.clone();
    let mut shapes = vec![shape];
    shapes.extend((0..200).map(|_| add(&mut file, b"NiTriShape", copy.clone())));
    let root = add(&mut file, b"NiNode", Body::Node(node([0.0; 3], &shapes)));
    file.roots = vec![root];
    let model = Model::of(&file).unwrap();
    let curves = model.parts.iter().filter(|part| {
        let motions = &part.surface.as_ref().unwrap().motions;
        motions.iter().any(|motion| motion.movement.is_some())
    });
    let curves = curves.count();
    assert_eq!(model.parts.len(), 201);
    assert!((100..200).contains(&curves), "{curves}");
    let named = model.left_out.iter().map(|one| (&*one.kind, one.why));
    assert_eq!(named.collect::<Vec<_>>(), [("NiFloatData", Why::Damaged)]);
}

#[test]
fn the_numbers_of_a_file_say_what_they_mean() {
    // Mixed as light is added: the alpha of the shape, and all of what is behind.
    let glow = AlphaRule {
        flags: 0x200d,
        threshold: 0,
    };
    let added = [Some(Factor::Alpha), Some(Factor::One)];
    assert_eq!(glow.mixture(), Some(added));
    assert_eq!((glow.test(), glow.unsorted()), (None, true));
    let odd = AlphaRule {
        flags: 0x1e | 1 | 9 << 5 | 1 << 9 | 6 << 10,
        threshold: 0,
    };
    let unknown = [None, Some(Factor::NotBehindAlpha)];
    assert_eq!(odd.mixture(), Some(unknown));
    assert_eq!(
        (odd.test(), odd.unsorted()),
        (Some(Compare::GreaterOrEqual), false)
    );
    assert_eq!(AlphaRule::default().mixture(), None);

    let stencil = |flags| Stencil {
        flags,
        ..Stencil::default()
    };
    let sides = [0, 1, 2, 3].map(|side| stencil(side << 10).sides());
    assert_eq!(
        sides,
        [Sides::Usual, Sides::Front, Sides::Back, Sides::Both]
    );
    let tests = [0, 1, 7].map(|test| stencil(test << 12).test());
    assert_eq!(tests, [Compare::Never, Compare::Less, Compare::Always]);
    assert!(stencil(1).is_on() && !stencil(2).is_on());

    let edges = [0, 1, 2, 3].map(|edges| (Edges(edges).across(), Edges(edges).down()));
    let expected = [(false, false), (false, true), (true, false), (true, true)];
    assert_eq!(edges, expected);

    let depth = Depth { flags: 0x0d };
    assert!(depth.is_hidden() && !depth.hides());
    assert_eq!(depth.test(), Compare::LessOrEqual);
    let roles = [0, 1, 2, 3].map(|role| VertexColours { flags: role << 4 }.role());
    let expected = [VertexRole::Nothing, VertexRole::Glow, VertexRole::Light].map(Some);
    assert_eq!(roles, [expected[0], expected[1], expected[2], None]);
    assert!(VertexColours { flags: 0x20 }.glow_only());
    assert!(!VertexColours { flags: 0x28 }.glow_only());
}

#[test]
fn the_flags_of_a_shader_have_a_number_and_most_a_name() {
    let flags = ShaderFlags::default()
        .with(ShaderFlag::DEPTH_TEST)
        .with(ShaderFlag::DEPTH_WRITE)
        .with(ShaderFlag::VERTEX_COLOURS);
    assert_eq!((flags.first, flags.second), (1 << 31, 1 | 1 << 5));
    let on: Vec<_> = flags.iter().map(ShaderFlag::number).collect();
    assert_eq!(on, [31, 32, 37]);
    assert!(flags.any(&[ShaderFlag::DECAL, ShaderFlag::DEPTH_TEST]));
    assert!(!flags.any(&[ShaderFlag::DECAL]));
    assert_eq!(ShaderFlag::DECAL.name(), Some("decal"));
    assert_eq!(ShaderFlag::NO_NORMAL_MAP.name(), Some("no normal map"));
    assert_eq!(ShaderFlag::new(4).unwrap().name(), None);
    assert_eq!(ShaderFlag::new(64), None);
}

#[test]
fn the_time_of_a_controller_repeats_runs_back_or_stays() {
    let timing = |flags: u16| Timing {
        flags: 1 << 3 | flags,
        frequency: 2.0,
        phase: 1.0,
        start: Some(1.0),
        stop: Some(5.0),
    };
    // After 0, 1, 2 and 3 seconds the time is 1, 3, 5 and 7, and the curve goes from 1 to 5.
    let times = |flags| [0.0, 1.0, 2.0, 3.0].map(|seconds| timing(flags).at(seconds));
    assert_eq!(times(0), [1.0, 3.0, 1.0, 3.0]);
    assert_eq!(times(1 << 1), [1.0, 3.0, 5.0, 3.0]);
    assert_eq!(times(2 << 1), [1.0, 3.0, 5.0, 5.0]);
    assert_eq!(times(2 << 1 | 1 << 4), [5.0, 3.0, 1.0, 1.0]);
    let odd = Timing {
        stop: Some(f32::NAN),
        ..timing(2 << 1)
    };
    assert!((odd.at(3.0) - 1.0).abs() < f32::EPSILON);
    assert_eq!(timing(2 << 1).repeat(), Repeat::Stay);
    // Without its ends a curve has the time as it is, and an end before the start leaves nothing to run through.
    let open = Timing {
        stop: None,
        ..timing(0)
    };
    assert!((open.at(3.0) - 7.0).abs() < f32::EPSILON);
    let turned = Timing {
        stop: Some(0.0),
        ..timing(0)
    };
    assert!((turned.at(3.0) - 1.0).abs() < f32::EPSILON);

    let mut motion = motions().remove(0);
    motion.timing = Timing {
        start: Some(0.0),
        stop: Some(4.0),
        ..Timing::default()
    };
    assert_eq!(motion.at(5.0), Some(Value::Number(Some(0.25))));
    // One that is not active, and one that a sequence moves.
    for flags in [0, 1 << 3 | 1 << 5] {
        motion.timing.flags = flags;
        assert_eq!(motion.at(5.0), None);
    }
}

#[test]
fn a_part_says_which_node_above_it_turns_with_the_camera() {
    let place = |x: f32, scale: f32| Transform {
        translation: [x, 0.0, 0.0],
        scale,
        ..Transform::default()
    };
    let part = |kind| {
        let billboard = Billboard {
            kind,
            place: place(10.0, 2.0),
            part: place(3.0, 1.0),
        };
        ModelPart {
            transform: billboard.place.after(&billboard.part),
            billboard: Some(billboard),
            ..triangle()
        }
    };
    let made = model(&[
        part(BillboardKind::Node(5)),
        part(BillboardKind::Value(3)),
        triangle(),
    ]);
    let file = made.to_file().unwrap();
    let read = Model::read(&file.write().unwrap()).unwrap();
    assert_eq!(read, read_back(made));
    assert!((read.parts[0].transform.translation[0] - 16.0).abs() < f32::EPSILON);
    // A reader of figures names the two nodes and has what is below them.
    let figure = Figure::of(&file).unwrap();
    assert_eq!(figure.parts.len(), 3);
    let named = figure.left_out.iter().map(|one| (&*one.kind, one.why));
    let named: Vec<_> = named.collect();
    let both = ["NiBillboardNode", "BSValueNode"].map(|kind| (kind, Why::Movement));
    assert_eq!(named, both);

    // One below another one is what counts, and the other is named.
    let mut nested = model(&[part(BillboardKind::Node(5))]).to_file().unwrap();
    let inner = i32::try_from(nested.blocks.len() - 1).unwrap();
    let outer = Body::Node(node([1.0, 0.0, 0.0], &[inner]));
    let mut outer = outer.write(NEWEST).unwrap();
    outer.extend([0; 2]);
    nested.roots = vec![add(&mut nested, b"NiBillboardNode", Body::Opaque(outer))];
    let below = Model::of(&nested).unwrap().parts.remove(0);
    let billboard = below.billboard.unwrap();
    assert_eq!(billboard.kind, BillboardKind::Node(5));
    assert!((billboard.place.translation[0] - 11.0).abs() < f32::EPSILON);
    let named = Model::of(&nested).unwrap().left_out;
    let named: Vec<_> = named.iter().map(|one| (one.block, one.why)).collect();
    assert_eq!(named, [(nested.blocks.len() - 1, Why::Movement)]);

    // A mode without a meaning is there and named, and the part goes with it.
    let unknown = model(&[part(BillboardKind::Node(10))]).to_file().unwrap();
    let read = Model::of(&unknown).unwrap().parts.remove(0);
    assert_eq!(read.billboard.unwrap().kind, BillboardKind::Node(10));
    assert_eq!(
        left_out(&unknown),
        [("NiBillboardNode".to_owned(), Why::Damaged)]
    );

    let turns = [0, 1, 5, 10].map(|mode| BillboardKind::Node(mode).turns());
    let known = [Turns::AllWays, Turns::AboutUp, Turns::AboutItsZ].map(Some);
    assert_eq!(turns, [known[0], known[1], known[2], None]);
    // A part has to be where the two places put it.
    let mut wrong = part(BillboardKind::Node(0));
    wrong.transform = Transform::default();
    assert!(model(&[wrong]).to_file().is_err());
    let without_its_flag = part(BillboardKind::Value(2));
    assert!(model(&[without_its_flag]).to_file().is_err());
}

#[test]
fn a_node_with_a_number_turns_only_with_its_flag_and_one_without_its_mode_is_named() {
    let billboard = Billboard {
        kind: BillboardKind::Value(1),
        place: Transform::default(),
        part: Transform::default(),
    };
    let made = ModelPart {
        billboard: Some(billboard),
        ..triangle()
    };
    let mut file = model(&[made]).to_file().unwrap();
    *bytes(&mut file, "BSValueNode").last_mut().unwrap() = 2;
    assert_eq!(Model::of(&file).unwrap().parts[0].billboard, None);
    assert_eq!(left_out(&file), []);
    bytes(&mut file, "BSValueNode").pop();
    assert_eq!(Model::of(&file).unwrap().parts.len(), 1);
    assert_eq!(left_out(&file), [("BSValueNode".to_owned(), Why::Damaged)]);
}

/// Claim C20: the file has the second number of a place in the texture first.
#[test]
fn the_first_list_of_directions_is_where_the_second_number_grows() {
    let mut file = whole();
    let mut blocks = file.blocks.iter_mut();
    let lists = blocks.find_map(|block| match &mut block.body {
        Body::TriShapeData(data) => data.geometry.tangents.clone(),
        _ => None,
    });
    let expected = (vec![[0.0, -1.0, 0.0]; 3], vec![[1.0, 0.0, 0.0]; 3]);
    assert_eq!(lists, Some(expected));
    let read = Model::of(&file).unwrap().parts.remove(0).tangents.unwrap();
    assert_eq!(read.across, [[1.0, 0.0, 0.0]; 3]);
    assert_eq!(read.down, [[0.0, -1.0, 0.0]; 3]);
}

#[test]
fn tangents_that_are_no_numbers_are_named_and_the_part_is_there() {
    let mut file = whole();
    for block in &mut file.blocks {
        if let Body::TriShapeData(data) = &mut block.body {
            data.geometry.tangents.as_mut().unwrap().1[2][0] = f32::NAN;
        }
    }
    assert_eq!(Model::of(&file).unwrap().parts[0].tangents, None);
    assert_eq!(
        left_out(&file),
        [("NiTriShapeData".to_owned(), Why::Damaged)]
    );
}

#[test]
fn a_surface_that_does_not_fit_its_part_is_refused() {
    type Change = fn(&mut ModelPart);
    let changes: [Change; 7] = [
        |part| part.unlit = true,
        |part| part.double_sided = false,
        |part| part.alpha.blend = false,
        |part| part.normals = None,
        |part| part.surface.as_mut().unwrap().material = None,
        |part| part.surface.as_mut().unwrap().shader = None,
        |part| {
            let shader = part.surface.as_mut().unwrap().shader.as_mut();
            shader.unwrap().kind = ShaderKind::Water;
        },
    ];
    for (number, change) in changes.into_iter().enumerate() {
        let mut part = part(surface(ShaderKind::Lighting(lighting())));
        change(&mut part);
        assert!(model(&[part]).to_file().is_err(), "change {number}");
    }
}

#[test]
fn a_shape_without_a_property_has_an_empty_surface() {
    let mut file = file();
    let Body::TriShape(shape) = &mut file.blocks[3].body else {
        panic!("the shape")
    };
    shape.av.properties.clear();
    assert_eq!(read(&file), Surface::default());
    let model = Model::of(&file).unwrap();
    assert_eq!(Model::of(&model.to_file().unwrap()).unwrap(), model);
}

#[test]
fn a_damaged_surface_never_stops_the_program_and_can_be_written_again() {
    let whole = whole().write().unwrap();
    let mut read = 0;
    for at in 0..whole.len() {
        for bit in [0, 3, 7] {
            let mut damaged = whole.clone();
            damaged[at] ^= 1 << bit;
            let Ok(mut model) = Model::read(&damaged) else {
                continue;
            };
            read += 1;
            let named = std::mem::take(&mut model.left_out);
            let Ok(file) = model.to_file() else {
                // Only a material of an older file has what no newer one can hold.
                let parts = model.parts.iter();
                let mut surfaces = parts.filter_map(|part| part.surface.as_ref()?.material);
                assert!(surfaces.any(|one| one.ambient_and_diffuse.is_some()));
                continue;
            };
            let again = Model::of(&file).unwrap();
            assert_eq!(again.parts, model.parts, "bit {bit} of byte {at}");
            // A number without a meaning is still there, and named again.
            let known = |one: &LeftOut| named.iter().any(|was| was.kind == one.kind);
            assert!(again.left_out.iter().all(known), "bit {bit} of byte {at}");
        }
    }
    assert!(read > whole.len());
}

/// FNV-1a with 64 bits.
fn digest(bytes: &[u8]) -> u64 {
    let start = 0xcbf2_9ce4_8422_2325;
    bytes.iter().fold(start, |sum: u64, byte| {
        (sum ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3)
    })
}

/// The numbers are those of the readers before there was one for particles. Both changed since then, when the two lists
/// of directions changed places (claim C20).
#[test]
fn a_model_without_particles_is_read_as_before() {
    let made = model(&kinds().map(|kind| part(surface(kind))));
    let file = made.to_file().unwrap();
    let bytes = file.write().unwrap();
    assert_eq!(digest(&bytes), 18_015_592_675_494_054_766);
    let read = Model::of(&file).unwrap();
    assert_eq!(read.left_out, []);
    let again = read.to_file().unwrap().write().unwrap();
    assert_eq!(digest(&again), digest(&bytes));
    let read = Figure::of(&file).unwrap();
    assert_eq!(read.left_out, []);
    let again = read.to_file().unwrap().write().unwrap();
    assert_eq!(digest(&again), 14_580_474_925_372_846_226);
}

/// A part that is seen from behind gets a stencil that draws both sides and is not on; one that is not gets none.
#[test]
fn a_part_seen_from_behind_gets_a_stencil_for_both_sides() {
    let part = ModelPart {
        double_sided: true,
        ..ModelPart::default()
    };
    let stencil = Surface::plain(&part)
        .stencil
        .expect("a stencil for both sides");
    assert_eq!(stencil.flags, 3 << 10);
    assert_eq!(stencil.sides(), Sides::Both);
    assert!(!stencil.is_on());
    assert_eq!(Surface::plain(&ModelPart::default()).stencil, None);
}
