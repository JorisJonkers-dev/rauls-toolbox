// SPDX-License-Identifier: GPL-3.0-only
//! What is seen of a picture, as square cells of the card.
//!
//! A picture may be stretched on its card. The cells are square on the card and not in the picture, so that a length is the
//! same in all directions. There are at most [`FINEST`] of them along the longer side, however large the picture is.

use crate::chance::stir;
use crate::picture::{Picture, Reason};
use crate::vector::{Flat, number, short, whole};

/// The most cells along the longer side of a card.
pub const FINEST: i32 = 512;
/// The fewest cells there. A small picture gets several cells for a pixel, because a blade needs a few of them.
const COARSEST: i32 = 192;
/// So many times as long as wide a card may be.
const LONGEST: f64 = 32.0;
/// Each cell looks at so many places of the picture in a row, in as many rows.
const LOOKS: i32 = 4;
/// A cell is filled when so many of its 16 places are. It is less than half, so that thin blades do not break.
const ENOUGH: usize = 6;

/// The way to a cell beside another one, in fifths of a cell. The way to one at a corner is [`ACROSS`].
pub const BESIDE: u32 = 5;
/// See [`BESIDE`].
pub const ACROSS: u32 = 7;

/// No piece, no node, no blade.
pub const NONE: u32 = u32::MAX;

/// The eight cells around a cell, and how far they are.
const AROUND: [(i32, i32, u32); 8] = [
    (-1, -1, ACROSS),
    (0, -1, BESIDE),
    (1, -1, ACROSS),
    (-1, 0, BESIDE),
    (1, 0, BESIDE),
    (-1, 1, ACROSS),
    (0, 1, BESIDE),
    (1, 1, ACROSS),
];

/// Which cells of a card are filled. The first row is the upper one.
#[derive(Debug, Clone, PartialEq)]
pub struct Mask {
    pub wide: i32,
    pub high: i32,
    pub cells: Vec<bool>,
    /// How long a cell is in the unit of the card.
    pub unit: f64,
    part: [f64; 4],
}

/// Cells that hang together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    pub cells: usize,
    /// The first column and row, and the last ones.
    pub from: [i32; 2],
    pub to: [i32; 2],
}

/// The pieces of a mask, and for each cell the number of its piece or [`NONE`].
#[derive(Debug)]
pub struct Pieces {
    pub all: Vec<Piece>,
    pub of: Vec<u32>,
}

/// Whether all the pieces together are more or less one filled rectangle that is no thin blade.
pub fn is_block(pieces: &[Piece], filled: usize) -> bool {
    let side = |axis: usize| {
        let low = pieces.iter().map(|piece| piece.from[axis]).min();
        let high = pieces.iter().map(|piece| piece.to[axis]).max();
        f64::from(high.unwrap_or(0) - low.unwrap_or(0) + 1)
    };
    number(filled) >= side(0) * side(1) * 0.9 && side(0) >= side(1) * 0.25
}

impl Mask {
    /// The mask of a picture on a card of this size, without specks and pinholes.
    pub fn of(picture: &Picture<'_>, size: [f32; 2], finest: i32) -> Result<Self, Reason> {
        picture.check()?;
        let [width, height] = size.map(f64::from);
        let is_size = |side: f64| (1e-6..1e9).contains(&side);
        if !is_size(width) || !is_size(height) || width.max(height) > width.min(height) * LONGEST {
            return Err(Reason::BrokenSize);
        }
        let part = picture.part.map(f64::from);
        let long = width.max(height);
        let pixels = [
            f64::from(picture.width) * (part[2] - part[0]) * long / width,
            f64::from(picture.height) * (part[3] - part[1]) * long / height,
        ];
        let finest = finest.min(FINEST);
        let steps = whole(pixels[0].max(pixels[1]).round()).clamp(COARSEST.min(finest), finest);
        let unit = long / f64::from(steps);
        let count = |side: f64| whole((side / unit).round()).clamp(1, finest);
        let (wide, high) = (count(width), count(height));
        let columns = looks(wide, part[0], part[2], picture.width);
        let rows = looks(high, part[1], part[3], picture.height);
        let width = picture.width as usize;
        let mut cells = Vec::with_capacity(columns.len() * rows.len() / 16);
        for rows in rows.as_chunks::<{ LOOKS as usize }>().0 {
            let rows = rows.map(|row| &picture.rgba[row * width * 4..][..width * 4]);
            for columns in columns.as_chunks::<{ LOOKS as usize }>().0 {
                let is_seen = |row: &[u8]| {
                    let seen = columns
                        .iter()
                        .filter(|x| row[**x * 4 + 3] >= picture.cutoff);
                    seen.count()
                };
                cells.push(rows.into_iter().map(is_seen).sum::<usize>() >= ENOUGH);
            }
        }
        if cells.iter().all(|filled| *filled) {
            return Err(Reason::NothingSeeThrough);
        }
        let mut mask = Self {
            wide,
            high,
            cells,
            unit,
            part,
        };
        mask.tidy();
        if mask.cells.iter().any(|filled| *filled) {
            Ok(mask)
        } else {
            Err(Reason::NothingToSee)
        }
    }

