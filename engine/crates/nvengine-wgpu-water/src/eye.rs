// SPDX-License-Identifier: GPL-3.0-only

//! Where the scene is seen from, and what of a water is seen from there.

use bevy::camera::{Camera, Projection};
use bevy::math::{Mat3, Mat4, Quat, Rect, Vec2, Vec3, Vec4, Vec4Swizzles};
use bevy::transform::components::Transform;

/// A camera in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Eye {
    /// Where it is.
    pub place: Vec3,
    /// It looks to -z, and up is y.
    pub rotation: Quat,
    /// How far the picture goes to the right and up at a distance of one metre.
    pub half: Vec2,
    /// What is closer than this is not seen.
    pub near: f32,
}

impl Eye {
    /// That of a camera. Its transform has to be the one in the world, so nothing carries it.
    pub fn of(camera: &Camera, at: &Transform, lens: &Projection) -> Option<Self> {
        let Projection::Perspective(lens) = lens else {
            return None;
        };
        let size = camera.physical_target_size()?.as_vec2();
        let up = (lens.fov / 2.0).tan();
        Some(Self {
            place: at.translation,
            rotation: at.rotation,
            half: Vec2::new(up * size.x / size.y, up),
            near: lens.near,
        })
    }

    /// The eye that sees from below what this one sees in level water of this height.
    ///
    /// It is a real camera and no mirrored one, so whatever draws needs to know nothing of mirrors. That is why its picture is
    /// turned around: what is on the left of the water is on the right of the picture.
    pub fn mirrored(&self, height: f32) -> Self {
        let mirror = |way: Vec3| Vec3::new(way.x, -way.y, way.z);
        let turned = Mat3::from_quat(self.rotation);
        // Two of the three sides change their sign for a mirror, and right does it once more, so that it stays a rotation.
        let rotation = Mat3::from_cols(
            -mirror(turned.x_axis),
            mirror(turned.y_axis),
            mirror(turned.z_axis),
        );
        let place = Vec3::new(self.place.x, 2.0 * height - self.place.y, self.place.z);
        Self {
            place,
            rotation: Quat::from_mat3(&rotation),
            ..*self
        }
    }

    /// From a place in the world to one in the picture: divided by its last number, x goes from -1 on the left to 1, and y from -1
    /// at the bottom to 1. The third number says nothing.
    pub fn picture_from_world(&self) -> Mat4 {
        let into_view = Mat4::from_rotation_translation(self.rotation, self.place).inverse();
        let spread = Mat4::from_cols(
            Vec4::X / self.half.x,
            Vec4::Y / self.half.y,
            -Vec4::W,
            Vec4::ZERO,
        );
        spread * into_view
    }

    /// The plane of level water as a camera wants it: the direction away from the camera as the camera sees it, and the distance as
    /// a negative number.
    pub fn plane(&self, height: f32) -> Vec4 {
        let away = self.rotation.inverse() * Vec3::Y;
        // Right on the surface nothing would be left between it and the camera.
        away.extend(-(height - self.place.y).max(1.0e-3))
    }

    /// How high the lowest place is at which the picture begins.
    pub fn lowest(&self) -> f32 {
        let corners = [
            Vec2::ONE,
            Vec2::NEG_ONE,
            Vec2::new(1.0, -1.0),
            Vec2::new(-1.0, 1.0),
        ];
        let height =
            |corner: Vec2| (self.rotation * (corner * self.half).extend(-1.0)).y * self.near;
        let lowest = corners
            .map(height)
            .into_iter()
            .fold(f32::INFINITY, f32::min);
        self.place.y + lowest
    }

    /// How much of the picture a level square covers when nothing hides it, from 0 to 1.
    pub fn share(&self, height: f32, area: Rect) -> f32 {
        let picture_from_world = self.picture_from_world();
        let corners = [
            area.min,
            Vec2::new(area.max.x, area.min.y),
            area.max,
            Vec2::new(area.min.x, area.max.y),
        ];
        let corners = corners.map(|at| picture_from_world * Vec4::new(at.x, height, at.y, 1.0));
        let borders = [
            Vec4::new(0.0, 0.0, 0.0, 1.0),
            Vec4::new(1.0, 0.0, 0.0, 1.0),
            Vec4::new(-1.0, 0.0, 0.0, 1.0),
            Vec4::new(0.0, 1.0, 0.0, 1.0),
            Vec4::new(0.0, -1.0, 0.0, 1.0),
        ];
        let seen = borders
            .iter()
            .enumerate()
            .fold(corners.to_vec(), |form, (number, border)| {
                cut(&form, *border, if number == 0 { self.near } else { 0.0 })
            });
        let flat: Vec<Vec2> = seen.iter().map(|at| at.xy() / at.w).collect();
        let next = flat.iter().cycle().skip(1);
        let twice: f32 = flat.iter().zip(next).map(|(a, b)| a.perp_dot(*b)).sum();
        // The whole picture is 2 by 2.
        (twice.abs() / 8.0).min(1.0)
    }
}

