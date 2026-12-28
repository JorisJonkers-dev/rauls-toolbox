// SPDX-License-Identifier: GPL-3.0-only

//! The steps with a real sky. Each leaves the plain one.
//!
//! Where a thing has to be comes from the almanac, whose own tests compare it with tables of NASA.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::camera::{Camera3d, Hdr};
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::image::{CompressedImageFormats, Image, ImageSampler, ImageType};
use bevy::math::{DMat3, DVec3, Quat, Vec2, Vec3};
use bevy::render::view::ColorGrading;
use bevy::transform::components::Transform;
use nvengine_render::place::FogState;
use nvengine_render::{CameraState, MilkyWayState, Sky, SkyState, StarState};
use nvengine_render_wgpu::Picture;
use nvengine_settings::{SettingKey, Settings};
use nvengine_sky::{
    Civil, GALAXY, MILKY_WAY_MAP, MOON_MAP, MOON_SIZE, PLACE, PLACES, REAL, STARS, SUN_SIZE,
    SkyTime,
};
use nvplay_contract::describe::SettingValue;
use nvsim_almanac::{Moment, Moon, refracted, turn};

use super::light::{self, is, light_at, numbers, place};
use super::{BOARD, BOX, HEIGHT, POST, Shown, WIDTH, moon, seen};

impl Shown {
    pub fn set(&mut self, name: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
    }

    pub fn real_sky(&mut self, on: bool) {
        self.set(REAL.name(), SettingValue::Bool(on));
    }

    /// The real sky at a place and a time, and that of the almanac.
    pub fn sky_at(&mut self, place: usize, civil: Civil) -> nvsim_almanac::Sky {
        let (name, place) = PLACES[place];
        self.set(PLACE.name(), SettingValue::Text(name.to_owned()));
        self.app.insert_resource(SkyTime(Some(civil)));
        self.real_sky(true);
        nvsim_almanac::Sky::at(civil, place)
    }

    /// Whether the camera has a picture with light that is brighter than white, as in a place of a game.
    pub fn keeps_what_is_bright(&mut self, keeps: bool) {
        let world = self.app.world_mut();
        let mut eyes = world.query_filtered::<Entity, With<Camera3d>>();
        let eye = eyes.single(world).unwrap();
        let mut eye = world.entity_mut(eye);
        if keeps {
            eye.insert(Hdr);
        } else {
            eye.remove::<Hdr>();
        }
    }

    /// The radius of the sun or the moon as it is drawn, from the real one.
    #[allow(clippy::cast_possible_truncation, reason = "it is a small angle")]
    #[allow(clippy::cast_precision_loss, reason = "it is at most 10")]
    fn drawn(&self, radius: f64, size: SettingKey<i64>) -> f32 {
        let times: i64 = self.app.world().resource::<Settings>().get(size);
        assert!(times > 1, "it is drawn larger");
        radius as f32 * times as f32
    }

    /// The real sky as the scene has it. Then it is off, and a step can show a sky of its own.
    pub fn take_sky(&mut self) -> Arc<SkyState> {
        self.app.update();
        let sky = self.app.world().resource::<Sky>().0.clone();
        self.real_sky(false);
        self.app.update();
        sky.unwrap()
    }
}

pub fn civil(year: i32, month: u8, day: u8, hour: f64) -> Civil {
    Civil::new(year, month, day, hour * 3600.0).unwrap()
}

/// Between the horizon and the sky above it the fog has no edge, as a bank of clouds would have: at no hour, to no side, and with a
/// fog that is darker than the sky as with one that is lighter. The hour before the sun is down is the hardest, because its sky is
/// the brightest one over a fog that is dark already.
pub fn no_bank_at_the_horizon(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    // Thin and thick ones. The thinnest of the games lies in the last three degrees, and there a corner is no edge any more.
    let fogs = [
        (0.0, 1500.0, 0.8),
        (0.0, 2857.0, 0.6),
        (-107.0, 4286.0, 0.2),
        (0.0, 229.0, 0.4),
    ];
    let colours = [Vec3::new(0.05, 0.03, 0.04), Vec3::new(0.9, 0.7, 0.5)];
    for hour in [6.3, 9.0, 13.0, 16.9, 17.3, 17.5, 17.8, 23.0] {
        let real = shown.sky_at(0, civil(2281, 10, 19, hour));
        let sun = DVec3::from_array(real.sun.direction).as_vec3();
        for turn in [0.2_f32, 3.0] {
            let side = Quat::from_rotation_y(turn) * Vec3::new(sun.x, 0.0, sun.z).normalize();
            let at = |degrees: f32| {
                side * degrees.to_radians().cos() + Vec3::Y * degrees.to_radians().sin()
            };
            let camera = looks(at(7.0), 0.35);
            shown.app.insert_resource(camera);
            // From just above the horizon up to 13 degrees, one after the other.
            let up = |picture: &Picture| {
                [
                    0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5, 10.5, 11.5, 12.5,
                ]
                .map(|degrees| {
                    numbers(light_at(
                        picture,
                        &camera,
                        camera.place + at(degrees) * 10.0,
                    ))
                    .y
                })
            };
            // How much the way up bends at its sharpest place, in the numbers of a screen, because those are what an eye sees.
            let corner = |light: &[f32]| {
                light
                    .windows(3)
                    .map(|three| (three[0] - 2.0 * three[1] + three[2]).abs())
                    .fold(0.0, f32::max)
            };
            place(shown).fog = None;
            let clear = up(&shown.picture());
            for colour in colours {
                let most = clear
                    .iter()
                    .map(|number| (number - numbers(colour).y).abs())
                    .fold(0.0, f32::max);
                for (near, far, power) in fogs {
                    place(shown).fog = Some(FogState {
                        colour,
                        near,
                        far,
                        power,
                        end: None,
                    });
                    let foggy = up(&shown.picture());
                    let sharp = (corner(&foggy) - corner(&clear)) / most;
                    assert!(
                        sharp < 0.1,
                        "{hour} o'clock, {turn} beside the sun, the fog {colour} to {far}: {sharp} in {foggy:?}"
                    );
                }
            }
        }
    }
    place(shown).fog = None;
    shown.app.insert_resource(before);
    shown.real_sky(false);
}

