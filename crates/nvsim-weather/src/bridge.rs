// SPDX-License-Identifier: GPL-3.0-only

//! What a script function gets of this domain.

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvsim_core::{Change, ChangeableForm, Refusal};
use nvsim_script::capabilities::{
    Asker, ListedWeather, Sky, SkyOrder, Weather as Capability, WeatherField,
};
use nvsim_script::stores::globals::GLOBALS;
use nvsim_script::{CallError, Value};
use nvsim_time::stores::clock::clock;
use nvsim_world::stores::attended::CENTRES;
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::stores::spaces::{SPACES, space_of};
use nvsim_world::{CellPlace, Space};

use crate::commands::order::{Order, give_order};
use crate::events::flash;
use crate::fields::{Fields, form as form_of};
use crate::forms::cell::CellWeather;
use crate::forms::climate::Climate;
use crate::forms::region::Region;
use crate::forms::weather::{Class, Weather};
use crate::forms::worldspace::WorldWeather;
use crate::stores::change_time::set_change_time;
use crate::stores::given::{GIVEN, climate_of, give_climate};
use crate::stores::shown::{SHOWN, Shown};
use crate::walk::MOST;
use crate::{Chance, WeatherEvent};

/// The bridge of the capability `weather`: a script changes the weather with the same functions as a command, through the
/// change of the tick in which it runs.
#[derive(Clone, Copy)]
pub struct ScriptWeather<'s, 'a, E>(&'s RefCell<Change<'a, E>>);

impl<'s, 'a, E> ScriptWeather<'s, 'a, E> {
    /// The bridge of a script that writes through this change.
    #[must_use]
    pub const fn new(script: &'s RefCell<Change<'a, E>>) -> Self {
        Self(script)
    }

    fn climate<T>(
        &self,
        climate: FormId,
        ask: impl FnOnce(&Climate, nvsim_time::Moment) -> T,
    ) -> Result<T, CallError> {
        let change = self.0.borrow();
        let form = change.forms().get::<Climate>(climate);
        let form = form.ok_or_else(|| none("climate", climate))?;
        Ok(ask(form, clock(&change).now()))
    }

    /// Changes a form as a whole. One that stays as it was is not written.
    fn change<F: ChangeableForm + Clone + PartialEq>(
        &self,
        id: FormId,
        how: impl FnOnce(&mut F) -> Result<(), String>,
    ) -> Option<Result<(), CallError>> {
        let change = &mut self.0.borrow_mut();
        let before = change.forms().get::<F>(id)?;
        let mut after = before.clone();
        if let Err(why) = how(&mut after) {
            return Some(Err(CallError::Failed(why)));
        }
        if after == *before {
            return Some(Ok(()));
        }
        Some(change.change_form(id, after).map_err(told))
    }
}

/// The weather that a script means. It is that of a player: of the one on whom it runs, or of somebody in the same space
/// as its reference, first the player for whom it runs and then the nearest one. When nobody is there it is that of the
/// player for whom it runs, and else of the first of all. The original has one player, and this question does not come up.
///
/// A condition that asks for the weather means the same one. A system in which this is asked states that it reads the
/// stores of what is shown, of the players' cells, and of where the references are.
#[must_use]
pub fn shown_for<E>(change: &Change<'_, E>, asker: Asker) -> Option<Shown> {
    let shown = change.read(SHOWN);
    let of = |player: FormId| shown.get(player).copied();
    let near = asker.on.and_then(|on| nearest(change, on, asker.acting));
    let one = asker.on.and_then(of).or_else(|| of(near?));
    one.or_else(|| of(asker.acting?))
        .or_else(|| shown.iter().next().map(|(_, shown)| *shown))
}

