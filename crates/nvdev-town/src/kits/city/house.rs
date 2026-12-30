// SPDX-License-Identifier: GPL-3.0-only

//! A house as four sides of walls, each 6 modules wide, with its edge, its corners and its roof.

use std::f32::consts::{FRAC_PI_2, PI};

use super::plan::{Plan, place};
use super::top::{self, Edge};
use super::upper::{self, Fell, Style};
use super::wall::Way;
use super::window::up;
use crate::form::count;
use crate::kit::{Frame, Name, Piece, State};

/// The sides of a house, by where they look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    North,
    South,
    East,
    West,
}

/// A box of a house in modules, from its north-west corner, with the height of its foot in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Block {
    pub(super) at: [f32; 2],
    pub(super) size: [f32; 2],
    pub(super) foot: f32,
}

impl Block {
    /// Where a piece of a side is that begins so many modules from its left end, as one sees it from behind the wall: from
    /// there the piece goes along its X.
    pub(super) fn on(&self, side: Side, along: f32, y: f32) -> Frame {
        let [x, z] = self.at;
        let [w, d] = self.size;
        let (at, yaw) = match side {
            Side::North => ([x + along, z], 0.0),
            Side::South => ([x + w - along, z + d], PI),
            Side::East => ([x + w, z + along], -FRAC_PI_2),
            Side::West => ([x, z + d - along], FRAC_PI_2),
        };
        place(at, self.foot + y, yaw)
    }

    pub(super) const fn long(&self, side: Side) -> f32 {
        match side {
            Side::North | Side::South => self.size[0],
            Side::East | Side::West => self.size[1],
        }
    }

    /// The places at which pieces of 6 modules begin on a side.
    pub(super) fn sixes(&self, side: Side) -> impl Iterator<Item = f32> + use<> {
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a house is small"
        )]
        let number = (self.long(side) / 6.0).round() as usize;
        (0..number).map(|n| count(n) * 6.0)
    }
}

/// The letter of a variant.
fn letter(n: u32) -> char {
    char::from(b'a' + u8::try_from(n % 26).unwrap_or(0))
}

/// The upper walls of a house.
#[derive(Debug, Clone, Copy)]
pub(super) struct Walls {
    pub(super) style: Style,
    pub(super) floors: usize,
    pub(super) state: State,
    pub(super) edge: Edge,
}

/// How high the walls are.
pub(super) fn high(style: Style, floors: usize) -> f32 {
    up(style.floor() * floors)
}

/// One upper wall.
pub(super) fn wall(plan: &mut Plan, walls: &Walls, at: Frame, variant: u32) {
    let Walls {
        style,
        floors,
        state,
        ..
    } = *walls;
    let name = format!("{}_6x{floors}_{}", style.word(), letter(variant));
    let seed = 40 + variant * 13;
    plan.add(&name, state, at, move |name| {
        upper::upper(name, style, floors, Way::Straight, None, seed)
    });
}

/// One wall next to another house.
pub(super) fn blind(plan: &mut Plan, walls: &Walls, at: Frame, variant: u32) {
    let Walls {
        style,
        floors,
        state,
        ..
    } = *walls;
    let name = format!("{}_blind_6x{floors}_{}", style.word(), letter(variant));
    plan.add(&name, state, at, move |name| {
        upper::blind(name, style, floors, 90 + variant * 7)
    });
}

/// One wall whose end fell.
pub(super) fn torn(plan: &mut Plan, walls: &Walls, at: Frame, fell: Fell, variant: u32) {
    let Walls {
        style,
        floors,
        state,
        ..
    } = *walls;
    let side = if fell.left { "left" } else { "right" };
    let name = format!(
        "{}_torn_6x{floors}_{side}_{}",
        style.word(),
        letter(variant)
    );
    plan.add(&name, state, at, move |name| {
        upper::upper(
            name,
            style,
            floors,
            Way::Straight,
            Some(fell),
            60 + variant * 9,
        )
    });
}

/// 6 modules of the upper edge.
pub(super) fn edge(plan: &mut Plan, walls: &Walls, at: Frame, variant: u32) {
    let Walls {
        style, state, edge, ..
    } = *walls;
    let name = format!(
        "edge_6_{}_{}_{}",
        edge.word(),
        style.word(),
        letter(variant)
    );
    plan.add(&name, state, at, move |name| {
        top::edge(name, edge, style, 5 + variant)
    });
}

/// The corner of the edge at the beginning of a side.
pub(super) fn corner(plan: &mut Plan, walls: &Walls, at: Frame) {
    let edge = walls.edge;
    plan.add(
        &format!("edge_corner_{}", edge.word()),
        walls.state,
        at,
        move |name| top::corner(name, edge),
    );
}

/// The roof of a box, this high above its foot.
pub(super) fn roof(plan: &mut Plan, block: &Block, y: f32, state: State) {
    let size = block.size;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a house is small"
    )]
    let [w, d] = size.map(|n| n as usize);
    plan.add(
        &format!("roof_{w}x{d}"),
        state,
        block.on(Side::North, 0.0, y),
        move |name| top::roof(name, size, 7),
    );
}

/// Something that stands on a roof, so many modules from its north-west corner.
pub(super) fn on_roof(
    plan: &mut Plan,
    block: &Block,
    [x, z]: [f32; 2],
    [y, yaw]: [f32; 2],
    what: (&str, State),
    make: impl Fn(Name) -> Piece + 'static,
) {
    let at = place(
        [block.at[0] + x, block.at[1] + z],
        block.foot + y + 0.02,
        yaw,
    );
    plan.add(what.0, what.1, at, make);
}
