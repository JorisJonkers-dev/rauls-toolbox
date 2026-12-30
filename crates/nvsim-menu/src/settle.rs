// SPDX-License-Identifier: GPL-3.0-only

//! Working out what depends on a change.
//!
//! Only the traits that a change can reach are looked at, each after those that it reads, and only those are worked out
//! that read something that really is another value now. So a trait is worked out once, however many ways lead to it.
//! Traits that depend on each other in a circle are worked out together, a few times over.

use std::fmt;
use std::sync::Arc;

use nvdata_menu::Operator;

use crate::pattern::{Operand, Work};
use crate::tree::{Link, NONE, TileId, TileTree, Trait};
use crate::value::{Value, apply, equal};

/// What a settle did.
#[derive(Clone, Default, PartialEq)]
pub struct Settled {
    /// The tiles that look different now, each once and in no order that means something: [`TileTree::seen`] says how.
    /// One that is hidden or gone is in the list too.
    pub changed: Vec<TileId>,
    /// Hidden texts whose size another tile reads (C68), when their words may be others now: ask [`TileTree::words`].
    pub hidden: Vec<TileId>,
    /// Which tile lies above which may be another one now: ask [`TileTree::back_to_front`] again.
    pub order: bool,
    /// How many steps were worked out.
    pub steps: usize,
    /// The limit of steps was reached. What is left over is done by the next settle.
    pub unfinished: bool,
    /// Traits that depend on themselves and did not come to rest. They keep the value of the last round
    /// `[hypothesis]` (C40), and each is named once in the life of the tree.
    pub circles: Vec<(TileId, Arc<str>)>,
}

impl fmt::Debug for Settled {
    /// The circles by their tiles, so that no name of a file gets into a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            changed,
            hidden,
            order,
            steps,
            unfinished,
            circles,
        } = self;
        let (changed, hidden) = (changed.len(), hidden.len());
        let circles: Vec<_> = circles.iter().map(|(tile, _)| tile).collect();
        write!(
            f,
            "Settled({changed} changed, {hidden} hidden, order {order}, {steps} steps, unfinished {unfinished}, circles {circles:?})"
        )
    }
}

/// What the search for the order knows of a trait.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Mark {
    /// The search that saw it.
    search: u32,
    index: u32,
    /// The earliest trait that is still open and that it reaches.
    low: u32,
    open: bool,
}

/// The touched traits and those that depend on them, in groups that depend on each other.
#[derive(Default)]
struct Order {
    /// The groups one after the other, each before those that it depends on.
    traits: Vec<u32>,
    /// Where each group ends.
    ends: Vec<usize>,
}

impl TileTree {
    /// Works out what depends on a change, and what is seen of each tile then.
    ///
    /// The steps are limited, so it always comes back in bounded time: see [`Settled::unfinished`].
    pub fn settle(&mut self) -> Settled {
        self.work_out();
        self.look();
        let mut settled = std::mem::take(&mut self.settled);
        settled.unfinished = !self.touched.is_empty();
        settled.changed.sort_unstable();
        settled.changed.dedup();
        settled
    }

    /// Works the values out and leaves what is seen for the next settle.
    pub(crate) fn work_out(&mut self) {
        self.link();
        if self.touched.is_empty() {
            return;
        }
        let order = self.order();
        let most = self.settled.steps + self.limits.steps;
        let mut end = order.traits.len();
        for group in (0..order.ends.len()).rev() {
            let start = if group == 0 { 0 } else { order.ends[group - 1] };
            let members = &order.traits[start..end];
            end = start;
            if self.settled.steps >= most {
                let left = members.iter().copied();
                let traits = &self.traits;
                self.touched
                    .extend(left.filter(|slot| traits[*slot as usize].touched));
                continue;
            }
            match members {
                [one] if !self.reads_itself(*one) => self.follow(*one),
                circle => self.go_round(circle),
            }
        }
    }

    /// Finds the order in which the touched traits and all that depend on them are worked out (Tarjan's search for
    /// strongly connected groups, without recursion).
    fn order(&mut self) -> Order {
        self.marks.resize(self.traits.len(), Mark::default());
        self.search = self.search.wrapping_add(1);
        if self.search == 0 {
            self.marks.fill(Mark::default());
            self.search = 1;
        }
        let mut order = Order::default();
        let mut next = 0;
        let mut open: Vec<u32> = Vec::new();
        // A trait on the way, and the place of the next one that reads it.
        let mut way: Vec<(u32, usize)> = Vec::new();
        for root in std::mem::take(&mut self.touched) {
            if !self.traits[root as usize].touched || self.is_marked(root) {
                continue;
            }
            self.mark(root, &mut next, &mut open, &mut way);
            while let Some((slot, at)) = way.last_mut() {
                let slot = *slot;
                if *at < self.users_of(slot).end {
                    let user = self.users[*at];
                    *at += 1;
                    if !self.is_marked(user) {
                        self.mark(user, &mut next, &mut open, &mut way);
                    } else if self.marks[user as usize].open {
                        let index = self.marks[user as usize].index;
                        let low = &mut self.marks[slot as usize].low;
                        *low = index.min(*low);
                    }
                    continue;
                }
                way.pop();
                let mark = self.marks[slot as usize];
                if let Some((before, _)) = way.last() {
                    let low = &mut self.marks[*before as usize].low;
                    *low = mark.low.min(*low);
                }
                if mark.low == mark.index {
                    while let Some(member) = open.pop() {
                        self.marks[member as usize].open = false;
                        order.traits.push(member);
                        if member == slot {
                            break;
                        }
                    }
                    order.ends.push(order.traits.len());
                }
            }
        }
        order
    }

