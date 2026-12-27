// SPDX-License-Identifier: GPL-3.0-only

//! The grass of a cell, as a function of its land.
//!
//! **Spots.** The whole worldspace has a grid of spots, and at each of them every grass gets its chance. A tuft stands a
//! little off its spot. It belongs to the cell in which it stands and not to that of its spot, so a cell looks at the spots
//! around it too, and two neighbours agree on every tuft without asking each other. That is why no edge of a cell is seen.
//!
//! **Chance.** It is the density of the grass times what is seen of its texture there. So the grass gets thinner where the
//! texture fades. Where the ground is too steep, or the water too near, nothing grows.
//!
//! **What rests on what.** That the density is a chance in percent, and that the range of the place shifts a tuft, is how
//! the wiki of the editor describes the fields, as far as an extract of its page Grass in a search says (2026-12-26). The
//! page itself could not be read, so all of it is a `[hypothesis]`, and so are how far apart the spots are, how the opacity
//! counts, and what the ranges do. The request `grass-placement` asks for the numbers. An answer changes this file alone.
//!
//! No function of the system's own mathematics is used here, because those give other last digits on other systems.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::Forms;
use nvsim_world::Ground;

use super::{FromWater, GrassForm, GrassesForm, WaterSide};

/// The way between two spots, in units of a plugin: half the way between two points of the land. A choice of this engine.
pub const SPOT: f32 = 64.0;
/// The spots along a side of a cell.
const SPOTS: i64 = 64;
/// The side of a cell.
const CELL: f32 = SPOT * 64.0;
/// The furthest that a tuft can stand from its spot, along each axis.
const FARTHEST: f32 = 512.0;
/// Every tuft can stand as far from its spot as half the way to the next one, or rows would be seen.
const NEAREST: f32 = SPOT / 2.0;
/// The most tufts of one grass at a spot.
const MOST_AT_A_SPOT: f32 = 4.0;
/// The lowest tuft, beside one of the height in its file.
const LOWEST: f32 = 0.1;

const _: () = assert!(Ground::SIDE == 33 && SPOTS == 64 && CELL == Ground::STEP * 32.0);

/// The squares between the points of the land, along a side of a cell and of a quarter.
const SQUARES: usize = Ground::SIDE - 1;
const QUARTER: usize = Ground::QUARTER_SIDE - 1;

/// What every plugin says about grass, for a thread that grows some.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Grasses {
    kinds: BTreeMap<FormId, GrassForm>,
    /// Which of them each texture of the land has.
    textures: BTreeMap<FormId, Box<[FormId]>>,
}

/// The land of a cell, as far as grass asks for it.
#[derive(Debug, Clone, Copy)]
pub struct Soil<'a> {
    /// The surface.
    pub ground: &'a Ground,
    /// The place of the cell on the grid of its worldspace, to the east and to the north.
    pub grid: [i32; 2],
    /// How high its water is.
    pub water: Option<f32>,
}

/// One tuft of grass, with the axes and the unit of a plugin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuft {
    /// Where it stands, in its worldspace.
    pub place: [f32; 3],
    /// Which way it points. The length is 1.
    pub up: [f32; 3],
    /// How far it is turned about that, as a part of a whole turn.
    pub turn: f32,
    /// How many times wider than in its file it is.
    pub width: f32,
    /// How many times higher.
    pub height: f32,
    /// The colour of the ground there, red, green and blue from 0 to 1, stored as the land has it.
    pub ground: [f32; 3],
    /// What is left of its brightness, from 0 to 1.
    pub light: f32,
}

impl Grasses {
    /// Those of a game.
    #[must_use]
    pub fn of(forms: Forms<'_>) -> Self {
        let kinds = forms.ids_of::<GrassForm>();
        let kinds = kinds.filter_map(|id| Some((id, forms.get::<GrassForm>(id)?.clone())));
        let textures = forms.ids_of::<GrassesForm>();
        let textures =
            textures.filter_map(|id| Some((id, forms.get::<GrassesForm>(id)?.0.clone())));
        Self {
            kinds: kinds.collect(),
            textures: textures.filter(|(_, all)| !all.is_empty()).collect(),
        }
    }