    /// Takes specks away and fills pinholes.
    fn tidy(&mut self) {
        let least = (self.cells.len() / 16_000).max(4);
        let specks = self.pieces(true);
        let holes = self.pieces(false);
        for (cell, filled) in self.cells.iter_mut().enumerate() {
            let pieces = if *filled { &specks } else { &holes };
            let piece = pieces.all[pieces.of[cell] as usize];
            let is_at_edge = piece.from[0] == 0
                || piece.from[1] == 0
                || piece.to[0] == self.wide - 1
                || piece.to[1] == self.high - 1;
            if piece.cells < least && (*filled || !is_at_edge) {
                *filled = !*filled;
            }
        }
    }

    /// The number of the cell in this column and row.
    pub fn at(&self, x: i32, y: i32) -> Option<usize> {
        let is_in = (0..self.wide).contains(&x) && (0..self.high).contains(&y);
        is_in.then(|| (y * self.wide + x).unsigned_abs() as usize)
    }

    /// Whether a cell is filled. Outside of the card none is.
    pub fn is_filled(&self, x: i32, y: i32) -> bool {
        self.at(x, y).is_some_and(|cell| self.cells[cell])
    }

    /// The column and the row of a cell.
    pub fn place(&self, cell: usize) -> [i32; 2] {
        let cell = i32::try_from(cell).unwrap_or(0);
        [cell % self.wide, cell / self.wide]
    }

    /// The middle of a cell.
    pub fn middle(&self, cell: usize) -> Flat {
        self.place(cell).map(|side| f64::from(side) + 0.5)
    }

    /// The filled cells, from the upper left.
    pub fn filled(&self) -> impl Iterator<Item = usize> {
        let all = self.cells.iter().enumerate();
        all.filter_map(|(cell, filled)| filled.then_some(cell))
    }

    /// The filled cells around one, each with the way to it.
    pub fn around(&self, cell: usize) -> impl Iterator<Item = (usize, u32)> {
        let [x, y] = self.place(cell);
        AROUND.into_iter().filter_map(move |(right, down, way)| {
            let other = self.at(x + right, y + down)?;
            self.cells[other].then_some((other, way))
        })
    }

    /// The pieces of filled cells, or of empty ones. Filled cells hang together at a corner too.
    pub fn pieces(&self, filled: bool) -> Pieces {
        let mut pieces = Pieces {
            all: Vec::new(),
            of: vec![NONE; self.cells.len()],
        };
        let mut next = Vec::new();
        for first in 0..self.cells.len() {
            if self.cells[first] != filled || pieces.of[first] != NONE {
                continue;
            }
            let number = u32::try_from(pieces.all.len()).unwrap_or(NONE);
            let mut piece = Piece {
                cells: 0,
                from: [i32::MAX; 2],
                to: [0; 2],
            };
            pieces.of[first] = number;
            next.push(first);
            while let Some(cell) = next.pop() {
                let place = self.place(cell);
                piece.cells += 1;
                for side in 0..2 {
                    piece.from[side] = piece.from[side].min(place[side]);
                    piece.to[side] = piece.to[side].max(place[side]);
                }
                for (right, down, way) in AROUND {
                    if way == ACROSS && !filled {
                        continue;
                    }
                    let Some(other) = self.at(place[0] + right, place[1] + down) else {
                        continue;
                    };
                    if self.cells[other] == filled && pieces.of[other] == NONE {
                        pieces.of[other] = number;
                        next.push(other);
                    }
                }
            }
            pieces.all.push(piece);
        }
        pieces
    }

    /// How far each cell is from the nearest empty one, in fifths of a cell. Outside of the card all is empty.
    pub fn to_edge(&self) -> Vec<u32> {
        self.to_empty(0)
    }

