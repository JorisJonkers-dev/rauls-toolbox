// SPDX-License-Identifier: GPL-3.0-only

//! What the models and the textures of the made-up world are made of.

use bevy::math::Vec3;
use nvdata_nif::model::{Model, ModelPart, Transform};
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::RecordSpec;
use nvengine_world::axes::to_plugin;
use nvsim_testkit::object;

/// A file of the archive: its path and its bytes.
pub type File = (String, Vec<u8>);

/// The record of an object with this model, which [`model`] or nobody makes.
pub fn named(form_id: u32, model: &str) -> RecordSpec {
    let path = format!("made\\{model}.nif\0");
    object(form_id).sub(b"MODL", path.as_bytes())
}

/// The file of a model.
pub fn model(name: &str, parts: Vec<ModelPart>) -> File {
    let model = Model {
        parts,
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    let bytes = file.expect("the model is sound");
    (format!("meshes/made/{name}.nif"), bytes)
}

/// The file of a texture that [`texture`] names.
pub fn surface(name: &str, bytes: Vec<u8>) -> File {
    (format!("textures/made/{name}.dds"), bytes)
}

/// The part, so many metres from the middle of its model.
pub fn moved(part: ModelPart, by: Vec3) -> ModelPart {
    let translation = to_plugin(by);
    ModelPart {
        transform: Transform {
            translation,
            ..Transform::default()
        },
        ..part
    }
}

pub fn texture(name: &str) -> Vec<String> {
    vec![format!("textures\\made\\{name}.dds")]
}

/// A block around its middle with these sides in metres. Its texture is there so many times along
/// each side.
pub fn block(sides: [f32; 3], times: f32) -> ModelPart {
    let half = Vec3::from_array(sides) / 2.0;
    let mut part = ModelPart::default();
    let (mut normals, mut uv) = (Vec::new(), Vec::new());
    for (front, right) in FACES {
        let up = front.cross(right);
        let first = u16::try_from(part.positions.len()).expect("a block is small");
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = (front + right * x + up * y) * half;
            part.positions.push(to_plugin(corner));
            // A direction has no unit, but it has the axes of the file.
            normals.push(to_plugin(front).map(|number| number / 70.0));
            uv.push([0.5 + x / 2.0, 0.5 - y / 2.0].map(|part| part * times));
        }
        part.triangles
            .extend([[first, first + 1, first + 2], [first, first + 2, first + 3]]);
    }
    part.normals = Some(normals);
    part.uv = Some(uv);
    part
}

/// Where each side of a cube faces, and what is to the right on it.
pub const FACES: [(Vec3, Vec3); 6] = [
    (Vec3::X, Vec3::NEG_Z),
    (Vec3::NEG_X, Vec3::Z),
    (Vec3::Y, Vec3::X),
    (Vec3::NEG_Y, Vec3::X),
    (Vec3::Z, Vec3::X),
    (Vec3::NEG_Z, Vec3::NEG_X),
];

/// How many pixels a small texture has along each side.
pub const SIZE: u32 = 16;

/// Two by two squares in two colours, with the smaller pictures for what is far away.
pub fn squares(one: u32, other: u32) -> Vec<u8> {
    masked_file(SIZE, SIZE, 4, &Layout::XRGB8888, |level, x, y| {
        let half = (SIZE >> level) / 2;
        if (x / half + y / half).is_multiple_of(2) {
            one
        } else {
            other
        }
    })
}
