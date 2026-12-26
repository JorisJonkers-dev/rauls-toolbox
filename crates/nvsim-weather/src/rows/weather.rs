// SPDX-License-Identifier: GPL-3.0-only

//! What readers outside the simulation get of the weather.

use nvdata_resolve::FormId;
use nvsim_core::{Forms, Projection, StoreKey};

use crate::Source;
use crate::stores::shown::{SHOWN, Shown};

/// The weather of one player, for whoever draws it and plays its sounds. There is one row for each player, under the
/// reference of their body. The colours, the clouds, the sounds and the speed of the wind are in the forms that it names, and
/// whoever shows them mixes those of the two weathers by the share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherRow {
    /// Whether the player is under the sky. In a room nothing of this is seen or heard.
    pub is_outside: bool,
    /// The worldspace whose weather it is, or the room that behaves like the outside.
    pub space: FormId,
    /// The cell, whose regions have sounds of their own.
    pub cell: Option<FormId>,
    /// The climate, with its sun, its night sky and its moons.
    pub climate: Option<FormId>,
    /// What gives the weather.
    pub source: Option<Source>,
    /// The weather that is on, or that comes.
    pub on: Option<FormId>,
    /// The weather that goes, while a change goes on.
    pub from: Option<FormId>,
    /// How much of the weather that is on is there, from 0 to 1.
    pub share: f32,
    /// Where the wind blows to, in degrees: 0 is north, 90 east and -90 west.
    pub wind: f32,
}

impl Projection for WeatherRow {
    type Value = Shown;
    type Row = Self;
    const STORE: StoreKey<Shown> = SHOWN;

    fn row(_: FormId, shown: &Shown, _: Forms<'_>) -> Self {
        Self {
            is_outside: shown.is_outside,
            space: shown.space,
            cell: shown.cell,
            climate: shown.climate,
            source: shown.source,
            on: shown.on,
            from: shown.from,
            share: shown.share(),
            wind: shown.wind,
        }
    }
}
