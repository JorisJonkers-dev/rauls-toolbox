// SPDX-License-Identifier: GPL-3.0-only

//! The step with the sky of the original.
//!
//! The model of the air is a level square one metre above the camera and one in front of it, whose corners all have the same
//! shares of the three colours. The model of the stars is the first square alone, with an even picture.

use bevy::asset::Assets;
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::ecs::entity::Entity;
use bevy::math::{Quat, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::RenderApp;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BufferDescriptor, BufferUsages, CommandEncoderDescriptor, MapMode, PollType,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::storage::GpuShaderBuffer;
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvdata_nif::model::{Model, ModelPart};
use nvdata_nif::surface::{Edges, Shader, ShaderKind, Surface};
use nvengine_render::place::{DiscState, DomeState, FogState, MaskState, NightState};
use nvengine_render::{CameraState, LightState, Sky};
use nvengine_wgpu_seam::sun::SunBuffer;
use nvengine_world::axes::to_plugin;

use super::Shown;
use super::clouds::{GREY, HALF, NUMBER};
use super::light::{is, light_at, place};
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
        glare_of: None,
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
    // The camera keeps what is bright, as the scene has it everywhere: whoever comes later mixes by the numbers.
}

/// Half of the width of the sun whose glare is looked at, and of that of the glare, in radians.
const SUN: f32 = 0.05;
const GLARE: f32 = 0.4;
/// In so many milliseconds the glare gets as it stays.
const LONG: u64 = 200;

/// A wall before the sun takes its glare away, half a wall takes a part of it, and one beside the sun nothing.
pub fn the_glare_of_a_sun_that_is_hidden(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let sun = Vec3::new(0.0, 0.3, -1.0).normalize();
    let camera = looks(sun, 0.6);
    let glare = DiscState {
        radius: GLARE,
        glare_of: Some(SUN),
        ..disc(GREY, sun, true)
    };
    let with_glare = DomeState {
        discs: vec![glare],
        ..dome()
    };
    let air = Vec3::from_array(SHARES);
    let whole = f32::from(NUMBER) / 255.0 * 0.25 * 0.5;
    // It is looked at to the left of every wall.
    let beside = camera.place + Quat::from_rotation_y(0.25) * sun * 10.0;
    let number = |shown: &mut Shown, dome: &DomeState| {
        place(shown).dome = Some(dome.clone());
        shown.app.insert_resource(camera);
        let _ = shown.picture();
        let light = light_at(&shown.moves(LONG), &camera, beside);
        Srgba::from(LinearRgba::from_vec3(light)).to_vec3() - air
    };
    let left = |number: Vec3| number.element_sum() / 3.0 / whole;
    let room = 1.0 / 255.0 / whole;

    let clear = left(number(shown, &with_glare));
    assert!((clear - 1.0).abs() < room, "nothing before it: {clear}");
    // From the left edge of each wall to the middle of the sun, in radians. The last one stands beside the sun.
    for (edge, expected) in [(-0.1, 0.0), (0.0, 0.25 + 0.75 * 0.5), (0.1, 1.0)] {
        let wall = wall(shown, &camera, edge);
        let seen = left(number(shown, &with_glare));
        assert!(
            (seen - expected).abs() < 0.05 + room,
            "a wall from {edge} on: {seen}, and not {expected}"
        );
        if expected == 0.0 {
            // To the last bit there is nothing of it.
            let hidden = shown.picture();
            let without = DomeState {
                discs: Vec::new(),
                ..with_glare.clone()
            };
            let _ = number(shown, &without);
            let without = shown.picture();
            assert!(hidden.pixels().eq(without.pixels()), "something is left");
        }
        shown.app.world_mut().despawn(wall);
    }
    a_pole_goes_past(shown, &camera, |shown| left(number(shown, &with_glare)));

    place(shown).dome = None;
    around_the_real_sun(shown);
    shown.app.insert_resource(before);
}

