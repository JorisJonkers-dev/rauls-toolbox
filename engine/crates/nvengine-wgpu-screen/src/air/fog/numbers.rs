// SPDX-License-Identifier: GPL-3.0-only

//! What the shader of the light in fog has to know of the camera, of the light and of the boxes.

use bevy::math::{Mat4, UVec2, Vec2, Vec3, Vec4};
use bevy::render::render_resource::ShaderType;
use bevy::render::view::ExtractedView;

use super::FogBox;

/// How much of the light goes on in about its old direction. So a beam is brightest when one looks toward the sun, and it is
/// still seen from the side.
const AHEAD: f32 = 0.55;

/// How many times as bright as in the real world a beam is. A real one is seen well only because the eye gets used to a dark room.
const BRIGHTER: f32 = 8.0;

/// The first layer of the grid ends about here, in metres. Nothing in it is seen as a beam.
const NEAREST: f32 = 0.5;

/// A light has at most so many maps of its shadows, one for each distance from the camera.
pub const CASCADES: usize = 4;

/// A light with its shadows, as one camera sees it.
#[derive(Debug, Clone, Copy)]
pub struct Light {
    /// As bright as it is for this camera.
    pub colour: Vec3,
    /// From where it comes.
    pub direction: Vec3,
    /// The shadows begin so far from what throws them, in metres.
    pub bias: f32,
    pub cascade_count: u32,
    /// Up to how far ahead each map is used.
    pub bounds: [f32; CASCADES],
    /// From the world to each map.
    pub cascades: [Mat4; CASCADES],
    /// Which of all maps its first one is.
    pub first_map: u32,
}

/// What the shader gets. The names are those of `Fog` in `fog.wesl`, and a place is in metres from the camera.
#[derive(Debug, Clone, Default, ShaderType)]
pub struct Numbers {
    /// What the camera sees at the corner on the left above, one metre ahead, and how far it is from there to the next pixel.
    corner: Vec3,
    near: f32,
    right: Vec3,
    beyond: f32,
    down: Vec3,
    ahead: f32,
    sun: Vec3,
    /// How far ahead the grid begins.
    nearest: f32,
    light: Vec3,
    /// How often this distance is doubled up to the end of the grid.
    stretch: f32,
    /// The part of the picture with the world, in pixels.
    at: Vec2,
    size: Vec2,
    bounds: Vec4,
    cascades: [Mat4; CASCADES],
    cascade_count: u32,
    first_map: u32,
    /// The steps of the exact way.
    steps: u32,
    #[shader(size(runtime))]
    boxes: Vec<BoxNumbers>,
}

#[derive(Debug, Clone, Copy, Default, ShaderType)]
struct BoxNumbers {
    low: Vec3,
    density: f32,
    high: Vec3,
    colour: Vec3,
}

impl BoxNumbers {
    fn of(fog: &FogBox, eye: Vec3) -> Self {
        let half = fog.size / 2.0;
        // The light has come through about half of the box before it is seen.
        let left = (-fog.density * half.length()).exp();
        Self {
            low: fog.place - half - eye,
            density: fog.density,
            high: fog.place + half - eye,
            colour: fog.colour * left,
        }
    }

    /// Between which distances its corners are along a direction of this length.
    fn reach(&self, along: Vec3) -> [f32; 2] {
        let [one, other] = [self.low * along, self.high * along];
        [one.min(other), one.max(other)].map(Vec3::element_sum)
    }
}

/// What a camera sees: the directions to the corners of its picture, one metre ahead, in the order in which they follow each other
/// around it.
#[derive(Debug, Clone, Copy)]
struct Sight {
    ahead: Vec3,
    corners: [Vec3; 4],
}

impl Sight {
    /// Whether a part of the box may be in the picture. It is a little generous beside a corner of the picture.
    fn meets(&self, one: &BoxNumbers) -> bool {
        let sides = (0..4).map(|side| {
            let across = self.corners[side].cross(self.corners[(side + 1) % 4]);
            // To the inside.
            across * across.dot(self.ahead).signum()
        });
        let mut all = sides.chain([self.ahead]);
        all.all(|inside| one.reach(inside)[1] > 0.0)
    }
}