/// A camera far above the world that looks past this direction, so that it is not in the middle.
fn beside(direction: Vec3, field_of_view: f32) -> CameraState {
    let ahead = Transform::default().looking_to(direction, Vec3::Y);
    let aside = ahead.rotation * Vec3::new(0.2, -0.15, 0.0) * field_of_view;
    CameraState {
        place: Vec3::Y * 500.0,
        rotation: ahead.looking_to(direction + aside, Vec3::Y).rotation,
        field_of_view,
    }
}

/// How bright each pixel is, from 0 to 1 and as an amount of light, with the place of its middle.
fn light(picture: &Picture) -> Vec<(Vec2, f32)> {
    let linear = |byte: u8| {
        let part = f32::from(byte) / 255.0;
        if part <= 0.04045 {
            part / 12.92
        } else {
            ((part + 0.055) / 1.055).powf(2.4)
        }
    };
    let pixels = picture.pixels().map(|([x, y], [r, g, b, _])| {
        #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
        let place = Vec2::new(x as f32, y as f32) + 0.5;
        (place, (linear(r) + linear(g) + linear(b)) / 3.0)
    });
    pixels.collect()
}

/// How many pixels the picture has for a radian in its middle.
#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
fn pixels_per_radian(camera: &CameraState) -> f32 {
    HEIGHT as f32 / 2.0 / (camera.field_of_view / 2.0).tan()
}

pub fn off_again(shown: &mut Shown) {
    let before = shown.picture();
    shown.sky_at(0, civil(2281, 10, 19, 13.0));
    let real = shown.picture();
    assert_ne!(real, before);
    shown.real_sky(false);
    assert_eq!(shown.picture(), before);
}

/// What there is to see at one time.
#[derive(Clone, Copy, PartialEq)]
enum See {
    Sun,
    Moon,
    Star,
}

/// By day, at dusk and at night, at both places.
pub fn bodies(shown: &mut Shown) {
    use See::{Moon, Star, Sun};
    let before = *shown.app.world().resource::<CameraState>();
    let times: [(usize, Civil, &[See]); 6] = [
        (0, civil(2281, 10, 19, 13.0), &[Sun, Moon]),
        (0, civil(2281, 10, 19, 17.6), &[Moon, Star]),
        (0, civil(2281, 10, 27, 22.0), &[Moon, Star]),
        (1, civil(2277, 8, 19, 8.0), &[Sun, Moon]),
        (1, civil(2277, 8, 22, 19.6), &[Star]),
        (1, civil(2277, 8, 19, 23.0), &[Moon, Star]),
    ];
    for (place, time, there) in times {
        let real = shown.sky_at(place, time);
        let up = |direction: [f64; 3]| {
            let direction = DVec3::from_array(refracted(direction)).as_vec3();
            (direction.y > 0.05).then_some(direction)
        };
        let sun = up(real.sun.direction);
        assert_eq!(sun.is_some(), there.contains(&Sun), "{time:?}");
        if let Some(sun) = sun {
            let radius = shown.drawn(real.sun.angular_radius, SUN_SIZE);
            find_sun(shown, sun, radius);
        }
        let moon = up(real.moon.body.direction);
        assert_eq!(moon.is_some(), there.contains(&Moon), "{time:?}");
        if let Some(direction) = moon {
            let radius = shown.drawn(real.moon.body.angular_radius, MOON_SIZE);
            find_moon(shown, direction, radius, &real.moon);
        }
        let stars = nvsim_almanac::stars(time.year());
        let stars = stars.filter_map(|star| {
            // Not a low one, whose light the air takes.
            let direction = up(turn(&real.from_stars, star.direction))?;
            (direction.y > 0.3).then_some((direction, star.magnitude))
        });
        let brightest = stars.min_by(|one, other| one.1.total_cmp(&other.1));
        find_star(shown, brightest.unwrap().0, there.contains(&Star));
    }
    shown.app.insert_resource(before);
    shown.real_sky(false);
}

