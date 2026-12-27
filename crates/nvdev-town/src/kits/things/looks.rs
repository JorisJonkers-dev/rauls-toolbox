// SPDX-License-Identifier: GPL-3.0-only

//! The surfaces of this kit, which are few, so that the pictures stay small in the memory of a card. What differs from one
//! thing to the next is the tint, and the place in the picture.

use super::rubble::byte;
use super::tools::{Point, Tools, part, weather};
use crate::kit::{Kind, Material, Name, Part, Piece, Solid, State, Surface};
use crate::write::Turn;

/// What bright metal is made of. It has lost its shine in places, and there it rusts.
pub(super) const CHROME: Material = Material::Steel;

/// A material as something in this state has it. What has burnt is rust and nothing else.
pub(super) const fn dull(kind: Material, state: State) -> Surface {
    match (kind, state) {
        (Material::Steel, State::Ruined) => Surface::new(Material::Rust, state),
        (Material::Steel, _) => old(kind, 0.62),
        _ => Surface::new(kind, state),
    }
}

/// A material with a wear of its own.
pub(super) const fn old(kind: Material, wear: f32) -> Surface {
    Surface {
        wear,
        ..Surface::new(kind, State::Worn)
    }
}

/// The paint of a car. What has burnt has none.
pub(super) fn paint(colour: [u8; 3], state: State) -> Surface {
    // As the sun has bleached it. The sides, which it seldom reached, get a tint.
    let colour = [(0, 214), (1, 206), (2, 186)].map(|(n, chalk): (usize, u16)| {
        let mixed = (u16::from(colour[n]) * 62 + chalk * 38) / 100;
        u8::try_from(mixed).unwrap_or(u8::MAX)
    });
    match state {
        State::Ruined => Surface::new(Material::Rust, state),
        State::Broken => old(Material::CarPaint, 0.85).colour(colour),
        _ => old(Material::CarPaint, 0.58).colour(colour),
    }
}

/// Parts by their surface: each surface is drawn once for a piece.
#[derive(Debug, Clone, Default)]
pub(super) struct Things {
    pub(super) parts: Vec<Part>,
    /// What is seen from afar.
    pub(super) far: Vec<Part>,
    /// What one bumps into. None: a box around all of it.
    pub(super) solid: Option<Vec<Solid>>,
}

/// Whether one sees what is below a part at one of its points.
pub(super) fn is_film(part: &Part) -> bool {
    part.tint.iter().any(|tint| tint[3] < u8::MAX)
}

impl Things {
    /// The part with this surface that hides what is behind it.
    pub(super) fn of(&mut self, surface: Surface) -> &mut Part {
        let place = self
            .parts
            .iter()
            .position(|part| part.surface == surface && !is_film(part));
        let place = place.unwrap_or_else(|| {
            self.parts.push(part(surface));
            self.parts.len() - 1
        });
        &mut self.parts[place]
    }

    pub(super) fn join(&mut self, other: Self) {
        for one in other.parts {
            if is_film(&one) {
                self.parts.push(one);
            } else {
                self.of(one.surface).append(&one);
            }
        }
    }

    pub(super) fn moved(&mut self, by: Point, turn: &Turn) {
        for one in &mut self.parts {
            one.moved(0, by, turn);
        }
    }

    pub(super) fn mirrored(&self) -> Self {
        Self {
            parts: self.parts.iter().map(Tools::mirrored).collect(),
            ..Self::default()
        }
    }

    /// Lets it down or up until its lowest point is on the ground, and drops parts without a triangle.
    pub(super) fn settle(&mut self) {
        self.parts.retain(|part| !part.triangles.is_empty());
        let points = self.parts.iter().flat_map(|part| &part.at);
        let low = points.fold(f32::MAX, |low, at| low.min(at[1]));
        self.moved([0.0, -low, 0.0], &Turn::new([0.0; 3]));
    }
}

