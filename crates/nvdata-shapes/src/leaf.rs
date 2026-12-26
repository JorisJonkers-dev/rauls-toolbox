// SPDX-License-Identifier: GPL-3.0-only
//! A card with leaves that is bent instead of flat.

use crate::chance::Chance;
use crate::mask::{BESIDE, Mask};
use crate::picture::{Picture, Reason};
use crate::shape::{Corner, Shape, facing};
use crate::vector::{
    Flat, Solid, cross, dot, length, minus, mix, number, plus, short, times, unit, whole,
};

/// A bent card has so many steps to each side.
pub const STEPS: usize = 4;
/// A leaf needs no finer look.
const FINEST: i32 = 128;
/// How far the middle of a card comes out, for each length of its longer side.
const BOWL: f64 = 0.16;
/// How far a leaf or a twig comes out, for each length that its middle is from its edge.
const ROUND: f64 = 1.2;

/// Makes a grid of 4 by 4 of a card of this size that shows leaves or a twig.
///
/// The middle of the card comes to the front, and its edge goes back, as a whole and for each leaf. From the front every pixel
/// is where it was. The grid is only as large as what is seen of the picture. All cards with the same picture get the same
/// [`Corner::own`], so whoever places them adds a number for the place.
///
/// For the light of a whole crown see [`Shape::light_as_ball`].
///
/// # Errors
/// The reason why the card has to stay flat.
pub fn bent_card(picture: &Picture<'_>, size: [f32; 2]) -> Result<Shape, Reason> {
    let mask = Mask::of(picture, size, FINEST)?;
    let [from, to] = seen(&mask);
    let sides = minus(to, from);
    let step = times(sides, 1.0 / number(STEPS));
    let heights = heights(&mask, from, step);
    // It bends to both sides of where the flat card was.
    let middle = heights.iter().sum::<f64>() / number(heights.len());
    let long = sides[0].max(sides[1]);
    let place = |column: usize, row: usize| -> (Flat, Solid) {
        let flat = plus(from, [step[0] * number(column), step[1] * number(row)]);
        let [x, y] = mask.on_card(flat);
        let front = heights[row * (STEPS + 1) + column] - middle;
        (flat, [x, y, front * mask.unit])
    };
    let own = Chance::new(mask.seed(), 0).share();
    // A twig is held at the middle of its lower edge.
    let held = mask.on_card([mix(from, to, 0.5)[0], to[1]]);
    let mut shape = Shape::default();
    for row in 0..=STEPS {
        for column in 0..=STEPS {
            let (flat, at) = place(column, row);
            let across = minus(
                place((column + 1).min(STEPS), row).1,
                place(column.saturating_sub(1), row).1,
            );
            let up = minus(
                place(column, row.saturating_sub(1)).1,
                place(column, (row + 1).min(STEPS)).1,
            );
            let front = [0.0, 0.0, 1.0];
            let away = length(minus([at[0], at[1]], held)) / mask.unit;
            shape.add(Corner {
                place: at.map(short),
                normal: facing(unit(cross(across, up), front), front).map(short),
                picture: mask.in_picture(flat),
                tint: [1.0; 3],
                from_root: short(at[1]),
                loose: short((away / long).min(1.0)),
                own: short(own),
            });
        }
    }
    let corner = |column: usize, row: usize| u32::try_from(row * (STEPS + 1) + column).unwrap_or(0);
    for row in 0..STEPS {
        for column in 0..STEPS {
            shape.add_four([
                corner(column, row + 1),
                corner(column + 1, row + 1),
                corner(column, row),
                corner(column + 1, row),
            ]);
        }
    }
    Ok(shape)
}

/// The upper left and the lower right corner of what is seen.
pub fn seen(mask: &Mask) -> [Flat; 2] {
    let mut from = [f64::from(mask.wide), f64::from(mask.high)];
    let mut to = [0.0; 2];
    for cell in mask.filled() {
        let at = mask.place(cell).map(f64::from);
        for side in 0..2 {
            from[side] = f64::min(from[side], at[side]);
            to[side] = f64::max(to[side], at[side] + 1.0);
        }
    }
    [from, to]
}