    /// The same, when the nearest empty cell outside of the card is `outside` away from its edge.
    pub fn to_empty(&self, outside: u32) -> Vec<u32> {
        let mut far = vec![0; self.cells.len()];
        let step = |far: &[u32], cell: usize, ways: &[(i32, i32, u32)]| {
            let [x, y] = self.place(cell);
            let nearest = ways.iter().map(|(right, down, way)| {
                let other = self.at(x + right, y + down);
                other.map_or(outside, |other| far[other]) + way
            });
            nearest.min().unwrap_or(0)
        };
        for cell in self.filled() {
            far[cell] = step(&far, cell, &AROUND[..4]);
        }
        for cell in (0..self.cells.len()).rev() {
            if self.cells[cell] {
                far[cell] = far[cell].min(step(&far, cell, &AROUND[4..]));
            }
        }
        far
    }

    /// A number that is another one for nearly every other mask.
    pub fn seed(&self) -> u64 {
        let start = stir(
            self.wide.unsigned_abs().into(),
            self.high.unsigned_abs().into(),
        );
        self.cells.chunks(64).fold(start, |seed, cells| {
            let bits = cells
                .iter()
                .fold(0, |bits, cell| bits << 1 | u64::from(*cell));
            stir(seed, bits)
        })
    }

    /// Where a point of the mask is in the whole picture.
    pub fn in_picture(&self, [x, y]: Flat) -> [f32; 2] {
        let [left, top, right, bottom] = self.part;
        let along = |at: f64, cells: i32, from: f64, to: f64| {
            short(from + (to - from) * (at / f64::from(cells)).clamp(0.0, 1.0))
        };
        [
            along(x, self.wide, left, right),
            along(y, self.high, top, bottom),
        ]
    }

    /// Where a point of the mask is on the card, from the middle of its lower edge: to the right and up.
    pub fn on_card(&self, [x, y]: Flat) -> [f64; 2] {
        [
            (x - f64::from(self.wide) / 2.0) * self.unit,
            (f64::from(self.high) - y) * self.unit,
        ]
    }
}

