// SPDX-License-Identifier: GPL-3.0-only
//! What shows and hides a part, and a texture that is one picture after the other.

use nvdata_testkit::nif::{Bytes, NifBuilder};
use nvdata_testkit::particle::{self, PLACE, SHAPE};
use nvdata_testkit::{covers, ids};

use super::*;
use crate::model::ModelError;
use crate::motion::Switch;
use crate::particles::Particles;

fn motion(changes: Changes, movement: Movement, pictures: &[&str]) -> SurfaceMotion {
    SurfaceMotion {
        changes,
        timing: Timing {
            start: Some(0.0),
            stop: Some(4.0),
            ..Timing::default()
        },
        movement: Some(movement),
        pictures: pictures.iter().map(|&path| path.to_owned()).collect(),
    }
}

fn switch(rest: bool) -> Movement {
    Movement::Switch(Switch {
        rest: Some(rest),
        keys: vec![(0.0, rest), (2.0, !rest)],
    })
}

/// A controller with four seconds, and the block that it hangs from.
fn controller(next: Option<u32>, of: u32, own: impl FnOnce(&mut Bytes)) -> Bytes {
    let mut out = Bytes::default();
    out.link(next).short(1 << 3);
    out.numbers(&[1.0, 0.0, 0.0, 4.0]).link(Some(of));
    own(&mut out);
    out
}

/// Something that is on for two seconds, or off.
fn interpolator(file: &mut NifBuilder, on: bool) -> u32 {
    let mut keys = Bytes::default();
    keys.word(2).word(5);
    keys.numbers(&[0.0]).byte(u8::from(on));
    keys.numbers(&[2.0]).byte(u8::from(!on));
    let keys = file.add("NiBoolData", keys);
    let mut out = Bytes::default();
    out.byte(u8::from(on)).link(Some(keys));
    file.add("NiBoolInterpolator", out)
}

/// Hangs a controller from a block. The link is behind the name and an empty list.
fn hang(file: &mut NifBuilder, controller: u32, of: u32) {
    file.block(of)[8..12].copy_from_slice(&controller.to_le_bytes());
}

fn shows(file: &mut NifBuilder, of: u32, on: bool) -> u32 {
    let curve = interpolator(file, on);
    let bytes = controller(None, of, |out| {
        out.link(Some(curve));
    });
    let block = file.add("NiVisController", bytes);
    hang(file, block, of);
    block
}

fn picture(file: &mut NifBuilder, path: &str) -> u32 {
    let name = file.text(path);
    let mut out = Bytes::default();
    out.link(None).links(&[]).link(None);
    out.byte(1).link(Some(name)).link(None);
    out.word(6).word(2).word(3).byte(1).byte(1).byte(0);
    file.add("NiSourceTexture", out)
}

/// Hangs a row of pictures from the first shader. Gives its block.
fn row(file: &mut NifBuilder, pictures: &[u32]) -> u32 {
    let shader = file.of_kind("BSShaderNoLightingProperty")[0];
    let curve = file.of_kind("NiFloatInterpolator")[0];
    let bytes = controller(None, shader, |out| {
        out.link(Some(curve)).word(0).links(pictures);
    });
    let block = file.add("NiFlipController", bytes);
    hang(file, block, shader);
    block
}

fn told(left_out: &[LeftOut]) -> Vec<(&str, Why)> {
    let all = left_out.iter();
    all.map(|one| (one.kind.as_str(), one.why)).collect()
}

#[test]
fn both_come_back_from_a_file_that_was_made() {
    covers(&[ids::formats::meshes_and_images::NIF_SURFACES]);
    let paths = ["textures\\made\\0.dds", "", "textures\\made\\2.dds"];
    let mut own = surface(ShaderKind::Lighting(lighting()));
    let row = motion(Changes::Picture { slot: 0 }, numbers(0.0, 2.0), &paths);
    // The motions of the shader come before all others, and what shows the part behind them.
    own.motions.insert(7, row);
    own.motions.push(motion(Changes::Shown, switch(true), &[]));
    own.motions.push(motion(Changes::Shown, switch(false), &[]));
    let made = model(&[part(own)]);
    let file = made.to_file().unwrap();
    assert_eq!(Model::of(&file).unwrap(), made);
    let figure = Figure::of(&file).unwrap();
    assert_eq!(figure.parts[0].part, made.parts[0]);
    assert_eq!(Figure::of(&figure.to_file().unwrap()).unwrap(), figure);
}

#[test]
fn only_a_row_of_pictures_has_pictures() {
    let mut own = surface(ShaderKind::Lighting(lighting()));
    own.motions[0].pictures.push(PATH.to_owned());
    assert!(model(&[part(own)]).to_file().is_err());
}