    /// What a plugin says about a grass.
    #[must_use]
    pub fn kind(&self, id: FormId) -> Option<&GrassForm> {
        self.kinds.get(&id)
    }

    /// The grasses that are named by a texture and that no plugin has, or that were left out because they are damaged.
    pub fn missing(&self) -> impl Iterator<Item = (FormId, FormId)> {
        let named = self.textures.iter();
        let named = named.flat_map(|(texture, all)| all.iter().map(move |one| (*texture, *one)));
        named.filter(|(_, grass)| !self.kinds.contains_key(grass))
    }

    /// The grasses of a ground, each with the textures on which it grows.
    fn on(&self, ground: &Ground) -> BTreeMap<FormId, Vec<FormId>> {
        let mut all: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for texture in ground.textures() {
            for grass in self.textures.get(&texture).into_iter().flatten() {
                all.entry(*grass).or_default().push(texture);
            }
        }
        all
    }
}

/// Grows the grass of a cell: the tufts of each kind that has some. `density` is how much of it the player wants, and 1 is as
/// much as the files say. With less the tufts that are left stand where they stood before.
#[must_use]
pub fn grow(grasses: &Grasses, soil: Soil<'_>, density: f32) -> BTreeMap<FormId, Vec<Tuft>> {
    let kinds = grasses.on(soil.ground).into_iter();
    let grown = kinds.filter_map(|(id, textures)| {
        let form = grasses.kind(id)?;
        let tufts = Bed {
            soil,
            form,
            id,
            textures: &textures,
            wanted: f32::from(form.density.min(100)) / 100.0 * density.max(0.0),
            up: form.slopes.map(up_of),
        }
        .tufts();
        (!tufts.is_empty()).then_some((id, tufts))
    });
    grown.collect()
}

/// Where one grass of a cell can grow.
struct Bed<'a> {
    soil: Soil<'a>,
    form: &'a GrassForm,
    id: FormId,
    /// The textures that have it.
    textures: &'a [FormId],
    /// How many tufts stand at a spot where its texture covers everything.
    wanted: f32,
    /// How far up the ground faces on its least and on its most slope.
    up: [f32; 2],
}

impl Bed<'_> {
    fn tufts(&self) -> Vec<Tuft> {
        let range = self.form.place_range.clamp(NEAREST, FARTHEST);
        #[expect(clippy::cast_possible_truncation, reason = "it is at most 8")]
        let beside = (range / SPOT).ceil() as i64;
        let first = self.soil.grid.map(|at| i64::from(at) * SPOTS);
        let along = || -beside..SPOTS + beside;
        let spots = along().flat_map(|y| along().map(move |x| [x, y]));
        let wanted = self.wanted.min(MOST_AT_A_SPOT);
        let mut tufts = Vec::new();
        for spot in spots {
            let mut number = 0;
            // One more tuft at a spot does not move those that are there.
            while f32::from(number) < wanted {
                let seed = [first[0] + spot[0], first[1] + spot[1]];
                let chance = Chance::of(seed, self.id, number);
                tufts.extend(self.tuft(spot, range, f32::from(number), wanted, chance));
                number += 1_u8;
            }
        }
        tufts
    }

    /// The tuft with this number at a spot, when it stands in this cell and may grow there.
    fn tuft(
        &self,
        spot: [i64; 2],
        range: f32,
        number: f32,
        wanted: f32,
        mut chance: Chance,
    ) -> Option<Tuft> {
        let decides = chance.next();
        let off = [chance.next(), chance.next()].map(|part| (2.0 * part - 1.0) * range);
        #[expect(clippy::cast_precision_loss, reason = "it is from -8 to 72")]
        let middle = spot.map(|at| (at as f32 + 0.5) * SPOT);
        let at = [middle[0] + off[0], middle[1] + off[1]];
        // One that stands on the border belongs to the cell that begins there.
        if at.iter().any(|at| !(0.0..CELL).contains(at)) {
            return None;
        }
        let here = Here::of(self.soil.ground, at);
        let covers = here.share_of(self.textures);
        if number + decides >= wanted * covers {
            return None;
        }
        let [least, most] = self.up;
        if here.up[2] > least || here.up[2] < most {
            return None;
        }
        if !self.form.from_water.allows(here.height, self.soil.water) {
            return None;
        }
        let up = if self.form.fits_to_slope {
            here.up
        } else {
            [0.0, 0.0, 1.0]
        };
        let height = 1.0 + (2.0 * chance.next() - 1.0) * self.form.height_range;
        let height = height.max(LOWEST);
        #[expect(clippy::cast_precision_loss, reason = "a worldspace is small")]
        let corner = self.soil.grid.map(|at| at as f32 * CELL);
        Some(Tuft {
            place: [corner[0] + at[0], corner[1] + at[1], here.height],
            up,
            turn: chance.next(),
            width: if self.form.is_uniform { height } else { 1.0 },
            height,
            ground: here.colour(),
            light: (1.0 - chance.next() * self.form.colour_range).clamp(0.0, 1.0),
        })
    }
}

