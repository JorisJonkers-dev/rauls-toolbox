// SPDX-License-Identifier: GPL-3.0-only

//! What a person does now and where he goes: the state of this domain, with its hash and its bytes in a save.

use nvdata_resolve::FormId;
use nvsim_core::{HashState, StateHash, Tick};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};
use nvsim_world::{Position, Space};

use crate::grounds::Spot;
use crate::way::Stop;

/// What a person does now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Doing {
    /// His task. Without one he stands.
    pub task: Option<FormId>,
    /// The tick in which he chooses again.
    pub again: Tick,
    /// Where he was when the task began.
    pub here: Spot,
    /// On a patrol the marker to which he goes or at which he is, and whether he goes back along the row.
    pub mark: Option<(FormId, bool)>,
    /// How far he is.
    pub now: Now,
}

/// How far a person is with his task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Now {
    /// He decides in this tick what comes next.
    Begins,
    /// He stands until another task comes.
    Rests,
    /// He looks for a way or walks. His [`Route`] says which.
    Goes,
    /// He stands until this tick, and then goes on with the task.
    Waits(Tick),
    /// He could not get where he had to, and tries again in this tick.
    GaveUp(Tick),
}

/// Where a person goes.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// Where to.
    pub goal: Spot,
    /// How near to it is near enough.
    pub radius: f32,
    /// How many ways he took before this one and could not walk to their end.
    pub failed: u8,
    /// How far he is.
    pub stage: Stage,
}

/// How far a person is with a way.
#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// He stands, and a way is looked for.
    Seeks {
        /// From where.
        from: Spot,
        /// Since when. Whoever has waited longest comes first.
        since: Tick,
        /// How many steps of the search are made. The search itself is no state: it is the same again after as many steps.
        spent: u32,
    },
    /// He walks.
    Walks {
        /// The whole way.
        stops: Vec<Stop>,
        /// The number of the stop to which he goes now.
        next: u32,
        /// In which space that is.
        space: Space,
        /// How long the rest of the way was when that was looked at last.
        left: f32,
        /// When it is looked at again.
        look_at: Tick,
    },
}

const fn parts(space: Space) -> (bool, FormId) {
    match space {
        Space::World(id) => (true, id),
        Space::Inside(id) => (false, id),
    }
}

/// A place goes into a hash like a [`Position`]. One that is none can only come from a damaged plugin.
fn hash_at(hash: &mut StateHash, at: [f32; 3]) {
    match Position::new(at) {
        Ok(position) => hash.put(&position),
        Err(_) => hash.put(&at.map(f32::to_bits)[..]),
    }
}

impl HashState for Spot {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.space);
        hash_at(hash, self.at);
    }
}

impl HashState for Now {
    fn hash_state(&self, hash: &mut StateHash) {
        let (kind, until) = self.parts();
        hash.put(&kind);
        hash.put(&until);
    }
}

impl HashState for Doing {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.task);
        hash.put(&self.again);
        hash.put(&self.here);
        hash.put(&self.mark.map(|(mark, _)| mark));
        hash.put(&self.mark.is_some_and(|(_, back)| back));
        hash.put(&self.now);
    }
}

impl HashState for Route {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.goal);
        hash.put(&self.radius);
        hash.put(&self.failed);
        match &self.stage {
            Stage::Seeks { from, since, spent } => {
                hash.put(&0_u8);
                hash.put(from);
                hash.put(since);
                hash.put(spent);
            }
            Stage::Walks {
                stops,
                next,
                space,
                left,
                look_at,
            } => {
                hash.put(&1_u8);
                hash.len(stops.len());
                for stop in stops {
                    hash_at(hash, stop.at);
                    hash.put(&stop.door);
                }
                hash.put(next);
                hash.put(space);
                hash.put(left);
                hash.put(look_at);
            }
        }
    }
}

impl Now {
    const fn parts(self) -> (u8, Tick) {
        match self {
            Self::Begins => (0, Tick(0)),
            Self::Rests => (1, Tick(0)),
            Self::Goes => (2, Tick(0)),
            Self::Waits(until) => (3, until),
            Self::GaveUp(until) => (4, until),
        }
    }
}

/// Writes the state of a person.
pub struct Writer<'o, 'k> {
    pub out: &'o mut SectionWriter,
    pub keys: &'o SessionKeys<'k>,
}

impl Writer<'_, '_> {
    pub fn form(&mut self, id: FormId) -> Result<(), SaveError> {
        self.out.form(&self.keys.to_stable(id)?)
    }

    pub fn maybe(&mut self, id: Option<FormId>) -> Result<(), SaveError> {
        self.out.bool(id.is_some());
        id.map_or(Ok(()), |id| self.form(id))
    }

    fn space(&mut self, space: Space) -> Result<(), SaveError> {
        let (is_world, id) = parts(space);
        self.out.bool(is_world);
        self.form(id)
    }

    fn at(&mut self, at: [f32; 3]) {
        for number in at {
            self.out.f32(number);
        }
    }

    pub(crate) fn spot(&mut self, spot: Spot) -> Result<(), SaveError> {
        self.space(spot.space)?;
        self.at(spot.at);
        Ok(())
    }