#[test]
fn a_part_is_shown_by_all_that_is_above_it() {
    covers(&[ids::formats::meshes_and_images::NIF_SURFACES]);
    let mut file = particle::model(34, 0).file;
    let before = file.clone();
    let shape = file.of_kind("NiTriShape")[0];
    // The one at the top first, although it comes last in the file.
    shows(&mut file, shape, false);
    shows(&mut file, 0, true);
    let bytes = file.build();
    let shown = [true, false].map(|on| motion(Changes::Shown, switch(on), &[]));

    let model = Model::read(&bytes).unwrap();
    let of_part = |part: &ModelPart| part.surface.as_ref().unwrap().motions.clone();
    assert_eq!(of_part(&model.parts[0]), shown);
    let figure = Figure::read(&bytes).unwrap();
    assert_eq!(of_part(&figure.parts[0].part), shown);
    // Everything else is as before.
    let plain = Model::read(&before.build()).unwrap();
    assert_eq!(model.left_out, plain.left_out);
    assert_eq!(model.parts[0].positions, plain.parts[0].positions);

    // Here each has its own, because the tree is there.
    let particles = Particles::read(&bytes).unwrap();
    assert_eq!(particles.left_out, []);
    assert_eq!(particles.objects[0].shown, shown[..1]);
    assert_eq!(particles.objects[SHAPE].shown, shown[1..]);
    assert_eq!(particles.objects[PLACE].shown, []);
}

#[test]
fn a_system_of_particles_is_shown_too() {
    let mut file = particle::model(34, 0).file;
    let system = file.of_kind("NiMeshParticleSystem")[0];
    shows(&mut file, system, true);
    let particles = Particles::read(&file.build()).unwrap();
    assert_eq!(particles.left_out, []);
    let second = &particles.systems[1];
    assert_eq!(second.controllers, []);
    assert_eq!(particles.objects[second.object].shown.len(), 1);
}

#[test]
fn a_hidden_part_stays_out_and_is_named() {
    let mut file = particle::model(34, 0).file;
    let shape = file.of_kind("NiTriShape")[0];
    shows(&mut file, shape, true);
    // The flags are behind the link to the controller.
    file.block(shape)[12] |= 1;
    let model = Model::read(&file.build()).unwrap();
    assert_eq!(model.parts, []);
    assert!(told(&model.left_out).contains(&("NiTriShape", Why::Hidden)));
    let figure = Figure::read(&file.build()).unwrap();
    assert!(figure.parts[0].hidden);
    let surface = figure.parts[0].part.surface.as_ref().unwrap();
    assert_eq!(surface.motions.len(), 1);
}

#[test]
fn a_row_of_pictures_has_their_paths_by_their_number() {
    covers(&[ids::formats::meshes_and_images::NIF_SURFACES]);
    let mut file = particle::model(34, 0).file;
    let pictures = ["one", "two", "three"];
    let pictures = pictures.map(|name| picture(&mut file, &format!("textures\\made\\{name}.dds")));
    row(&mut file, &pictures);
    let particles = Particles::read(&file.build()).unwrap();
    assert_eq!(particles.left_out, []);
    let [motion] = &particles.systems[0].surface.motions[..] else {
        panic!("no motion");
    };
    assert_eq!(motion.changes, Changes::Picture { slot: 0 });
    assert!(matches!(motion.movement, Some(Movement::Number(_))));
    assert_eq!(
        motion.pictures,
        [
            "textures\\made\\one.dds",
            "textures\\made\\two.dds",
            "textures\\made\\three.dds"
        ]
    );
}

#[test]
fn a_picture_that_does_not_read_is_named_and_keeps_its_number() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut file = particle::model(34, 0).file;
    let good = picture(&mut file, "textures\\made\\up.dds");
    let long = picture(&mut file, &"long".repeat(200));
    let cut = picture(&mut file, "textures\\made\\up.dds");
    file.block(cut).truncate(14);
    let node = file.of_kind("NiNode")[1];
    let inside = picture(&mut file, "textures\\made\\in.dds");
    // Its pixels are in the file, which nothing reads.
    let pixels = file.add("NiPixelData", Bytes::default());
    file.block(inside)[12] = 0;
    file.block(inside)[17..21].copy_from_slice(&pixels.to_le_bytes());
    row(&mut file, &[long, cut, node, inside, 60_000, good]);
    let particles = Particles::read(&file.build()).unwrap();
    assert_eq!(
        particles.systems[0].surface.motions[0].pictures,
        [
            "",
            "",
            "",
            "textures\\made\\in.dds",
            "",
            "textures\\made\\up.dds"
        ]
    );
    let told = told(&particles.left_out);
    assert_eq!(
        told,
        [
            ("NiSourceTexture", Why::Damaged),
            ("NiSourceTexture", Why::Damaged),
            ("NiNode", Why::Damaged),
            ("NiPixelData", Why::Property),
            ("NiFlipController", Why::Damaged)
        ]
    );
}

