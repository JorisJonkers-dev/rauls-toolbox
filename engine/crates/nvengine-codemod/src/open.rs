// SPDX-License-Identifier: GPL-3.0-only

//! How a mod gets the data that it kept, before the first tick of a game.

use std::collections::BTreeSet;
use std::fmt;

use nvsim_core::{Answer, Answered, CommandEnvelope, Forms, ModId};
use nvsim_moddata::commands::clean_up;
use nvsim_moddata::commands::open::{self, Instead};
use nvsim_moddata::{About, CameFrom, Data, DataProblem, ModData, ModDataCommand, Place, Values};

use crate::border::cross;
use crate::call::{EngineRows, May};
use crate::data::{data_value, value_of};
use crate::host::CodeModHost;
use crate::loaded::{Disabled, LoadedMod};
use crate::runtime::{KeptValue, Trap};
use crate::text::shown;

/// Where a mod stands with its data in this game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataState {
    /// It declares none.
    None,
    /// It declares some, and nobody opened it yet. The mod is not called.
    Waits,
    /// The same, and the player has to agree first.
    Asks,
    /// The command with this number opens it in the next tick.
    Sent(u64),
    /// The mod has it.
    Open,
}

/// What [`CodeModHost::open_data`] gave.
#[derive(Debug, PartialEq, Eq)]
pub struct OpenedData<C> {
    /// The commands that give the mods their data. They have to be queued before the first tick.
    pub commands: Vec<CommandEnvelope<C>>,
    /// The mods for which the player has to be asked, in their order.
    pub asks: Vec<OtherSource>,
}

/// The data in the game is of a mod with the same id from somewhere else. As text it is fit to be
/// shown to the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherSource {
    /// The id of both.
    pub id: ModId,
    /// The mod that the data is of.
    pub kept: CameFrom,
    /// The mod that would get it.
    pub now: CameFrom,
}

impl fmt::Display for OtherSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { id, kept, now } = self;
        write!(
            f,
            "this game has data of the mod `{id}` {} from `{}`, and the mod `{id}` {} that is installed \
             is from `{}`; it gets the data only when you agree, and does not run otherwise",
            shown(&kept.version),
            shown(&kept.source),
            shown(&now.version),
            shown(&now.source)
        )
    }
}

impl<C: From<ModDataCommand>> CodeModHost<C> {
    /// Gives every mod that declares data its own, from what is kept in the game. This is done for
    /// a new game and after every load, after [`CodeModHost::go_on_from`] and before
    /// [`CodeModHost::begin`] of the first tick.
    ///
    /// - The data stays when it has the schema of the mod, and nothing is sent when nothing changes.
    /// - When it is older, the mod makes the new data from a copy of it, once. A mod that fails at
    ///   that is disabled, with those that need it, and the data stays as it is.
    /// - When it is newer, the mod is disabled as well.
    /// - When it is of a mod with the same id from somewhere else, that is among the
    ///   [questions](OpenedData::asks). Call this again with the ids of the mods for which the
    ///   player `agreed`. A mod for which nobody did is disabled in the first tick.
    ///
    /// `kept` has to be what the game keeps when the commands that already wait for the next tick
    /// are applied ([`ModData::after`]). Data that changed since is refused by the simulation, and
    /// nothing of it is lost.
    #[must_use]
    pub fn open_data(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        kept: &ModData,
        agreed: &BTreeSet<ModId>,
    ) -> OpenedData<C> {
        let (mut commands, mut asks) = (Vec::new(), Vec::new());
        for at in 0..self.mods.len() {
            let loaded = &self.mods[at];
            let manifest = &loaded.manifest;
            let Some(schema) = manifest.data.clone().filter(|_| loaded.waits_for_data()) else {
                continue;
            };
            let id = manifest.id.clone();
            let mut command = open::Command {
                schema,
                came_from: CameFrom {
                    source: loaded.came_from.clone(),
                    version: manifest.version.to_string(),
                },
                limits: self.limits.data,
                instead: None,
            };
            if let Some(data) = kept.of(&id) {
                match self.instead_of(engine, at, data, &command, agreed.contains(&id)) {
                    Ok(instead) => command.instead = instead,
                    Err(Not::Agreed) => {
                        self.mods[at].data = DataState::Asks;
                        let (kept, now) = (data.came_from().clone(), command.came_from);
                        asks.push(OtherSource { id, kept, now });
                        continue;
                    }
                    Err(Not::Fits(why)) => {
                        self.disable(at, Disabled::Data(why));
                        continue;
                    }
                }
            }
            match command.check(&id, kept) {
                Ok(true) => commands.push(self.opening(at, command)),
                // It is as the mod wants it, so the game goes on as if it had not been away.
                Ok(false) => self.mods[at].data = DataState::Open,
                Err(problem) => {
                    let made = command.instead.is_some() && problem != DataProblem::BadSource;
                    let why = if made {
                        given(&problem)
                    } else {
                        problem.to_string()
                    };
                    self.disable(at, Disabled::Data(why));
                }
            }
        }
        OpenedData { commands, asks }
    }

    /// The envelope for the command that opens the data of this mod.
    fn opening(&mut self, at: usize, command: open::Command) -> CommandEnvelope<C> {
        let tick = self.now.next();
        let loaded = &mut self.mods[at];
        let seq = loaded.next_seq();
        loaded.data = DataState::Sent(seq);
        CommandEnvelope {
            source: loaded.source(),
            seq,
            tick,
            command: ModDataCommand::from(command).into(),
        }
    }
}

/// Why the data of a mod is not cleaned up. As text it is fit to be shown to the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoCleanUp {
    /// The mod runs and uses its data.
    InUse(ModId),
    /// Nothing is kept for the mod.
    NoData(ModId),
}