/// A camera that keeps what is brighter than white has a sun that is far brighter and a moon that is a little so, and the same
/// air. Without it the picture is as before to the last bit.
pub fn brighter_than_white(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    // A picture has nothing above white, so what was kept is looked at so many stops darker.
    let kept = |shown: &mut Shown, darker: Option<f32>| {
        let world = shown.app.world_mut();
        let mut eyes = world.query_filtered::<Entity, With<Camera3d>>();
        let eye = eyes.single(world).unwrap();
        let mut grading = ColorGrading::default();
        let mut eye = world.entity_mut(eye);
        if let Some(stops) = darker {
            grading.global.exposure = -stops;
            eye.insert((Hdr, Tonemapping::Linear, grading));
        } else {
            eye.remove::<Hdr>();
            eye.insert((Tonemapping::None, grading));
        }
        shown.picture()
    };
    for (time, is_sun) in [
        (civil(2281, 10, 19, 16.4), true),
        (civil(2281, 10, 27, 22.0), false),
    ] {
        let real = shown.sky_at(0, time);
        let (direction, radius, stops) = if is_sun {
            let radius = shown.drawn(real.sun.angular_radius, SUN_SIZE);
            (real.sun.direction, radius, 4.0)
        } else {
            let moon = &real.moon.body;
            let radius = shown.drawn(moon.angular_radius, MOON_SIZE);
            (moon.direction, radius, 1.0)
        };
        let direction = DVec3::from_array(refracted(direction)).as_vec3();
        let camera = beside(direction, 9.0 * radius);
        shown.app.insert_resource(camera);
        let cut = kept(shown, None);
        let [same, darker] = [0.0, stops].map(|stops| kept(shown, Some(stops)));
        assert_eq!(kept(shown, None), cut, "{time:?}");

        let at = seen(&camera, camera.place + direction);
        let radius = radius * pixels_per_radian(&camera);
        let pictures = [&cut, &same, &darker].map(light);
        let (mut of_the_disc, mut on_a_screen) = (0.0, 0.0);
        for (((place, cut), (_, same)), (_, darker)) in
            pictures[0].iter().zip(&pictures[1]).zip(&pictures[2])
        {
            let far = place.distance(at);
            let kept = darker * stops.exp2();
            if far > radius + 1.5 {
                // One step of a screen is less than this.
                assert!((same - cut).abs() < 0.01, "{place} {cut} {same}");
            } else if is_sun && far < 0.8 * radius {
                assert!(kept > 5.0, "{place} is {kept} times as bright as white");
            } else if !is_sun && *cut < 0.9 {
                of_the_disc += kept;
                on_a_screen += cut;
            }
        }
        let moon = of_the_disc / on_a_screen;
        assert!(is_sun || (moon > 1.05 && moon < 1.15), "{moon}");
    }
    let world = shown.app.world_mut();
    let mut eyes = world.query_filtered::<Entity, With<Camera3d>>();
    let eye = eyes.single(world).unwrap();
    world.entity_mut(eye).insert(Hdr);
    shown.app.insert_resource(before);
    shown.real_sky(false);
}

/// The white disc is as wide as the sun and around its middle.
fn find_sun(shown: &mut Shown, direction: Vec3, radius: f32) {
    let camera = beside(direction, 9.0 * radius);
    shown.app.insert_resource(camera);
    let light = light(&shown.picture());
    let disc = light.iter().filter(|(_, light)| *light > 0.99);
    let (sum, count) = disc.fold((Vec2::ZERO, 0.0), |(sum, count), (place, _)| {
        (sum + place, count + 1.0)
    });
    let (middle, at) = (sum / count, seen(&camera, camera.place + direction));
    assert!(middle.distance(at) < 1.0, "{middle} {at}");
    let wide = (count / std::f32::consts::PI).sqrt();
    let right = radius * pixels_per_radian(&camera);
    assert!((wide - right).abs() < 1.0, "{wide} {right}");
}

/// What is brighter than the air next to the moon is as large a part of its disc as the almanac says.
#[allow(clippy::cast_possible_truncation, reason = "it is a small angle")]
#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
fn find_moon(shown: &mut Shown, direction: Vec3, radius: f32, real: &Moon) {
    let camera = beside(direction, 4.5 * radius);
    shown.app.insert_resource(camera);
    let light = light(&shown.picture());
    let at = seen(&camera, camera.place + direction);
    let radius = radius * pixels_per_radian(&camera);
    // Close to it, where the air is the same. A star is a few pixels of many.
    let beside = light.iter().filter(|(place, _)| {
        let far = place.distance(at);
        far > radius + 1.0 && far < 1.3 * radius
    });
    let mut beside: Vec<f32> = beside.map(|(_, light)| *light).collect();
    beside.sort_unstable_by(f32::total_cmp);
    let air = beside[beside.len() * 19 / 20];
    let light = light
        .iter()
        .filter(|(place, _)| place.distance(at) < radius + 1.0);
    // By day the moon is pale, and at night its dark side has a faint light.
    let more = if air > 0.1 { 0.01 } else { 0.02 };
    let brighter = light.filter(|(_, light)| *light > air + more);
    let part = brighter.count() as f32 / (radius * radius * std::f32::consts::PI);
    let lit = real.lit as f32;
    assert!(part > lit - 0.1 && part < lit + 0.03, "{part} {lit}");
}

