// SPDX-License-Identifier: GPL-3.0-only

//! The step with the clouds.
//!
//! The model has two layers, each a level square one metre above the camera. One width of a picture is one metre there, and
//! straight ahead of a camera that looks up is the middle of the square.

use std::sync::Arc;
use std::time::Duration;

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::{Vec2, Vec3};
use nvdata_nif::model::{Model, ModelPart};
use nvdata_nif::surface::{Edges, Shader, ShaderKind, Surface};
use nvdata_testkit::dds::{Layout, masked_file};
use nvengine_render::place::{CloudState, CloudsState, FogState};
use nvengine_render::{AirState, CameraState, Sky, SkyState, light_of_number};
use nvengine_world::axes::to_plugin;

use super::Shown;
use super::light::{is, place};
use super::sky::{ahead, civil, looks};

const MODEL: &str = "meshes\\made\\clouds.nif";
/// A picture that is grey and thick everywhere, with this number of 255.
pub const GREY: &str = "even-cloud";
pub const NUMBER: u8 = 204;
/// One that is white and thick in its western half, and has nothing in the other one.
pub const HALF: &str = "half-cloud";
/// What the block of a sky says of a part with clouds.
const CLOUDS: u32 = 3;
/// How thick the second layer is at its corners.
const THIN: f32 = 0.5;