impl fmt::Display for NoCleanUp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InUse(id) => write!(
                f,
                "the mod `{id}` runs and uses its data, so nothing was removed; take the mod out of \
                 the profile first"
            ),
            Self::NoData(id) => write!(f, "this game has no data of the mod `{id}`"),
        }
    }
}

impl std::error::Error for NoCleanUp {}

impl<C> CodeModHost<C> {
    /// What there is of the data that a mod left behind, and the command that removes it for good.
    /// The player sees the first before the second is sent as a command of theirs.
    ///
    /// The mod can be one that is not loaded, one that is disabled, or one whose data is
    /// [asked about](OpenedData::asks): it starts with none after that, when its data is opened again.
    ///
    /// # Errors
    ///
    /// Returns [`NoCleanUp`] when the mod uses its data, or has none.
    pub fn clean_up(
        &self,
        id: &ModId,
        kept: &ModData,
        forms: Forms<'_>,
    ) -> Result<(About, clean_up::Command), NoCleanUp> {
        if self.get(id).is_some_and(LoadedMod::uses_data) {
            return Err(NoCleanUp::InUse(id.clone()));
        }
        let found = kept.clean_up(id, forms);
        found.ok_or_else(|| NoCleanUp::NoData(id.clone()))
    }
}

/// Why a mod does not get the data that is there.
enum Not {
    /// It is of a mod from somewhere else, and nobody agreed.
    Agreed,
    /// It does not fit the mod, for this reason.
    Fits(String),
}

/// What is wrong with what a mod made of its data.
fn given(problem: &dyn fmt::Display) -> String {
    format!("what `migrate` gave cannot be kept: {problem}")
}

impl<C> CodeModHost<C> {
    /// What takes the place of the data that is there, so that the mod can have it. `None` when the
    /// data stays.
    fn instead_of(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        at: usize,
        data: &Data,
        command: &open::Command,
        agreed: bool,
    ) -> Result<Option<Instead>, Not> {
        let seen_from = if agreed {
            data.came_from()
        } else {
            &command.came_from
        };
        let values = match data.fits_mod(&command.schema, seen_from) {
            Ok(()) if data.came_from().source == command.came_from.source => return Ok(None),
            Ok(()) => data.values().clone(),
            Err(DataProblem::OtherSource { .. }) => return Err(Not::Agreed),
            Err(DataProblem::OtherSchema { kept, now }) if kept < now => {
                self.migrate(engine, at, data).map_err(Not::Fits)?
            }
            Err(problem) => return Err(Not::Fits(problem.to_string())),
        };
        let of = data.digest();
        Ok(Some(Instead { of, values }))
    }

    /// Lets the mod at this place make its data for its schema from a copy of what is kept.
    fn migrate(
        &mut self,
        engine: &mut dyn EngineRows<C>,
        at: usize,
        data: &Data,
    ) -> Result<Values, String> {
        let (mut forms, mut old) = (Vec::new(), Vec::new());
        for (place, named) in data.values() {
            let about = if *place == Place::Game {
                None
            } else {
                forms.push(place);
                u32::try_from(forms.len() - 1).ok()
            };
            old.extend(named.iter().map(|(name, value)| KeptValue {
                name: name.clone(),
                about,
                value: value_of(value),
            }));
        }
        let (from, budget) = (data.schema().version(), self.limits.migrate);
        let made = self.enter(
            engine,
            at,
            May::ReadAlone,
            "`migrate`",
            budget,
            |instance, host| {
                let ran = instance.migrate(from, &old, host, budget);
                ran.and_then(|made| {
                    let across = made.into_iter().map(|kept| {
                        let value = cross(kept.value).map_err(Trap::BadValue)?;
                        Ok(KeptValue { value, ..kept })
                    });
                    across.collect::<Result<Vec<_>, _>>()
                })
            },
        );
        let made = made.ok_or_else(|| {
            format!("it is of version {from}, and the mod failed to bring it to its own")
        })?;
        let mut values = Values::new();
        for KeptValue { name, about, value } in made {
            let place = match about {
                None => &Place::Game,
                Some(about) => {
                    let form = usize::try_from(about).ok().and_then(|at| forms.get(at));
                    *form.ok_or_else(|| given(&format!("nothing had the number {about}")))?
                }
            };
            let value = data_value(&value);
            let value = value.ok_or_else(|| given(&format!("`{}` has no value", shown(&name))))?;
            let named = values.entry(place.clone()).or_default();
            if named.insert(name.clone(), value).is_some() {
                return Err(given(&DataProblem::Twice(name)));
            }
        }
        Ok(values)
    }

    /// Looks for the answer to the command that opened the data of this mod. The mod did not send
    /// it, so it is not told. When it was refused the mod is disabled.
    pub(crate) fn data_opened(&mut self, at: usize, answers: &[Answered]) {
        let loaded = &mut self.mods[at];
        let DataState::Sent(seq) = loaded.data else {
            return;
        };
        let source = loaded.source();
        let mut answers = answers.iter();
        let answer = answers.find(|answered| answered.seq == seq && answered.source == source);
        let why = match answer.map(|answered| &answered.answer) {
            None => return,
            Some(Answer::Applied { .. }) => {
                loaded.data = DataState::Open;
                return;
            }
            Some(Answer::Refused(refusal)) => refusal.to_string(),
            Some(Answer::Dropped) => "too many commands came before it".to_owned(),
        };
        // What the mod sent in this tick would change data that is not its own.
        self.outbox.retain(|sent| sent.source != source);
        self.disable(at, Disabled::Data(why));
    }
}