impl FromWater {
    /// Whether a grass with this rule grows at this height. Without water it is as if that were infinitely far below, which is
    /// a `[hypothesis]` like the reading of the rules.
    fn allows(self, height: f32, water: Option<f32>) -> bool {
        let above = water.map_or(f32::INFINITY, |water| height - water);
        let amount = f32::from(self.amount);
        match self.side {
            WaterSide::AboveAtLeast => above >= amount,
            WaterSide::AboveAtMost => (0.0..=amount).contains(&above),
            WaterSide::BelowAtLeast => -above >= amount,
            WaterSide::BelowAtMost => (-amount..=0.0).contains(&above),
            WaterSide::EitherAtLeast => above.abs() >= amount,
            WaterSide::EitherAtMost => above.abs() <= amount,
            WaterSide::EitherAtMostAbove => above <= amount,
            WaterSide::EitherAtMostBelow => above >= -amount,
        }
    }
}

/// One place of a ground.
struct Here<'a> {
    ground: &'a Ground,
    /// The square of the land in which it is, and where in that.
    square: [usize; 2],
    part: [f32; 2],
    height: f32,
    /// Where the triangle faces on which it is.
    up: [f32; 3],
}

impl<'a> Here<'a> {
    /// `at` is counted from the south-west corner of the cell, and is in it.
    fn of(ground: &'a Ground, at: [f32; 2]) -> Self {
        let squares = at.map(|at| at / Ground::STEP);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is from 0 to 32"
        )]
        let square = squares.map(|at| (at as usize).min(SQUARES - 1));
        #[expect(clippy::cast_precision_loss, reason = "it is below 32")]
        let part = [0, 1].map(|axis| squares[axis] - square[axis] as f32);
        let [x, y] = square;
        let [east, north] = part;
        let height = |over: usize, up: usize| ground.height(x + over, y + up);
        let [sw, se, nw, ne] = [height(0, 0), height(1, 0), height(0, 1), height(1, 1)];
        // How far it goes up to the east and to the north on the triangle. The squares are cut as in the picture: in one
        // direction and in the other by turns.
        let (to_east, to_north, from) = if (x + y).is_multiple_of(2) {
            if north <= east {
                (se - sw, ne - se, sw)
            } else {
                (ne - nw, nw - sw, sw)
            }
        } else if east + north <= 1.0 {
            (se - sw, nw - sw, sw)
        } else {
            (ne - nw, ne - se, se + nw - ne)
        };
        let [a, b] = [-to_east / Ground::STEP, -to_north / Ground::STEP];
        let length = (a * a + b * b + 1.0).sqrt();
        Self {
            ground,
            square,
            part,
            height: from + to_east * east + to_north * north,
            up: [a / length, b / length, 1.0 / length],
        }
    }

    /// The number between those at the four corners of the square.
    fn between(&self, corner: impl Fn(usize, usize) -> f32) -> f32 {
        let [x, y] = self.square;
        let [east, north] = self.part;
        let row = |y| corner(x, y) * (1.0 - east) + corner(x + 1, y) * east;
        row(y) * (1.0 - north) + row(y + 1) * north
    }

    /// How much of the ground is seen as one of these textures: what each covers, less what lies on it.
    fn share_of(&self, textures: &[FormId]) -> f32 {
        let [x, y] = self.square;
        let [west, south] = [x, y].map(|at| at / QUARTER * QUARTER);
        let quarter = &self.ground.quarters()[y / QUARTER * 2 + x / QUARTER];
        let has = |texture: Option<FormId>| texture.is_some_and(|one| textures.contains(&one));
        let mut share = f32::from(u8::from(has(quarter.base)));
        for layer in &quarter.layers {
            let covers = self.between(|x, y| {
                let point = (y - south) * Ground::QUARTER_SIDE + x - west;
                f32::from(layer.opacity[point]) / 255.0
            });
            share *= 1.0 - covers;
            if has(layer.texture) {
                share += covers;
            }
        }
        share
    }

    fn colour(&self) -> [f32; 3] {
        [0, 1, 2].map(|part| self.between(|x, y| f32::from(self.ground.colour(x, y)[part]) / 255.0))
    }
}

