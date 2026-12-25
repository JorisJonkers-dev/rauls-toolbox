// SPDX-License-Identifier: GPL-3.0-only

//! Where something is beside something else, with the axes and the unit of the engine.

use bevy::math::{Affine3A, Mat3, Quat, Vec3};
use nvdata_nif::model::Transform;
use nvengine_world::axes::{direction_to_bevy, to_bevy, to_plugin};

/// The largest number of a place. Bones multiply, so a damaged file could ask for one that is none.
const FARTHEST: f32 = 1e15;

/// Where a bone is, how it is turned and how large what hangs from it is. A point goes through the
/// scale, then the turn, then the move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// The place of its origin, in metres.
    pub translation: Vec3,
    /// The turn, of length 1.
    pub rotation: Quat,
    /// The scale, the same in all directions. Below 0 it is a mirror too.
    pub scale: f32,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: 1.0,
        }
    }
}

impl Place {
    /// The place that a file gives. Nine numbers that are no turn become the one that is near them, or
    /// none.
    pub(crate) fn of(transform: &Transform) -> Self {
        let [x, y, z] = columns(transform).map(Vec3::normalize_or_zero);
        // A mirror is a turn and a scale below 0.
        let side = if x.cross(y).dot(z) < 0.0 { -1.0 } else { 1.0 };
        let x = x * side;
        let y = (y * side - x * x.dot(y * side)).normalize_or_zero();
        let rotation = if x == Vec3::ZERO || y == Vec3::ZERO {
            Quat::IDENTITY
        } else {
            Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y))).normalize()
        };
        Self {
            translation: to_bevy(transform.translation),
            rotation,
            scale: transform.scale * side,
        }
    }

    /// Where a point is after it.
    #[must_use]
    pub fn point(&self, point: Vec3) -> Vec3 {
        self.rotation * (point * self.scale) + self.translation
    }

    /// First `inner`, then this one: the place of what stands at `inner` beside a bone that is here.
    #[must_use]
    pub fn after(&self, inner: &Self) -> Self {
        Self {
            translation: self.point(inner.translation),
            rotation: self.rotation * inner.rotation,
            scale: self.scale * inner.scale,
        }
    }

    /// A place on the way to another one: this one for a share of 0, the other for 1. The turn goes the
    /// shorter way.
    #[must_use]
    pub fn mix(&self, to: &Self, share: f32) -> Self {
        Self {
            translation: self.translation.lerp(to.translation, share),
            rotation: self.rotation.lerp(to.rotation, share),
            scale: self.scale + (to.scale - self.scale) * share,
        }
    }

    /// The same as a matrix.
    #[must_use]
    pub fn affine(&self) -> Affine3A {
        let scale = Vec3::splat(self.scale);
        Affine3A::from_scale_rotation_translation(scale, self.rotation, self.translation)
    }

    /// Whether every number is one that can be drawn.
    pub(crate) fn is_whole(&self) -> bool {
        self.translation.is_finite()
            && self.translation.abs().max_element() < FARTHEST
            && self.scale.abs() < FARTHEST
            && self.rotation.is_finite()
    }
}

/// The place that a file gives as a matrix, with all of its nine numbers as they are.
pub(crate) fn matrix(transform: &Transform) -> Affine3A {
    let [x, y, z] = columns(transform).map(|column| (column * transform.scale).into());
    Affine3A::from_cols(x, y, z, to_bevy(transform.translation).into())
}

/// The turn of the four numbers w, x, y and z of a file.
pub(super) fn turn([w, x, y, z]: [f32; 4]) -> Quat {
    // The axis of a turn is a direction like any other, because the change of axes is no mirror.
    Quat::from_vec4(direction_to_bevy([x, y, z]).extend(w))
}

/// Whether every number of a matrix is one that can be multiplied with a [`Place`] and drawn.
pub(super) fn is_whole(matrix: &Affine3A) -> bool {
    let numbers = matrix.to_cols_array();
    // Something that is no number is not below another one.
    numbers.iter().all(|number| number.abs() < FARTHEST)
}

