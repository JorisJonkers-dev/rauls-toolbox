// SPDX-License-Identifier: GPL-3.0-only

//! Rectangles of cells: which cells are new in one, what is left of one beside another, and few of them for many cells.

use std::collections::BTreeMap;

/// The cells of a rectangle on the grid, from the one in the south-west to the one in the north-east.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Squares {
    /// The first one, by its number to the east and to the north.
    pub first: [i32; 2],
    /// The last one.
    pub last: [i32; 2],
}

impl Squares {
    /// This cell with so many around it.
    #[must_use]
    pub fn around(middle: [i32; 2], around: i32) -> Self {
        Self {
            first: middle.map(|cell| cell.saturating_sub(around)),
            last: middle.map(|cell| cell.saturating_add(around)),
        }
    }

    /// Whether this cell is one of them.
    #[must_use]
    pub fn has(&self, grid: [i32; 2]) -> bool {
        [0, 1].iter().all(|axis| {
            let along = self.first[*axis]..=self.last[*axis];
            along.contains(&grid[*axis])
        })
    }

    /// Those that are not in the other ones, first to the east and then to the north.
    pub fn without(self, other: Option<Self>) -> impl Iterator<Item = [i32; 2]> {
        let along = move |axis: usize| self.first[axis]..=self.last[axis];
        let all = along(1).flat_map(move |y| along(0).map(move |x| [x, y]));
        all.filter(move |grid| !other.is_some_and(|other| other.has(*grid)))
    }

    /// What is left of it beside the other one, in up to four rectangles.
    pub fn beside(self, other: Self) -> impl Iterator<Item = Self> {
        let first = [0, 1].map(|axis| self.first[axis].max(other.first[axis]));
        let last = [0, 1].map(|axis| self.last[axis].min(other.last[axis]));
        let meet = first[0] <= last[0] && first[1] <= last[1];
        let part = |first, last| Self { first, last };
        let sides = [
            // All of the south and of the north, and of the lines between them the west and the east.
            part(self.first, [self.last[0], first[1] - 1]),
            part([self.first[0], last[1] + 1], self.last),
            part([self.first[0], first[1]], [first[0] - 1, last[1]]),
            part([last[0] + 1, first[1]], [self.last[0], last[1]]),
        ];
        let is_there = |one: &Self| one.first[0] <= one.last[0] && one.first[1] <= one.last[1];
        let sides = sides.into_iter().filter(move |side| meet && is_there(side));
        sides.chain((!meet).then_some(self))
    }
}

/// Rectangles in which all cells have the same, so that a lake is few of them. The cells are by their number to the north and then
/// to the east.
#[must_use]
pub fn merged<T: PartialEq>(mut cells: BTreeMap<[i32; 2], T>) -> Vec<(Squares, T)> {
    let mut all = Vec::new();
    while let Some(([y, x], what)) = cells.pop_first() {
        let is_same = |at: [i32; 2]| cells.get(&at) == Some(&what);
        let mut last = [x, y];
        while let Some(next) = last[0].checked_add(1)
            && is_same([y, next])
        {
            last[0] = next;
        }
        while let Some(next) = last[1].checked_add(1)
            && (x..=last[0]).all(|x| is_same([next, x]))
        {
            last[1] = next;
        }
        let whole = Squares {
            first: [x, y],
            last,
        };
        for [x, y] in whole.without(None) {
            cells.remove(&[y, x]);
        }
        all.push((whole, what));
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_to_the_next_cell_brings_one_row_and_no_step_brings_nothing() {
        let new = |to: Squares, from| to.without(from).count();
        let here = Squares::around([7, -3], 4);
        let there = Squares::around([8, -3], 4);
        assert_eq!(new(here, None), 81);
        assert_eq!(new(here, Some(here)), 0);
        let row: Vec<_> = there.without(Some(here)).collect();
        assert_eq!(row, (-7..=1).map(|y| [12, y]).collect::<Vec<_>>());
        assert_eq!(new(Squares::around([80, 0], 4), Some(here)), 81);
    }

    #[test]
    fn what_is_left_beside_another_one_is_every_other_cell_once() {
        let whole = Squares {
            first: [-3, 2],
            last: [6, 8],
        };
        let square = |first, last| Squares { first, last };
        for other in [
            square([0, 4], [2, 5]),
            square([-9, -9], [0, 3]),
            square([-3, 5], [6, 5]),
            square([5, 0], [9, 20]),
            square([-3, 2], [6, 8]),
            square([-9, -9], [9, 9]),
            square([7, 2], [9, 8]),
        ] {
            let parts: Vec<_> = whole.beside(other).collect();
            assert!(parts.len() <= 4);
            let mut found: Vec<_> = parts.iter().flat_map(|part| part.without(None)).collect();
            found.sort_unstable_by_key(|[x, y]| [*y, *x]);
            let expected: Vec<_> = whole.without(Some(other)).collect();
            assert_eq!(found, expected, "{other:?}");
        }
    }

    #[test]
    fn a_lake_is_few_rectangles_and_every_cell_is_in_one() {
        // A lake of 6 by 4 cells with a bay, and one cell of another water in it.
        let mut cells: BTreeMap<_, _> = (0..4)
            .flat_map(|y| (0..6).map(move |x| ([y, x], 'a')))
            .collect();
        cells.insert([4, 2], 'a');
        cells.insert([1, 3], 'b');
        // One at the end of all numbers, which a damaged file can have.
        cells.insert([i32::MAX; 2], 'a');
        let found = merged(cells.clone());
        assert_eq!(found.len(), 7, "{found:?}");
        let mut again = BTreeMap::new();
        for (squares, what) in found {
            for [x, y] in squares.without(None) {
                assert_eq!(again.insert([y, x], what), None);
            }
        }
        assert_eq!(again, cells);
    }
}