/// The picture from which a surface is drawn, so that a card holds one for all that is alike: cloth of one kind, whatever its
/// colour, and metal that is nearly as old.
fn picture(surface: Surface) -> Surface {
    use Material::{
        BareBoards, Canvas, Concrete, Cotton, DryEarth, Galvanised, Glass, Leather, PaintedBoards,
        PaintedMetal, PoleWood, Rubber, Rust, Sand, WoodenFloor, Wool,
    };
    const WHITE: Option<[u8; 3]> = Some([196, 194, 182]);
    let own = surface.wear;
    let old = own.max(0.7);
    let (wear, colour) = match (surface.kind, surface.colour) {
        (Cotton | Leather, _) => (0.4, Some([206, 200, 184])),
        (Wool, _) => (0.4, Some([150, 130, 92])),
        (Canvas, _) => (0.4, Some([190, 170, 134])),
        (Rubber, Some(_)) => (0.4, Some([206, 192, 172])),
        (PoleWood, _) => (0.75, Some([158, 134, 98])),
        (Rust | BareBoards, _) => (old, None),
        // The rust in a paint and the wood below it would take the tint too, so only what is nearly alike shares a picture.
        (PaintedMetal, None | Some([150 | 120, ..]))
        | (Rubber | Concrete | Glass | Sand | DryEarth | Galvanised | WoodenFloor, _) => {
            (0.4, None)
        }
        (PaintedMetal, Some([72 | 64, ..])) => (own, Some([82, 104, 118])),
        (PaintedMetal, Some([186 | 168 | 126 | 198, ..])) => (own, WHITE),
        (PaintedBoards, colour) if colour != Some([156, 74, 58]) => (own, None),
        (_, colour) => (own, colour),
    };
    Surface {
        wear,
        colour,
        ..surface
    }
}

/// Draws all parts of a piece from the pictures that things share. What the picture is lighter than they are is a tint.
pub(super) fn share(piece: &mut Piece) {
    for parts in [&mut piece.near, &mut piece.far] {
        let mut all: Vec<Part> = Vec::new();
        for mut one in std::mem::take(parts) {
            let colour = |of: Surface| of.colour.unwrap_or_else(|| of.kind.facts().colour);
            let own = colour(one.surface);
            one.surface = picture(one.surface);
            let from = colour(one.surface);
            if own != from {
                let by: [f32; 3] = std::array::from_fn(|n| f32::from(own[n]) / f32::from(from[n]));
                one.tint.resize(one.at.len(), [u8::MAX; 4]);
                for tint in &mut one.tint {
                    for (part, by) in tint.iter_mut().zip(by) {
                        *part = byte(f32::from(*part) / 255.0 * by);
                    }
                }
            }
            let film = is_film(&one);
            let same = |part: &&mut Part| part.surface == one.surface && !is_film(part);
            match all.iter_mut().find(same).filter(|_| !film) {
                Some(part) => part.append(&one),
                None => all.push(one),
            }
        }
        *parts = all;
    }
}

/// The smallest box around some parts: its lowest corner and its highest one.
pub(super) fn bounds(parts: &[Part]) -> [Point; 2] {
    let points = parts.iter().flat_map(|part| &part.at);
    points.fold([[f32::MAX; 3], [f32::MIN; 3]], |[low, high], at| {
        [
            std::array::from_fn(|n| low[n].min(at[n])),
            std::array::from_fn(|n| high[n].max(at[n])),
        ]
    })
}

/// A piece that stands still, with dirt at its foot. One bumps into it when it is larger than a hand.
pub(super) fn piece(name: &str, state: State, mut all: Things, seed: u32) -> Piece {
    all.parts.retain(|part| !part.triangles.is_empty());
    let [low, high] = bounds(&all.parts);
    let half = [0, 1, 2].map(|n| (high[n] - low[n]) / 2.0);
    // What hangs in the air has no foot.
    let light = weather(
        seed,
        if low[1] < -0.1 {
            0.0
        } else {
            (half[1] * 0.5).min(0.35)
        },
    );
    // Earth has no dirt on it.
    let earth =
        |part: &&mut Part| !matches!(part.surface.kind, Material::DryEarth | Material::Sand);
    for one in all.parts.iter_mut().filter(earth) {
        one.shaded(|at, faces| light([at[0], at[1] - low[1], at[2]], faces));
    }
    let centre = [0, 1, 2].map(|n| f32::midpoint(low[n], high[n]));
    let whole = Solid::Box {
        centre,
        half,
        yaw: 0.0,
    };
    // What one can pick up or push falls to the ground, and needs a body for it.
    let falls = matches!(
        super::kind(name),
        Kind::Pushed | Kind::Taken | Kind::Seat | Kind::Holds
    );
    let large = falls || (half.iter().any(|n| *n > 0.22) && half[1] > 0.07);
    Piece {
        near: all.parts,
        far: all.far,
        solid: all
            .solid
            .unwrap_or_else(|| if large { vec![whole] } else { Vec::new() }),
        ..Piece::new(Name::new("things", name, state))
    }
}
