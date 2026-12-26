// SPDX-License-Identifier: GPL-3.0-only

//! Changes the weather around a player, as a script does.

use nvdata_resolve::FormId;
use nvsim_core::{Change, Guarded, Permission, Refusal, SaveCommand, read_named, write_named};
use nvsim_save::{SaveError, SectionReader, SectionWriter, SessionKeys};

use crate::stores::held::{hold_climate, hold_weather, hold_wind, let_go, missing};
use crate::stores::shown::SHOWN;

/// What the weather shall be, for everybody in the worldspace of a player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Command {
    /// The reference of the body of a player.
    pub player: FormId,
    /// What shall be.
    pub order: Order,
}

/// What can be asked of the weather of a worldspace.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Order {
    /// This weather comes and stays.
    Weather(FormId),
    /// This climate counts, or without one the climate and the regions of the place again.
    Climate(Option<FormId>),
    /// The wind blows to there, in degrees.
    Wind(f32),
    /// The weather and the wind are what the climate and the regions give, and at once.
    LetGo,
}

impl Command {
    /// Applies the command.
    ///
    /// # Errors
    ///
    /// Returns [`Refusal::Impossible`] when there is no such player, weather or climate, and for a direction that is no
    /// number. Nothing is changed then.
    pub fn apply<E>(&self, change: &mut Change<'_, E>) -> Result<(), Refusal> {
        let shown = change.read(SHOWN).get(self.player);
        let space = shown.map(|shown| shown.space);
        let space = space.ok_or_else(|| missing("player", self.player))?;
        give_order(change, space, self.order)
    }
}

/// Does what is asked in a worldspace.
pub(crate) fn give_order<E>(
    change: &mut Change<'_, E>,
    space: FormId,
    order: Order,
) -> Result<(), Refusal> {
    match order {
        Order::Weather(weather) => hold_weather(change, space, weather),
        Order::Climate(climate) => hold_climate(change, space, climate),
        Order::Wind(degrees) => hold_wind(change, space, degrees),
        Order::LetGo => {
            let_go(change, space);
            Ok(())
        }
    }
}

impl Guarded for Command {
    fn permission(&self) -> Permission {
        crate::WRITE
    }
}

/// The player, the number of the order, and what it names.
impl SaveCommand for Command {
    fn write(&self, keys: &SessionKeys<'_>, out: &mut SectionWriter) -> Result<(), SaveError> {
        write_named(self.player, keys, out)?;
        match self.order {
            Order::Weather(weather) => {
                out.u8(1);
                write_named(weather, keys, out)
            }
            Order::Climate(climate) => {
                out.u8(2);
                out.bool(climate.is_some());
                climate.map_or(Ok(()), |climate| write_named(climate, keys, out))
            }
            Order::Wind(degrees) => {
                out.u8(3);
                out.f32(degrees);
                Ok(())
            }
            Order::LetGo => {
                out.u8(4);
                Ok(())
            }
        }
    }

    fn read(
        _version: u32,
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<Self, SaveError> {
        let player = read_named(input, keys)?;
        let order = match input.u8()? {
            1 => Order::Weather(read_named(input, keys)?),
            2 if input.bool()? => Order::Climate(Some(read_named(input, keys)?)),
            2 => Order::Climate(None),
            3 => Order::Wind(input.f32()?),
            4 => Order::LetGo,
            other => return Err(input.wrong(format!("there is no order {other}"))),
        };
        Ok(Self { player, order })
    }
}