/// How far each corner of the grid comes out, in cells.
fn heights(mask: &Mask, from: Flat, step: Flat) -> Vec<f64> {
    let to_edge = mask.to_edge();
    let mut heights = Vec::new();
    let half = times(step, number(STEPS) / 2.0);
    let long = half[0].max(half[1]) * 2.0;
    for row in 0..=STEPS {
        for column in 0..=STEPS {
            let at = plus(from, [step[0] * number(column), step[1] * number(row)]);
            // The middle of what is around the corner, and what is nearer counts more.
            let (mut sum, mut all) = (0.0, 0.0);
            let rows = whole(at[1] - step[1])..=whole(at[1] + step[1]);
            for y in rows {
                for x in whole(at[0] - step[0])..=whole(at[0] + step[0]) {
                    let Some(cell) = mask.at(x, y) else { continue };
                    let off = minus(mask.middle(cell), at);
                    let near = (1.0 - (off[0] / step[0]).abs()).max(0.0)
                        * (1.0 - (off[1] / step[1]).abs()).max(0.0);
                    all += near;
                    sum += near * f64::from(to_edge[cell]) / f64::from(BESIDE);
                }
            }
            let off = minus(at, plus(from, half));
            let off = [off[0] / half[0], off[1] / half[1]];
            let bowl = BOWL * long * (1.0 - dot(off, off) / 2.0);
            heights.push(bowl + ROUND * sum / all.max(1e-9));
        }
    }
    heights
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::look::compare;
    use crate::tests::made::{self, Sheet};
    use crate::tests::{check, print, turned_right};

    #[test]
    fn a_card_is_bent_and_stays_the_same_from_the_front() {
        for sheet in [made::twig(256, 14, 4), made::leaves(256, 9)] {
            let shape = bent_card(&sheet.picture(), [0.5, 0.5]).unwrap();
            assert_eq!([shape.corners.len(), shape.triangles.len()], [25, 32]);
            check(&shape);
            assert!(turned_right(&shape) > 0.999);
            let [covered, beside] = compare(&[(&shape, &sheet)], &sheet, [0.5, 0.5], 0);
            assert!(covered > 0.98 && beside < 0.02, "{covered} {beside}");
            // The middle is in front of all corners, as far as a bowl is deep.
            let front = |corner: usize| shape.corners[corner].place[2];
            for corner in [0, 4, 20, 24] {
                let deep = front(12) - front(corner);
                assert!((0.05..0.2).contains(&deep), "{deep}");
            }
            // As much of it is behind the old card as in front of it.
            let sum: f32 = shape.corners.iter().map(|corner| corner.place[2]).sum();
            assert!(sum.abs() < 1e-5);
        }
    }

    #[test]
    fn a_thick_leaf_comes_out_more_than_a_thin_one() {
        let deep = |half: u32| {
            let sheet = Sheet::from(256, 256, |x, y| {
                x.abs_diff(128) < half && y > 20 || (y > 236 && x > 20 && x < 236)
            });
            let shape = bent_card(&sheet.picture(), [1.0, 1.0]).unwrap();
            shape.corners[12].place[2] - shape.corners[10].place[2]
        };
        assert!(deep(60) > deep(20) + 0.02, "{} {}", deep(60), deep(20));
    }

    #[test]
    fn the_grid_is_only_around_what_is_seen() {
        let sheet = Sheet::from(256, 256, |x, y| {
            (64..128).contains(&x) && y >= 128 && (x + y) % 32 != 0
        });
        let shape = bent_card(&sheet.picture(), [1.0, 1.0]).unwrap();
        let first = shape.corners[0];
        let last = shape.corners[24];
        assert_eq!([first.place[0], first.place[1]], [-0.25, 0.5]);
        assert_eq!([last.place[0], last.place[1]], [0.0, 0.0]);
        assert_eq!([first.picture, last.picture], [[0.25, 0.5], [0.5, 1.0]]);
        // It is held below and is loose above.
        assert!(first.loose > 0.9 && last.loose < 0.5);
    }

    #[test]
    fn a_crown_takes_the_light_of_a_ball() {
        let mut shape = bent_card(&made::leaves(256, 9).picture(), [1.0, 1.0]).unwrap();
        let before = shape.clone();
        shape.light_as_ball([0.0, 0.5, -1.0], 0.0);
        for (one, other) in shape.corners.iter().zip(&before.corners) {
            assert!((0..3).all(|side| (one.normal[side] - other.normal[side]).abs() < 1e-6));
        }
        shape.light_as_ball([0.0, 0.5, -1.0], 1.0);
        for corner in &shape.corners {
            let out = [
                corner.place[0],
                corner.place[1] - 0.5,
                corner.place[2] + 1.0,
            ];
            let long = out.iter().map(|side| side * side).sum::<f32>().sqrt();
            assert!((0..3).all(|side| (out[side] / long - corner.normal[side]).abs() < 1e-5));
        }
        // A corner in the very middle keeps its own.
        let middle = shape.corners[0].place;
        let own = shape.corners[0].normal;
        shape.light_as_ball(middle, 1.0);
        assert!((0..3).all(|side| (shape.corners[0].normal[side] - own[side]).abs() < 1e-6));
    }

    #[test]
    fn a_card_without_holes_stays_flat() {
        let why = |sheet: &Sheet| bent_card(&sheet.picture(), [1.0, 1.0]).unwrap_err();
        assert_eq!(
            why(&Sheet::from(32, 32, |_, _| true)),
            Reason::NothingSeeThrough
        );
        assert_eq!(why(&Sheet::empty(32, 32)), Reason::NothingToSee);
    }

    #[test]
    fn the_same_picture_gives_the_same_leaf_on_every_machine() {
        let shape = bent_card(&made::leaves(256, 9).picture(), [0.5, 0.5]).unwrap();
        assert_eq!(print(&shape), 14_830_533_622_940_024_974);
    }
}
