// SPDX-License-Identifier: GPL-3.0-only

//! The step with the sky of the original.
//!
//! The model of the air is a level square one metre above the camera and one in front of it, whose corners all have the same
//! shares of the three colours. The model of the stars is the first square alone, with an even picture.

use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::math::Vec3;
use nvdata_nif::model::{Model, ModelPart};
use nvdata_nif::surface::{Edges, Shader, ShaderKind, Surface};
use nvengine_render::place::{DiscState, DomeState, FogState, MaskState, NightState};
use nvengine_render::{CameraState, LightState, Sky};
use nvengine_world::axes::to_plugin;

use super::Shown;
use super::clouds::{GREY, HALF, NUMBER};
use super::light::{is, place};
use super::sky::{ahead, civil, looks};

const AIR: &str = "meshes\\made\\air.nif";
const STARS: &str = "meshes\\made\\stars.nif";
/// The shares of the colour at the horizon, of the low one and of the one above.
const SHARES: [f32; 3] = [0.2, 0.3, 0.4];
/// What the block of a sky says of the air and of stars.
const SKY: u32 = 2;
const NIGHT: u32 = 5;

/// A square whose middle is there, one metre from the camera and so wide that it fills the picture.
fn square(middle: Vec3, what: u32, picture: &str) -> ModelPart {
    let (one, other) = if middle.y == 0.0 {
        (Vec3::X, Vec3::Y)
    } else {
        (Vec3::X, Vec3::Z)
    };
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let at = |[x, y]: [f32; 2]| to_plugin(middle + (one * x + other * y) * 80.0);
    let [red, green, blue] = if what == SKY { SHARES } else { [1.0; 3] };
    ModelPart {
        positions: corners.map(at).into(),
        normals: Some(vec![[0.0, 0.0, -1.0]; 4]),
        uv: Some(corners.into()),
        colours: Some(vec![[red, green, blue, 1.0]; 4]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        unlit: true,
        textures: vec![format!("textures/made/{picture}.dds")],
        surface: Some(Surface {
            shader: Some(Shader {
                kind: ShaderKind::Sky(Edges(0), what),
                ..Shader::default()
            }),
            ..Surface::default()
        }),
        ..ModelPart::default()
    }
}

pub fn files() -> Vec<(String, Vec<u8>)> {
    let file = |name: &str, parts: Vec<ModelPart>| {
        let model = Model {
            parts,
            left_out: Vec::new(),
        };
        let file = model.to_file().and_then(|file| file.write());
        (
            format!("meshes/made/{name}.nif"),
            file.expect("it is sound"),
        )
    };
    let air = [Vec3::Y, Vec3::NEG_Z].map(|middle| square(middle, SKY, "none"));
    vec![
        file("air", air.into()),
        file("stars", vec![square(Vec3::Y, NIGHT, GREY)]),
    ]
}

/// The light of a screen for a number.
fn light(number: Vec3) -> Vec3 {
    LinearRgba::from(Srgba::from_vec3(number)).to_vec3()
}

/// The three colours are red, green and blue, so what is seen is the shares.
fn dome() -> DomeState {
    DomeState {
        model: AIR.into(),
        above: Vec3::Z,
        low: Vec3::Y,
        horizon: Vec3::X,
        discs: Vec::new(),
        night: None,
        clear: 1.0,
        spread: 0.0,
        by_moon: false,
    }
}

/// One whose air has no light.
pub fn black() -> DomeState {
    grey(0.0)
}

/// One whose air shows the same number everywhere.
pub fn grey(number: f32) -> DomeState {
    let [above, low, horizon] = [light(Vec3::splat(number)); 3];
    DomeState {
        above,
        low,
        horizon,
        ..dome()
    }
}

/// A picture, whose number is multiplied with a fourth, and half of it.
fn disc(picture: &str, direction: Vec3, adds: bool) -> DiscState {
    DiscState {
        picture: format!("textures\\made\\{picture}.dds").into(),
        direction,
        radius: 0.2,
        colour: light(Vec3::splat(0.25)),
        share: 0.5,
        adds,
    }
}

/// What is straight ahead with this sky.
fn with(shown: &mut Shown, camera: &CameraState, dome: DomeState) -> Vec3 {
    place(shown).dome = Some(dome);
    shown.app.insert_resource(*camera);
    ahead(&shown.picture(), camera)
}

pub fn of_the_original(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let above = Vec3::new(0.0, 1.0, -1.0e-3).normalize();
    let up = looks(above, 0.5);
    shown.app.insert_resource(up);
    let plain = ahead(&shown.picture(), &up);

    // The three colours are added up in the numbers of a screen.
    let air = Vec3::from_array(SHARES);
    is(with(shown, &up, dome()), light(air));

    pictures(shown, &up, air);
    stars(shown, &up);

    // At the horizon there is nothing left but the fog.
    let level = looks(Vec3::NEG_Z, 0.3);
    let colour = Vec3::new(0.9, 0.7, 0.5);
    place(shown).fog = Some(FogState {
        colour,
        near: 0.0,
        far: 4000.0,
        power: 1.0,
        end: None,
    });
    is(with(shown, &level, dome()), colour);
    place(shown).fog = None;

    // A place with a light of its own is no room when it has this sky.
    place(shown).light = Some(LightState {
        from: Vec3::Y,
        direct: Vec3::ONE,
        around: Vec3::ONE,
    });
    is(with(shown, &up, dome()), light(air));
    place(shown).light = None;

    // The real sky takes its place, and gives it back.
    shown.sky_at(0, civil(2281, 10, 28, 13.0));
    let sky = shown.take_sky();
    shown.app.insert_resource(Sky(Some(sky)));
    let real = ahead(&shown.picture(), &up);
    assert!(real.distance(light(air)) > 0.05, "{real}");
    shown.app.insert_resource(Sky::default());
    is(ahead(&shown.picture(), &up), light(air));

    // What no file has is not there, and nothing stands in for it.
    let gone = DomeState {
        model: "meshes\\made\\gone.nif".into(),
        ..dome()
    };
    is(with(shown, &up, gone), plain);
    let gone = DomeState {
        discs: vec![disc("gone", above, true)],
        ..dome()
    };
    is(with(shown, &up, gone), light(air));

    place(shown).dome = None;
    is(ahead(&shown.picture(), &up), plain);
    shown.app.insert_resource(before);
}

/// A sun adds its number to that of the sky, and a moon takes the place of the sky.
fn pictures(shown: &mut Shown, up: &CameraState, air: Vec3) {
    let above = up.rotation * Vec3::NEG_Z;
    let own = f32::from(NUMBER) / 255.0 * 0.25 * 0.5;
    let on_it = |discs| DomeState { discs, ..dome() };
    let sun = on_it(vec![disc(GREY, above, true)]);
    is(with(shown, up, sun.clone()), light(air + own));
    let moon = on_it(vec![disc(GREY, above, false)]);
    is(with(shown, up, moon), light(air * 0.5 + own));
    // The first is the farthest: the sun is added to the moon.
    let both = on_it(vec![disc(GREY, above, false), disc(GREY, above, true)]);
    is(with(shown, up, both), light(air * 0.5 + own * 2.0));
    // It is as wide as its angle says, and there is no second one behind the camera.
    for (angle, is_there) in [(0.18_f32, true), (0.22, false)] {
        let beside = looks(Vec3::new(angle.sin(), angle.cos(), 0.0), 0.05);
        let expected = if is_there { air + own } else { air };
        is(with(shown, &beside, sun.clone()), light(expected));
    }
    let behind = on_it(vec![disc(GREY, -above, true)]);
    is(with(shown, up, behind), light(air));
    // It stands upright: the left half of the picture is to the left of who looks to the north, and the right one has nothing.
    let north = on_it(vec![disc(HALF, Vec3::NEG_Z, true)]);
    for (east, own) in [(-0.1, 0.125), (0.1, 0.0)] {
        let camera = looks(Vec3::new(east, 0.05, -1.0).normalize(), 0.05);
        is(with(shown, &camera, north.clone()), light(air + own));
    }
}

/// The stars add their number to that of the sky, and are not in front of the moon.
fn stars(shown: &mut Shown, up: &CameraState) {
    let sky = 0.4;
    let night = |moon: Option<Vec3>| {
        // The shares are 0.9 together.
        let even = light(Vec3::splat(sky));
        DomeState {
            above: even,
            low: even,
            horizon: even,
            night: Some(NightState {
                model: STARS.into(),
                colour: light(Vec3::splat(0.25)),
                moon: moon.map(|direction| MaskState {
                    direction,
                    radius: 0.05,
                }),
            }),
            ..dome()
        }
    };
    // The pass that mixes numbers is there for a camera that keeps what is brighter than white.
    shown.keeps_what_is_bright(true);
    let without = with(
        shown,
        up,
        DomeState {
            night: None,
            ..night(None)
        },
    );
    is(without, light(Vec3::splat(sky * 0.9)));
    let number = |light: Vec3| Srgba::from(LinearRgba::from_vec3(light)).to_vec3();
    let of_a_star = f32::from(NUMBER) / 255.0 * 0.25;
    let more = number(with(shown, up, night(None))) - number(without);
    assert!((more - of_a_star).abs().max_element() < 0.008, "{more}");
    let above = up.rotation * Vec3::NEG_Z;
    is(with(shown, up, night(Some(above))), without);
    let beside = with(shown, up, night(Some(Vec3::new(0.1, 1.0, 0.0).normalize())));
    assert!(number(beside).x > number(without).x + 0.1);

    // Without Hdr no pass turns the picture, so the light of the stars is added to the light of the sky and their number
    // comes out smaller, as `night.wesl` says.
    shown.keeps_what_is_bright(false);
    let plain = with(
        shown,
        up,
        DomeState {
            night: None,
            ..night(None)
        },
    );
    let more = number(with(shown, up, night(None))) - number(plain);
    let want = number(plain + light(Vec3::splat(of_a_star))) - number(plain);
    assert!(
        (more - want).abs().max_element() < 0.01,
        "{more} for {want}"
    );
}