/// The star is the brightest thing where it has to be, or there is none because it is day.
fn find_star(shown: &mut Shown, direction: Vec3, is_seen: bool) {
    let camera = beside(direction, 0.04);
    shown.app.insert_resource(camera);
    let light = light(&shown.picture());
    let at = seen(&camera, camera.place + direction);
    let brightest = light.iter().max_by(|one, other| one.1.total_cmp(&other.1));
    let brightest = brightest.unwrap();
    let faintest = light.iter().map(|(_, light)| *light).fold(1.0, f32::min);
    if is_seen {
        assert!(brightest.0.distance(at) < 1.5, "{brightest:?} {at}");
        assert!(brightest.1 > faintest + 0.05, "{brightest:?} {faintest}");
    } else {
        assert!(brightest.1 < faintest + 0.05, "{brightest:?} {faintest}");
    }
}

/// With the stars at 100 percent a bright one is about as wide as a faint one, and with more it is much wider.
pub fn width_of_stars(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let to = Vec3::new(0.0, 0.8, 0.6);
    let camera = CameraState {
        place: Vec3::Y * 500.0,
        rotation: Transform::default().looking_to(to, Vec3::Y).rotation,
        field_of_view: 0.2,
    };
    let middle = seen(&camera, camera.place + to);
    let widths = [100, 200].map(|percent| {
        shown.set(STARS.name(), SettingValue::Integer(percent));
        // The moon is down.
        shown.sky_at(0, civil(2281, 10, 31, 19.0));
        let mut sky = SkyState::clone(&shown.take_sky());
        shown.app.insert_resource(camera);
        sky.stars = [].into();
        sky.milky_way.light = Vec3::ZERO;
        [0.0, 5.0].map(|magnitude| {
            for (number, planet) in sky.planets.iter_mut().enumerate() {
                *planet = StarState {
                    direction: if number == 0 { to } else { Vec3::NEG_Y },
                    magnitude,
                    colour: Vec3::ONE,
                };
            }
            shown.app.insert_resource(Sky(Some(Arc::new(sky.clone()))));
            let light = light(&shown.picture());
            let near = light.iter().filter(|(at, _)| at.distance(middle) < 20.0);
            let near: Vec<f32> = near.map(|(_, light)| *light).collect();
            let air = near.iter().copied().fold(1.0, f32::min);
            let most = near.iter().copied().fold(0.0, f32::max);
            // The pixels that one with the light of its middle all over would have.
            near.iter().map(|light| light - air).sum::<f32>() / (most - air)
        })
    });
    let [[bright, faint], [wide, still_faint]] = widths;
    assert!(faint > 2.0 && bright < 2.0 * faint, "{widths:?}");
    assert!(wide > 2.5 * bright, "{widths:?}");
    assert!(still_faint < 1.6 * faint, "{widths:?}");
    shown.app.insert_resource(Sky(None));
    shown.app.insert_resource(before);
}

/// A star goes out where the moon is, on its dark side too, and so does the Milky Way. The dark side is a
/// little brighter than the sky. It goes out behind a thing of the world as well.
pub fn hidden(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    shown.sky_at(0, civil(2281, 10, 19, 19.0));
    let night = shown.take_sky();
    let moon = night.moon;
    assert!(moon.direction.y > 0.05);
    // Half a radius from the middle, away from the sun.
    let to_sun = moon.to_sun - moon.direction * moon.direction.dot(moon.to_sun);
    let aside = to_sun.normalize() * moon.radius;
    let star = |radii: f32| StarState {
        direction: (moon.direction + aside * radii).normalize(),
        magnitude: 0.0,
        colour: Vec3::ONE,
    };
    let camera = CameraState {
        place: Vec3::Y * 500.0,
        rotation: Transform::default()
            .looking_to(moon.direction, Vec3::Y)
            .rotation,
        field_of_view: 4.5 * moon.radius,
    };
    shown.app.insert_resource(camera);
    let mut show = |planet: StarState, band: f32| {
        let mut planets = night.planets.map(|_| star(-1000.0));
        planets[0] = planet;
        let sky = SkyState {
            planets,
            // No other one, which could be close to the moon by chance.
            stars: [].into(),
            milky_way: MilkyWayState {
                light: Vec3::splat(band),
                ..night.milky_way
            },
            ..SkyState::clone(&night)
        };
        shown.app.insert_resource(Sky(Some(Arc::new(sky))));
        light(&shown.picture())
    };
    let near = |light: &[(Vec2, f32)], radii: f32| {
        let at = seen(&camera, camera.place + star(radii).direction);
        let near = light.iter().filter(|(place, _)| place.distance(at) < 3.0);
        near.map(|(_, light)| *light).fold(0.0, f32::max)
    };
    let behind = show(star(-0.5), 0.0);
    let band = show(star(-0.5), 1.0);
    let next_to_it = show(star(-1.5), 0.0);
    assert!(near(&next_to_it, -1.5) > 0.3);
    assert!(near(&behind, -0.5) < 0.1);
    // Without a star in either place, the dark side is brighter than the air.
    assert!(near(&behind, -0.5) > near(&behind, -1.5) + 0.002);
    // On this evening the moon is in the band of the Milky Way, and hides a part of it.
    assert!(near(&band, -1.5) > near(&behind, -1.5) + 0.02);
    assert!((near(&band, -0.5) - near(&behind, -0.5)).abs() < 0.002);
    // The same star, with the blue post in front of it and with nothing.
    let star = star(-1.5).direction;
    let mut in_the_middle = |place: Vec3| {
        let camera = CameraState {
            place,
            rotation: Transform::default().looking_to(star, Vec3::Y).rotation,
            field_of_view: 0.2,
        };
        shown.app.insert_resource(camera);
        let light = light(&shown.picture());
        let at = seen(&camera, place + star);
        let near = light.iter().filter(|(place, _)| place.distance(at) < 3.0);
        near.map(|(_, light)| *light).fold(0.0, f32::max)
    };
    assert!(in_the_middle(Vec3::Y * 500.0) > 0.3);
    assert!(in_the_middle(POST.middle - star * 3.0) < 0.1);
    shown.app.insert_resource(Sky(None));
    shown.app.insert_resource(before);
}

