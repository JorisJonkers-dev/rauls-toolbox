// SPDX-License-Identifier: GPL-3.0-only

//! [`Families`]: who is switched on and off together, by the enable parents of the plugins.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Forms, HashState, StateHash};

use crate::forms::reference::{EnableParent, all, find};

/// What a reference has to do with others when it is switched. One that has no parent and no children is in no family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Family {
    /// Another one decides for it, over one step or several.
    Member,
    /// It decides for itself and for these, in the order of their ids. With each stands whether it is switched on when the
    /// one that decides is off.
    Head(Vec<(FormId, bool)>),
}

/// It follows from the plugins alone, which all machines of a session have alike.
impl HashState for Family {
    fn hash_state(&self, _: &mut StateHash) {}
}

/// The families of a game.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Families {
    /// Everybody in a family, by their id.
    pub(crate) of: BTreeMap<FormId, Family>,
    /// The rings: references of which each is the parent of the one before it, and the first that of the last. Each ring
    /// is here once and begins with its smallest id.
    pub(crate) rings: Vec<Vec<FormId>>,
}

impl Families {
    /// Finds them all. A parent that no plugin has, or whose record says no place, is none. Everybody in a ring decides
    /// for themselves, because nobody there comes first. Both are choices of this engine: how the game treats such a
    /// plugin is not known.
    pub(crate) fn new(forms: Forms<'_>) -> Self {
        let parents = all(forms).filter_map(|(id, form)| Some((id, form.parent?)));
        let parents = parents.filter(|(_, parent)| find(forms, parent.reference).is_some());
        let parents: BTreeMap<_, _> = parents.collect();
        let mut rings = Vec::new();
        // Who decides for each, and whether the two are opposite. Nothing for those on the way that is being followed.
        let mut heads: BTreeMap<FormId, Option<(FormId, bool)>> = BTreeMap::new();
        for first in parents.keys() {
            let mut way: Vec<(FormId, bool)> = Vec::new();
            let mut at = *first;
            let (head, mut is_opposite) = loop {
                match (heads.get(&at), parents.get(&at)) {
                    (Some(Some(known)), _) => break *known,
                    (Some(None), _) => {
                        let from = way.iter().rposition(|(id, _)| *id == at);
                        let ring = way.split_off(from.expect("who is on the way is in it"));
                        let mut ring: Vec<_> = ring.into_iter().map(|(id, _)| id).collect();
                        heads.extend(ring.iter().map(|id| (*id, Some((*id, false)))));
                        let smallest = (0..ring.len()).min_by_key(|at| ring[*at]);
                        ring.rotate_left(smallest.unwrap_or(0));
                        rings.push(ring);
                    }
                    (
                        None,
                        Some(EnableParent {
                            reference,
                            is_opposite,
                        }),
                    ) => {
                        heads.insert(at, None);
                        way.push((at, *is_opposite));
                        at = *reference;
                    }
                    (None, None) => break (at, false),
                }
            };
            for (id, turns) in way.into_iter().rev() {
                is_opposite ^= turns;
                heads.insert(id, Some((head, is_opposite)));
            }
        }
        let mut of = BTreeMap::new();
        for (id, head) in heads {
            let (head, is_opposite) = head.expect("every way was followed to its end");
            if head != id {
                of.insert(id, Family::Member);
                if let Family::Head(members) = of.entry(head).or_insert(Family::Head(Vec::new())) {
                    members.push((id, is_opposite));
                }
            }
        }
        Self { of, rings }
    }
}

/// The rings among the enable parents of these forms: in each, every reference has the next one as its parent, and the
/// last one the first. A ring is a fault in the plugins. Each is here once, for whoever shows the problems of a start.
///
/// Nobody in a ring has somebody who decides for them, so each is switched by itself.
#[must_use]
pub fn rings(forms: Forms<'_>) -> Vec<Vec<FormId>> {
    Families::new(forms).rings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Game, id, placed, with_parent};

    /// The families of a game in which each of these references has the second as its parent, and whether it is its
    /// opposite.
    fn families(parents: &[(u32, u32, bool)]) -> Families {
        let child = |&(id, parent, is_opposite): &(u32, u32, bool)| {
            with_parent(placed(id, 7, [0.0; 3]), parent, is_opposite)
        };
        let mut records: Vec<_> = parents.iter().map(child).collect();
        records.push(placed(0x10, 7, [0.0; 3]));
        let game = Game::new(&[("Base.esm", &[], &records)]);
        assert_eq!(game.problems, []);
        Families::new(game.stores().forms())
    }

    fn head(members: &[(u32, bool)]) -> Family {
        let member = |&(local, is_opposite): &(u32, bool)| (id(0, local), is_opposite);
        Family::Head(members.iter().map(member).collect())
    }

    #[test]
    fn one_decides_over_several_steps_and_two_opposites_are_alike() {
        let Families { of, rings } = families(&[
            (0x05, 0x20, true),
            (0x20, 0x21, false),
            (0x21, 0x10, true),
            (0x22, 0x10, false),
        ]);
        assert_eq!(rings, Vec::<Vec<FormId>>::new());
        let expected = [
            (0x05, Family::Member),
            (
                0x10,
                head(&[(0x05, false), (0x20, true), (0x21, true), (0x22, false)]),
            ),
            (0x20, Family::Member),
            (0x21, Family::Member),
            (0x22, Family::Member),
        ];
        let expected = expected.map(|(local, family)| (id(0, local), family));
        assert_eq!(of, BTreeMap::from(expected));
    }

    #[test]
    fn a_ring_ends_and_is_named_once_and_who_hangs_on_it_follows() {
        let Families { of, rings } = families(&[
            // Two who hang on the ring, one of them over the other.
            (0x05, 0x06, true),
            (0x06, 0x32, true),
            // The ring.
            (0x31, 0x32, true),
            (0x32, 0x33, false),
            (0x33, 0x31, false),
            // One who is their own parent.
            (0x40, 0x40, true),
        ]);
        let named = [&[0x31, 0x32, 0x33][..], &[0x40]];
        let named = named.map(|ring| ring.iter().map(|local| id(0, *local)).collect::<Vec<_>>());
        assert_eq!(rings, named);
        let expected = [
            (0x05, Family::Member),
            (0x06, Family::Member),
            (0x32, head(&[(0x05, false), (0x06, true)])),
        ];
        let expected = expected.map(|(local, family)| (id(0, local), family));
        assert_eq!(of, BTreeMap::from(expected));
    }

    #[test]
    fn a_parent_that_is_not_there_is_none() {
        let alone = families(&[(0x20, 0x99, true), (0x21, 0, false)]);
        assert_eq!(alone, Families::default());
    }

    #[test]
    fn a_long_chain_is_followed_once() {
        let chain: Vec<_> = (0x100..0x8000).map(|id| (id, id + 1, true)).collect();
        let Families { of, rings } = families(&chain);
        assert_eq!(rings, Vec::<Vec<FormId>>::new());
        // The last parent of the chain is not there.
        assert_eq!(of.len(), chain.len());
        let Some(Family::Head(members)) = of.get(&id(0, 0x7FFF)) else {
            panic!("nobody decides");
        };
        let opposite = members.iter().filter(|(_, is_opposite)| *is_opposite);
        assert_eq!((members.len(), opposite.count()), (chain.len() - 1, 0x3F80));
    }
}
