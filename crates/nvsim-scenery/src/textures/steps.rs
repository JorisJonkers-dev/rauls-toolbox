// SPDX-License-Identifier: GPL-3.0-only

//! The steps that bring what is held nearer to the aim, under a budget in bytes.
//!
//! [`Budget`] is a pure value: the caller owns it and puts it where the sizes are managed, and each
//! [`step`](Budget::step) takes what changed since the last one and returns a [`Plan`] of the sizes to give
//! up and to load, in order. Nothing here is a store of the crate, in a hash or in a save.
//!
//! The rule, in short:
//!
//! - A thing sees a texture through a [`Sight`](super::need::Sight); [`needed_size`] gives its raw need
//!   and [`banded_need`] bands it, so a need that changes a little keeps the size it had. One texture on
//!   many things takes the thing whose banded need is the most.
//! - The aim ([`aim`]) is a pure function of the banded needs and the limit, with no history of its own:
//!   the same needs and limit give the same aim in any order. The band keeps the last need of each thing,
//!   so history enters through the need: seen at 600 and then 500 keeps 600, first seen at 500 takes 500.
//!   The aim is worked out anew only when something changed, and giving up what it does not want happens
//!   with it, at once and for free.
//! - Everything that waits has a place in a line: a number from one counter that only goes up, given when
//!   the wait begins, kept while the wait continues without interruption, never used again. There are two
//!   lines — the smallest sizes of the textures that hold nothing, and the raises — and a texture waits in
//!   at most one. Waits that begin together join in the order of the texture numbers, one that begins
//!   between two steps when the report that caused it arrives. A wait ends when its load is planned, when
//!   what is held is given up, when the aim no longer wants a finer size than is held, or when the texture
//!   goes out of sight; wanted again, it joins at the end.
//! - In each step the first of each line loads, whatever its size — also when it is larger than the
//!   allowance, and then it is the only one of its line in that step. What is left of the allowance goes
//!   to the others: the smallest sizes in the order of the line, the raises by the largest lack (equal
//!   lacks by place in the line), while they fit; the first that does not fit stays waiting with its
//!   place, and the loading of that line stops there. An allowance of 0 loads nothing of its kind.
//! - The promise, as long as the allowance of its line is not 0: what waits without interruption is planned
//!   after at most as many steps as there were others before it in its line when it joined, and one more.
//!   Nothing that joins later changes that: a later wait joins behind it, and the first of the line loads in
//!   every step, so the waits before it only become fewer. What this does not promise: with a thousand before
//!   it the worst case is a thousand steps; in practice the allowance brings many in each step.
//! - The limit holds as before. What does not fit under the limit is not wanted by the aim, so it does not
//!   stand in a line; and giving up what the aim no longer wants — held sizes or a load under way — happens
//!   at once when the aim is worked out anew, at the start of the step, before anything loads, so the bytes
//!   are free when the first of the line loads. The one exception is when the smallest sizes in sight alone
//!   are more than the limit: the aim wants every floor all the same, the first of the line loads whatever
//!   its size, and [`Plan::over`] says by how much the step stands above the limit.
//! - Every planned load has its own number ([`LoadId`]), a counter that goes up and is never used twice.
//!   The caller reports it back with [`Budget::loaded`] or [`Budget::failed`]: done and held, or failed
//!   and freed. A report whose number is not the load under way changes nothing and says so, so a late
//!   report of an old load is never taken for a new one; a load the aim no longer wants is cancelled at
//!   once, named in [`Plan::cancelled`] so the caller can stop the read, and its late report is answered
//!   false. A failed load is tried again only when the need changed or after [`RETRY_STEPS`] steps; the
//!   failed loads wait in the order of the step at which they may be tried again, and a step looks only
//!   at the ones due.
//! - With nothing changed and the aim reached, a step does nothing at all. [`Budget::looked`] counts the
//!   lookups a step does, and [`Budget::evaluations`] the needs worked out from a sight.
//! - The order of every plan comes from sorted maps and sets whose keys are distinct, never from a hash
//!   map, so the same changes give the same plan on every machine.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use super::aim::{Aim, Chain, TextureId, Wanted, aim, ratio};
use super::need::{Setting, banded_need, needed_size};
use super::plan::{Change, LoadId, Plan, Planned, ThingId};