/// The post throws a shadow away from the sun, and at night away from the moon. It is as long as their height
/// says, and there is none when both are down.
pub fn shadows(shown: &mut Shown) {
    /// The longest shadow that the picture has room for, in metres.
    const MOST: f32 = 6.0;
    let before = *shown.app.world().resource::<CameraState>();
    // These would hide a part of it, or throw one of their own there.
    for thing in [BOX, BOARD] {
        shown.send(thing.moved_to(Vec3::new(-5.0, -5.0, 5.0)));
    }
    shown.pass(Duration::from_millis(50));
    // Straight down, with north at the top.
    let camera = CameraState {
        place: Vec3::new(POST.middle.x, 20.0, 0.0),
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        field_of_view: 0.5,
    };
    shown.app.insert_resource(camera);
    // How bright the ground is, in a circle of three pixels.
    let ground = |picture: &Picture, place: Vec3| {
        let at = seen(&camera, place);
        let near = picture.pixels().filter(|([x, y], _)| {
            #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
            let middle = Vec2::new(*x as f32, *y as f32) + 0.5;
            middle.distance(at) < 1.5
        });
        let near: Vec<f32> = near.map(|(_, colour)| f32::from(colour[1])).collect();
        #[allow(clippy::cast_precision_loss, reason = "there are a few")]
        let count = near.len() as f32;
        near.iter().sum::<f32>() / count
    };
    let pixel = 20.0 / pixels_per_radian(&camera);
    let foot = Vec3::new(POST.middle.x, 0.0, POST.middle.z);
    let around = |picture: &Picture| {
        let sides = [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z];
        let lights = sides.map(|side| ground(picture, foot + side * 1.5));
        let most = lights.into_iter().fold(0.0, f32::max);
        // Two colours make the squares of the ground. The darker one has a sixth less in the bytes of the picture, also
        // in a dark night. A shadow has far less.
        (
            most,
            lights.into_iter().fold(f32::MAX, f32::min) > 0.7 * most,
        )
    };
    let mut sides = Vec::new();
    for (day, hour) in [
        (19, 9.0),
        (19, 11.6),
        (19, 15.0),
        // The moon, almost full, in the east and in the west.
        (27, 20.5),
        (28, 4.0),
    ] {
        let sky = shown.sky_at(0, civil(2281, 10, day, hour));
        let [sun, moon] = [sky.sun.direction, sky.moon.body.direction];
        let from = if sun[1] > 0.0 { sun } else { moon };
        let from = DVec3::from_array(refracted(from)).as_vec3();
        let side = Vec3::new(from.x, 0.0, from.z).normalize();
        let picture = shown.picture();
        let (light, _) = around(&picture);
        assert!(light > 40.0, "{day}, {hour}: the ground is seen, {light}");
        let is_dark = |far: f32| ground(&picture, foot - side * far) < 0.75 * light;
        // The post is two metres high, and the shadow ends with that of the farthest edge of its top. A
        // little outside of the post it begins.
        let edge = 0.2 / side.x.abs().max(side.z.abs());
        let long = 2.0 * from.with_y(0.0).length() / from.y + edge;
        assert!(long < MOST, "{day}, {hour}: {long} does not fit");
        assert!(!is_dark(-edge - 3.0 * pixel), "{day}, {hour}");
        let mut end = edge + 3.0 * pixel;
        while end < MOST + 1.0 && is_dark(end) {
            end += pixel / 2.0;
        }
        let off = (end - long) / pixel;
        assert!(
            off.abs() < 4.0,
            "{day}, {hour}: {end} for {long}, {off} pixels"
        );
        sides.push(side);
    }
    // They turned with the hours.
    assert!(sides[0].distance(sides[2]) > 1.0 && sides[3].distance(sides[4]) > 1.0);
    // Neither of them is up.
    shown.sky_at(0, civil(2281, 10, 19, 23.5));
    let (light, same) = around(&shown.picture());
    assert!(light > 8.0 && same, "{light}");
    // The plain sky throws none either.
    shown.real_sky(false);
    assert!(around(&shown.picture()).1);
    shown.app.insert_resource(before);
}