    fn is_marked(&self, slot: u32) -> bool {
        self.marks[slot as usize].search == self.search
    }

    fn mark(
        &mut self,
        slot: u32,
        next: &mut u32,
        open: &mut Vec<u32>,
        way: &mut Vec<(u32, usize)>,
    ) {
        self.marks[slot as usize] = Mark {
            search: self.search,
            index: *next,
            low: *next,
            open: true,
        };
        *next += 1;
        open.push(slot);
        way.push((slot, self.users_of(slot).start));
    }

    fn reads_itself(&self, slot: u32) -> bool {
        let links = &self.traits[slot as usize].links;
        links.iter().any(|link| link.to == slot)
    }

    /// Works a trait out when something that it reads changed, and marks those that read it when its value is another
    /// one.
    fn follow(&mut self, slot: u32) {
        let found = &mut self.traits[slot as usize];
        if !std::mem::take(&mut found.touched) {
            return;
        }
        let Some(work) = found.work.clone() else {
            return;
        };
        let mut machine = Machine {
            traits: &self.traits,
            links: &self.traits[slot as usize].links,
            chance: &mut self.chance,
            steps: 0,
        };
        let value = machine.run(&work);
        self.settled.steps += machine.steps + 1;
        let found = &mut self.traits[slot as usize];
        if found.value == value {
            return;
        }
        found.value = value;
        let (tile, name) = (found.tile, found.name);
        self.look_again(tile, name);
        for at in self.users_of(slot) {
            let user = self.users[at];
            self.traits[user as usize].touched = true;
        }
    }

    /// Works out traits that depend on each other, in the order of the file, until nothing changes or the rounds are
    /// over. They keep what they have then `[hypothesis]` (C40). The limit of steps does not cut the rounds off: half a
    /// round would be a value that nobody can explain, and the size of a tree bounds them all the same.
    fn go_round(&mut self, circle: &[u32]) {
        let mut members = circle.to_vec();
        members.sort_by_cached_key(|slot| {
            let found = &self.traits[*slot as usize];
            (self.tile(found.tile).order, found.place)
        });
        for _ in 0..self.limits.rounds {
            if !members
                .iter()
                .any(|slot| self.traits[*slot as usize].touched)
            {
                break;
            }
            for slot in &members {
                self.follow(*slot);
            }
        }
        for slot in members {
            let found = &mut self.traits[slot as usize];
            if std::mem::take(&mut found.touched) && !std::mem::replace(&mut found.named, true) {
                let (tile, name) = (found.tile, found.name);
                let named = (self.id(tile), Arc::clone(self.names.text(name)));
                self.settled.circles.push(named);
            }
        }
    }
}

/// Works one trait out.
struct Machine<'a> {
    traits: &'a [Trait],
    links: &'a [Link],
    chance: &'a mut u64,
    steps: usize,
}

impl Machine<'_> {
    fn run(&mut self, work: &Work) -> Value {
        let start = self.operand(&work.start, &Value::ZERO);
        let mut is_there = start.is_some();
        let mut so_far = start.unwrap_or(Value::ZERO);
        for (operator, operand) in &work.steps {
            self.steps += 1;
            let with = self.operand(operand, &so_far);
            // By the tutorial these are a condition for what stands before them [documented] (C21), and that is all of
            // the value so far: when it does not count, nothing is left of it [observed] (C53). What is not there does
            // not hold.
            let counts_if = match operator {
                Operator::OnlyIf => Some(true),
                Operator::OnlyIfNot => Some(false),
                _ => None,
            };
            if let Some(counts_if) = counts_if {
                if with.is_some_and(|with| with.holds()) != counts_if {
                    so_far = Value::ZERO;
                    is_there = true;
                }
                continue;
            }
            let chance = &mut *self.chance;
            let next = apply(*operator, &so_far, with.as_ref(), || part_of_one(chance));
            if let Some(next) = next {
                so_far = next;
                is_there = true;
            }
        }
        // A copy of what is not there is not there either (C6).
        if is_there { so_far } else { Value::nothing() }
    }

    /// What a step works with, or nothing when the operator is empty or the tile that it names is not there.
    fn operand(&mut self, operand: &Operand, so_far: &Value) -> Option<Value> {
        match operand {
            Operand::Nothing => None,
            Operand::Plain(value) => Some(value.clone()),
            Operand::Source(at) => self.read(*at),
            // A number that no name has gives nothing, and of one with a dot the whole part counts [hypothesis].
            Operand::Series(series) => {
                let asked = so_far.number().trunc();
                let one = series.iter();
                let mut one = one.filter(|(number, _)| equal(f32::from(*number), asked));
                let one = one.next().and_then(|(_, at)| self.read(*at));
                Some(one.unwrap_or(Value::ZERO))
            }
            Operand::Work(work) => Some(self.run(work)),
        }
    }

    fn read(&self, at: usize) -> Option<Value> {
        let to = self.links[at].to;
        (to != NONE).then(|| self.traits[to as usize].value.clone())
    }
}

/// The next random number, from 0 up to and without 1 (xorshift64*).
fn part_of_one(state: &mut u64) -> f32 {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    let bits = state.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40;
    #[allow(clippy::cast_precision_loss, reason = "24 bits fit into the number")]
    let part = bits as f32 / 16_777_216.0;
    part
}