/// How many steps pass before a failed load is tried again, unless the need changed first: a broken file
/// is not read in every picture, and a file that heals is tried again within a stated number of pictures.
pub const RETRY_STEPS: u32 = 30;

/// What is known of a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Thing {
    texture: TextureId,
    /// The need that goes into the aim, already banded.
    banded: u32,
}

/// What is known of a texture.
#[derive(Debug, Clone)]
struct Texture {
    chain: Chain,
    /// How many things have each banded need, in an ordered map with counts, so the largest need is the
    /// last key and no change looks through all the things of the texture again.
    needs: BTreeMap<u32, u32>,
    /// The largest level whose bytes count: the sizes `top..len` are held or under way, `len` when nothing
    /// counts. A load is planned one level at a time below `top`, its bytes counting from the plan.
    top: u32,
    /// The number of the load under way, planned and not yet reported; None when none is. At most one.
    under_way: Option<LoadId>,
    /// The place in the line this texture waits in, given when the wait began and kept while it waits
    /// without interruption; None when it waits in no line.
    place: Option<u64>,
}

impl Texture {
    /// The largest banded need any thing has; 0 when nothing sees the texture.
    fn need(&self) -> u32 {
        self.needs.iter().next_back().map_or(0, |(need, _)| *need)
    }
}

/// A load that failed, and the step at which it may be tried again.
#[derive(Debug, Clone, Copy)]
struct Failure {
    /// The largest banded need when the load failed; a change of it tries the load again at once.
    need: u32,
    /// The step at which the load may be tried again.
    due: u64,
}

/// One raise waiting in the line of raises: the texture, the level it holds (the raise loads `top - 1`),
/// the lack that orders it among the others once the first of the line is served, and its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Raise {
    /// The need over the size held, as a fixed-point number.
    lack: u64,
    /// The texture.
    texture: TextureId,
    /// The level it holds; the raise loads `top - 1`.
    top: u32,
    /// The place in the line, given when the wait began.
    place: u64,
}

impl PartialOrd for Raise {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Raise {
    /// Largest lack first when the greatest entry is taken; equal lacks by place, the earlier wait first.
    /// The place is never used twice, so every key is distinct and the order depends only on the keys.
    fn cmp(&self, other: &Self) -> Ordering {
        self.lack
            .cmp(&other.lack)
            .then_with(|| other.place.cmp(&self.place))
            .then_with(|| self.texture.cmp(&other.texture))
            .then_with(|| self.top.cmp(&other.top))
    }
}

/// The rule over all the textures: what is held, what is needed, and the budget they are held to.
#[derive(Debug, Clone)]
pub struct Budget {
    limit: u64,
    step_bytes: u64,
    floor_bytes: u64,
    setting: Setting,
    things: BTreeMap<ThingId, Thing>,
    textures: BTreeMap<TextureId, Texture>,
    /// Bytes held or under way now: a planned load counts from the moment of the plan.
    total: u64,
    /// How many needs have been worked out from a sight.
    evaluations: u64,
    /// How many lookups the steps have done.
    looked: u64,
    /// The aim last worked out; it is worked out anew only when something changed.
    aim: Aim,
    /// Whether the aim must be worked out anew.
    dirty: bool,
    /// The line of the smallest sizes of the textures that hold nothing: place to texture. The first
    /// entry is the wait that began first.
    floors: BTreeMap<u64, TextureId>,
    /// The line of the raises, by place in the line.
    raise_line: BTreeMap<u64, Raise>,
    /// The same raises by largest lack (equal lacks by place), for what is left of the allowance after
    /// the first of the line.
    raise_lack: BTreeSet<Raise>,
    /// The loads that failed, by texture, each with the step at which it may be tried again.
    failures: BTreeMap<TextureId, Failure>,
    /// The failed loads by the step at which they may be tried again, so a step looks only at the due ones.
    failure_due: BTreeMap<u64, BTreeSet<TextureId>>,
    /// The number of the next planned load; it goes up and is never used twice.
    next_load: u64,
    /// The place of the next wait that begins; it goes up and is never used twice.
    next_place: u64,
    /// The step being worked out; the reports between two steps see the last one.
    step_no: u64,
}

impl Budget {
    /// A budget of `limit` bytes, loading at most `step_bytes` bytes of raises and `floor_bytes` bytes of
    /// smallest sizes in one step — the first of each line loads whatever its size, alone in its step when
    /// larger than the allowance — for the picture `setting`. An allowance of 0 loads nothing of its kind.
    #[must_use]
    pub fn new(limit: u64, step_bytes: u64, floor_bytes: u64, setting: Setting) -> Self {
        Self {
            limit,
            step_bytes,
            floor_bytes,
            setting,
            things: BTreeMap::new(),
            textures: BTreeMap::new(),
            total: 0,
            evaluations: 0,
            looked: 0,
            aim: Aim::default(),
            dirty: true,
            floors: BTreeMap::new(),
            raise_line: BTreeMap::new(),
            raise_lack: BTreeSet::new(),
            failures: BTreeMap::new(),
            failure_due: BTreeMap::new(),
            next_load: 1,
            next_place: 1,
            step_no: 0,
        }
    }