fn square(alpha: f32) -> ModelPart {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|corner| {
        let [east, south]: [f32; 2] = corner;
        [east * 80.0, south * 80.0]
    });
    ModelPart {
        positions: corners
            .map(|[east, south]| to_plugin(Vec3::new(east, 1.0, south)))
            .into(),
        normals: Some(vec![[0.0, 0.0, -1.0]; 4]),
        uv: Some(corners.into()),
        colours: Some(vec![[1.0, 1.0, 1.0, alpha]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        unlit: true,
        // The weather has the pictures, and the one of the model is not looked at.
        textures: vec!["textures/made/none.dds".to_owned()],
        surface: Some(Surface {
            shader: Some(Shader {
                kind: ShaderKind::Sky(Edges(0), CLOUDS),
                ..Shader::default()
            }),
            ..Surface::default()
        }),
        ..ModelPart::default()
    }
}

pub fn files() -> Vec<(String, Vec<u8>)> {
    let model = Model {
        parts: vec![square(1.0), square(THIN)],
        left_out: Vec::new(),
    };
    let model = model.to_file().and_then(|file| file.write());
    let grey = u32::from_be_bytes([255, NUMBER, NUMBER, NUMBER]);
    let grey = masked_file(4, 4, 1, &Layout::ARGB8888, |_, _, _| grey);
    let half = masked_file(16, 16, 1, &Layout::ARGB8888, |_, x, _| {
        if x < 8 { u32::MAX } else { 0x00ff_ffff }
    });
    vec![
        (
            "meshes/made/clouds.nif".to_owned(),
            model.expect("it is sound"),
        ),
        (format!("textures/made/{GREY}.dds"), grey),
        (format!("textures/made/{HALF}.dds"), half),
    ]
}

/// A layer that stands still, whose picture is multiplied with this number.
fn layer(layer: u8, picture: &str, number: f32, share: f32) -> CloudState {
    CloudState {
        layer,
        picture: format!("textures\\made\\{picture}.dds").into(),
        speed: Vec2::ZERO,
        colour: light_of_number(Vec3::splat(number)),
        share,
    }
}

/// The light of a screen for a grey number.
fn grey(number: f32) -> Vec3 {
    LinearRgba::from(Srgba::from_vec3(Vec3::splat(number))).to_vec3()
}

/// This cloud shows the mixture of its number with that of the sky behind it, where it is so thick. Mixing their light would make the
/// blue of the sky behind a dark cloud 30 of 255 too bright.
fn is_mixed(seen: Vec3, behind: Vec3, cloud: f32, thick: f32) {
    let number = |light| Srgba::from(LinearRgba::from_vec3(light)).to_vec3();
    let expected = number(behind).lerp(Vec3::splat(cloud), thick);
    let differs = (number(seen) - expected).abs().max_element();
    assert!(differs < 0.008, "{} and {expected}", number(seen));
}

/// What is straight ahead with these clouds.
fn with(shown: &mut Shown, camera: &CameraState, layers: &[CloudState]) -> Vec3 {
    place(shown).clouds = Some(CloudsState {
        model: MODEL.into(),
        layers: layers.into(),
        ..CloudsState::default()
    });
    ahead(&shown.picture(), camera)
}

pub fn over_the_sky(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let time = place(shown).time;
    let up = looks(Vec3::new(0.0, 1.0, -1.0e-3).normalize(), 0.5);
    shown.app.insert_resource(up);
    // As every place of a game. Without it the light of a cloud is mixed.
    shown.keeps_what_is_bright(true);
    let behind = ahead(&shown.picture(), &up);
    let of_the_picture = f32::from(NUMBER) / 255.0;

    // The number of the picture is multiplied with that of the colour, as that of a surface with that of a light.
    let thick = with(shown, &up, &[layer(0, GREY, 0.5, 1.0)]);
    is(thick, grey(of_the_picture * 0.5));
    // The corners say how thick a layer is, and the second one is in front of the first.
    let both = [layer(1, GREY, 1.0, 1.0), layer(0, GREY, 0.625, 1.0)];
    let first = grey(of_the_picture * 0.625);
    is_mixed(with(shown, &up, &both), first, of_the_picture, THIN);
    is_mixed(with(shown, &up, &both[..1]), behind, of_the_picture, THIN);
    // It is so for a cloud that is darker than the sky too.
    let dark = [layer(1, GREY, 0.1, 1.0)];
    let light = with(shown, &up, &dark);
    is_mixed(light, behind, of_the_picture * 0.1, THIN);
    // While a weather comes no sky is seen between two pictures that are both thick.
    let change = [layer(0, GREY, 1.0, 0.25), layer(0, GREY, 0.5, 0.75)];
    is(
        with(shown, &up, &change),
        grey(of_the_picture * (0.25 + 0.5 * 0.75)),
    );
    // One that comes alone gets thicker.
    let comes = with(shown, &up, &[layer(0, GREY, 1.0, 0.25)]);
    is_mixed(comes, behind, of_the_picture, 0.25);

    moves(shown, &up, behind);
    hides_the_sun(shown);

    // What no file has is not there, and no magenta stands in for it.
    is(with(shown, &up, &[layer(0, "gone", 1.0, 1.0)]), behind);
    let clouds = place(shown).clouds.clone().map(|clouds| CloudsState {
        model: Arc::from("meshes\\made\\gone.nif"),
        layers: vec![layer(0, GREY, 1.0, 1.0)],
        ..clouds
    });
    place(shown).clouds = clouds;
    is(ahead(&shown.picture(), &up), behind);

    place(shown).clouds = None;
    place(shown).time = time;
    is(ahead(&shown.picture(), &up), behind);
    // The camera keeps what is bright, as the scene has it everywhere: whoever comes later mixes by the numbers.
    shown.app.insert_resource(before);
}

/// Straight up is the western edge of the picture, so a quarter of a width further is the middle of its thick half.
fn moves(shown: &mut Shown, up: &CameraState, behind: Vec3) {
    let speed = Vec2::new(0.25, 0.0);
    let moving = CloudState {
        speed,
        ..layer(0, HALF, 1.0, 1.0)
    };
    for (seconds, is_seen) in [(1, true), (3, false), (5, true), (4003, false)] {
        place(shown).time = Duration::from_secs(seconds);
        let light = with(shown, up, std::slice::from_ref(&moving));
        is(light, if is_seen { Vec3::ONE } else { behind });
    }
}

/// The clouds are in front of the sun and all of the sky, and the fog is in front of them.
fn hides_the_sun(shown: &mut Shown) {
    let real = shown.sky_at(0, civil(2281, 10, 19, 13.0));
    let sun = bevy::math::DVec3::from_array(real.sun.direction).as_vec3();
    let camera = looks(sun, 0.3);
    shown.app.insert_resource(camera);
    place(shown).clouds = None;
    assert!(ahead(&shown.picture(), &camera).min_element() > 0.9);
    let cloud = [layer(0, GREY, 0.25, 1.0)];
    with(shown, &camera, &cloud);
    let expected = grey(f32::from(NUMBER) / 255.0 * 0.25);
    for (_, [r, g, b, _]) in shown.picture().pixels() {
        is(LinearRgba::from(Srgba::rgb_u8(r, g, b)).to_vec3(), expected);
    }

    // Where a layer has a hole there is no sun either when the sky is said to be closed, and the air is that of the weather.
    let sky = shown.take_sky();
    place(shown).clouds = None;
    let air = AirState {
        overhead: grey(0.4),
        horizon: grey(0.4),
        glow_strength: 0.0,
        halo: Vec3::ZERO,
        ..sky.air
    };
    let closed = SkyState {
        air,
        clear: 0.0,
        ..SkyState::clone(&sky)
    };
    let open = SkyState {
        clear: 1.0,
        ..closed.clone()
    };
    shown.app.insert_resource(Sky(Some(Arc::new(open))));
    assert!(ahead(&shown.picture(), &camera).min_element() > 0.9);
    shown.app.insert_resource(Sky(Some(Arc::new(closed))));
    is(ahead(&shown.picture(), &camera), grey(0.4));
    shown.app.insert_resource(Sky(Some(sky)));

    let level = looks(Vec3::NEG_Z, 0.3);
    shown.app.insert_resource(level);
    let colour = Vec3::new(0.9, 0.7, 0.5);
    place(shown).fog = Some(FogState {
        colour,
        near: 0.0,
        far: 4000.0,
        power: 1.0,
        end: None,
    });
    is(with(shown, &level, &cloud), colour);
    place(shown).fog = None;
    place(shown).clouds = None;
    let up = looks(Vec3::new(0.0, 1.0, -1.0e-3).normalize(), 0.5);
    shown.app.insert_resource(up);
    shown.app.insert_resource(Sky::default());
}