/// What of a form is on this side of a border: where the product with it is as large as this, or larger.
fn cut(form: &[Vec4], border: Vec4, least: f32) -> Vec<Vec4> {
    let next = form.iter().cycle().skip(1);
    let mut left = Vec::with_capacity(form.len() + 1);
    for (one, other) in form.iter().zip(next) {
        let [here, there] = [one, other].map(|at| at.dot(border) - least);
        if here >= 0.0 {
            left.push(*one);
        }
        if (here >= 0.0) != (there >= 0.0) {
            left.push(one.lerp(*other, here / (here - there)));
        }
    }
    left
}

/// The height of the water that gets the mirror image: of the one that takes most of the picture.
///
/// The one of before keeps it until another one is clearly larger, because it would jump to and fro between two lakes otherwise.
pub fn chosen(before: Option<f32>, waters: &[Water]) -> Option<f32> {
    let seen = waters.iter().filter(|water| water.share > 0.0);
    let largest = seen.max_by(|a, b| a.share.total_cmp(&b.share))?;
    let before = before.and_then(|before| {
        let mut same = waters.iter().filter(|water| water.is_as_high(before));
        same.find(|water| water.share * 1.3 > largest.share)
    });
    Some(before.unwrap_or(largest).height)
}

/// All water of one height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Water {
    /// How high it is.
    pub height: f32,
    /// How much of the picture it covers, from 0 to 1.
    pub share: f32,
}

impl Water {
    /// Whether it is as high as this.
    pub fn is_as_high(self, height: f32) -> bool {
        is_same(self.height, height)
    }
}

/// Puts sheets of the same height together, such as the squares of a lake. Each comes with its height and its share.
pub fn grouped(sheets: impl Iterator<Item = (f32, f32)>) -> Vec<Water> {
    let mut waters: Vec<Water> = Vec::new();
    for (height, share) in sheets {
        match waters.iter_mut().find(|water| water.is_as_high(height)) {
            Some(water) => water.share += share,
            None => waters.push(Water { height, share }),
        }
    }
    waters
}