    /// Sets the limit in bytes. When it changed, the aim is worked out anew in the next step; the same
    /// value changes nothing, so a caller that sets it in every picture still rests.
    pub fn set_limit(&mut self, limit: u64) {
        if limit != self.limit {
            self.limit = limit;
            self.dirty = true;
        }
    }

    /// Adds a texture with its chain; it stays for the life of the budget. False when the id is taken.
    pub fn add_texture(&mut self, id: TextureId, chain: Chain) -> bool {
        if self.textures.contains_key(&id) {
            return false;
        }
        let len = chain.len();
        self.textures.insert(
            id,
            Texture {
                chain,
                needs: BTreeMap::new(),
                top: len,
                under_way: None,
                place: None,
            },
        );
        true
    }

    /// The bytes held or under way now: a planned load counts from the moment of the plan.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.total
    }

    /// How many needs have been worked out from a sight. A step works out only the things that changed, so
    /// this grows with what changed, not with all textures times all things.
    #[must_use]
    pub fn evaluations(&self) -> u64 {
        self.evaluations
    }

    /// How many lookups the steps have done, counted by hand where the work does them: each change, each
    /// membership visit, the aim when worked out anew, each line entry a step examines, each failed load
    /// whose wait has run out, each report. It counts only what the code says it does — a walk that forgot
    /// to count would not show here — so the tests guard the walks that are counted and cannot see one not.
    #[must_use]
    pub fn looked(&self) -> u64 {
        self.looked
    }

    /// Reports a planned load as done: the size is held from now, and the next size of the texture is
    /// planned in a later step if the aim still wants it. Returns false when `load` is not the load under
    /// way for that texture — unknown, already reported, cancelled meanwhile, or never planned — and
    /// nothing changes, so a late report of an old load is never taken for a new one.
    pub fn loaded(&mut self, texture: TextureId, load: LoadId) -> bool {
        self.looked = self.looked.saturating_add(1);
        let Some(t) = self.textures.get_mut(&texture) else {
            return false;
        };
        if t.under_way != Some(load) {
            return false;
        }
        t.under_way = None;
        let top = t.top;
        let len = t.chain.len();
        let aimed = self.aim.levels.get(&texture).copied().unwrap_or(len);
        if top > aimed && !self.failures.contains_key(&texture) {
            self.push_raise(texture, top);
        }
        true
    }

    /// Reports a planned load as failed: its bytes are freed, and the size is tried again only when the
    /// need changed or after [`RETRY_STEPS`] steps, so a broken file is not read in every picture. Returns
    /// false when `load` is not the load under way for that texture, and nothing changes.
    pub fn failed(&mut self, texture: TextureId, load: LoadId) -> bool {
        self.looked = self.looked.saturating_add(1);
        let Some(t) = self.textures.get_mut(&texture) else {
            return false;
        };
        if t.under_way != Some(load) {
            return false;
        }
        t.under_way = None;
        let level = t.top;
        self.total = self.total.saturating_sub(t.chain.bytes(level));
        t.top += 1;
        let need = t.need();
        let due = self.step_no.saturating_add(u64::from(RETRY_STEPS));
        self.failures.insert(texture, Failure { need, due });
        self.failure_due.entry(due).or_default().insert(texture);
        true
    }