/// Where the three axes of the engine point after the turn of a file.
fn columns(transform: &Transform) -> [Vec3; 3] {
    Vec3::AXES.map(|axis| to_bevy(transform.direction(to_plugin(axis))))
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{FRAC_PI_2, PI};

    use super::*;

    /// A quarter turn about the axis that is up in a file, from X to Y.
    const LEFT: [[f32; 3]; 3] = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

    fn near(a: Vec3, b: Vec3) -> bool {
        a.distance(b) < 1e-5
    }

    #[test]
    fn a_place_of_a_file_does_in_the_axes_of_the_engine_what_it_does_in_its_own() {
        let mirror = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        for (rotation, scale) in [(LEFT, 2.0), (mirror, 1.0), (LEFT, -0.5)] {
            let transform = Transform {
                rotation,
                scale,
                translation: [70.0, -140.0, 35.0],
            };
            let place = Place::of(&transform);
            for point in [[0.0, 0.0, 0.0], [70.0, 0.0, 0.0], [7.0, -14.0, 21.0]] {
                let expected = to_bevy(transform.point(point));
                let point = to_bevy(point);
                assert!(near(place.point(point), expected), "{place:?}");
                assert!(near(place.affine().transform_point3(point), expected));
                assert!(near(matrix(&transform).transform_point3(point), expected));
            }
        }
        let place = Place::of(&Transform {
            rotation: LEFT,
            ..Transform::default()
        });
        let expected = Quat::from_rotation_y(FRAC_PI_2);
        assert!(place.rotation.abs_diff_eq(expected, 1e-6));
    }

    #[test]
    fn numbers_that_are_no_turn_become_the_one_near_them_or_none() {
        let bent = [[0.0, -1.001, 0.0], [0.999, 0.002, 0.0], [0.0, 0.0, 1.0]];
        let flat = [[1.0, 1.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]];
        for (rotation, expected) in [
            (bent, Quat::from_rotation_y(FRAC_PI_2)),
            ([[0.0; 3]; 3], Quat::IDENTITY),
            (flat, Quat::IDENTITY),
        ] {
            let place = Place::of(&Transform {
                rotation,
                ..Transform::default()
            });
            let turn = place.rotation;
            assert!(turn.abs_diff_eq(expected, 2e-3), "{turn}");
            assert!((turn.length() - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_place_beside_a_place_and_a_place_between_two() {
        let above = Place {
            translation: Vec3::Y,
            rotation: Quat::from_rotation_y(FRAC_PI_2),
            scale: 2.0,
        };
        let inner = Place {
            translation: Vec3::X,
            ..Place::default()
        };
        // Up by one, and then two metres along what was X and is -Z now.
        let place = above.after(&inner);
        assert!(near(place.translation, Vec3::new(0.0, 1.0, -2.0)));
        assert!(near(place.point(Vec3::X), Vec3::new(0.0, 1.0, -4.0)));

        // From a quarter turn to the left to an eighth to the right, by none and not the other way round,
        // whatever the sign of the four numbers.
        let other = Place {
            translation: Vec3::new(4.0, 1.0, 0.0),
            rotation: -Quat::from_rotation_y(-FRAC_PI_2 / 2.0),
            scale: 1.0,
        };
        let middle = above.mix(&other, 0.5);
        assert!(near(middle.translation, Vec3::new(2.0, 1.0, 0.0)));
        let expected = Quat::from_rotation_y(FRAC_PI_2 / 4.0) * Vec3::X;
        assert!(near(middle.rotation * Vec3::X, expected));
        assert!((middle.scale - 1.5).abs() < 1e-6);
        assert_eq!(above.mix(&other, 0.0).translation, above.translation);
    }

    #[test]
    fn a_place_that_is_no_number_is_known() {
        let place = |translation, scale| Place {
            translation,
            scale,
            rotation: Quat::from_rotation_x(PI),
        };
        assert!(place(Vec3::ONE, -1.0).is_whole());
        for bad in [f32::NAN, f32::INFINITY, 1e20] {
            assert!(!place(Vec3::new(0.0, bad, 0.0), 1.0).is_whole());
            assert!(!place(Vec3::ZERO, bad).is_whole());
        }
    }
}
