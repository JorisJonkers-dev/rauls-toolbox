// SPDX-License-Identifier: GPL-3.0-only

//! How often somebody gets a new pose: it follows from how high they are in the picture.
//!
//! What somebody does goes on in every tick, and only the pose of it is worked out less often. So whoever comes nearer is where they
//! would have been. All numbers are choices of this engine.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use nvengine_render::{CameraState, LightState};

/// Whoever is at least so many pixels high has a new pose in every so many frames.
const OFTEN: [(f32, u32); 3] = [(60.0, 1), (25.0, 2), (10.0, 4)];
/// And whoever is smaller.
const SMALL: u32 = 8;
/// Of whom nothing but the shadow can be in the picture.
const SHADOW: u32 = 4;
/// The frames count as if there were so many in a second. When there are fewer, somebody has a new pose as soon as that time is over,
/// so nobody jerks on a slow machine.
const FRAMES: f32 = 240.0;
/// How far the light of a lamp throws a shadow, in metres.
const NEAR: f32 = 10.0;
/// How many times as long as somebody is high their shadow is at most. That is a sun two degrees above the ground.
const LONGEST: f32 = 30.0;
/// How level somebody looks at least who looks straight down, as the length of that direction over the ground.
const LEVEL: f32 = 0.05;
/// The widest picture there is, for as long as nobody says how large it is: 32 to 9.
const WIDEST: Vec2 = Vec2::new(32.0, 9.0);

/// What a picture shows, as far as it matters for who is in it.
#[derive(Debug, Clone, Copy)]
pub struct Seen {
    eye: Vec3,
    /// Where the camera looks.
    ahead: Vec3,
    /// How far the upper edge of the picture is from its middle, one metre before the eye, and how far a corner is.
    edge: f32,
    corner: f32,
    /// How many pixels it is high. Nothing when each picture is looked at by itself, and then every pose is one of its frame.
    rows: Option<f32>,
    /// How many times as long as somebody is high their shadow is.
    shadow: f32,
}

impl Seen {
    /// `picture` is its size in pixels while one follows the other, as in a window.
    pub fn new(
        camera: &CameraState,
        light: Option<&LightState>,
        picture: Option<[u32; 2]>,
    ) -> Self {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a picture has some thousand pixels"
        )]
        let size = picture.map(|size| Vec2::from(size.map(|side| side.max(1) as f32)));
        let shape = size.unwrap_or(WIDEST);
        let edge = (camera.field_of_view * 0.5).tan();
        let ahead = camera.rotation * Vec3::NEG_Z;
        let light = light.filter(|light| light.direct != Vec3::ZERO);
        let shadow: f32 = light.map_or(0.0, |light| {
            let from = light.from;
            from.xz().length() / from.y.max(f32::MIN_POSITIVE)
        });
        Self {
            eye: camera.place,
            ahead,
            edge,
            corner: edge * (shape.length() / shape.y),
            rows: size.map(|size| size.y),
            shadow: shadow.min(LONGEST),
        }
    }

    /// In every how many frames somebody has a new pose who stands there and is so many metres high. Nothing when neither they nor
    /// their shadow can be in the picture.
    pub fn every(&self, feet: Vec3, tall: f32) -> Option<u32> {
        let way = feet + Vec3::Y * (tall * 0.5) - self.eye;
        // Water has their image straight below them. How far, is not known here, so it is taken to be where the camera sees it best, and
        // as large as they are, which it never is.
        let steep = self.ahead.y / self.ahead.xz().length().max(LEVEL);
        let image = way.with_y(way.y.min(way.xz().length() * steep));
        let beside = self.beside(way).min(self.beside(image));
        if beside > (tall * self.shadow).max(NEAR) {
            return None;
        }
        let Some(rows) = self.rows else {
            return Some(1);
        };
        if beside > tall {
            return Some(SHADOW);
        }
        // Who stands before the eye is as high as the picture or higher.
        let pixels = tall / (2.0 * self.edge * way.length().max(tall)) * rows;
        let often = OFTEN.iter().find(|(least, _)| pixels >= *least);
        Some(often.map_or(SMALL, |(_, every)| *every))
    }

    /// How far something is beside a cone that has the whole picture in it, in metres. In it that is less than nothing.
    fn beside(&self, way: Vec3) -> f32 {
        let along = way.dot(self.ahead);
        let aside = (way.length_squared() - along * along).max(0.0).sqrt();
        (aside - along * self.corner) / self.corner.hypot(1.0)
    }
}

/// The turns of one frame. Whoever has a new pose in every so many frames comes one after the other, so that each frame has as many
/// turns as the next, or one more.
#[derive(Debug)]
pub struct Turns {
    /// The number of the frame.
    frame: u32,
    /// How many people there were so far, for every frame, every 2nd, every 4th and every 8th.
    people: [u32; 4],
}

impl Turns {
    pub const fn of(frame: u32) -> Self {
        Self {
            frame,
            people: [0; 4],
        }
    }