    /// The task, when he chooses again, where he was, the marker, whether he goes back, and how far he is.
    pub fn doing(&mut self, doing: &Doing) -> Result<(), SaveError> {
        self.maybe(doing.task)?;
        self.out.u64(doing.again.0);
        self.spot(doing.here)?;
        self.maybe(doing.mark.map(|(mark, _)| mark))?;
        self.out.bool(doing.mark.is_some_and(|(_, back)| back));
        let (kind, until) = doing.now.parts();
        self.out.u8(kind);
        self.out.u64(until.0);
        Ok(())
    }

    /// The goal with its radius, how many ways failed, and either the search or the way.
    pub fn route(&mut self, route: &Route) -> Result<(), SaveError> {
        self.spot(route.goal)?;
        self.out.f32(route.radius);
        self.out.u8(route.failed);
        self.out.bool(matches!(route.stage, Stage::Walks { .. }));
        match &route.stage {
            Stage::Seeks { from, since, spent } => {
                self.spot(*from)?;
                self.out.u64(since.0);
                self.out.u32(*spent);
                Ok(())
            }
            Stage::Walks {
                stops,
                next,
                space,
                left,
                look_at,
            } => {
                self.out.u32(*next);
                self.space(*space)?;
                self.out.f32(*left);
                self.out.u64(look_at.0);
                let keys = self.keys;
                self.out.list(stops, |out, stop| {
                    let mut writer = Writer { out, keys };
                    writer.at(stop.at);
                    writer.maybe(stop.door)
                })
            }
        }
    }
}

/// Reads the state of a person.
pub struct Reader<'i, 'a, 'k> {
    pub input: &'i mut SectionReader<'a>,
    pub keys: &'i SessionKeys<'k>,
    /// Whether every form was there. When one is not, what was read counts for nothing.
    pub is_whole: bool,
}

impl<'i, 'a, 'k> Reader<'i, 'a, 'k> {
    pub const fn new(input: &'i mut SectionReader<'a>, keys: &'i SessionKeys<'k>) -> Self {
        Self {
            input,
            keys,
            is_whole: true,
        }
    }

    pub fn form(&mut self) -> Result<FormId, SaveError> {
        let id = self.keys.from_stable(&self.input.form()?);
        self.is_whole &= id.is_some();
        Ok(id.unwrap_or(FormId::MAX))
    }

    pub fn maybe(&mut self) -> Result<Option<FormId>, SaveError> {
        self.input.bool()?.then(|| self.form()).transpose()
    }

    fn space(&mut self) -> Result<Space, SaveError> {
        let is_world = self.input.bool()?;
        let id = self.form()?;
        Ok(if is_world {
            Space::World(id)
        } else {
            Space::Inside(id)
        })
    }

    fn number(&mut self) -> Result<f32, SaveError> {
        let number = self.input.f32()?;
        if number.is_finite() {
            return Ok(number);
        }
        Err(self.input.wrong(format!("{number} is no length")))
    }

    fn at(&mut self) -> Result<[f32; 3], SaveError> {
        Ok([self.number()?, self.number()?, self.number()?])
    }

    pub(crate) fn spot(&mut self) -> Result<Spot, SaveError> {
        let space = self.space()?;
        let at = self.at()?;
        Ok(Spot { space, at })
    }

    /// Reads what [`Writer::doing`] wrote.
    pub fn doing(&mut self) -> Result<Doing, SaveError> {
        let task = self.maybe()?;
        let again = Tick(self.input.u64()?);
        let here = self.spot()?;
        let mark = self.maybe()?;
        let back = self.input.bool()?;
        let (kind, until) = (self.input.u8()?, Tick(self.input.u64()?));
        let now = match kind {
            0 => Now::Begins,
            1 => Now::Rests,
            2 => Now::Goes,
            3 => Now::Waits(until),
            4 => Now::GaveUp(until),
            other => return Err(self.input.wrong(format!("nobody is {other} with a task"))),
        };
        let mark = mark.map(|mark| (mark, back));
        Ok(Doing {
            task,
            again,
            here,
            mark,
            now,
        })
    }

    /// Reads what [`Writer::route`] wrote.
    pub fn route(&mut self) -> Result<Route, SaveError> {
        let goal = self.spot()?;
        let radius = self.number()?;
        let failed = self.input.u8()?;
        let stage = if self.input.bool()? {
            let next = self.input.u32()?;
            let space = self.space()?;
            let left = self.number()?;
            let look_at = Tick(self.input.u64()?);
            let keys = self.keys;
            let mut is_whole = true;
            let stops = self.input.list(|input| {
                let mut reader = Reader::new(input, keys);
                let stop = Stop {
                    at: reader.at()?,
                    door: reader.maybe()?,
                };
                is_whole &= reader.is_whole;
                Ok(stop)
            })?;
            self.is_whole &= is_whole;
            Stage::Walks {
                stops,
                next,
                space,
                left,
                look_at,
            }
        } else {
            let from = self.spot()?;
            let since = Tick(self.input.u64()?);
            let spent = self.input.u32()?;
            Stage::Seeks { from, since, spent }
        };
        Ok(Route {
            goal,
            radius,
            failed,
            stage,
        })
    }
}
