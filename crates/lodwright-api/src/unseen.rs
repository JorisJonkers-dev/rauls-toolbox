// SPDX-License-Identifier: GPL-3.0-only
//! Where a player can be who sees the far land of a world: on its land, on its objects, and in its child worlds.

use std::collections::{BTreeMap, HashMap};

use lodwright_core::objects::{base_bounds, references_where};
use lodwright_core::plugin::{Placement, Plugin};
use lodwright_core::unseen::{Sight, Top};
use lodwright_core::worldspace::Worldspace;

use crate::Error;
use crate::generate::load_order_error;

/// How far an object reaches to every side when its plugin states no size: half a cell, which few objects do.
const UNKNOWN_SIZE: i16 = 2048;

/// The worlds as the game loads them, with the size of every object that can be placed in them.
pub(crate) struct Lookout<'a> {
    worlds: BTreeMap<u32, &'a Worldspace>,
    plugins: &'a [(String, Plugin)],
    bounds: HashMap<u32, [i16; 6]>,
    above: f32,
}

/// A world, the worlds that can show its far land, and the tops of the objects in all of them.
pub(crate) struct Places<'a> {
    near: &'a Worldspace,
    children: Vec<&'a Worldspace>,
    tops: Vec<Top>,
    above: f32,
}

impl Places<'_> {
    pub(crate) fn sight(&self) -> Sight<'_> {
        Sight {
            near: self.near,
            children: &self.children,
            tops: &self.tops,
            above: self.above,
        }
    }
}

impl<'a> Lookout<'a> {
    /// Eyes up to `above` over whatever somebody can stand on in `worlds`, which are put together from `plugins`.
    pub(crate) fn new(
        worlds: &'a [Worldspace],
        plugins: &'a [(String, Plugin)],
        above: f32,
    ) -> Result<Self, Error> {
        Ok(Self {
            worlds: worlds.iter().map(|w| (w.form_id(), w)).collect(),
            plugins,
            bounds: base_bounds(plugins).map_err(|e| load_order_error(&e))?,
            above,
        })
    }

    fn descends_from(&self, world: &Worldspace, id: u32) -> bool {
        let parent = |id: &u32| self.worlds.get(id).and_then(|w| w.parent());
        std::iter::successors(world.parent(), parent)
            // a world that is its own ancestor ends the search too
            .take(self.worlds.len())
            .any(|p| p == id)
    }

    /// Where somebody can be who sees the far land of the world `id`; `None` when there is no such world.
    pub(crate) fn places(&self, id: u32) -> Result<Option<Places<'a>>, Error> {
        let Some(near) = self.worlds.get(&id).copied() else {
            return Ok(None);
        };
        // whether a child shows the far land of its parent is in flags that are not read here: every one counts
        let children: Vec<&Worldspace> = self
            .worlds
            .values()
            .copied()
            .filter(|w| w.form_id() != id && self.descends_from(w, id))
            .collect();
        let mut tops = Vec::new();
        for world in std::iter::once(&near).chain(&children) {
            let placed = references_where(self.plugins, world.form_id(), &|_| true)
                .map_err(|e| load_order_error(&e))?;
            // an object that is off when the game starts may be on later
            tops.extend(placed.taken.iter().chain(&placed.held_back).map(|i| {
                let stated = self.bounds.get(&i.base).copied();
                top_of(&i.placement, stated)
            }));
        }
        Ok(Some(Places {
            near,
            children,
            tops,
            above: self.above,
        }))
    }
}

/// The top of an object with the bounds `[x, y, z, x, y, z]`. One that is tilted counts as a ball round its origin, and one
/// without bounds, or with a box of nothing, as a large one.
fn top_of(placement: &Placement, stated: Option<[i16; 6]>) -> Top {
    let bounds = stated.filter(|b| *b != [0; 6]).unwrap_or([UNKNOWN_SIZE; 6]);
    let reach = |axis: usize| {
        let of = |i: usize| f32::from(bounds[i]).abs();
        of(axis).max(of(axis + 3)) * placement.scale.abs()
    };
    let aside = reach(0).hypot(reach(1));
    let tilted = placement.rot[..2].iter().any(|r| *r != 0.0);
    let (radius, up) = if tilted {
        let ball = aside.hypot(reach(2));
        (ball, ball)
    } else {
        let high = f32::from(bounds[2].max(bounds[5])).max(0.0);
        (aside, high * placement.scale.abs())
    };
    Top {
        at: [placement.pos[0], placement.pos[1]],
        radius,
        height: placement.pos[2] + up,
    }
}

#[cfg(test)]
mod tests {
    use super::top_of;
    use lodwright_core::plugin::Placement;
    use lodwright_testkit::{covers, ids};

    #[test]
    fn a_tilted_object_reaches_as_high_as_it_is_long() {
        covers(&[ids::terrain::mesh::UNSEEN_FACES_HIDDEN]);
        let mast = [-30, -40, -10, 30, 40, 1200];
        let mut placed = Placement {
            pos: [100.0, 200.0, 5000.0],
            rot: [0.0, 0.0, 1.0],
            scale: 2.0,
        };
        let upright = top_of(&placed, Some(mast));
        assert_eq!((upright.at, upright.height), ([100.0, 200.0], 7400.0));
        assert!((upright.radius - 100.0).abs() < 0.01);
        placed.rot[0] = 0.1;
        let tilted = top_of(&placed, Some(mast));
        assert!(tilted.radius >= 2400.0 && tilted.height >= 7400.0);
        // an object whose size nobody states is a large one
        for stated in [None, Some([0; 6])] {
            let large = top_of(&placed, stated);
            assert!(large.radius > 2.0 * 2048.0 && large.height > 5000.0 + 2.0 * 2048.0);
        }
    }
}
