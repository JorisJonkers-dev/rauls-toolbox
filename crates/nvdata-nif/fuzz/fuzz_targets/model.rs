// SPDX-License-Identifier: GPL-3.0-only
//! Fuzz harness for the reader of the static geometry of a model.
//!
//! The first byte picks the mode. Even: the rest is a list of changes of 6 bytes to a sound file, each the place as a
//! little-endian `u16` and the four bytes to put there. Odd: the rest is a file.

#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use nvdata_nif::model::{
    Alpha, AlphaTest, MAX_TRIANGLES, MAX_VERTICES, Model, ModelPart, Tangents, Transform,
};
use nvdata_nif::motion::{Channel, Curve, Key, Movement, Switch};
use nvdata_nif::surface::{
    Billboard, BillboardKind, Changes, Depth, Edges, Material, MaterialColour, ShaderKind, Surface,
    SurfaceMotion, TextureChange, Timing, VertexColours,
};

/// Every property and every controller, on the plain surface of a part.
fn rich(mut part: ModelPart, kind: ShaderKind) -> ModelPart {
    let texture = Changes::Texture {
        of_shader: true,
        slot: 0,
        change: TextureChange::MoveDown,
    };
    let changes = [
        texture,
        Changes::RefractionStrength,
        Changes::RefractionPeriod,
        Changes::Colour(MaterialColour::Glow),
        Changes::Alpha,
        Changes::GlowScale,
        Changes::AlphaThreshold,
        Changes::Picture { slot: 0 },
        Changes::Shown,
    ];
    let key = |time| Key {
        time,
        value: [time],
    };
    let number = Movement::Number(Channel {
        rest: Some([0.5]),
        curve: Some(Curve::Linear(vec![key(0.0), key(2.0)])),
    });
    let switch = Movement::Switch(Switch {
        rest: Some(true),
        keys: vec![(0.0, true), (1.0, false)],
    });
    let motion = |changes| SurfaceMotion {
        changes,
        timing: Timing {
            start: Some(0.0),
            stop: Some(2.0),
            ..Timing::default()
        },
        movement: Some(if changes == Changes::Shown {
            switch.clone()
        } else {
            number.clone()
        }),
        pictures: match changes {
            Changes::Picture { .. } => ["one.dds", "two.dds"].map(str::to_owned).to_vec(),
            _ => Vec::new(),
        },
    };
    let mut surface = Surface {
        material: Some(Material::default()),
        vertex_colours: Some(VertexColours { flags: 0x28 }),
        depth: Some(Depth { flags: 0x0f }),
        specular: Some(1),
        wireframe: Some(0),
        dither: Some(1),
        shade: Some(1),
        motions: changes.map(motion).to_vec(),
        ..part.whole_surface()
    };
    if let Some(shader) = &mut surface.shader {
        shader.kind = kind;
    }
    part.surface = Some(surface);
    part.tangents = Some(Tangents {
        across: vec![[1.0, 0.0, 0.0]; 3],
        down: vec![[0.0, 1.0, 0.0]; 3],
    });
    part.billboard = Some(Billboard {
        kind: BillboardKind::Node(1),
        place: Transform::default(),
        part: Transform::default(),
    });
    part
}

static SOUND: LazyLock<Vec<u8>> = LazyLock::new(|| {
    let part = |unlit: bool| ModelPart {
        positions: vec![[0.0; 3], [8.0, 0.0, 0.0], [0.0, 8.0, 0.5]],
        normals: Some(vec![[0.0, 0.0, 1.0]; 3]),
        uv: Some(vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]),
        colours: Some(vec![[1.0; 4]; 3]),
        triangles: vec![[0, 1, 2]],
        textures: vec!["textures\\made\\up.dds".to_owned()],
        unlit,
        double_sided: true,
        alpha: Alpha {
            blend: true,
            test: Some(AlphaTest {
                function: 4,
                threshold: 128,
            }),
        },
        ..ModelPart::default()
    };
    let kinds = [
        ShaderKind::Lighting(Default::default()),
        ShaderKind::NoLighting(Edges(1), Default::default()),
        ShaderKind::Sky(Edges(0), 3),
        ShaderKind::Tile(Edges(2)),
        ShaderKind::TallGrass,
    ];
    let mut parts = vec![part(false), part(true)];
    parts.extend(kinds.map(|kind| rich(part(!kind.is_lit()), kind)));
    let model = Model {
        parts,
        left_out: Vec::new(),
    };
    let file = model.to_file().and_then(|file| file.write());
    file.expect("a sound model")
});

fuzz_target!(|data: &[u8]| {
    let Some((&pick, rest)) = data.split_first() else {
        return;
    };
    let mut bytes = rest.to_vec();
    if pick % 2 == 0 {
        bytes.clone_from(&SOUND);
        for change in rest.chunks_exact(6) {
            let at = usize::from(u16::from_le_bytes([change[0], change[1]]));
            if let Some(word) = bytes.get_mut(at..at + 4) {
                word.copy_from_slice(&change[2..]);
            }
        }
    }
    let Ok(mut model) = Model::read(&bytes) else {
        return;
    };
    let (mut vertices, mut triangles) = (0, 0);
    for part in &model.parts {
        vertices += part.positions.len();
        triangles += part.triangles.len();
        let there = part.triangles.as_flattened().iter();
        assert!(
            there
                .copied()
                .all(|corner| usize::from(corner) < part.positions.len())
        );
        assert!(
            part.positions
                .as_flattened()
                .iter()
                .all(|number| number.is_finite())
        );
    }
    assert!(vertices <= MAX_VERTICES && triangles <= MAX_TRIANGLES);
    // A number without a meaning is kept, and named again.
    model.left_out.clear();
    // A text that is no UTF-8 becomes longer when it is read, and strips give more triangles than one list holds.
    if let Ok(file) = model.to_file()
        && let Ok(again) = Model::of(&file)
    {
        assert!(again.parts == model.parts);
    }
});