/// The brightest part of the band is where the almanac has the middle of the galaxy, another galaxy is in its
/// place, and what is far from the band is dark. When the moon is up, less of it is seen.
pub fn milky_way(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    // Four degrees south of the middle of the galaxy, where no dust is in front of it, and next to it.
    let at = |longitude: f64, latitude: f64| {
        let (longitude, latitude) = (longitude.to_radians(), latitude.to_radians());
        let place = DVec3::new(
            longitude.cos() * latitude.cos(),
            longitude.sin() * latitude.cos(),
            latitude.sin(),
        );
        // From the rows to the frame of the stars.
        (DMat3::from_cols_array_2d(&GALAXY) * place).to_array()
    };
    let mut middle = |day: u8, hour: f64, place: [f64; 3]| {
        let sky = shown.sky_at(0, civil(2281, 10, day, hour));
        let to = DVec3::from_array(refracted(turn(&sky.from_stars, place))).as_vec3();
        assert!(to.y > 0.1, "{to}");
        shown.app.insert_resource(CameraState {
            place: Vec3::Y * 500.0,
            rotation: Transform::default().looking_to(to, Vec3::Y).rotation,
            field_of_view: 0.05,
        });
        let mut light = light(&shown.picture());
        // The middle one of all pixels, so that no star counts.
        let half = light.len() / 2;
        light
            .select_nth_unstable_by(half, |one, other| one.1.total_cmp(&other.1))
            .1
            .1
    };
    // On the evening of the 31st the moon is down, and on that of the 28th it is up and almost full.
    let [dark, moonlit] = [31, 28].map(|day| {
        let band = middle(day, 18.5, at(1.5, -4.0));
        let next =
            [(60.0, 45.0), (60.0, -45.0)].map(|(east, north)| middle(day, 18.5, at(east, north)));
        (band, next[0].max(next[1]))
    });
    assert!(dark.0 > 5.0 * dark.1, "{dark:?}");
    assert!(
        moonlit.0 - moonlit.1 < 0.35 * (dark.0 - dark.1),
        "{moonlit:?} {dark:?}"
    );
    // The band is much alike on both sides of its middle. The galaxy in Andromeda is only on one.
    let andromeda = middle(31, 18.5, at(121.17, -21.57));
    let beside = middle(31, 18.5, at(121.17, -28.0));
    assert!(andromeda > 1.5 * beside, "{andromeda} {beside}");
    shown.real_sky(false);
    shown.app.insert_resource(before);
}

/// Straight up a thin fog changes next to nothing, and a thick one hides all of the sky with its stars.
pub fn in_the_fog(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    // One that is brighter than the sky, so it hides as much of it as a lit hill would have before itself.
    let colour = Vec3::new(0.9, 0.7, 0.5);
    let of = |far: f32| FogState {
        colour,
        near: 0.0,
        far,
        power: 1.0,
        end: None,
    };
    // By day, and in a night without a moon.
    for time in [civil(2281, 10, 19, 13.0), civil(2281, 10, 12, 23.0)] {
        shown.sky_at(0, time);
        for (degrees, share) in [
            // Straight up one looks through 150 of 4000 metres, and so high up a thin fog is thinner still.
            (89.0_f32, 0.0014),
            // Twice as long a way, of which there is a little more than half.
            (30.0, 0.0405),
            (0.0, 1.0),
        ] {
            let up = degrees.to_radians();
            // To the north, where the sun never is.
            let camera = looks(Vec3::new(0.0, up.sin(), -up.cos()), 0.5);
            shown.app.insert_resource(camera);
            let clear = shown.picture();
            place(shown).fog = Some(of(4000.0));
            let thin = shown.picture();
            place(shown).fog = Some(of(100.0));
            let thick = shown.picture();
            place(shown).fog = None;
            let [clear, thin] = [clear, thin].map(|picture| ahead(&picture, &camera));
            is(thin, light::in_the_fog(clear, colour, share));
            for (_, [r, g, b, _]) in thick.pixels() {
                is(LinearRgba::from(Srgba::rgb_u8(r, g, b)).to_vec3(), colour);
            }
        }
    }
    shown.app.insert_resource(before);
    shown.real_sky(false);
}

/// The land far away has the colour of the fog, so a hill there has an edge as soon as the sky right above the horizon has another
/// one. It has none, at any hour, to any side, and in fogs as near and as far, and as even and as uneven, as those of the games:
/// claim C39 of `specs/weather/weather-climate-and-day.md`.
pub fn fog_at_the_horizon(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let fogs = [
        (-107.0, 4286.0, 0.2),
        (57.0, 4286.0, 1.0),
        (0.0, 229.0, 0.4),
    ];
    // One that is darker than every sky by day, and lighter than every one at night.
    let colour = Vec3::new(0.05, 0.03, 0.04);
    for hour in [6.3, 9.0, 13.0, 16.9, 17.5, 23.0] {
        let real = shown.sky_at(0, civil(2281, 10, 19, hour));
        let sun = DVec3::from_array(real.sun.direction).as_vec3();
        // Beside the sun, where the glow of the evening is, and away from it.
        for turn in [0.2_f32, 3.0] {
            let side = Quat::from_rotation_y(turn) * Vec3::new(sun.x, 0.0, sun.z).normalize();
            let camera = looks((side + Vec3::Y * 0.3_f32.to_radians()).normalize(), 0.1);
            shown.app.insert_resource(camera);
            for (near, far, power) in fogs {
                place(shown).fog = Some(FogState {
                    colour,
                    near,
                    far,
                    power,
                    end: None,
                });
                is(ahead(&shown.picture(), &camera), colour);
            }
        }
    }
    place(shown).fog = None;
    shown.app.insert_resource(before);
    shown.real_sky(false);
}