impl Numbers {
    /// Nothing when none of the boxes is in the picture.
    pub fn of(
        boxes: &[FogBox],
        view: &ExtractedView,
        light: &Light,
        [at, size]: [UVec2; 2],
        steps: u32,
    ) -> Option<Self> {
        let world_from_view = view.world_from_view.to_matrix();
        let eye = world_from_view.w_axis.truncate();
        let turn = |x: f32, y: f32, z: f32| world_from_view.transform_vector3(Vec3::new(x, y, z));
        let clip = view.clip_from_view;
        let size = size.as_vec2();
        // A place of the picture from -1 to 1 is so far to the side, one metre ahead.
        let [wide, high] = [clip.x_axis.x, clip.y_axis.y].map(f32::recip);
        let sight = Sight {
            ahead: turn(0.0, 0.0, -1.0),
            corners: [(-wide, high), (wide, high), (wide, -high), (-wide, -high)]
                .map(|(x, y)| turn(x, y, -1.0)),
        };
        let boxes = boxes.iter().map(|fog| BoxNumbers::of(fog, eye));
        let boxes: Vec<_> = boxes.filter(|one| sight.meets(one)).collect();
        let reach = boxes.iter().map(|one| one.reach(sight.ahead));
        let [from, to] = reach.fold([f32::MAX, 0.0], |[from, to], [near, far]| {
            [from.min(near), to.max(far)]
        });
        let nearest = from.max(NEAREST);
        // A map goes from 0 to 1 to the right and down.
        let map_from_clip = Mat4::from_cols(
            Vec4::new(0.5, 0.0, 0.0, 0.0),
            Vec4::new(0.0, -0.5, 0.0, 0.0),
            Vec4::Z,
            Vec4::new(0.5, 0.5, 0.0, 1.0),
        );
        let from_here = Mat4::from_translation(eye + light.direction * light.bias);
        (!boxes.is_empty()).then(|| Self {
            corner: sight.corners[0],
            near: clip.w_axis.z,
            right: turn(2.0 * wide / size.x, 0.0, 0.0),
            beyond: clip.z_axis.z,
            down: turn(0.0, -2.0 * high / size.y, 0.0),
            ahead: AHEAD,
            sun: light.direction,
            nearest,
            light: light.colour * BRIGHTER,
            stretch: (to / nearest).max(1.001).log2(),
            at: at.as_vec2(),
            size,
            bounds: light.bounds.into(),
            cascades: light.cascades.map(|map| map_from_clip * map * from_here),
            cascade_count: light.cascade_count,
            first_map: light.first_map,
            steps,
            boxes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EYE: Vec3 = Vec3::new(100.0, 20.0, -30.0);

    /// It looks north. The picture is twice as wide as high, and its upper edge is one metre up when one is one metre ahead.
    const SIGHT: Sight = Sight {
        ahead: Vec3::NEG_Z,
        corners: [
            Vec3::new(-2.0, 1.0, -1.0),
            Vec3::new(2.0, 1.0, -1.0),
            Vec3::new(2.0, -1.0, -1.0),
            Vec3::new(-2.0, -1.0, -1.0),
        ],
    };

    /// Two metres wide, with its middle there from the camera.
    fn at(middle: Vec3) -> BoxNumbers {
        let fog = FogBox {
            place: EYE + middle,
            size: Vec3::splat(2.0),
            density: 0.1,
            colour: Vec3::ONE,
        };
        BoxNumbers::of(&fog, EYE)
    }

    #[test]
    fn only_fog_in_the_picture_is_worked_out() {
        let sees = |x, y, z| SIGHT.meets(&at(Vec3::new(x, y, z)));
        assert!(sees(0.0, 0.0, -10.0));
        assert!(sees(0.0, 0.0, 0.0), "the camera is in it");
        assert!(!sees(0.0, 0.0, 10.0), "it is behind the camera");
        // At the near side of the box the edge is 18 metres to the right, and at the far side 22.
        assert!(sees(22.0, 0.0, -10.0) && !sees(24.0, 0.0, -10.0));
        assert!(sees(-22.0, 0.0, -10.0) && !sees(-24.0, 0.0, -10.0));
        assert!(sees(0.0, 11.0, -10.0) && !sees(0.0, 13.0, -10.0));
        assert!(sees(0.0, -11.0, -10.0) && !sees(0.0, -13.0, -10.0));
    }

    #[test]
    fn a_box_reaches_from_its_nearest_to_its_farthest_corner() {
        let [near, far] = at(Vec3::new(5.0, 5.0, -10.0)).reach(SIGHT.ahead);
        assert!((near - 9.0).abs() < 1e-5 && (far - 11.0).abs() < 1e-5);
        // To a camera that is turned, a corner is the nearest and not a side.
        let turned = Vec3::new(1.0, 0.0, -1.0).normalize();
        let [near, far] = at(Vec3::new(0.0, 0.0, -10.0)).reach(turned);
        let [middle, half] = [10.0, 2.0].map(|long: f32| long / 2.0_f32.sqrt());
        assert!((near - middle + half).abs() < 1e-5 && (far - middle - half).abs() < 1e-5);
    }
}
