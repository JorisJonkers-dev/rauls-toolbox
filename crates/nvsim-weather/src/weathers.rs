// SPDX-License-Identifier: GPL-3.0-only

//! [`Weathers`]: finds the weather for each player in every tick, and lets one go over into the next.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{Access, Change, Forms, SimSystem, SystemId};
use nvsim_script::stores::globals::GLOBALS;
use nvsim_time::stores::clock::{CLOCK, clock};
use nvsim_time::stores::rate::{RATE, rate};
use nvsim_world::CellPlace;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::stores::attended::CENTRES;

use crate::draw::Draw;
use crate::events::{began, ended};
use crate::forms::cell::CellWeather;
use crate::forms::climate::Climate;
use crate::forms::region::Region;
use crate::forms::weather::Weather;
use crate::forms::worldspace::{WorldWeather, has_the_climate};
use crate::stores::change_time::{CHANGE_TIME, HOME};
use crate::stores::given::{GIVEN, climate_of};
use crate::stores::held::HELD;
use crate::stores::shown::{SHOWN, Shown};
use crate::{Source, WeatherEvent};

/// What this domain asks of the ones beside it.
///
/// It exists because the random numbers of the simulation belong to another domain. What joins the domains answers.
pub trait Around<E>: Send + Sync + 'static {
    /// Adds what [`Around::seed`] reads.
    fn access(&self, access: Access) -> Access;

    /// The seed of the game. Every draw follows from it.
    fn seed(&self, change: &Change<'_, E>) -> u64;
}

/// The system that finds the weather of each player. It runs after the players have their cells.
#[derive(Debug)]
pub struct Weathers<A> {
    around: A,
    /// The cells by their places in a worldspace. Nothing in play moves one. Of two cells at one place the first counts.
    cells: BTreeMap<CellPlace, FormId>,
}

/// The place whose weather counts for a player.
#[derive(Debug, Clone, Copy)]
struct Under {
    space: FormId,
    cell: Option<FormId>,
    is_outside: bool,
}

/// What the weather of a place should be now.
#[derive(Debug, Clone, Copy)]
struct Wanted {
    source: Option<Source>,
    climate: Option<FormId>,
    weather: Option<FormId>,
    wind: f32,
}

impl<A> Weathers<A> {
    /// The name of the system.
    pub const ID: SystemId = SystemId("weather.change");

    /// The system for a game with these forms.
    #[must_use]
    pub fn new(around: A, forms: Forms<'_>) -> Self {
        let mut cells = BTreeMap::new();
        for id in forms.ids_of::<CellWeather>() {
            let place = forms.get::<CellForm>(id).and_then(|cell| cell.place(id));
            if let Some(place @ CellPlace::Grid(..)) = place {
                cells.entry(place).or_insert(id);
            }
        }
        Self { around, cells }
    }

    /// Under which sky a player is. In a room without one it is the last one that they had: claim C13 of
    /// `specs/weather/weather-climate-and-day.md`.
    fn under<E>(&self, change: &Change<'_, E>, at: CellPlace, before: Option<&Shown>) -> Under {
        let forms = change.forms();
        // A cell without regions and without a climate says nothing, and neither does its number. A script can give it a
        // climate.
        let says = |cell: &FormId| {
            let of_plugin = forms.get::<CellWeather>(*cell);
            of_plugin.is_some_and(|cell| !cell.regions.is_empty() || cell.climate.is_some())
                || change.read(GIVEN).get(*cell).is_some()
        };
        match at {
            CellPlace::Grid(space, _) => Under {
                space,
                cell: self.cells.get(&at).copied().filter(says),
                is_outside: true,
            },
            CellPlace::Room(room) => {
                let cell = forms.get::<CellWeather>(room);
                if cell.is_some_and(|cell| cell.is_like_outside) {
                    return Under {
                        space: room,
                        cell: Some(room),
                        is_outside: true,
                    };
                }
                Under {
                    space: before.map_or(room, |before| before.space),
                    cell: before.and_then(|before| before.cell),
                    is_outside: false,
                }
            }
        }
    }
}

/// What the sky over `under` should be now: claim C12 there.
fn wanted<E>(change: &Change<'_, E>, seed: u64, under: Under) -> Wanted {
    let (forms, given) = (change.forms(), change.read(GIVEN));
    let held = change.read(HELD).get(under.space);
    let held = held.copied().unwrap_or_default();
    let cell = under.cell.and_then(|id| forms.get::<CellWeather>(id));
    // A climate that no plugin has, or whose record is damaged, is none.
    let known = |climate: Option<FormId>| climate.filter(|id| forms.get::<Climate>(*id).is_some());
    let climate = known(held.climate)
        .or_else(|| known(climate_of(given, cell?.climate, under.cell?)))
        .or_else(|| {
            let world = has_the_climate(forms, under.space);
            let of_plugin = forms.get::<WorldWeather>(world)?.climate;
            known(climate_of(given, of_plugin, world))
        });
    let form = climate.and_then(|id| forms.get::<Climate>(id));

    let mut regions = Vec::new();
    if let Some(cell) = cell.filter(|_| held.climate.is_none()) {
        for id in &cell.regions {
            let region = forms.get::<Region>(*id);
            if let Some(weathers) = region.and_then(|region| region.weathers.as_ref()) {
                regions.push((*id, weathers));
            }
        }
    }
    regions.sort_by_key(|(id, says)| (Reverse(says.priority), !says.overrides, *id));
    let regions = regions.into_iter();
    let regions = regions.map(|(id, says)| (Source::Region(id), says.all.as_slice()));
    let of_climate = climate.zip(form);
    let of_climate =
        of_climate.map(|(id, climate)| (Source::Climate(id), climate.weathers.as_slice()));

    let hours = form.map_or_else(
        || Climate::default().hours_of_a_weather(),
        Climate::hours_of_a_weather,
    );
    let stretch = clock(change).now().whole_hours() / hours;
    let globals = change.read(GLOBALS);
    let drawn = regions.chain(of_climate).find_map(|(source, list)| {
        let draw = Draw::of(seed, source, stretch);
        let weather = draw.weather(list, forms, globals)?;
        Some((source, weather, draw.wind()))
    });
    let by_script = held.weather.map(|_| Source::Script);
    Wanted {
        source: by_script.or(drawn.map(|(source, ..)| source)),
        climate,
        weather: held.weather.or(drawn.map(|(_, weather, _)| weather)),
        wind: held
            .wind
            .or(drawn.map(|(.., wind)| wind))
            .unwrap_or_default(),
    }
}

