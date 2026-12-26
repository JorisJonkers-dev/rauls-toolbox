// SPDX-License-Identifier: GPL-3.0-only

//! God rays and volumetric lighting, looked at in a picture. It is high above the land, where nothing is but what the test puts
//! there, and each check compares two pictures that differ in one thing only.

use bevy::asset::Assets;
use bevy::camera::MainPassResolutionOverride;
use bevy::color::Color;
use bevy::diagnostic::{DiagnosticPath, DiagnosticsStore};
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::math::{Quat, UVec2, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::render::RenderApp;
use bevy::render::camera::ExtractedCamera;
use bevy::render::view::Msaa;
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_looks::Costs;
use nvengine_render::{CameraState, Scene};
use nvengine_render_wgpu::Picture;
use nvengine_settings::SettingValue;
use nvengine_sky::REAL;
use nvengine_testkit::places::Street;
use nvengine_wgpu_screen::air::{Fineness, FogBox, GOD_RAYS, VOLUMETRIC_LIGHTING};
use nvengine_wgpu_seam::{CameraNeeds, SceneCamera};

use crate::made_up::{MadeUp, looks};
use crate::{SIZE, differ, text};

/// Where the camera is.
const HIGH: Vec3 = Vec3::new(0.0, 300.0, 0.0);

/// All checks share one engine, because most of the time goes to its shaders.
pub fn drawn() {
    let mut air = Air(MadeUp::new(SIZE, &Street, looks));
    air.0.at(15, 0);
    let stands = *air.0.app.world().resource::<CameraState>();
    air.look(HIGH, Quat::IDENTITY);
    let _ = air.picture();
    air.sample(Msaa::Off);
    // Only now, because more of the land is there after the camera was somewhere else.
    air.look(stands.place, stands.rotation);
    let first = air.picture();
    // Somebody else may need the depths too, and then they stay when the rays go.
    for (samples, depths) in [(Msaa::Off, false), (Msaa::Sample4, true)] {
        air.sample(samples);
        air.0.app.insert_resource(CameraNeeds {
            depths,
            ..CameraNeeds::default()
        });
        a_pole_throws_rays_away_from_the_sun(&mut air);
        light_in_fog_ends_where_a_shadow_begins(&mut air);
        no_light_comes_through_a_wall(&mut air);
    }
    air.sample(Msaa::Off);
    air.0.app.insert_resource(CameraNeeds::default());
    under_the_plain_sky_both_are_off(&mut air);
    air.look(stands.place, stands.rotation);
    assert_eq!(differ(&air.picture(), &first), 0, "something is left");
}

/// A pole stands beside the sun, and its upper end is as high as the sun. So the lines from the sun to the right of it and
/// down go through the pole, and those up go past it.
fn a_pole_throws_rays_away_from_the_sun(air: &mut Air) {
    let sun = air.sun();
    // The sun is on the left, so there is room for the rays.
    let ahead = Quat::from_rotation_y(-0.2) * sun;
    let camera = Transform::default().looking_to(ahead, Vec3::Y);
    air.look(HIGH, camera.rotation);
    let place = air.place_of(sun);

    // Nothing is in front of the sun.
    air.set_rays(0);
    let clear = air.picture();
    air.set_rays(100);
    assert_eq!(differ(&air.picture(), &clear), 0, "rays without a shadow");

    let side = sun.cross(Vec3::Y).normalize();
    let up = side.cross(sun);
    let half = Vec3::new(0.3, 5.0, 0.3);
    let turned = Transform::default().looking_to(sun, Vec3::Y).rotation;
    let to_pole = sun * 20.0 + side * 0.75 - up * half.y;
    let pole = air.block(HIGH + to_pole, turned, half);
    rays_go_past_the_pole(air, place, 4.0);
    // The world has a quarter of the pixels, in the corner of the picture, as when somebody scales it up afterwards. The rest is of
    // one colour, on which a ray is seen less.
    air.draw_the_world_with(Some(UVec2::from(SIZE) / 2));
    rays_go_past_the_pole(air, place, 2.0);
    air.draw_the_world_with(None);

    // The sun is behind the camera or far outside of the picture, and another pole is where the first one was in it.
    for turn in [std::f32::consts::PI, 1.2].map(Quat::from_rotation_y) {
        let other = air.block(HIGH + turn * to_pole, turn * turned, half);
        air.look(HIGH, turn * camera.rotation);
        air.nothing_changes_with_rays();
        air.look(HIGH, camera.rotation);
        let _ = air.picture();
        air.0.app.world_mut().despawn(other);
    }
    // The sun is down.
    air.0.at(18, 30);
    air.nothing_changes_with_rays();
    air.0.app.world_mut().despawn(pole);
    // It is two degrees above the horizon, and nothing but that hides a part of its glow.
    air.0.at(16, 47);
    let sun = air.sun();
    assert!((0.02..0.06).contains(&sun.y), "it is at {sun}");
    let camera = Transform::default().looking_to(sun, Vec3::Y);
    air.look(HIGH, camera.rotation);
    air.nothing_changes_with_rays();
    air.0.at(15, 0);
}

/// The lines from the sun that go through the pole are darker than those above it, by so much at least. The sun is at this place.
fn rays_go_past_the_pole(air: &mut Air, sun: Vec2, least: f32) {
    air.set_rays(0);
    let without = air.picture();
    air.set_rays(100);
    let with = air.picture();
    air.set_rays(0);
    let _ = air.picture();
    air.set_rays(100);
    let again = differ(&air.picture(), &with);
    assert_eq!(again, 0, "the first picture after the switch");
    let gained = |[x, y]: [f32; 2]| {
        let at = sun + Vec2::new(x, y) / 100.0;
        light_at(&with, at) - light_at(&without, at)
    };
    // In hundredths of the height of the picture. The pole is from 3 to 6 to the right.
    for away in [18.0, 26.0, 34.0] {
        let behind = gained([away, away * 0.4]);
        let past = gained([away, -away * 0.4]);
        assert!(
            past > behind + least,
            "{away} to the right it is {past} past the pole and {behind} behind it"
        );
    }
    // On the other side of the sun there is nothing of the pole, above as below.
    for away in [-12.0, -20.0] {
        let [above, below] = [-0.4, 0.4].map(|slope| gained([away, away.abs() * slope]));
        assert!(
            above > 4.0 && (above - below).abs() < 4.0,
            "{away} to the left it is {above} above and {below} below"
        );
    }
}

/// The sun shines between two walls into a box of dust, and a post stands between them. The camera looks across the beam.
fn light_in_fog_ends_where_a_shadow_begins(air: &mut Air) {
    let sun = air.sun();
    let across = sun.cross(Vec3::Y).normalize();
    let up = across.cross(sun).normalize();
    // Up in the picture is across the beam, and to the right it goes to the sun.
    let camera = Transform::default().looking_to(up, across);
    air.look(HIGH, camera.rotation);
    let middle = HIGH + up * 14.0;
    let turned = Transform::default().looking_to(sun, up).rotation;
    // The walls go along `up`, which is away from the camera.
    let block = |air: &mut Air, side: f32, half: f32| {
        let place = middle + sun * 9.0 + across * side;
        air.block(place, turned, Vec3::new(half, 6.0, 0.2))
    };
    let blocks = [(-6.0, 4.4), (0.0, 0.35), (6.0, 4.4)];
    let blocks = blocks.map(|(side, half)| block(air, side, half));
    let without = air.picture();
    air.set_fog("high");
    assert_eq!(differ(&air.picture(), &without), 0, "there is no fog yet");

    let fog = FogBox {
        place: middle,
        size: Vec3::splat(5.0),
        density: 0.2,
        colour: Vec3::ONE,
    };
    let fog = air.0.app.world_mut().spawn(fog).id();
    for word in ["high", "ultra"] {
        air.set_fog(word);
        let with = air.picture();
        // The height of the picture is 2 * 14 * tan(22.5 degrees) = 11.6 metres in the middle of the box.
        let light = |side: f32| {
            let at = Vec2::new(0.5 * aspect(), 0.5 - side / 11.6);
            light_at(&with, at) - light_at(&without, at)
        };
        let [beam, other] = [0.95, -0.95].map(light);
        let shades = [0.0, 2.1, -2.1].map(light);
        for shade in shades {
            assert!(
                shade < 2.0 && beam > shade + 10.0 && other > shade + 10.0,
                "{word}: {beam} and {other} in the beams, {shade} beside them"
            );
        }
    }
    air.set_fog("off");
    assert_eq!(differ(&air.picture(), &without), 0, "the fog is left");

    // Two plates that look to the camera. One stands before the fog, so nothing of the beam behind it is seen there. The other is in
    // the middle of the fog.
    let mut plate = |far: f32, side: f32| {
        let place = HIGH + up * far + across * side;
        air.block(place, turned, Vec3::new(0.45, 0.1, 0.45))
    };
    let plates = [plate(10.8, 0.95), plate(14.0, -0.95)];
    air.fog_is_as_exact(0.6);
    let before = |[x, y]: [u32; 2]| {
        let at = Vec2::new(0.5 * aspect(), 0.5 - 0.95 / 8.9) * height();
        // The half of the plate is 9 pixels.
        x.abs_diff(at.as_uvec2().x) <= 6 && y.abs_diff(at.as_uvec2().y) <= 6
    };
    air.set_fog("off");
    let without = air.picture();
    air.set_fog("high");
    let with = air.picture();
    let changed = differ_where(&with, &without, before);
    assert_eq!(changed, 0, "light before a wall in front of the fog");
    let far = differ_where(&with, &without, |place| !before(place));
    assert!(far > 5_000, "only {far} pixels have fog");

    // Nothing is remembered of another view, and nothing changes while nothing moves.
    let camera = *air.0.app.world().resource::<CameraState>();
    air.look(HIGH + up * 9.0, camera.rotation);
    assert!(differ(&air.picture(), &with) > 5_000);
    air.look(HIGH, camera.rotation);
    for _ in 0..2 {
        assert_eq!(differ(&air.picture(), &with), 0, "there is grain");
    }

    // The world has a quarter of the pixels, in the corner of the picture. The fog is there and as good, and nowhere else.
    let small = UVec2::from(SIZE) / 2;
    air.draw_the_world_with(Some(small));
    air.fog_is_as_exact(0.6);
    let with = air.picture();
    air.set_fog("off");
    let without = air.picture();
    let inside = |[x, y]: [u32; 2]| x < small.x && y < small.y;
    let [in_it, beside] = [true, false]
        .map(|is_meant| differ_where(&with, &without, |place| inside(place) == is_meant));
    assert!(
        in_it > 1_200 && beside == 0,
        "{in_it} in it, {beside} beside it"
    );
    air.draw_the_world_with(None);
    let world = air.0.app.world_mut();
    for one in blocks.into_iter().chain(plates).chain([fog]) {
        world.despawn(one);
    }
}

/// A wall stands askew in the middle of fog, and the sun is behind it. So all the fog before it is in its shadow, and what the
/// camera sees of it is not brighter than without the fog.
fn no_light_comes_through_a_wall(air: &mut Air) {
    let sun = air.sun();
    let camera = Transform::default().looking_to(sun, Vec3::Y);
    air.look(HIGH, camera.rotation);
    let middle = HIGH + sun * 8.0;
    let askew = camera.rotation * Quat::from_rotation_y(0.5);
    let wall = air.block(middle, askew, Vec3::new(3.0, 3.0, 0.1));
    let without = air.picture();
    let fog = FogBox {
        place: middle,
        size: Vec3::splat(12.0),
        density: 0.1,
        colour: Vec3::ONE,
    };
    let fog = air.0.app.world_mut().spawn(fog).id();
    // The wall is as high as nine tenths of the picture. These places are well inside of it.
    let [x, y] = [SIZE[0] / 2, SIZE[1] / 2];
    let on_the_wall = |place: [u32; 2]| place[0].abs_diff(x) < 40 && place[1].abs_diff(y) < 40;
    for word in ["high", "ultra"] {
        air.set_fog(word);
        let with = air.picture();
        let both = with.pixels().zip(without.pixels());
        let (mut brighter, mut beside) = (0, 0);
        for ((place, one), (_, other)) in both {
            let is_brighter = one.into_iter().zip(other).any(|(one, other)| one > other);
            if on_the_wall(place) {
                brighter += usize::from(is_brighter);
            } else {
                beside += usize::from(is_brighter);
            }
        }
        assert_eq!(brighter, 0, "{word}: light comes through the wall");
        assert!(beside > 5_000, "{word}: only {beside} pixels have light");
    }
    air.set_fog("off");
    let world = air.0.app.world_mut();
    world.despawn(wall);
    world.despawn(fog);
}

/// Without the real sky there is no sun in the picture and no shadow on the ground.
fn under_the_plain_sky_both_are_off(air: &mut Air) {
    let sun = air.sun();
    let camera = Transform::default().looking_to(sun, Vec3::Y);
    air.look(HIGH, camera.rotation);
    let half = Vec3::new(0.3, 5.0, 0.3);
    let pole = air.block(HIGH + sun * 20.0, camera.rotation, half);
    let fog = FogBox {
        place: HIGH + sun * 5.0,
        size: Vec3::splat(4.0),
        density: 0.2,
        colour: Vec3::ONE,
    };
    let fog = air.0.app.world_mut().spawn(fog).id();
    air.set_rays(100);
    air.set_fog("high");
    let _ = air.picture();
    let is_on = |air: &Air, name| air.0.app.world().resource::<Costs>().beside(name).is_some();
    let names = [GOD_RAYS.name(), VOLUMETRIC_LIGHTING.name()];
    assert_eq!(names.map(|name| is_on(air, name)), [true; 2]);
    // The names under which they are timed. Every machine has the time of the processor. It comes some frames after the
    // picture that it belongs to, and later on a slow machine.
    for pass in ["god_rays", "volumetric_lighting"] {
        let path = DiagnosticPath::from_components(["render", pass, "elapsed_cpu"]);
        let is_timed = (0..200).any(|_| {
            air.0.app.update();
            let store = air.0.app.world().resource::<DiagnosticsStore>();
            store.get(&path).is_some()
        });
        assert!(is_timed, "`{pass}` is no pass");
    }

    air.set(REAL.name(), SettingValue::Bool(false));
    let with = air.picture();
    assert_eq!(names.map(|name| is_on(air, name)), [false; 2]);
    air.set_rays(0);
    air.set_fog("off");
    assert_eq!(differ(&air.picture(), &with), 0, "there is a ray");
    air.set(REAL.name(), SettingValue::Bool(true));
    let world = air.0.app.world_mut();
    world.despawn(pole);
    world.despawn(fog);
}

struct Air(MadeUp);

impl Air {
    fn picture(&mut self) -> Picture {
        // The light follows the sky one frame later.
        self.0.app.update();
        self.0.picture()
    }

    /// Where the sun is at the time that was set last.
    fn sun(&mut self) -> Vec3 {
        self.0.app.update();
        let scene = self.0.app.world().resource::<Scene>();
        scene
            .frame()
            .sky
            .as_ref()
            .expect("the sky is real")
            .light
            .from
    }

    fn look(&mut self, place: Vec3, rotation: Quat) {
        let mut camera = self.0.app.world_mut().resource_mut::<CameraState>();
        (camera.place, camera.rotation) = (place, rotation);
    }

    /// Whether a pixel has one depth or several. The setting for it is one of another folder.
    fn sample(&mut self, samples: Msaa) {
        let world = self.0.app.world_mut();
        let mut cameras = world.query_filtered::<Entity, With<SceneCamera>>();
        let camera = cameras.single(world).expect("there is one camera");
        world.entity_mut(camera).insert(samples);
    }

    /// With how many pixels the world is drawn, when it is not as many as the picture has.
    fn draw_the_world_with(&mut self, size: Option<UVec2>) {
        let world = self.0.app.sub_app_mut(RenderApp).world_mut();
        let mut cameras = world.query_filtered::<Entity, With<ExtractedCamera>>();
        let camera = cameras.single(world).expect("there is one camera");
        let mut camera = world.entity_mut(camera);
        match size {
            Some(size) => camera.insert(MainPassResolutionOverride(size)),
            None => camera.remove::<MainPassResolutionOverride>(),
        };
    }

    fn set_rays(&mut self, strength: i64) {
        self.set(GOD_RAYS.name(), SettingValue::Integer(strength));
    }

    fn set_fog(&mut self, word: &str) {
        self.set(VOLUMETRIC_LIGHTING.name(), text(word));
    }

    /// With high and with ultra a pixel with fog is on average less than so many of the 255 steps of a screen from the exact
    /// picture.
    fn fog_is_as_exact(&mut self, most: f32) {
        self.set_fog("off");
        let without = self.picture();
        self.set_fog("high");
        self.0.app.insert_resource(Fineness::Pixels(256));
        let exact = self.picture();
        self.0.app.world_mut().remove_resource::<Fineness>();
        for word in ["high", "ultra"] {
            self.set_fog(word);
            let off = off(&self.picture(), &exact, &without);
            assert!(off < most, "{word} is {off} steps from the exact picture");
        }
    }

    fn set(&mut self, name: &str, value: SettingValue) {
        self.0.set(name, value).expect("it is a setting");
    }

    /// The rays are on, and those of the view before must not stay.
    fn nothing_changes_with_rays(&mut self) {
        let with = self.picture();
        self.set_rays(0);
        assert_eq!(differ(&self.picture(), &with), 0, "there is a ray");
        self.set_rays(100);
    }

    /// A black block, which hides the sun and has no light of its own.
    fn block(&mut self, place: Vec3, rotation: Quat, half: Vec3) -> Entity {
        let world = self.0.app.world_mut();
        let shape = Mesh::from(Cuboid::from_size(half * 2.0));
        let shape = world.resource_mut::<Assets<Mesh>>().add(shape);
        let black = StandardMaterial {
            base_color: Color::BLACK,
            perceptual_roughness: 1.0,
            reflectance: 0.0,
            ..StandardMaterial::default()
        };
        let black = world.resource_mut::<Assets<StandardMaterial>>().add(black);
        let place = Transform::from_translation(place).with_rotation(rotation);
        world
            .spawn((Mesh3d(shape), MeshMaterial3d(black), place))
            .id()
    }

    /// Where a direction is in the picture, in heights of it from the left and from the top.
    fn place_of(&self, direction: Vec3) -> Vec2 {
        let camera = self.0.app.world().resource::<CameraState>();
        let seen = camera.rotation.inverse() * direction;
        let half = (camera.field_of_view / 2.0).tan();
        let place = Vec2::new(seen.x, -seen.y) / -seen.z / half;
        (place + Vec2::new(aspect(), 1.0)) / 2.0
    }
}

/// The middle of red, green and blue of 5 by 5 pixels, as a screen gets them. The place is in heights of the picture.
fn light_at(picture: &Picture, place: Vec2) -> f32 {
    let height = f32::from(u16::try_from(SIZE[1]).expect("it is small"));
    let [x, y] = (place * height).as_uvec2().to_array();
    let near = picture
        .pixels()
        .filter(|([right, down], _)| right.abs_diff(x) <= 2 && down.abs_diff(y) <= 2);
    let (sum, count) = near.fold((0.0, 0.0), |(sum, count), (_, [red, green, blue, _])| {
        let all = f32::from(red) + f32::from(green) + f32::from(blue);
        (sum + all / 3.0, count + 1.0)
    });
    sum / count
}

/// How far the pixels with fog are from the exact picture on average, in the steps of a screen, of which each colour has 255.
fn off(picture: &Picture, exact: &Picture, without: &Picture) -> f32 {
    let exact = exact.pixels().zip(without.pixels());
    let with_fog = picture.pixels().zip(exact);
    let with_fog = with_fog.filter(|(_, (exact, without))| exact != without);
    let (sum, count) = with_fog.fold((0.0, 0.0), |(sum, count), ((_, one), ((_, exact), _))| {
        let parts = one.into_iter().zip(exact).take(3);
        let all: f32 = parts
            .map(|(one, exact)| f32::from(one.abs_diff(exact)))
            .sum();
        (sum + all / 3.0, count + 1.0)
    });
    assert!(count > 1_000.0, "only {count} pixels have fog");
    sum / count
}

/// How many pixels of these places are not the same to the last bit.
fn differ_where(one: &Picture, other: &Picture, is_meant: impl Fn([u32; 2]) -> bool) -> usize {
    let both = one.pixels().zip(other.pixels());
    both.filter(|((place, one), (_, other))| is_meant(*place) && one != other)
        .count()
}

fn height() -> f32 {
    f32::from(u16::try_from(SIZE[1]).expect("it is small"))
}

/// How much wider than high the picture is.
fn aspect() -> f32 {
    let [width, height] = SIZE.map(|side| f32::from(u16::try_from(side).expect("it is small")));
    width / height
}