/// A camera far above the world that looks there.
pub fn looks(to: Vec3, field_of_view: f32) -> CameraState {
    CameraState {
        place: Vec3::Y * 500.0,
        rotation: Transform::default().looking_to(to, Vec3::Y).rotation,
        field_of_view,
    }
}

/// What is in the middle of its picture.
pub fn ahead(picture: &Picture, camera: &CameraState) -> Vec3 {
    let there = camera.place + camera.rotation * Vec3::NEG_Z * 10.0;
    light_at(picture, camera, there)
}

/// With another file for the moon or for the Milky Way the picture is another one, and with the first file
/// it is the first one again.
pub fn other_maps(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    shown.sky_at(0, civil(2281, 10, 28, 21.0));
    let mut sky = SkyState::clone(&shown.take_sky());
    sky.milky_way.light = Vec3::ONE;
    shown.app.insert_resource(CameraState {
        place: Vec3::Y * 500.0,
        rotation: Transform::default()
            .looking_to(sky.moon.direction, Vec3::Y)
            .rotation,
        field_of_view: 4.0 * sky.moon.radius,
    });
    let mut show = |moon: &'static [u8], milky_way: &'static [u8]| {
        let mut sky = sky.clone();
        (sky.moon.map, sky.milky_way.map) = (moon, milky_way);
        shown.app.insert_resource(Sky(Some(Arc::new(sky))));
        shown.picture()
    };
    // Each is a picture of a whole ball, so one can stand in for the other.
    let first = show(MOON_MAP, MILKY_WAY_MAP);
    let (moon, milky_way) = (show(MILKY_WAY_MAP, MILKY_WAY_MAP), show(MOON_MAP, MOON_MAP));
    assert_ne!(moon, first);
    assert_ne!(milky_way, first);
    assert_ne!(moon, milky_way);
    assert_eq!(show(MOON_MAP, MILKY_WAY_MAP), first);
    shown.app.insert_resource(Sky(None));
    shown.app.insert_resource(before);
}

/// A row of NASA's table of the moon in 2021: the hours since the year began, the lit part in percent, the
/// diameter in seconds of arc, the place on the moon under the earth and that under the sun (east and
/// north, in degrees), and how far the north pole of the moon leans to the east.
struct Row(f64, f32, f32, [f32; 2], [f32; 2], f32);

/// One hour of each month, from `mooninfo_2021.json` of the page "Moon Phase and Libration, 2021" of
/// NASA's Scientific Visualization Studio (<https://svs.gsfc.nasa.gov/4874>).
const NASA: [Row; 12] = [
    Row(
        390.0,
        17.82,
        1822.8,
        [4.962, 6.738],
        [135.213, -0.994],
        336.851,
    ),
    Row(
        1164.0,
        38.16,
        1771.9,
        [-0.691, 3.37],
        [102.942, -1.495],
        344.772,
    ),
    Row(
        1962.0,
        70.85,
        1848.0,
        [-7.276, -4.587],
        [58.118, -1.48],
        12.784,
    ),
    Row(
        2772.0,
        99.26,
        1998.4,
        [-2.419, -4.693],
        [6.686, -0.914],
        19.856,
    ),
    Row(
        3438.0,
        92.62,
        1988.4,
        [-3.477, -4.296],
        [27.814, -0.226],
        18.884,
    ),
    Row(
        3726.0,
        22.65,
        1780.4,
        [4.754, 5.44],
        [-118.595, 0.141],
        338.693,
    ),
    Row(
        5010.0,
        76.22,
        1828.4,
        [5.883, 6.005],
        [-52.454, 1.345],
        337.311,
    ),
    Row(
        5160.0,
        19.64,
        1779.6,
        [-1.465, -1.246],
        [-128.832, 1.407],
        356.794,
    ),
    Row(
        6510.0,
        48.52,
        1786.5,
        [-3.857, -3.784],
        [-95.473, 1.322],
        4.785,
    ),
    Row(
        7164.0,
        71.91,
        1775.1,
        [-3.692, -3.925],
        [-67.574, 0.769],
        4.438,
    ),
    Row(
        7458.0,
        11.84,
        1981.3,
        [3.18, 2.749],
        [143.044, 0.444],
        0.648,
    ),
    Row(
        8280.0,
        59.65,
        1830.2,
        [7.534, 5.912],
        [86.294, -0.524],
        337.32,
    ),
];

pub fn year_of_nasa(shown: &mut Shown) {
    let before = *shown.app.world().resource::<CameraState>();
    let map = Map::new();
    shown.sky_at(0, civil(2021, 1, 1, 0.0));
    let any = shown.take_sky();
    let new_year = Moment::new(civil(2021, 1, 1, 0.0), 0.0);
    for row in NASA {
        let moon = Moon::from_earths_centre(new_year.later(row.0 / 24.0));
        let sky = moon::alone(&moon, &any);
        let camera = moon::camera(0.0105);
        shown.app.insert_resource(Sky(Some(Arc::new(sky))));
        shown.app.insert_resource(camera);
        let light = light(&shown.picture());
        let drawn = Disc::new(&light, &camera, row.2);
        let (part, hour) = (drawn.lit(), row.0);
        assert!((part - row.1).abs() < 2.0, "{hour}: {part} {}", row.1);
        let same = drawn.like(&map, &row, [0.0; 3]);
        assert!(same > 0.96, "{hour}: {same}");
        // Turned by two degrees more, any way, it looks less like the picture.
        for number in 0..3 {
            for other in [-2.0, 2.0] {
                let mut turned = [0.0; 3];
                turned[number] = other;
                let turned_like = drawn.like(&map, &row, turned);
                assert!(
                    same > turned_like,
                    "{hour}, {turned:?}: {same} {turned_like}"
                );
            }
        }
    }
    shown.app.insert_resource(Sky(None));
    shown.app.insert_resource(before);
}