/// How far up the ground faces on a slope of so many degrees: the cosine, by its series, so that it is the same everywhere.
fn up_of(degrees: u8) -> f32 {
    let angle = f64::from(degrees.min(90)) * (std::f64::consts::PI / 180.0);
    let square = angle * angle;
    let parts = [132.0, 90.0, 56.0, 30.0, 12.0, 2.0];
    let sum = parts
        .iter()
        .fold(1.0, |sum, part| 1.0 - square / part * sum);
    #[expect(clippy::cast_possible_truncation, reason = "it is from 0 to 1")]
    let up = sum as f32;
    // A flat ground has no slope, whatever the last digit says.
    if degrees == 0 { 1.0 } else { up }
}

/// Numbers that look like chance and are always the same for a spot.
struct Chance(u64);

impl Chance {
    fn of(spot: [i64; 2], grass: FormId, number: u8) -> Self {
        let parts = [
            spot[0].cast_unsigned(),
            spot[1].cast_unsigned(),
            grass.as_u64(),
            u64::from(number),
        ];
        // An odd number between each two, or two spots that are close would have numbers that are close.
        let seed = parts
            .iter()
            .fold(RATIO, |seed, part| stir(seed ^ part.wrapping_mul(RATIO)));
        Self(seed)
    }

    /// The next one, from 0 to below 1.
    fn next(&mut self) -> f32 {
        self.0 = stir(self.0.wrapping_add(RATIO));
        #[expect(clippy::cast_precision_loss, reason = "24 bits fit")]
        let part = (self.0 >> 40) as f32;
        part / 16_777_216.0
    }
}

/// The golden ratio as a whole number of 64 bits.
const RATIO: u64 = 0x9e37_79b9_7f4a_7c15;

/// Spreads a change of one bit over all of them: it multiplies, and folds the upper half on the lower one.
const fn stir(number: u64) -> u64 {
    let number = (number ^ (number >> 32)).wrapping_mul(RATIO);
    let number = (number ^ (number >> 32)).wrapping_mul(RATIO);
    number ^ (number >> 32)
}

#[cfg(test)]
pub(super) mod testing;
#[cfg(test)]
mod tests;