    /// The plan of a step, from what changed since the last one.
    ///
    /// A change that names a texture that was never added, or a thing that is not seen, is ignored.
    pub fn step(&mut self, changes: &[Change]) -> Plan {
        self.step_no = self.step_no.saturating_add(1);
        let mut plan = Plan::default();
        // The textures whose largest need changed; only their failed loads are tried again at once.
        let mut need_changed = BTreeSet::new();
        for change in changes {
            match *change {
                Change::Seen {
                    thing,
                    texture,
                    sight,
                } => {
                    let Some(largest) = self.textures.get(&texture).map(|t| t.chain.size(0)) else {
                        continue;
                    };
                    let raw = needed_size(&sight, &self.setting, largest);
                    self.evaluations += 1;
                    self.looked += 1;
                    let previous = self.things.get(&thing).copied();
                    // A thing seen again on the same texture keeps its banded need through the band; a new
                    // thing, or one moved from another texture, takes its raw need at once.
                    let banded = match previous {
                        Some(old) if old.texture == texture => {
                            banded_need(old.banded, raw, &self.textures[&texture].chain)
                        }
                        _ => raw,
                    };
                    if previous == Some(Thing { texture, banded }) {
                        continue;
                    }
                    if let Some(old) = previous
                        && self.remove_membership(old)
                    {
                        need_changed.insert(old.texture);
                        self.dirty = true;
                    }
                    if self.add_membership(thing, texture, banded) {
                        need_changed.insert(texture);
                        self.dirty = true;
                    }
                }
                Change::Gone { thing } => {
                    if let Some(old) = self.things.remove(&thing) {
                        self.looked += 1;
                        if self.remove_membership(old) {
                            need_changed.insert(old.texture);
                            self.dirty = true;
                        }
                    }
                }
            }
        }
        if self.dirty {
            self.recompute(&mut plan, &need_changed);
        } else {
            self.retry_due();
        }
        self.load_floors(&mut plan);
        self.load_raises(&mut plan);
        plan.over = self.total.saturating_sub(self.limit);
        plan
    }

    /// Takes a thing's membership off its texture; returns whether the texture's largest need changed.
    /// The visits are counted in [`Budget::looked`], as said there.
    fn remove_membership(&mut self, old: Thing) -> bool {
        self.looked = self.looked.saturating_add(1);
        let Some(t) = self.textures.get_mut(&old.texture) else {
            return false;
        };
        self.looked = self.looked.saturating_add(1);
        let before = t.need();
        self.looked = self.looked.saturating_add(1);
        if let Some(count) = t.needs.get_mut(&old.banded) {
            *count -= 1;
            if *count == 0 {
                self.looked = self.looked.saturating_add(1);
                t.needs.remove(&old.banded);
            }
        }
        self.looked = self.looked.saturating_add(1);
        before != t.need()
    }

    /// Puts a thing on a texture with its banded need; returns whether the texture's largest need changed.
    /// The visits are counted as in [`Budget::remove_membership`].
    fn add_membership(&mut self, thing: ThingId, texture: TextureId, banded: u32) -> bool {
        self.looked = self.looked.saturating_add(1);
        let Some(t) = self.textures.get_mut(&texture) else {
            return false;
        };
        self.looked = self.looked.saturating_add(1);
        let before = t.need();
        self.looked = self.looked.saturating_add(1);
        *t.needs.entry(banded).or_insert(0) += 1;
        self.looked = self.looked.saturating_add(1);
        let changed = before != t.need();
        self.looked = self.looked.saturating_add(1);
        self.things.insert(thing, Thing { texture, banded });
        changed
    }

    /// Works the aim out anew, gives up what it does not want, and rebuilds the lines of sizes to load.
    ///
    /// Giving up is free and at once: after it, everything held is inside what the aim wants, so the bytes
    /// held are at most the aim's own total; a texture out of sight gives up all it held. The lines are
    /// rebuilt in one pass over the textures in the order of their numbers, so the waits that begin here
    /// join in that order; a wait that continues keeps its place, a wait that begins takes the next place
    /// of the counter. A failure whose wait ran out or whose need changed is dropped in the same pass.
    fn recompute(&mut self, plan: &mut Plan, need_changed: &BTreeSet<TextureId>) {
        let wanted: Vec<Wanted> = self
            .textures
            .iter()
            .filter(|(_, t)| !t.needs.is_empty())
            .map(|(id, t)| Wanted {
                texture: *id,
                chain: &t.chain,
                need: t.need(),
            })
            .collect();
        let new_aim = aim(&wanted, self.limit);
        self.looked = self.looked.saturating_add(new_aim.looked);
        // One pass over the textures by number, so the waits that begin here join in that order.
        let ids: Vec<TextureId> = self.textures.keys().copied().collect();
        let mut floors = BTreeMap::new();
        let mut raise_line = BTreeMap::new();
        let mut raise_lack = BTreeSet::new();
        for id in ids {
            self.looked = self.looked.saturating_add(1);
            self.drop_failure(id, need_changed);
            let Some(t) = self.textures.get(&id) else {
                continue;
            };
            let aimed = new_aim.levels.get(&id).copied().unwrap_or(t.chain.len());
            self.give_up_to(id, aimed, plan);
            self.rebuild_wait(id, &new_aim, &mut floors, &mut raise_line, &mut raise_lack);
        }
        self.floors = floors;
        self.raise_line = raise_line;
        self.raise_lack = raise_lack;
        self.aim = new_aim;
        self.dirty = false;
    }

