// SPDX-License-Identifier: GPL-3.0-only

//! Room for a body that begins to fall.

use std::sync::Arc;

use parry3d::bounding_volume::{Aabb, BoundingVolume as _};
use parry3d::math::{Rotation, Vector};

use super::fallen::{Fallen, Stands};
use super::limbs::Limbs;
use super::touch::{Beside, Face};
use crate::solids::{Piece, Solids};

/// How often a body is moved to the side at most. In a corner it takes two.
const TRIES: usize = 4;
/// Up to how far a wall may be tilted, as the upward share of the way that it faces.
const WALL: f32 = 0.5;

impl Fallen {
    /// Moves a body that has just [begun](Self::begin) to the side until no part of it is in a wall, as far as there is room.
    ///
    /// Whoever stands is a post for the mover, and that is thinner than a long creature: its head can be in the wall before
    /// it, or through it, and would hang there. So the way from the middle of the post, which is free, to each ball is looked
    /// at, and the body goes back by what the worst one is too far. What lies flat is no wall here, because the feet stand on
    /// it. What the body falls off is none either, because it is in that.
    pub fn finds_room(&mut self, limbs: &Limbs, stands: &Stands, solids: &[Arc<Solids>]) {
        let middle = Vector::from_array(stands.at) - Vector::from_array(self.origin);
        for _ in 0..TRIES {
            let Some(back) = self.too_far(limbs, middle, solids) else {
                return;
            };
            for part in &mut self.parts {
                part.at = (Vector::from_array(part.at) + back).to_array();
            }
        }
    }

    /// How the ball that is the furthest in a wall comes out of it.
    fn too_far(&self, limbs: &Limbs, middle: Vector, solids: &[Arc<Solids>]) -> Option<Vector> {
        let balls = self.parts.iter().zip(&limbs.parts);
        let balls = balls.flat_map(|(part, limb)| {
            let at = Vector::from_array(part.at);
            let turn = Rotation::from_array(part.turn);
            let place = move |ball: &super::limbs::Ball| (at + turn * ball.at, ball.radius);
            limb.balls.iter().map(place)
        });
        let balls: Vec<(Vector, f32)> = balls.collect();
        let mut area = Aabb::new(middle, middle);
        for (at, radius) in &balls {
            area.merge(&Aabb::new(*at - *radius, *at + *radius));
        }
        let (mut pieces, mut own) = (Vec::new(), Vec::new());
        for solids in solids {
            solids.near_apart(self.origin, &area, self.off, [&mut pieces, &mut own]);
        }
        let mut worst = Vector::ZERO;
        for (at, radius) in balls {
            let from = Vector::new(middle.x, middle.y, at.z);
            for piece in &pieces {
                if let Some(back) = back(piece, from, at, radius)
                    && back.length_squared() > worst.length_squared()
                {
                    worst = back;
                }
            }
        }
        // What is less than this comes out by itself.
        (worst.length_squared() > 0.25).then_some(worst)
    }
}

/// The way back for a ball that meets a wall on its way from one place to another.
fn back(piece: &Piece<'_>, from: Vector, to: Vector, radius: f32) -> Option<Vector> {
    if piece.is_ground() {
        return None;
    }
    let strides = (from.distance(to) / radius).ceil().clamp(1.0, 32.0);
    let face = Face::of(piece);
    let beside = Beside::of(piece, &face, from);
    let mut stride = 0.0;
    while stride <= strides {
        let at = from.lerp(to, stride / strides);
        if let Some(touch) = beside.touch(at, from, radius) {
            if touch.out.z.abs() > WALL {
                return None;
            }
            let further = (at - to).dot(touch.out).max(0.0);
            let out = Vector::new(touch.out.x, touch.out.y, 0.0);
            return Some(out * (touch.deep + further));
        }
        stride += 1.0;
    }
    None
}
