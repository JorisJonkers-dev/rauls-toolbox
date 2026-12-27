// SPDX-License-Identifier: GPL-3.0-only

//! Far things, and that those of a near cell are not there twice.

use nvengine_wgpu_far::NearThings;
use nvengine_wgpu_seam::alone;

use crate::plain::{CELL, Door, FLAT, Plain, ROOFS, block, cells, count};

/// The two roofs from above: how many pixels are green in the west and in the east.
fn roofs(plain: &mut Plain) -> [usize; 2] {
    let green = |plain: &mut Plain, cell: f32| {
        let picture = plain.seen_from_above([(cell + 0.5) * CELL, -0.5 * CELL], CELL);
        count(&picture)[2]
    };
    [green(plain, 0.0), green(plain, 1.0)]
}

pub fn by_their_cells() {
    let mut plain = Plain::new();
    plain.things(block(0, 0), Some(ROOFS));
    let [west, east] = roofs(&mut plain);
    assert!(west > 500, "{west}");
    assert_eq!(west, east);
    // The one in the west stands in a near cell now, and the other one does not, although the square reaches to its wall.
    plain.place().near = Some(cells([-3.0, -1.0], [1.0, 3.0]));
    assert_eq!(roofs(&mut plain), [0, east]);
    plain.place().near = Some(cells([-2.0, -2.0], [2.0, 2.0]));
    assert_eq!(roofs(&mut plain), [0, 0]);
    plain.place().near = Some(cells([1.0, -2.0], [5.0, 2.0]));
    assert_eq!(roofs(&mut plain), [west, 0]);
    plain.things(block(0, 0), None);
    assert_eq!(roofs(&mut plain), [0, 0]);
}

/// The near house of a cell is not drawn before its files are there, so its far one stays as long.
pub fn until_the_near_ones_are_drawn() {
    let mut plain = Plain::new();
    plain.things(block(0, 0), Some(ROOFS));
    let [west, east] = roofs(&mut plain);
    let middle = [CELL, -0.5 * CELL];
    let both = count(&plain.seen_from_above(middle, 2.0 * CELL))[2];

    let closed = Door::closed();
    plain.place().near = Some(cells([-2.0, -2.0], [2.0, 2.0]));
    plain.thing([0.0, 0.0], Some(FLAT));
    let waits = |plain: &Plain| plain.app.world().resource::<NearThings>().waiting();
    for _ in 0..3 {
        // Nothing waits in the cell in the east.
        let one = count(&alone::picture(&mut plain.app))[2];
        assert!(one > 0 && one.abs_diff(both / 2) <= 2, "{one} of {both}");
        assert_eq!(waits(&plain), 1);
    }

    drop(closed);
    assert_eq!(roofs(&mut plain), [0, 0]);
    assert_eq!(waits(&plain), 0);
    // What comes into the cell later brings no far house back.
    let closed = Door::closed();
    plain.thing([0.0, 0.0], Some(ROOFS));
    assert_eq!(count(&alone::picture(&mut plain.app))[2], 0);
    drop(closed);
    // Without the near cells everything is as it was.
    plain.thing([0.0, 0.0], None);
    plain.place().near = None;
    assert_eq!(roofs(&mut plain), [west, east]);
}