    /// Drops the failure of `id` when its wait has run out or its largest need changed, so the size is
    /// tried again at once. Only the textures whose largest need changed are compared.
    fn drop_failure(&mut self, id: TextureId, need_changed: &BTreeSet<TextureId>) {
        let Some(failure) = self.failures.get(&id) else {
            return;
        };
        let due = failure.due <= self.step_no;
        let changed = need_changed.contains(&id)
            && self
                .textures
                .get(&id)
                .is_some_and(|t| t.need() != failure.need);
        if !due && !changed {
            return;
        }
        let at = failure.due;
        self.failures.remove(&id);
        if let Some(ids) = self.failure_due.get_mut(&at) {
            ids.remove(&id);
            if ids.is_empty() {
                self.failure_due.remove(&at);
            }
        }
    }

    /// Gives up what the aim no longer wants of `id` — the held sizes down to `aimed`, and a load under
    /// way the aim no longer wants, cancelled and named in the plan so the caller can stop the read —
    /// and frees the bytes at once.
    fn give_up_to(&mut self, id: TextureId, aimed: u32, plan: &mut Plan) {
        let Some(t) = self.textures.get_mut(&id) else {
            return;
        };
        if t.top >= aimed {
            return;
        }
        if let Some(load) = t.under_way.take() {
            let level = t.top;
            plan.cancelled.push(Planned {
                id: load,
                texture: id,
                level,
                size: t.chain.size(level),
                bytes: t.chain.bytes(level),
            });
            self.total = self.total.saturating_sub(t.chain.bytes(level));
            t.top += 1;
        }
        for level in t.top..aimed {
            let bytes = t.chain.bytes(level);
            plan.give_up.push(Planned {
                id: LoadId(0),
                texture: id,
                level,
                size: t.chain.size(level),
                bytes,
            });
            self.total = self.total.saturating_sub(bytes);
        }
        t.top = aimed;
        t.place = None;
    }

    /// Rebuilds the wait of `id` under `new_aim` into the fresh lines. A wait that continues in the same
    /// line keeps its place — within the pass the level held cannot change for it, so the same line means
    /// the same wait —; a wait that begins takes the next place of the counter, joining at the end.
    fn rebuild_wait(
        &mut self,
        id: TextureId,
        new_aim: &Aim,
        floors: &mut BTreeMap<u64, TextureId>,
        raise_line: &mut BTreeMap<u64, Raise>,
        raise_lack: &mut BTreeSet<Raise>,
    ) {
        let Some(t) = self.textures.get(&id) else {
            return;
        };
        let len = t.chain.len();
        let aimed = new_aim.levels.get(&id).copied().unwrap_or(len);
        let top = t.top;
        let need = t.need();
        let busy = t.under_way.is_some();
        let failed = self.failures.contains_key(&id);
        let old = t.place.and_then(|place| {
            if self.floors.contains_key(&place) {
                Some((place, true))
            } else if self.raise_line.contains_key(&place) {
                Some((place, false))
            } else {
                None
            }
        });
        let floor_wait = top == len && aimed < len && !busy && !failed;
        let raise_wait = top < len && top > aimed && !busy && !failed;
        if !floor_wait && !raise_wait {
            if let Some(t) = self.textures.get_mut(&id) {
                t.place = None;
            }
            return;
        }
        let is_floor = floor_wait;
        let place = match old {
            Some((place, was_floor)) if was_floor == is_floor => place,
            _ => {
                let place = self.next_place;
                self.next_place = self.next_place.saturating_add(1);
                place
            }
        };
        if let Some(t) = self.textures.get_mut(&id) {
            t.place = Some(place);
        }
        if is_floor {
            floors.insert(place, id);
        } else {
            let raise = Raise {
                lack: ratio(need, self.textures[&id].chain.size(top)),
                texture: id,
                top,
                place,
            };
            raise_line.insert(place, raise);
            raise_lack.insert(raise);
        }
    }