/// The player for whom a script runs when they are in the same space as this reference, or else the nearest of those who
/// are.
fn nearest<E>(change: &Change<'_, E>, reference: FormId, acting: Option<FormId>) -> Option<FormId> {
    let space = space_of(change.forms(), change.read(SPACES), reference)?;
    let positions = change.read(POSITIONS);
    let here = positions.get(reference)?.xyz();
    let is_here = |place: &CellPlace| match (place, space) {
        (CellPlace::Grid(world, _), Space::World(space)) => *world == space,
        (CellPlace::Room(room), Space::Inside(space)) => *room == space,
        _ => false,
    };
    let far = |player: FormId| {
        let at = positions.get(player)?.xyz();
        let way = [0, 1, 2].map(|axis| f64::from(at[axis]) - f64::from(here[axis]));
        Some(way.iter().map(|part| part * part).sum::<f64>())
    };
    let there = change.read(CENTRES).iter();
    let there = there.filter(|(_, place)| is_here(place));
    let there = there.map(|(player, _)| {
        let far = far(player).unwrap_or(f64::INFINITY);
        (Some(player) != acting, far, player)
    });
    let nearest = there.min_by(|one, other| {
        let far = one.1.total_cmp(&other.1);
        one.0.cmp(&other.0).then(far).then(one.2.cmp(&other.2))
    });
    nearest.map(|(_, _, player)| player)
}

impl<E: From<WeatherEvent>> Capability for ScriptWeather<'_, '_, E> {
    fn field(&self, form: FormId, field: WeatherField) -> Result<Value, CallError> {
        let change = self.0.borrow();
        let forms = change.forms();
        let value = match field {
            WeatherField::Climate => {
                let of_world = forms.get::<WorldWeather>(form).map(|world| world.climate);
                let of_cell = || forms.get::<CellWeather>(form).map(|cell| cell.climate);
                let of_plugin = of_world.or_else(of_cell);
                let of_plugin = of_plugin.ok_or_else(|| none("worldspace and no cell", form))?;
                Ok(Value::Form(climate_of(change.read(GIVEN), of_plugin, form)))
            }
            WeatherField::Priority | WeatherField::Overrides => {
                let region = forms.get::<Region>(form);
                region.ok_or_else(|| none("region", form))?.get(field)
            }
            WeatherField::ClimateNumber(_)
            | WeatherField::NightSky
            | WeatherField::Sun
            | WeatherField::Glare => {
                let climate = forms.get::<Climate>(form);
                climate.ok_or_else(|| none("climate", form))?.get(field)
            }
            _ => {
                let weather = forms.get::<Weather>(form);
                weather.ok_or_else(|| none("weather", form))?.get(field)
            }
        };
        value.map_err(CallError::Failed)
    }

    fn set_field(
        &mut self,
        form: FormId,
        field: WeatherField,
        value: Value,
    ) -> Result<(), CallError> {
        // In a save only a form that is there has a name.
        if let Some(named) = form_of(&value)
            && self.0.borrow().forms().record_kind(named).is_none()
        {
            return Err(none("form", named));
        }
        let (what, done) = match field {
            WeatherField::Climate => {
                let climate = form_of(&value);
                let climate = climate
                    .ok_or_else(|| CallError::Failed("the script names no climate".to_owned()))?;
                return give_climate(&mut self.0.borrow_mut(), form, climate).map_err(told);
            }
            WeatherField::Priority | WeatherField::Overrides => (
                "region",
                self.change(form, |region: &mut Region| region.set(field, &value)),
            ),
            WeatherField::ClimateNumber(_)
            | WeatherField::NightSky
            | WeatherField::Sun
            | WeatherField::Glare => (
                "climate",
                self.change(form, |climate: &mut Climate| climate.set(field, &value)),
            ),
            _ => (
                "weather",
                self.change(form, |weather: &mut Weather| weather.set(field, &value)),
            ),
        };
        done.unwrap_or_else(|| Err(none(what, form)))
    }

    fn weathers(&self, form: FormId) -> Result<Vec<ListedWeather>, CallError> {
        let change = self.0.borrow();
        let forms = change.forms();
        let of_climate = forms.get::<Climate>(form).map(|climate| &climate.weathers);
        let of_region = || {
            let region = forms.get::<Region>(form)?;
            region.weathers.as_ref().map(|weathers| &weathers.all)
        };
        let all = of_climate.or_else(of_region);
        let all = all.ok_or_else(|| none("climate and no region with weathers", form))?;
        let listed = |entry: &Chance| ListedWeather {
            weather: entry.weather,
            chance: entry.chance.into(),
            global: entry.global,
        };
        Ok(all.iter().map(listed).collect())
    }