impl Shown {
    /// The sky of somebody who has just come under it: what should be on is on.
    const fn settled(under: Under, wanted: Wanted) -> Self {
        Self {
            space: under.space,
            cell: under.cell,
            is_outside: under.is_outside,
            source: wanted.source,
            climate: wanted.climate,
            on: wanted.weather,
            from: None,
            passed: 0,
            lasts: 0,
            wind: wanted.wind,
            at_once: false,
        }
    }

    /// The same sky a tick later. `lasts` says how many ticks a change to a weather takes. A change that has begun is
    /// completed before the next one begins: claim C21 there.
    fn later(self, under: Under, wanted: Wanted, lasts: impl Fn(Option<FormId>) -> u32) -> Self {
        let mut next = Self {
            on: self.on,
            from: self.from,
            passed: self.passed,
            lasts: self.lasts,
            ..Self::settled(under, wanted)
        };
        if self.lasts > 0 {
            next.passed += 1;
            if next.passed >= next.lasts {
                (next.from, next.passed, next.lasts) = (None, 0, 0);
            }
        } else if wanted.weather != self.on {
            next.on = wanted.weather;
            next.from = self.on;
            next.lasts = lasts(wanted.weather).max(1);
        }
        next
    }
}

impl<E: From<WeatherEvent>, A: Around<E>> SimSystem<E> for Weathers<A> {
    fn id(&self) -> SystemId {
        Self::ID
    }

    fn access(&self) -> Access {
        let access = Access::new().reads(CENTRES).reads(CLOCK).reads(RATE);
        let access = access.reads(GLOBALS).reads(HELD).reads(GIVEN);
        self.around.access(access.reads(CHANGE_TIME).writes(SHOWN))
    }

    fn run(&self, change: &mut Change<'_, E>) {
        let (seed, per_second) = (self.around.seed(change), rate(change).per_second().get());
        let (forms, before) = (change.forms(), change.read(SHOWN));
        let by_script = change.read(CHANGE_TIME).get(HOME);
        let by_script = by_script.map(|seconds| seconds.saturating_mul(per_second));
        let lasts = |weather: Option<FormId>| {
            let weather = weather.and_then(|id| forms.get::<Weather>(id));
            // Nothing says how long a weather goes when none comes, so it takes the longest time.
            let own = || {
                let longest = Weather::LONGEST.saturating_mul(per_second);
                weather.map_or(longest, |weather| weather.ticks_to_come(per_second))
            };
            by_script.unwrap_or_else(own)
        };

        let (mut now, mut come) = (BTreeMap::new(), Vec::new());
        for (player, at) in change.read(CENTRES).iter() {
            let was = before.get(player);
            let under = self.under(change, *at, was);
            let wanted = wanted(change, seed, under);
            match was.filter(|was| was.space == under.space && !was.at_once) {
                Some(was) => {
                    now.insert(player, was.later(under, wanted, lasts));
                }
                None => come.push((player, Shown::settled(under, wanted))),
            }
        }
        // Whoever comes to somebody else under the same sky sees the change that goes on there.
        for (player, mut shown) in come {
            let is_same = |other: &&Shown| {
                let same = |shown: &Shown| (shown.space, shown.source, shown.on);
                same(other) == same(&shown)
            };
            if let Some(other) = now.values().find(is_same) {
                (shown.from, shown.passed, shown.lasts) = (other.from, other.passed, other.lasts);
            }
            now.insert(player, shown);
        }

        let mut written = Vec::new();
        for (player, shown) in &now {
            let was = before.get(*player).copied();
            if was != Some(*shown) {
                written.push((*player, was, *shown));
            }
        }
        let gone: Vec<_> = before
            .iter()
            .map(|(player, _)| player)
            .filter(|player| !now.contains_key(player))
            .collect();
        for player in gone {
            change.write(SHOWN).remove(player);
        }
        for (player, was, shown) in written {
            change.write(SHOWN).insert(player, shown);
            if let Some(was) = was.filter(|was| was.space == shown.space) {
                say(change, player, &was, &shown);
            }
        }
    }
}

/// Says that a change began or ended between two ticks. One that a script wanted at once does both.
fn say<E: From<WeatherEvent>>(
    change: &mut Change<'_, E>,
    player: FormId,
    was: &Shown,
    shown: &Shown,
) {
    let weather = shown.on;
    if was.on != weather {
        let from = was.on;
        let event = began::Event {
            player,
            weather,
            from,
        };
        change.emit(WeatherEvent::from(event).into());
    }
    let was_changing = was.lasts > 0 || was.on != weather;
    if was_changing && shown.lasts == 0 {
        let from = if was.on == weather { was.from } else { was.on };
        let event = ended::Event {
            player,
            weather,
            from,
        };
        change.emit(WeatherEvent::from(event).into());
    }
}

#[cfg(test)]
mod tests;