    /// Tries again the failed loads whose wait has run out, in the order of the texture numbers, so the
    /// waits that begin here join in that order; a recompute does this in its own pass instead.
    fn retry_due(&mut self) {
        let mut due = BTreeSet::new();
        while let Some((&at, _)) = self.failure_due.first_key_value() {
            if at > self.step_no {
                break;
            }
            let Some((_, ids)) = self.failure_due.pop_first() else {
                break;
            };
            for id in ids {
                if self.failures.remove(&id).is_some() {
                    due.insert(id);
                }
            }
        }
        for id in due {
            self.reconsider(id);
        }
    }

    /// Puts a texture back on the lines after its failure wait ran out: the floor when it holds nothing,
    /// else the next raise when the aim still wants a finer size. The wait joins at the end.
    fn reconsider(&mut self, id: TextureId) {
        self.looked = self.looked.saturating_add(1);
        let Some(t) = self.textures.get(&id) else {
            return;
        };
        let len = t.chain.len();
        let aimed = self.aim.levels.get(&id).copied().unwrap_or(len);
        let top = t.top;
        let busy = t.under_way.is_some();
        if aimed >= len || busy || self.failures.contains_key(&id) {
            return;
        }
        if top == len {
            self.push_floor(id);
        } else if top > aimed {
            self.push_raise(id, top);
        }
    }

    /// Puts the smallest size of `id` at the end of its line with a fresh place. The caller has checked
    /// that the aim wants it; a texture already waiting is left alone.
    fn push_floor(&mut self, id: TextureId) {
        let Some(t) = self.textures.get_mut(&id) else {
            return;
        };
        if t.place.is_some() {
            return;
        }
        let place = self.next_place;
        self.next_place = self.next_place.saturating_add(1);
        t.place = Some(place);
        self.floors.insert(place, id);
    }

    /// Puts the raise of `id` — loading `top - 1` — at the end of its line with a fresh place. The caller
    /// has checked that the aim wants it; a texture already waiting is left alone.
    fn push_raise(&mut self, id: TextureId, top: u32) {
        let Some(t) = self.textures.get_mut(&id) else {
            return;
        };
        if t.place.is_some() {
            return;
        }
        let place = self.next_place;
        self.next_place = self.next_place.saturating_add(1);
        t.place = Some(place);
        let raise = Raise {
            lack: ratio(t.need(), t.chain.size(top)),
            texture: id,
            top,
            place,
        };
        self.raise_line.insert(place, raise);
        self.raise_lack.insert(raise);
    }

    /// Whether the raise entry (id, top) may still be planned under `aim`: the texture is there, still
    /// holds `top`, has no load under way, is not waiting out a failure, and the aim wants a finer size.
    fn raise_wanted(&self, aim: &Aim, id: TextureId, top: u32) -> bool {
        let Some(t) = self.textures.get(&id) else {
            return false;
        };
        let aimed = aim.levels.get(&id).copied().unwrap_or(t.chain.len());
        t.top == top && t.under_way.is_none() && top > aimed && !self.failures.contains_key(&id)
    }

    /// Whether the floor of `id` may still be planned under `aim`: the texture is there, holds nothing, is
    /// not waiting out a failure, and the aim wants at least its smallest size.
    fn floor_wanted(&self, aim: &Aim, id: TextureId) -> bool {
        let Some(t) = self.textures.get(&id) else {
            return false;
        };
        let len = t.chain.len();
        let aimed = aim.levels.get(&id).copied().unwrap_or(len);
        t.top == len && aimed < len && !self.failures.contains_key(&id)
    }

    /// Clears the place of `id` when it still is `place`; the entry is already out of its line.
    fn clear_place(&mut self, id: TextureId, place: u64) {
        if let Some(t) = self.textures.get_mut(&id)
            && t.place == Some(place)
        {
            t.place = None;
        }
    }