/// With the real sky the bright ring close to the sun goes with as much of the sun as is hidden, and the light of the air stays.
fn around_the_real_sun(shown: &mut Shown) {
    shown.sky_at(0, civil(2281, 10, 28, 15.0));
    let sky = shown.take_sky();
    let sun = sky.sun.direction;
    shown.app.insert_resource(Sky(Some(sky)));
    let camera = looks(sun, 1.2);
    let turned = |degrees: f32| {
        let side = camera.rotation * Vec3::X;
        camera.place + (sun + side * degrees.to_radians().tan()) * 10.0
    };
    let around = |shown: &mut Shown| {
        shown.app.insert_resource(camera);
        let _ = shown.picture();
        let picture = shown.moves(LONG);
        // On the left side, where no wall is before it.
        [-4.0, -25.0].map(|degrees| light_at(&picture, &camera, turned(degrees)))
    };
    let clear = around(shown);
    // It is a stripe from the top to the bottom, 2.5 degrees to each side of the sun.
    let pole = block(shown, &camera, 0.0, 2.5_f32.to_radians().tan() * 10.0);
    let hidden = around(shown);
    shown.app.world_mut().despawn(pole);
    let [close, far] = [0, 1].map(|place| (clear[place] - hidden[place]).max_element());
    assert!(close > 0.02, "close to the sun: {clear:?} and {hidden:?}");
    assert!(far < 0.01, "far from it: {clear:?} and {hidden:?}");
    // Without the enhanced look half a sun keeps a quarter of the ring and a half of the rest.
    let wall = wall(shown, &camera, 0.0);
    let half = around(shown);
    shown.app.world_mut().despawn(wall);
    let gone = (clear[0] - half[0]).max_element() / close;
    assert!((gone - 0.375).abs() < 0.05, "{gone} of the ring is gone");
    shown.app.insert_resource(Sky::default());
}

/// A wall that hides everything to the right of an angle beside the middle of the picture.
fn wall(shown: &mut Shown, camera: &CameraState, edge: f32) -> Entity {
    block(shown, camera, edge.tan() * 10.0 + 5.0, 5.0)
}

/// A thing 10 metres ahead, as far to the right and half as wide as this.
fn block(shown: &mut Shown, camera: &CameraState, right: f32, half: f32) -> Entity {
    let world = shown.app.world_mut();
    let shape = Cuboid::new(2.0 * half, 20.0, 0.1);
    let mesh = world.resource_mut::<Assets<Mesh>>().add(Mesh::from(shape));
    let mut paints = world.resource_mut::<Assets<StandardMaterial>>();
    let paint = paints.add(StandardMaterial::default());
    let at = camera.place + camera.rotation * Vec3::new(right, 0.0, -10.0);
    let at = Transform::from_translation(at).with_rotation(camera.rotation);
    world.spawn((Mesh3d(mesh), MeshMaterial3d(paint), at)).id()
}

/// How much of the glare is left, as the graphics card has it.
fn glare(shown: &Shown) -> f32 {
    let sun = shown.app.world().resource::<SunBuffer>().0.id();
    let world = shown.app.sub_app(RenderApp).world();
    let answer = world.resource::<RenderAssets<GpuShaderBuffer>>().get(sun);
    let device = world.resource::<RenderDevice>();
    // How much of the disc is seen comes first, and then the glare.
    let buffer = device.create_buffer(&BufferDescriptor {
        label: None,
        size: 8,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
    encoder.copy_buffer_to_buffer(&answer.unwrap().buffer, 0, &buffer, 0, 8);
    world.resource::<RenderQueue>().submit([encoder.finish()]);
    let bytes = buffer.slice(..);
    bytes.map_async(MapMode::Read, |copied| copied.unwrap());
    device.poll(PollType::wait_indefinitely()).unwrap();
    let bytes = bytes.get_mapped_range().unwrap();
    f32::from_le_bytes(bytes[4..8].try_into().unwrap())
}

/// A pole as wide as the sun goes past it in half a second. From one frame to the next the glare changes by a tenth at the most.
fn a_pole_goes_past(
    shown: &mut Shown,
    camera: &CameraState,
    mut whole: impl FnMut(&mut Shown) -> f32,
) {
    let _ = whole(shown);
    let pole = block(shown, camera, 2.0, SUN.tan() * 10.0);
    let mut before = glare(shown);
    let mut least = before;
    for step in 0_u16..=30 {
        let right = 2.0 - 4.0 * f32::from(step) / 30.0;
        let at = camera.place + camera.rotation * Vec3::new(right, 0.0, -10.0);
        let mut pole = shown.app.world_mut().entity_mut(pole);
        pole.get_mut::<Transform>().unwrap().translation = at;
        let _ = shown.moves(16);
        let now = glare(shown);
        assert!((now - before).abs() < 0.101, "{before} and then {now}");
        least = least.min(now);
        before = now;
    }
    assert!(least < 0.7, "the pole hides the sun: {least}");
    assert!((before - 1.0).abs() < 1e-3, "it is gone again: {before}");
    shown.app.world_mut().despawn(pole);
    // The frames took 496 milliseconds, and the next step wants to begin with a tick of the game, which takes 50.
    let _ = shown.moves(4);
}