/// The columns, or the rows, of the picture at which the cells look: four for each.
fn looks(cells: i32, from: f64, to: f64, pixels: u32) -> Vec<usize> {
    let all = cells * LOOKS;
    let last = pixels - 1;
    let look = |number: i32| {
        let share = (f64::from(number) + 0.5) / f64::from(all);
        let pixel = whole((from + (to - from) * share) * f64::from(pixels));
        u32::try_from(pixel).unwrap_or(0).min(last) as usize
    };
    (0..all).map(look).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::made::Sheet;

    fn mask(sheet: &Sheet, size: [f32; 2]) -> Result<Mask, Reason> {
        Mask::of(&sheet.picture(), size, FINEST)
    }

    #[test]
    fn a_stretched_picture_gets_cells_that_are_square_on_the_card() {
        // It is twice as wide as high in pixels, and the card is twice as high as wide.
        let sheet = Sheet::from(256, 128, |x, y| x >= 64 && y >= 32);
        let mask = mask(&sheet, [1.0, 2.0]).unwrap();
        assert_eq!((mask.wide, mask.high), (256, 512));
        assert!((mask.unit - 2.0 / 512.0).abs() < 1e-12);
        assert!(mask.is_filled(64, 128) && !mask.is_filled(63, 128) && !mask.is_filled(64, 127));
        assert_eq!(mask.in_picture([64.0, 128.0]), [0.25, 0.25]);
        assert_eq!(mask.on_card([64.0, 128.0]), [-0.25, 1.5]);
    }

    #[test]
    fn a_small_picture_gets_more_cells_and_a_large_one_fewer() {
        let small = Sheet::from(16, 16, |x, _| x < 8);
        let small = mask(&small, [1.0, 1.0]).unwrap();
        assert_eq!((small.wide, small.high), (192, 192));
        assert!(small.is_filled(95, 0) && !small.is_filled(96, 0));
        let large = Sheet::from(1024, 1024, |x, _| x < 512);
        let large = mask(&large, [1.0, 1.0]).unwrap();
        assert_eq!((large.wide, large.high), (512, 512));
        assert!(large.is_filled(255, 0) && !large.is_filled(256, 0));
    }

    #[test]
    fn only_the_part_of_the_card_counts() {
        let sheet = Sheet::from(400, 200, |x, y| x >= 300 && y < 100);
        let picture = sheet.picture().part([0.5, 0.0, 1.0, 1.0]);
        let mask = Mask::of(&picture, [1.0, 1.0], FINEST).unwrap();
        assert_eq!((mask.wide, mask.high), (200, 200));
        assert!(mask.is_filled(100, 99) && !mask.is_filled(99, 99) && !mask.is_filled(100, 100));
        assert_eq!(mask.in_picture([100.0, 0.0]), [0.75, 0.0]);
    }

    #[test]
    fn specks_go_and_pinholes_are_filled() {
        let sheet = Sheet::from(200, 200, |x, y| {
            let is_block = (50..150).contains(&x) && (50..150).contains(&y);
            (is_block && (x, y) != (100, 100)) || (x, y) == (10, 10)
        });
        let mask = mask(&sheet, [1.0, 1.0]).unwrap();
        assert!(mask.is_filled(100, 100) && !mask.is_filled(10, 10));
        assert_eq!(mask.filled().count(), 10_000);
    }

    #[test]
    fn an_empty_piece_at_the_edge_stays_open() {
        let sheet = Sheet::from(200, 200, |x, y| x != 199 || y != 100);
        let mask = mask(&sheet, [1.0, 1.0]).unwrap();
        assert!(mask.is_filled(198, 100));
        assert!(!mask.is_filled(199, 100));
    }

    #[test]
    fn pieces_hang_together_at_a_corner_and_holes_do_not() {
        let sheet = Sheet::from(200, 200, |x, y| (x < 100) == (y < 100));
        let mask = mask(&sheet, [1.0, 1.0]).unwrap();
        assert_eq!(mask.pieces(true).all.len(), 1);
        let holes = mask.pieces(false).all;
        assert_eq!(holes.len(), 2);
        assert_eq!(
            holes[0],
            Piece {
                cells: 10_000,
                from: [100, 0],
                to: [199, 99]
            }
        );
    }

    #[test]
    fn the_way_to_the_edge_grows_to_the_middle() {
        let sheet = Sheet::from(200, 200, |x, y| {
            (50..71).contains(&x) && (0..200).contains(&y)
        });
        let mask = mask(&sheet, [1.0, 1.0]).unwrap();
        let far = mask.to_edge();
        let at = |x, y| far[mask.at(x, y).unwrap()];
        assert_eq!([at(49, 100), at(50, 100), at(60, 100)], [0, 5, 55]);
        assert_eq!(at(70, 100), 5);
        // The end of the card is an edge too.
        assert_eq!([at(60, 0), at(60, 199)], [5, 5]);
    }

    #[test]
    fn a_picture_or_a_size_that_cannot_be_is_refused() {
        let sheet = Sheet::from(8, 8, |x, _| x < 4);
        let good = sheet.picture();
        let of = |picture: &Picture<'_>, size| Mask::of(picture, size, FINEST).unwrap_err();
        let short = Picture::new(8, 8, &sheet.rgba[1..]);
        let none = Picture::new(0, 0, &[]);
        let long = Picture::new(LARGEST_AND_ONE, 1, &[]);
        for picture in [
            short,
            none,
            long,
            good.part([0.5, 0.0, 0.5, 1.0]),
            good.part([0.0, 0.0, 1.5, 1.0]),
            good.part([f32::NAN, 0.0, 1.0, 1.0]),
        ] {
            assert_eq!(of(&picture, [1.0, 1.0]), Reason::BrokenPicture);
        }
        for size in [
            [0.0, 1.0],
            [1.0, f32::INFINITY],
            [1e10, 1e10],
            [f32::NAN, 1.0],
            [-1.0, 1.0],
            [1.0, 33.0],
        ] {
            assert_eq!(of(&good, size), Reason::BrokenSize);
        }
    }
    const LARGEST_AND_ONE: u32 = crate::picture::LARGEST + 1;

    #[test]
    fn a_picture_without_holes_and_one_without_anything_are_refused() {
        let of = |is_seen| mask(&Sheet::from(8, 8, |_, _| is_seen), [1.0, 1.0]).unwrap_err();
        assert_eq!(of(true), Reason::NothingSeeThrough);
        assert_eq!(of(false), Reason::NothingToSee);
    }

    #[test]
    fn one_more_cell_makes_another_seed() {
        let of = |edge| {
            mask(&Sheet::from(200, 200, |x, _| x < edge), [1.0, 1.0])
                .unwrap()
                .seed()
        };
        assert_eq!(of(100), of(100));
        assert_ne!(of(100), of(101));
    }
}