    /// Plans the load of one level of `id`; the caller has checked that the aim wants it and has taken the
    /// wait out of its line. The bytes count from this moment; the load is under way under a fresh number
    /// until it is reported.
    fn plan_load(&mut self, id: TextureId, level: u32, spent: &mut u64, plan: &mut Plan) {
        let Some(t) = self.textures.get_mut(&id) else {
            return;
        };
        let cost = t.chain.bytes(level);
        t.place = None;
        t.top = level;
        let load = LoadId(self.next_load);
        self.next_load = self.next_load.saturating_add(1);
        t.under_way = Some(load);
        self.total = self.total.saturating_add(cost);
        *spent = (*spent).saturating_add(cost);
        plan.load.push(Planned {
            id: load,
            texture: id,
            level,
            size: t.chain.size(level),
            bytes: cost,
        });
    }

    /// Loads the smallest sizes of the textures that hold nothing. The first of the line loads whatever its
    /// size — also when it is larger than the allowance, and then it is the only one of the line in this
    /// step. What is left goes to the others in the order of the line, while they fit; the first that does
    /// not fit stays waiting with its place. Entries no longer wanted are dropped on the way.
    fn load_floors(&mut self, plan: &mut Plan) {
        if self.floor_bytes == 0 {
            return;
        }
        let mut spent = 0_u64;
        while let Some((&place, &id)) = self.floors.first_key_value() {
            self.looked = self.looked.saturating_add(1);
            if !self.floor_wanted(&self.aim, id) {
                self.floors.pop_first();
                self.clear_place(id, place);
                continue;
            }
            self.floors.pop_first();
            let level = self.textures[&id].chain.len() - 1;
            self.plan_load(id, level, &mut spent, plan);
            break;
        }
        while spent < self.floor_bytes {
            let Some((&place, &id)) = self.floors.first_key_value() else {
                break;
            };
            self.looked = self.looked.saturating_add(1);
            if !self.floor_wanted(&self.aim, id) {
                self.floors.pop_first();
                self.clear_place(id, place);
                continue;
            }
            let level = self.textures[&id].chain.len() - 1;
            let cost = self.textures[&id].chain.bytes(level);
            if spent.saturating_add(cost) <= self.floor_bytes {
                self.floors.pop_first();
                self.plan_load(id, level, &mut spent, plan);
            } else {
                // The first that does not fit stays waiting with its place; the first of the line loads in
                // every step, so the waits before it only become fewer.
                break;
            }
        }
    }

    /// Loads towards the aim. The first of the line — the wait that began first — loads whatever its size;
    /// what is left of the allowance goes to the others by the largest lack (equal lacks by place), while
    /// they fit; the first that does not fit stays waiting with its place. Entries no longer wanted are
    /// dropped on the way.
    fn load_raises(&mut self, plan: &mut Plan) {
        if self.step_bytes == 0 {
            return;
        }
        let mut spent = 0_u64;
        while let Some((&place, &raise)) = self.raise_line.first_key_value() {
            self.looked = self.looked.saturating_add(1);
            if !self.raise_wanted(&self.aim, raise.texture, raise.top) {
                self.raise_line.pop_first();
                self.raise_lack.remove(&raise);
                self.clear_place(raise.texture, place);
                continue;
            }
            self.raise_line.pop_first();
            self.raise_lack.remove(&raise);
            self.plan_load(raise.texture, raise.top - 1, &mut spent, plan);
            break;
        }
        while spent < self.step_bytes {
            let Some(&raise) = self.raise_lack.last() else {
                break;
            };
            self.looked = self.looked.saturating_add(1);
            if !self.raise_wanted(&self.aim, raise.texture, raise.top) {
                self.raise_lack.pop_last();
                self.raise_line.remove(&raise.place);
                self.clear_place(raise.texture, raise.place);
                continue;
            }
            let cost = self.textures[&raise.texture].chain.bytes(raise.top - 1);
            if spent.saturating_add(cost) <= self.step_bytes {
                self.raise_lack.pop_last();
                self.raise_line.remove(&raise.place);
                self.plan_load(raise.texture, raise.top - 1, &mut spent, plan);
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod steps_tests;

#[cfg(test)]
#[path = "steps_scene_tests.rs"]
mod steps_scene_tests;

#[cfg(test)]
#[path = "steps_scale_tests.rs"]
mod steps_scale_tests;

#[cfg(test)]
#[path = "steps_report_tests.rs"]
mod steps_report_tests;

#[cfg(test)]
#[path = "steps_promise_tests.rs"]
mod steps_promise_tests;
