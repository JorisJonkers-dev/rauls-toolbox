// SPDX-License-Identifier: GPL-3.0-only

//! What scripts hold in a worldspace.
//!
//! It wins over what is drawn there, for everybody who is in that worldspace, until a script lets it go (P39 of
//! `docs/design/original-places.md`). With one player that is the original, which has one weather.

use nvdata_resolve::FormId;
use nvsim_core::{Change, HashState, Refusal, Start, StateHash, StoreKey};

use crate::forms::climate::Climate;
use crate::forms::weather::Weather;
use crate::stores::shown::SHOWN;

/// What scripts hold in one worldspace, or in one room that behaves like the outside.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Held {
    /// The weather.
    pub weather: Option<FormId>,
    /// The climate.
    pub climate: Option<FormId>,
    /// Where the wind blows to, in degrees.
    pub wind: Option<f32>,
}

impl HashState for Held {
    fn hash_state(&self, hash: &mut StateHash) {
        hash.put(&self.weather);
        hash.put(&self.climate);
        hash.put(&self.wind);
    }
}

/// What is held, under the worldspace or the room. One in which nothing is held is not there.
pub const HELD: StoreKey<Held> = StoreKey::new("weather.held");

/// Adds the store of this file. The build calls it. No plugin holds anything.
pub fn register(start: &mut Start<'_>) {
    start.store(HELD, []);
}

/// Changes what is held in `space`.
fn hold<E>(change: &mut Change<'_, E>, space: FormId, how: impl FnOnce(&mut Held)) {
    let before = change.read(HELD).get(space).copied();
    let mut held = before.unwrap_or_default();
    how(&mut held);
    if held == Held::default() {
        if before.is_some() {
            change.write(HELD).remove(space);
        }
    } else if before != Some(held) {
        change.write(HELD).insert(space, held);
    }
}

/// Holds a weather in `space`. It comes with a change like any other: claim C23 of
/// `specs/weather/weather-climate-and-day.md`.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such weather. Nothing is changed then.
pub fn hold_weather<E>(
    change: &mut Change<'_, E>,
    space: FormId,
    weather: FormId,
) -> Result<(), Refusal> {
    if change.forms().get::<Weather>(weather).is_none() {
        return Err(missing("weather", weather));
    }
    hold(change, space, |held| held.weather = Some(weather));
    Ok(())
}

/// Holds a climate in `space`, or lets go of the one that is held: claim C24 there.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] when there is no such climate. Nothing is changed then.
pub fn hold_climate<E>(
    change: &mut Change<'_, E>,
    space: FormId,
    climate: Option<FormId>,
) -> Result<(), Refusal> {
    if let Some(climate) = climate
        && change.forms().get::<Climate>(climate).is_none()
    {
        return Err(missing("climate", climate));
    }
    hold(change, space, |held| held.climate = climate);
    Ok(())
}

/// Holds the direction of the wind in `space`, in degrees. A number outside of the circle is turned into it.
///
/// # Errors
///
/// Returns [`Refusal::Impossible`] for something that is no number. Nothing is changed then.
pub fn hold_wind<E>(
    change: &mut Change<'_, E>,
    space: FormId,
    degrees: f32,
) -> Result<(), Refusal> {
    if !degrees.is_finite() {
        let reason = format!("{degrees} is no direction");
        return Err(Refusal::Impossible { reason });
    }
    // The rest of a division is exact, and so is one turn more or less.
    let rest = degrees % 360.0;
    let turned = if rest > 180.0 {
        rest - 360.0
    } else if rest < -180.0 {
        rest + 360.0
    } else {
        rest
    };
    hold(change, space, |held| held.wind = Some(turned));
    Ok(())
}

/// Lets go of the weather and the wind in `space`, and lets everybody there see at once what the climate or the region
/// gives now: claims C22 and C24 there. A climate that is held stays.
pub fn let_go<E>(change: &mut Change<'_, E>, space: FormId) {
    hold(change, space, |held| {
        held.weather = None;
        held.wind = None;
    });
    let shown = change.read(SHOWN).iter();
    let there: Vec<_> = shown.filter(|(_, shown)| shown.space == space).collect();
    let there: Vec<_> = there
        .iter()
        .map(|(player, shown)| (*player, **shown))
        .collect();
    for (player, mut shown) in there {
        shown.at_once = true;
        change.write(SHOWN).insert(player, shown);
    }
}

pub(crate) fn missing(what: &str, id: FormId) -> Refusal {
    let reason = format!("there is no {what} with the id {id}");
    Refusal::Impossible { reason }
}
