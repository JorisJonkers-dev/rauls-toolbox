// SPDX-License-Identifier: GPL-3.0-only

//! God rays and volumetric lighting, looked at in a picture. It is high above the land, where nothing is but what the test puts
//! there, and each check compares two pictures that differ in one thing only.

use bevy::asset::Assets;
use bevy::color::Color;
use bevy::diagnostic::{DiagnosticPath, DiagnosticsStore};
use bevy::ecs::entity::Entity;
use bevy::math::{Quat, Vec2, Vec3};
use bevy::mesh::{Mesh, Mesh3d};
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::shape::Cuboid;
use bevy::transform::components::Transform;
use nvengine_looks::Costs;
use nvengine_render::{CameraState, Scene};
use nvengine_render_wgpu::Picture;
use nvengine_settings::SettingValue;
use nvengine_sky::REAL;
use nvengine_testkit::places::Street;
use nvengine_wgpu_screen::air::{Fineness, FogBox, GOD_RAYS, VOLUMETRIC_LIGHTING};
use nvengine_wgpu_seam::CameraNeeds;

use crate::made_up::{MadeUp, looks};
use crate::{SIZE, differ, text};

/// The settings of another folder that change how the world is drawn.
const ANTI_ALIASING: &str = "graphics.anti-aliasing";
const RENDER_SCALE: &str = "graphics.render-scale";

/// Where the camera is.
const HIGH: Vec3 = Vec3::new(0.0, 300.0, 0.0);

/// All checks share one engine, because most of the time goes to its shaders.
pub fn drawn() {
    let mut air = Air(MadeUp::new(SIZE, &Street, looks));
    air.0.at(15, 0);
    let stands = *air.0.app.world().resource::<CameraState>();
    air.look(HIGH, Quat::IDENTITY);
    let _ = air.picture();
    // Only now, because more of the land is there after the camera was somewhere else.
    air.look(stands.place, stands.rotation);
    let first = air.picture();
    // Somebody else may need the depths too, and then they stay when the rays go.
    for (samples, depths) in [("off", false), ("msaa-4x", true)] {
        air.set(ANTI_ALIASING, text(samples));
        air.0.app.insert_resource(CameraNeeds {
            depths,
            ..CameraNeeds::default()
        });
        a_pole_throws_rays_away_from_the_sun(&mut air);
        light_in_fog_ends_where_a_shadow_begins(&mut air);
        no_light_comes_through_a_wall(&mut air);
    }
    air.set(ANTI_ALIASING, text("off"));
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
    // Also when the world has a quarter of the pixels and is scaled up afterwards.
    for scale in [100, 50] {
        air.scale(scale);
        rays_go_past_the_pole(air, place);
    }
    air.scale(100);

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

/// The lines from the sun that go through the pole are darker than those above it. The sun is at this place.
///
/// The rays are a hint and no more, so the numbers are small: past the pole a pixel gets 4 to 5 of the 255 steps of a screen, and
/// behind it 2 to 3. Two pictures without a ray are the same to the last bit, so 1 is already far from chance.
fn rays_go_past_the_pole(air: &mut Air, sun: Vec2) {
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
        // The picture has a quarter of the pixels, so the gain of a ray is measured to a quarter of the detail.
        assert!(
            past > behind + 0.5,
            "{away} to the right it is {past} past the pole and {behind} behind it"
        );
    }
    // On the other side of the sun there is nothing of the pole, above as below.
    for away in [-12.0, -20.0] {
        let [above, below] = [-0.4, 0.4].map(|slope| gained([away, away.abs() * slope]));
        assert!(
            above > 3.0 && (above - below).abs() < 1.0,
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
    // In the last one the world has a quarter of the pixels and is scaled up afterwards.
    for (word, scale) in [("high", 100), ("ultra", 100), ("high", 50)] {
        air.scale(scale);
        air.set_fog("off");
        let without = air.picture();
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
            // The fog takes away light of the sky behind it, and in a beam the sun gives a part of that back. At this hour that is
            // 9 to 12 of the 255 steps of a screen. Without a shadow it would be the same everywhere.
            assert!(
                shade < 2.0 && beam > shade + 6.0 && other > shade + 6.0,
                "{word}, {scale} percent: {beam} and {other} in the beams, {shade} beside them"
            );
        }
    }
    air.scale(100);
    air.set_fog("off");
    assert_eq!(differ(&air.picture(), &without), 0, "the fog is left");

    // Two plates that look to the camera. One stands before the fog, so nothing of the beam behind it is seen there. The other is in
    // the middle of the fog.
    let mut plate = |far: f32, side: f32| {
        let place = HIGH + up * far + across * side;
        air.block(place, turned, Vec3::new(0.45, 0.1, 0.45))
    };
    let plates = [plate(10.8, 0.95), plate(14.0, -0.95)];
    air.fog_is_as_exact(0.2);
    let plate = Vec2::new(0.5 * aspect(), 0.5 - 0.95 / 8.9) * height();
    let plate = plate.as_uvec2();
    // The half of the plate is 4 or 5 pixels.
    let before = |within: u32, [x, y]: [u32; 2]| x.abs_diff(plate.x) <= within && y.abs_diff(plate.y) <= within;
    air.set_fog("off");
    let without = air.picture();
    air.set_fog("high");
    let with = air.picture();
    let changed = differ_where(&with, &without, |place| before(3, place));
    assert_eq!(changed, 0, "light before a wall in front of the fog");
    let far = differ_where(&with, &without, |place| !before(3, place));
    assert!(far > 1_250, "only {far} pixels have fog");

    // Nothing is remembered of another view, and nothing changes while nothing moves.
    let camera = *air.0.app.world().resource::<CameraState>();
    air.look(HIGH + up * 9.0, camera.rotation);
    assert!(differ(&air.picture(), &with) > 1_250);
    air.look(HIGH, camera.rotation);
    for _ in 0..2 {
        assert_eq!(differ(&air.picture(), &with), 0, "there is grain");
    }

    // With a quarter of the pixels the fog is as good, and still nothing of it is seen on the plate in front of it.
    air.scale(50);
    air.fog_is_as_exact(0.2);
    let with = air.picture();
    air.set_fog("off");
    let without = air.picture();
    // The smaller world is drawn to half of this again and scaled up, which smears the edge of the plate by a pixel.
    let changed = differ_where(&with, &without, |place| before(2, place));
    assert_eq!(changed, 0, "light before a wall in a smaller world");
    let far = differ_where(&with, &without, |place| !before(2, place));
    assert!(far > 1_250, "only {far} pixels of a smaller world have fog");
    air.scale(100);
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
    let on_the_wall = |place: [u32; 2]| place[0].abs_diff(x) < 20 && place[1].abs_diff(y) < 20;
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
        // Fog also takes light away, so only the pixels close to the sun become brighter. There were 3,470 at twice this size.
        assert!(beside > 500, "{word}: only {beside} pixels have light");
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

    /// With how many percent of the pixels along each side the world is drawn.
    fn scale(&mut self, percent: i64) {
        self.set(RENDER_SCALE, SettingValue::Integer(percent));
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