#[test]
fn a_damaged_controller_is_named_and_costs_no_part() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let sound = particle::model(34, 0).file;
    let shape = sound.of_kind("NiTriShape")[0];
    // One with a number behind it is none that shows.
    let mut file = sound.clone();
    let block = shows(&mut file, shape, true);
    let number = file.of_kind("NiFloatInterpolator")[0];
    file.block(block)[26..30].copy_from_slice(&number.to_le_bytes());
    let model = Model::read(&file.build()).unwrap();
    assert!(told(&model.left_out).contains(&("NiVisController", Why::Damaged)));
    let surface = model.parts[0].surface.as_ref().unwrap();
    assert_eq!(surface.motions[0].movement, None);
    // A row that claims more pictures than it has.
    for count in [2, 1000, 0x4000_0000, u32::MAX] {
        let mut file = sound.clone();
        let one = picture(&mut file, PATH);
        let block = row(&mut file, &[one]);
        file.block(block)[34..38].copy_from_slice(&count.to_le_bytes());
        let particles = Particles::read(&file.build()).unwrap();
        assert_eq!(
            told(&particles.left_out),
            [("NiFlipController", Why::Damaged)]
        );
        let motions = &particles.systems[0].surface.motions;
        assert_eq!(motions[0].pictures, [""; 0]);
    }
    // One that names itself as the next.
    let mut file = sound.clone();
    let block = shows(&mut file, shape, true);
    file.block(block)[..4].copy_from_slice(&block.to_le_bytes());
    let model = Model::read(&file.build()).unwrap();
    assert!(told(&model.left_out).contains(&("NiVisController", Why::Damaged)));
    assert_eq!(model.parts.len(), 1);
    // Another one of a node is named as before.
    let mut file = sound;
    let bytes = controller(None, 0, |out| {
        out.link(None);
    });
    let block = file.add("NiTransformController", bytes);
    hang(&mut file, block, 0);
    for left_out in [
        Model::read(&file.build()).unwrap().left_out,
        Figure::read(&file.build()).unwrap().left_out,
        Particles::read(&file.build()).unwrap().left_out,
    ] {
        assert!(told(&left_out).contains(&("NiTransformController", Why::Movement)));
    }
}

#[test]
fn many_parts_below_one_long_list_of_switches_are_refused() {
    covers(&[ids::formats::meshes_and_images::NIF_PARTICLES_HOSTILE_INPUT]);
    let mut own = surface(ShaderKind::Plain);
    own.motions.clear();
    let parts = vec![part(own); 100];
    let mut file = model(&parts).to_file().unwrap();
    let long = Movement::Switch(Switch {
        rest: None,
        keys: vec![(0.0, true); 100_000],
    });
    let mut above = surface(ShaderKind::Plain);
    above.motions = vec![motion(Changes::Shown, long, &[])];
    let with_list = model(&[part(above)]).to_file().unwrap();
    // The controller with its curve goes behind the blocks of the other file, and hangs from the node at the top.
    let start = file.blocks.len();
    let kinds = [
        ("NiBoolData", None),
        ("NiBoolInterpolator", Some(1)),
        ("NiVisController", Some(26)),
    ];
    for (at, (kind, link)) in kinds.into_iter().enumerate() {
        let mut bytes = bytes(&mut with_list.clone(), kind).clone();
        if let Some(link) = link {
            let before = i32::try_from(start + at - 1).unwrap();
            bytes[link..link + 4].copy_from_slice(&before.to_le_bytes());
        }
        file.header.block_types.push(kind.as_bytes().to_vec());
        file.blocks.push(crate::file::Block {
            type_index: u16::try_from(file.header.block_types.len() - 1).unwrap(),
            body: Body::Opaque(bytes),
        });
    }
    let last = i32::try_from(file.blocks.len() - 1).unwrap();
    bytes(&mut file, "BSFadeNode")[8..12].copy_from_slice(&last.to_le_bytes());
    assert!(matches!(Model::of(&file), Err(ModelError::Block { .. })));
    // The same for a few is no trouble.
    file.roots = vec![0];
    let Body::Opaque(root) = &mut file.blocks[0].body else {
        panic!("no node");
    };
    // The number of children is behind the 16 fields of a thing with a place, and here only the first eight stay.
    let children = 4 + 4 + 4 + 4 + 12 + 36 + 4 + 4 + 4;
    root[children..children + 4].copy_from_slice(&8_u32.to_le_bytes());
    root.truncate(children + 4 + 8 * 4);
    root.extend([0; 4]);
    let model = Model::of(&file).unwrap();
    assert_eq!(model.parts.len(), 8);
}