    /// Whether the next one has a turn, who has a new pose in `every` so many frames and got the last one so many seconds ago.
    pub fn next(&mut self, every: u32, late: f64) -> bool {
        let people = &mut self.people[every.trailing_zeros() as usize];
        *people += 1;
        self.frame.wrapping_add(*people).is_multiple_of(every)
            || (late * f64::from(FRAMES)).round() >= f64::from(every)
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use bevy::math::Quat;

    use super::*;

    /// A window of 1920 by 1080 that looks north from the height of the eyes.
    fn window() -> CameraState {
        CameraState {
            place: Vec3::Y * 1.7,
            field_of_view: 1.0,
            ..CameraState::default()
        }
    }

    fn seen(camera: &CameraState, light: Option<&LightState>) -> Seen {
        Seen::new(camera, light, Some([1920, 1080]))
    }

    fn sun(up: f32) -> LightState {
        LightState {
            from: Vec3::new(up.cos(), up.sin(), 0.0),
            direct: Vec3::ONE,
            around: Vec3::ONE,
        }
    }

    #[test]
    fn whoever_is_smaller_in_the_picture_has_a_new_pose_less_often() {
        let seen = seen(&window(), None);
        let every = |metres: f32| seen.every(Vec3::NEG_Z * metres, 1.8).unwrap();
        // 1080 rows are 1.09 metres high one metre before the eye, so somebody 10 metres away has 178 pixels.
        let expected = [
            (0.0, 1),
            (10.0, 1),
            (29.0, 1),
            (31.0, 2),
            (70.0, 2),
            (73.0, 4),
            (175.0, 4),
            (180.0, 8),
            (400.0, 8),
        ];
        for (metres, often) in expected {
            assert_eq!(every(metres), often, "{metres}");
        }
        // Something three times as high is as large in the picture three times as far away.
        assert_eq!(seen.every(Vec3::NEG_Z * 87.0, 5.4), Some(1));
        // A picture that is looked at by itself has every pose as it is.
        let single = Seen::new(&window(), None, None);
        assert_eq!(single.every(Vec3::NEG_Z * 400.0, 1.8), Some(1));
    }

    #[test]
    fn whoever_is_not_in_the_picture_has_none_and_one_with_a_shadow_in_it_has_some() {
        let camera = window();
        let behind = Vec3::Z * 50.0;
        assert_eq!(seen(&camera, None).every(behind, 1.8), None);
        assert_eq!(seen(&camera, Some(&sun(0.02))).every(behind, 1.8), Some(4));
        // Just beside the picture, where the light of a lamp may throw a shadow into it.
        let beside = |metres: f32| Vec3::new(metres, 0.0, -1.0);
        assert_eq!(seen(&camera, None).every(beside(9.0), 1.8), Some(4));
        assert_eq!(seen(&camera, None).every(beside(20.0), 1.8), None);
        // The shadow of a low sun is long.
        assert_eq!(
            seen(&camera, Some(&sun(0.1))).every(beside(20.0), 1.8),
            Some(4)
        );
        assert_eq!(
            seen(&camera, Some(&sun(1.0))).every(beside(20.0), 1.8),
            None
        );
        let level = sun(0.0);
        let level = seen(&camera, Some(&level));
        assert_eq!(level.every(beside(80.0), 1.8), Some(4));
        assert_eq!(level.every(beside(90.0), 1.8), None);
    }

    #[test]
    fn whoever_is_seen_only_in_water_is_seen() {
        let looks = |up: f32| CameraState {
            rotation: Quat::from_rotation_x(up),
            ..window()
        };
        let every = |up: f32| seen(&looks(up), None).every(Vec3::NEG_Z * 60.0, 1.8);
        // From a bridge straight down, and up into the sky.
        assert_eq!((every(-FRAC_PI_2), every(FRAC_PI_2)), (Some(2), None));
    }

    #[test]
    fn the_turns_are_spread_over_the_frames_and_nobody_waits_long() {
        let turns = |frame, every, late| {
            let mut turns = Turns::of(frame);
            let turns = (0..30).map(move |_| turns.next(every, late));
            turns.collect::<Vec<_>>()
        };
        for every in [1, 2, 4, 8] {
            let frames: Vec<_> = (100..100 + every)
                .map(|frame| turns(frame, every, 0.0))
                .collect();
            for person in 0..30 {
                assert_eq!(frames.iter().filter(|turns| turns[person]).count(), 1);
            }
            let in_frame = frames
                .iter()
                .map(|turns| turns.iter().filter(|has| **has).count());
            let (least, most) = (in_frame.clone().min(), in_frame.max().unwrap());
            assert!(least >= Some(most - 1), "{least:?} and {most}");
        }
        // At 60 frames in a second whoever is smallest has a new pose in every second one, and the others in every one.
        let all = |every, late| turns(1, every, late).into_iter().all(|has| has);
        assert!(!all(8, 1.0 / 60.0) && all(8, 1.0 / 30.0) && all(4, 1.0 / 60.0));
    }
}