    /// An entry of a plugin can name what no plugin has, and a save has no name for that. So it leaves the list here. It
    /// was never on, and a global that is not there switches nothing off.
    fn set_weathers(&mut self, form: FormId, all: Vec<ListedWeather>) -> Result<(), CallError> {
        let before = self.weathers(form)?;
        if all.len() > MOST as usize {
            let why = format!("a list has at most {MOST} weathers");
            return Err(CallError::Failed(why));
        }
        let change = self.0.borrow();
        let forms = change.forms();
        let globals = change.read(GLOBALS);
        let is_there = |form: &FormId| forms.record_kind(*form).is_some();
        let mut entries = Vec::new();
        for one in all {
            if !before.contains(&one) {
                if forms.get::<Weather>(one.weather).is_none() {
                    return Err(none("weather", one.weather));
                }
                if let Some(global) = one.global.filter(|global| globals.get(*global).is_none()) {
                    return Err(none("global", global));
                }
            } else if !is_there(&one.weather) {
                continue;
            }
            entries.push(Chance {
                weather: one.weather,
                chance: u32::try_from(one.chance.max(0)).unwrap_or(u32::MAX),
                global: one.global.filter(is_there),
            });
        }
        drop(change);
        let all = entries;
        let of_climate = self.change(form, |climate: &mut Climate| {
            climate.weathers.clone_from(&all);
            Ok(())
        });
        let of_region = || {
            self.change(form, |region: &mut Region| {
                let weathers = region.weathers.as_mut();
                let weathers = weathers.ok_or("it says nothing about the weather")?;
                weathers.all.clone_from(&all);
                Ok(())
            })
        };
        let done = of_climate.or_else(of_region);
        done.unwrap_or_else(|| Err(none("climate and no region", form)))
    }

    fn sky(&self, asker: Asker) -> Option<Sky> {
        let shown = shown_for(&self.0.borrow(), asker)?;
        Some(Sky {
            weather: shown.on,
            outgoing: shown.from,
            climate: shown.climate,
            wind: shown.wind.into(),
        })
    }

    fn order(&mut self, asker: Asker, order: SkyOrder) -> Result<(), CallError> {
        let change = &mut self.0.borrow_mut();
        let Some(shown) = shown_for(change, asker) else {
            return Ok(());
        };
        let order = match order {
            SkyOrder::Weather(weather) => Order::Weather(weather),
            SkyOrder::Climate(climate) => Order::Climate(climate),
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a direction has few digits"
            )]
            SkyOrder::Wind(degrees) => Order::Wind(degrees as f32),
            SkyOrder::Refresh => Order::LetGo,
            SkyOrder::Lightning => {
                let weather = shown.on.and_then(|id| change.forms().get::<Weather>(id));
                let rains = weather.is_some_and(|weather| weather.is(Class::Rainy));
                if shown.is_outside && rains {
                    let space = shown.space;
                    change.emit(WeatherEvent::from(flash::Event { space }).into());
                }
                return Ok(());
            }
        };
        give_order(change, shown.space, order).map_err(told)
    }

    /// A number of seconds below 0 counts as 0.
    fn set_change_time(&mut self, seconds: i64) {
        let seconds = u32::try_from(seconds.max(0)).unwrap_or(u32::MAX);
        set_change_time(&mut self.0.borrow_mut(), seconds);
    }

    fn is_night(&self, climate: FormId) -> Result<bool, CallError> {
        self.climate(climate, Climate::is_night)
    }

    fn moon_phase(&self, climate: FormId) -> Result<i64, CallError> {
        self.climate(climate, |climate, now| climate.moon_phase(now).into())
    }
}

fn none(what: &str, id: FormId) -> CallError {
    CallError::Failed(format!("there is no {what} with the id {id}"))
}

/// A script is told what the sender of a command is told.
#[allow(clippy::needless_pass_by_value)]
fn told(refusal: Refusal) -> CallError {
    CallError::Failed(refusal.to_string())
}