/// Whether two waters are as high as one another. `surface.wesl` asks the same.
pub fn is_same(one: f32, other: f32) -> bool {
    (one - other).abs() < 0.01
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eye(place: Vec3, down: f32, around: f32) -> Eye {
        Eye {
            place,
            rotation: Quat::from_rotation_y(around) * Quat::from_rotation_x(-down),
            half: Vec2::new(1.6, 0.9) * 0.4,
            near: 0.1,
        }
    }

    fn seen(eye: &Eye, place: Vec3) -> Option<Vec2> {
        let at = eye.picture_from_world() * place.extend(1.0);
        (at.w > 0.0).then(|| at.xy() / at.w)
    }

    #[test]
    fn a_picture_has_its_middle_ahead_and_its_corner_where_the_view_ends() {
        let eye = eye(Vec3::new(3.0, 2.0, 1.0), 0.0, 0.0);
        assert_eq!(seen(&eye, Vec3::new(3.0, 2.0, -9.0)), Some(Vec2::ZERO));
        let corner = Vec3::new(3.0 + 6.4, 2.0 + 3.6, -9.0);
        let corner = seen(&eye, corner).unwrap();
        assert!((corner - Vec2::ONE).length() < 1.0e-5, "{corner}");
        assert_eq!(seen(&eye, Vec3::new(3.0, 2.0, 5.0)), None, "behind it");
    }

    /// Whatever stands over the water is seen by the mirrored eye where the first one would see what hangs below it, with left and
    /// right changed.
    #[test]
    fn the_mirrored_eye_sees_what_hangs_below_the_water() {
        let height = 1.5;
        let eye = eye(Vec3::new(2.0, 4.0, -3.0), 0.3, 0.7);
        let below = eye.mirrored(height);
        assert!((below.place - Vec3::new(2.0, -1.0, -3.0)).length() < 1.0e-6);
        assert!((below.rotation.length() - 1.0).abs() < 1.0e-5);
        for place in [
            Vec3::new(-8.0, 3.0, -14.0),
            Vec3::new(-14.0, 9.0, -12.0),
            Vec3::new(-5.0, 1.5, -20.0),
        ] {
            let hanging = Vec3::new(place.x, 2.0 * height - place.y, place.z);
            let first = seen(&eye, hanging).unwrap();
            let second = seen(&below, place).unwrap();
            let expected = Vec2::new(-first.x, first.y);
            assert!((second - expected).length() < 1.0e-4, "{second} {expected}");
        }
    }

    #[test]
    fn the_plane_of_the_water_is_in_front_of_the_mirrored_eye() {
        let below = eye(Vec3::new(2.0, 4.0, -3.0), 0.3, 0.7).mirrored(1.5);
        let plane = below.plane(1.5);
        assert!((plane.xyz().length() - 1.0).abs() < 1.0e-5);
        // Every place on the water is on the plane, and one over it is behind.
        let distance = |place: Vec3| {
            let view = below.rotation.inverse() * (place - below.place);
            view.dot(plane.xyz()) + plane.w
        };
        assert!(distance(Vec3::new(9.0, 1.5, -30.0)).abs() < 1.0e-4);
        assert!((distance(Vec3::new(9.0, 3.5, -30.0)) - 2.0).abs() < 1.0e-4);
    }

    #[test]
    fn the_lowest_corner_of_the_picture_is_below_the_eye() {
        let level = eye(Vec3::Y * 2.0, 0.0, 1.0).lowest();
        assert!((level - (2.0 - 0.036)).abs() < 1.0e-5, "{level}");
        let down = eye(Vec3::Y * 2.0, std::f32::consts::FRAC_PI_2, 0.0).lowest();
        assert!((down - 1.9).abs() < 1.0e-5, "{down}");
        let rolled = Eye {
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            ..eye(Vec3::Y * 2.0, 0.0, 0.0)
        };
        let rolled = rolled.lowest();
        assert!((rolled - (2.0 - 0.064)).abs() < 1.0e-5, "{rolled}");
    }

    #[test]
    fn a_square_covers_as_much_of_the_picture_as_is_seen_of_it() {
        // Straight down from 10 metres one sees 12.8 by 7.2 of them.
        let eye = eye(Vec3::Y * 10.0, std::f32::consts::FRAC_PI_2, 0.0);
        let share = |min: Vec2, max: Vec2| eye.share(0.0, Rect::from_corners(min, max));
        assert!((share(Vec2::splat(-50.0), Vec2::splat(50.0)) - 1.0).abs() < 1.0e-4);
        assert!((share(Vec2::splat(-50.0), Vec2::new(0.0, 50.0)) - 0.5).abs() < 1.0e-4);
        let small = share(Vec2::splat(-1.0), Vec2::splat(1.0));
        assert!((small - 4.0 / (12.8 * 7.2)).abs() < 1.0e-4, "{small}");
        assert_eq!(share(Vec2::splat(20.0), Vec2::splat(50.0)), 0.0);
        assert_eq!(eye.share(20.0, Rect::new(-9.0, -9.0, 9.0, 9.0)), 0.0);
    }

    #[test]
    fn water_that_goes_behind_the_camera_is_seen_up_to_the_horizon() {
        let eye = eye(Vec3::Y * 2.0, 0.0, 0.0);
        let share = eye.share(0.0, Rect::new(-1.0e5, -1.0e5, 1.0e5, 1.0e5));
        assert!((share - 0.5).abs() < 1.0e-3, "{share}");
    }

    #[test]
    fn the_largest_water_is_chosen_and_keeps_the_image_for_a_while() {
        let two = |one: f32, other: f32| grouped([(5.0, one), (9.0, other)].into_iter());
        assert_eq!(chosen(None, &two(0.2, 0.3)), Some(9.0));
        assert_eq!(chosen(Some(5.0), &two(0.25, 0.3)), Some(5.0));
        assert_eq!(chosen(Some(5.0), &two(0.2, 0.3)), Some(9.0));
        assert_eq!(chosen(Some(5.0), &two(0.0, 0.0)), None);
        // Squares of one lake count together, and another height is gone.
        let lake = grouped([(5.0, 0.2), (9.0, 0.3), (5.001, 0.2)].into_iter());
        assert_eq!(chosen(Some(1.0), &lake), Some(5.0));
    }
}