/// The map of the moon as light, with the middle of 8 times 8 pixels in one.
struct Map(Vec<f32>);

impl Map {
    const WIDTH: usize = 256;

    fn new() -> Self {
        let image = Image::from_buffer(
            MOON_MAP,
            ImageType::Extension("jpg"),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::all(),
        );
        let image = image.unwrap();
        let mut sums = vec![0.0; Self::WIDTH * Self::WIDTH / 2];
        for (number, pixel) in image.data.unwrap().as_chunks::<4>().0.iter().enumerate() {
            let [x, y] = [number % 2048 / 8, number / 2048 / 8];
            // Near enough to what a screen makes of the number.
            sums[y * Self::WIDTH + x] += (f32::from(pixel[1]) / 255.0).powf(2.2) / 64.0;
        }
        Self(sums)
    }

    /// The colour at a point of the ball.
    #[allow(clippy::cast_possible_truncation, reason = "it is a pixel")]
    #[allow(clippy::cast_precision_loss, reason = "the map is small")]
    #[allow(clippy::cast_sign_loss, reason = "it is not below 0")]
    fn at(&self, point: Vec3) -> f32 {
        let width = Self::WIDTH as f32;
        let x = (0.5 + point.y.atan2(point.x) / std::f32::consts::TAU) * width;
        let y = (0.5 - point.z.clamp(-1.0, 1.0).asin() / std::f32::consts::PI) * width / 2.0;
        let x = (x as usize).min(Self::WIDTH - 1);
        self.0[(y as usize).min(Self::WIDTH / 2 - 1) * Self::WIDTH + x]
    }
}

/// The pixels of the moon in the middle of a picture: their place, with the edge at 1, up and to the
/// right, and their light.
struct Disc(Vec<(Vec2, f32)>);

impl Disc {
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    fn new(light: &[(Vec2, f32)], camera: &CameraState, seconds_of_arc: f32) -> Self {
        let radius = (seconds_of_arc / 2.0 / 3600.0).to_radians() * pixels_per_radian(camera);
        let middle = Vec2::new(WIDTH as f32, HEIGHT as f32) / 2.0;
        let places = light.iter().map(|(place, light)| {
            let place = (*place - middle) / radius;
            (Vec2::new(place.x, -place.y), *light)
        });
        let (inside, outside): (Vec<_>, Vec<_>) =
            places.partition(|(place, _)| place.length() < 1.0);
        let edge = 1.0 + 1.5 / radius;
        let around = outside.iter().filter(|(place, _)| place.length() > edge);
        assert_eq!(around.filter(|(_, light)| *light > 0.01).count(), 0);
        Self(inside)
    }

    /// The part of it that is lit, in percent.
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    fn lit(&self) -> f32 {
        let lit = self.0.iter().filter(|(_, light)| *light > 0.01);
        100.0 * lit.count() as f32 / self.0.len() as f32
    }

    /// How much it looks like the map on a ball that is turned and lit as the row says: 1 is alike, and 0
    /// is nothing in common. The turn is changed by some degrees: the lean, to the east and to the north.
    #[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
    fn like(&self, map: &Map, row: &Row, more: [f32; 3]) -> f32 {
        let point = |east: f32, north: f32| {
            let (east, north) = (east.to_radians(), north.to_radians());
            Vec3::new(
                north.cos() * east.cos(),
                north.cos() * east.sin(),
                north.sin(),
            )
        };
        let (lean, sun) = ((row.5 + more[0]).to_radians(), point(row.4[0], row.4[1]));
        let middle = point(row.3[0] + more[1], row.3[1] + more[2]);
        let east = Vec3::Z.cross(middle).normalize();
        let north = middle.cross(east);
        let pairs = self.0.iter().map(|(place, light)| {
            // The pole leans to the left, which is the east of the sky.
            let along = Vec2::from_angle(lean);
            let (x, y) = (place.dot(along), place.dot(along.perp()));
            let facing = (1.0 - place.length_squared()).sqrt();
            let there = middle * facing + east * x + north * y;
            let height = there.dot(sun).max(0.0);
            (map.at(there) * height / (height + facing), *light)
        });
        let pairs: Vec<(f32, f32)> = pairs.collect();
        let mean =
            |of: fn(&(f32, f32)) -> f32| pairs.iter().map(of).sum::<f32>() / pairs.len() as f32;
        let (one, other) = (mean(|pair| pair.0), mean(|pair| pair.1));
        let sum = |of: &dyn Fn(f32, f32) -> f32| {
            pairs
                .iter()
                .map(|pair| of(pair.0 - one, pair.1 - other))
                .sum::<f32>()
        };
        sum(&|a, b| a * b) / (sum(&|a, _| a * a) * sum(&|_, b| b * b)).sqrt()
    }
}
