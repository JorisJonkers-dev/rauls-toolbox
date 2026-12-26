// SPDX-License-Identifier: GPL-3.0-only

//! What a save keeps of this domain.
//!
//! What scripts changed of a weather, a climate or a region is not here: whoever joins the domains saves every changed
//! form in one place.

use std::collections::BTreeMap;

use nvdata_resolve::FormId;
use nvsim_core::{DomainSection, Form, Start, Stores, Tick};
use nvsim_save::{
    SaveError, SaveSection, SectionId, SectionReader, SectionWriter, SessionKeys, StableKey,
};

use crate::Source;
use crate::forms::cell::CellWeather;
use crate::forms::climate::Climate;
use crate::forms::region::Region;
use crate::forms::weather::Weather;
use crate::stores::change_time::{CHANGE_TIME, HOME};
use crate::stores::given::{GIVEN, has_a_climate};
use crate::stores::held::{HELD, Held};
use crate::stores::shown::{SHOWN, Shown};

/// The section `weather`: what each player has over them, what scripts hold in a worldspace, which climates they gave to
/// worldspaces and cells, and how long they want a change to be.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherSection {
    /// Nobody has a weather in what sleeps.
    shown: BTreeMap<StableKey, Sky>,
    held: BTreeMap<StableKey, Holds>,
    given: BTreeMap<StableKey, StableKey>,
    change_time: Option<u32>,
}

/// A [`Shown`] by the names that outlast a load order.
#[derive(Debug, Clone, PartialEq)]
struct Sky {
    space: StableKey,
    cell: Option<StableKey>,
    is_outside: bool,
    source: Option<(u8, Option<StableKey>)>,
    climate: Option<StableKey>,
    on: Option<StableKey>,
    from: Option<StableKey>,
    passed: u32,
    lasts: u32,
    wind: f32,
    at_once: bool,
}

/// A [`Held`] by the same names.
#[derive(Debug, Clone, PartialEq)]
struct Holds {
    weather: Option<StableKey>,
    climate: Option<StableKey>,
    wind: Option<f32>,
}

impl Sky {
    fn of(shown: &Shown, keys: SessionKeys<'_>) -> Result<Self, SaveError> {
        let stable = |id: Option<FormId>| id.map(|id| keys.to_stable(id)).transpose();
        let source = shown.source.map(|source| {
            let (kind, form) = source.parts();
            stable(form).map(|form| (kind, form))
        });
        Ok(Self {
            space: keys.to_stable(shown.space)?,
            cell: stable(shown.cell)?,
            is_outside: shown.is_outside,
            source: source.transpose()?,
            climate: stable(shown.climate)?,
            on: stable(shown.on)?,
            from: stable(shown.from)?,
            passed: shown.passed,
            lasts: shown.lasts,
            wind: shown.wind,
            at_once: shown.at_once,
        })
    }

    /// The same in this load order. When something that it names is gone or is of another kind now, the next tick finds
    /// what is on, without a change. Without its worldspace there is no weather at all.
    fn restore(&self, stores: &Stores, keys: SessionKeys<'_>) -> Option<Shown> {
        let mut is_gone = false;
        let mut find = |key: Option<&StableKey>, by: Find| {
            let id = key.and_then(|key| by(stores, keys, key));
            is_gone |= key.is_some() && id.is_none();
            id
        };
        let source = self.source.as_ref().and_then(|(kind, named)| {
            let by: Find = if *kind == 1 {
                form::<Climate>
            } else {
                form::<Region>
            };
            Source::of(*kind, find(named.as_ref(), by))
        });
        let cell = find(self.cell.as_ref(), form::<CellWeather>);
        let climate = find(self.climate.as_ref(), form::<Climate>);
        let [on, from] = [&self.on, &self.from].map(|key| find(key.as_ref(), form::<Weather>));
        Some(Shown {
            space: there(stores, keys, &self.space)?,
            cell,
            is_outside: self.is_outside,
            source,
            climate,
            on,
            from,
            passed: self.passed,
            lasts: self.lasts,
            wind: self.wind,
            at_once: self.at_once || is_gone,
        })
    }

    fn write(&self, out: &mut SectionWriter) -> Result<(), SaveError> {
        out.form(&self.space)?;
        write_maybe(self.cell.as_ref(), out)?;
        out.bool(self.is_outside);
        let source = self.source.as_ref();
        out.u8(source.map_or(0, |(kind, _)| *kind));
        write_maybe(source.and_then(|(_, form)| form.as_ref()), out)?;
        for form in [&self.climate, &self.on, &self.from] {
            write_maybe(form.as_ref(), out)?;
        }
        out.u32(self.passed);
        out.u32(self.lasts);
        out.f32(self.wind);
        out.bool(self.at_once);
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let (space, cell, is_outside) = (input.form()?, read_maybe(input)?, input.bool()?);
        let (kind, form) = (input.u8()?, read_maybe(input)?);
        let source = match (kind, &form) {
            (0, None) => None,
            (1 | 2, Some(_)) | (3, None) => Some((kind, form)),
            _ => return Err(input.wrong(format!("nothing of the kind {kind} gives a weather"))),
        };
        let sky = Self {
            space,
            cell,
            is_outside,
            source,
            climate: read_maybe(input)?,
            on: read_maybe(input)?,
            from: read_maybe(input)?,
            passed: input.u32()?,
            lasts: input.u32()?,
            wind: read_wind(input)?,
            at_once: input.bool()?,
        };
        let (passed, lasts) = (sky.passed, sky.lasts);
        if passed > lasts || (passed == lasts && lasts > 0) {
            return Err(input.wrong(format!("a change of {lasts} ticks cannot be at {passed}")));
        }
        if lasts == 0 && sky.from.is_some() {
            return Err(input.wrong("a weather goes and no change goes on"));
        }
        Ok(sky)
    }
}

impl DomainSection for WeatherSection {
    fn of(stores: &Stores, keys: &SessionKeys<'_>, asleep: Self) -> Result<Self, SaveError> {
        let stable = |id: FormId| keys.to_stable(id);
        let mut section = asleep;
        for (player, shown) in stores.get(SHOWN).iter() {
            section
                .shown
                .insert(stable(player)?, Sky::of(shown, *keys)?);
        }
        for (space, held) in stores.get(HELD).iter() {
            let holds = Holds {
                weather: held.weather.map(stable).transpose()?,
                climate: held.climate.map(stable).transpose()?,
                wind: held.wind,
            };
            section.held.insert(stable(space)?, holds);
        }
        for (place, climate) in stores.get(GIVEN).iter() {
            section.given.insert(stable(place)?, stable(*climate)?);
        }
        section.change_time = stores.get(CHANGE_TIME).get(HOME).copied();
        Ok(section)
    }

    /// What a script holds in a worldspace sleeps as a whole when the worldspace, the weather or the climate is gone, and
    /// what it gave to a place when the place or the climate is. What a script holds or gives there anew takes its place.
    ///
    /// # Panics
    ///
    /// Panics when these stores were changed in a tick already.
    fn restore(mut self, stores: &mut Stores, keys: &SessionKeys<'_>) -> Self {
        for (player, sky) in std::mem::take(&mut self.shown) {
            let shown = sky.restore(stores, *keys);
            if let Some((player, shown)) = there(stores, *keys, &player).zip(shown) {
                let mut all = stores.get_mut(SHOWN).at(Tick(0), &Start::ORIGIN);
                all.insert(player, shown);
            }
        }
        self.held.retain(|space, holds| {
            let Some((space, held)) = there(stores, *keys, space).zip(holds.restore(stores, *keys))
            else {
                return true;
            };
            let mut all = stores.get_mut(HELD).at(Tick(0), &Start::ORIGIN);
            all.insert(space, held);
            false
        });
        self.given.retain(|place, climate| {
            let climate = form::<Climate>(stores, *keys, climate);
            let place = there(stores, *keys, place);
            let place = place.filter(|place| has_a_climate(stores.forms(), *place));
            let Some((place, climate)) = place.zip(climate) else {
                return true;
            };
            let mut all = stores.get_mut(GIVEN).at(Tick(0), &Start::ORIGIN);
            all.insert(place, climate);
            false
        });
        if let Some(seconds) = self.change_time.take() {
            let mut all = stores.get_mut(CHANGE_TIME).at(Tick(0), &Start::ORIGIN);
            all.insert(HOME, seconds);
        }
        self
    }
}

impl Holds {
    /// The same in this load order. Nothing when the weather or the climate is gone.
    fn restore(&self, stores: &Stores, keys: SessionKeys<'_>) -> Option<Held> {
        let weather = match &self.weather {
            Some(key) => Some(form::<Weather>(stores, keys, key)?),
            None => None,
        };
        let climate = match &self.climate {
            Some(key) => Some(form::<Climate>(stores, keys, key)?),
            None => None,
        };
        Some(Held {
            weather,
            climate,
            wind: self.wind,
        })
    }
}

/// How the id of a form is found.
type Find = fn(&Stores, SessionKeys<'_>, &StableKey) -> Option<FormId>;

/// The id of a form that is there, of whatever kind.
fn there(stores: &Stores, keys: SessionKeys<'_>, key: &StableKey) -> Option<FormId> {
    let id = keys.from_stable(key)?;
    stores.forms().record_kind(id).map(|_| id)
}

/// The id of a form that is of this kind.
fn form<F: Form>(stores: &Stores, keys: SessionKeys<'_>, key: &StableKey) -> Option<FormId> {
    let id = keys.from_stable(key)?;
    stores.forms().get::<F>(id).map(|_| id)
}

/// Version 1 has three lists and a number. Whether there is a form is written before each form that can be missing.
///
/// An item of the first is a player; the space, the cell, and whether it is outside; what gives the weather as `u8`, 0 for
/// nothing, 1 for a climate, 2 for a region and 3 for a script, and its form; the climate, the weather that is on and the
/// one that goes; how many ticks of the change have passed and how many there are, as `u32`; the direction of the wind as
/// `f32`; and whether a script wants to see at once what the climate gives. An item of the second is a space, the weather
/// and the climate that are held there, and whether a direction is and which. An item of the third is a worldspace or a
/// cell and its climate. The number is the time of a change in seconds as `u32`, and 0 when no script set one.
impl SaveSection for WeatherSection {
    type State = Self;
    const ID: SectionId = SectionId::new("weather");
    const VERSION: u32 = 1;
    // A game from before this domain goes on with the weather that a new game has at this hour.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Self,
        _keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(&state.shown, |out, (player, sky)| {
            out.form(player)?;
            sky.write(out)
        })?;
        out.list(&state.held, |out, (space, holds)| {
            out.form(space)?;
            write_maybe(holds.weather.as_ref(), out)?;
            write_maybe(holds.climate.as_ref(), out)?;
            out.bool(holds.wind.is_some());
            if let Some(wind) = holds.wind {
                out.f32(wind);
            }
            Ok(())
        })?;
        out.list(&state.given, |out, (place, climate)| {
            out.form(place)?;
            out.form(climate)
        })?;
        out.u32(state.change_time.unwrap_or(0));
        Ok(())
    }

    fn read(input: &mut SectionReader<'_>, _keys: &SessionKeys<'_>) -> Result<Self, SaveError> {
        let shown = read_all(input, Sky::read)?;
        let held = read_all(input, |input| {
            let (weather, climate) = (read_maybe(input)?, read_maybe(input)?);
            let has_wind = input.bool()?;
            Ok(Holds {
                weather,
                climate,
                wind: has_wind.then(|| read_wind(input)).transpose()?,
            })
        })?;
        Ok(Self {
            shown,
            held,
            given: read_all(input, read_form)?,
            change_time: Some(input.u32()?).filter(|seconds| *seconds > 0),
        })
    }
}

/// A list of forms, each once, with something for each of them.
fn read_all<T>(
    input: &mut SectionReader<'_>,
    one: impl Fn(&mut SectionReader<'_>) -> Result<T, SaveError>,
) -> Result<BTreeMap<StableKey, T>, SaveError> {
    let mut all = BTreeMap::new();
    input.list(|input| {
        let form = input.form()?;
        if all.contains_key(&form) {
            return Err(input.wrong(format!("{form} is there twice")));
        }
        all.insert(form, one(input)?);
        Ok(())
    })?;
    Ok(all)
}

fn write_maybe(form: Option<&StableKey>, out: &mut SectionWriter) -> Result<(), SaveError> {
    out.bool(form.is_some());
    form.map_or(Ok(()), |form| out.form(form))
}

fn read_form(input: &mut SectionReader<'_>) -> Result<StableKey, SaveError> {
    input.form()
}

fn read_maybe(input: &mut SectionReader<'_>) -> Result<Option<StableKey>, SaveError> {
    Ok(if input.bool()? {
        Some(input.form()?)
    } else {
        None
    })
}

fn read_wind(input: &mut SectionReader<'_>) -> Result<f32, SaveError> {
    let wind = input.f32()?;
    if !(-180.0..=180.0).contains(&wind) {
        return Err(input.wrong(format!("{wind} is no direction")));
    }
    Ok(wind)
}

#[cfg(test)]
mod tests {
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_save::Section;
    use nvsim_testkit::{Plugins, id, object};

    use super::*;
    use crate::commands::order::{Order, give_order};
    use crate::stores::change_time::set_change_time;
    use crate::stores::given::give_climate;
    use crate::testing::{
        ANN, BOB, COLD, Game, MILD, OTHER, RAIN, ROOM, SNOW, WORLD, YARD, of, places, weather,
    };

    /// The plugin of the places, and a second one with a weather.
    fn plugins() -> Plugins {
        with(Some(weather(0x0100_0010, 6, 8)))
    }

    /// The plugin of the places, and perhaps a second one with this record.
    fn with(more: Option<RecordSpec>) -> Plugins {
        let mut files = vec![("Base.esm", places())];
        files.extend(more.map(|record| {
            let more = PluginFile::new().master("Base.esm");
            let group = GroupSpec::top(&record.sig).record(record);
            ("More.esm", more.group(group))
        }));
        Plugins::from_files(&files)
    }

    /// The weather of the second plugin.
    fn more() -> FormId {
        id(1, 0x10)
    }

    /// A game in which there is something of everything that the section keeps, in the middle of a change to `held`.
    fn game(held: FormId) -> Game {
        let mut game = Game::of(plugins(), 5);
        game.after(|change| {
            give_climate(change, of(OTHER), of(MILD)).unwrap();
            give_climate(change, of(YARD), of(MILD)).unwrap();
            set_change_time(change, 5);
        });
        game.stand(ANN, OTHER, 0);
        game.stand(BOB, WORLD, 2);
        game.after(move |change| {
            give_order(change, of(WORLD), Order::Weather(held)).unwrap();
            give_order(change, of(WORLD), Order::Wind(33.5)).unwrap();
            give_order(change, of(ROOM), Order::Climate(Some(of(COLD)))).unwrap();
        });
        game.run(17);
        game
    }

    #[test]
    fn a_game_that_was_saved_in_the_middle_of_a_change_goes_on_bit_by_bit() {
        let mut game = game(of(SNOW));
        assert_eq!((game.shown(BOB).passed, game.shown(BOB).lasts), (17, 300));
        let mut again = game.again(plugins());
        assert_eq!(again.asleep, WeatherSection::default());
        assert_eq!(again.shown(BOB), game.shown(BOB));
        for tick in 0..400 {
            assert_eq!(again.hash(), game.hash(), "tick {tick}");
            // The change ends in both at the same tick, and hours later the same weathers come.
            if tick % 100 == 99 {
                assert_eq!(again.pass(9.0), game.pass(9.0));
            } else {
                assert_eq!(again.run(1), game.run(1), "tick {tick}");
            }
        }
        assert_eq!(game.shown(BOB).lasts, 0);
    }

    #[test]
    fn what_has_no_plugin_sleeps_and_what_is_on_is_found_again() {
        let full = game(more());
        assert_eq!(full.on(BOB), more());
        // The plugin is gone, or it has another kind of thing with that id now.
        for second in [None, Some(object(0x0100_0010))] {
            let mut bare = full.again(with(second));
            let asleep = &bare.asleep;
            assert_eq!((asleep.held.len(), asleep.shown.len()), (1, 0));
            // The next tick finds what the region gives, and nothing changes slowly from a weather that is gone.
            bare.run(1);
            let shown = bare.shown(BOB);
            assert_eq!((shown.on, shown.lasts), (Some(of(RAIN)), 0));
            // A save that was made without the plugin keeps it, and it is back with the plugin.
            let mut back = bare.again(plugins());
            assert_eq!(back.asleep, WeatherSection::default());
            back.run(301);
            assert_eq!((back.on(BOB), back.shown(BOB).wind), (more(), 33.5));
        }
    }

    #[test]
    fn a_damaged_section_is_an_error_and_never_a_panic() {
        let game = game(of(SNOW));
        let save = game.save();
        let bytes = save.section(&WeatherSection::ID).unwrap().body().to_vec();
        let read = |bytes: Vec<u8>| {
            let mut save = game.save();
            save.insert(Section::new(WeatherSection::ID, 1, bytes));
            save.get::<WeatherSection>(&game.keys()).map(Option::unwrap)
        };
        assert_eq!(read(bytes.clone()).unwrap().shown.len(), 2);
        for end in 0..bytes.len() {
            assert!(read(bytes[..end].to_vec()).is_err(), "{end}");
        }
        for at in 0..bytes.len() {
            let mut other = bytes.clone();
            other[at] ^= 0xFF;
            let _ = read(other);
        }
        let mut other = bytes;
        let wind = 33.5_f32.to_le_bytes();
        let at = other.windows(4).position(|four| four == wind).unwrap();
        other[at..at + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        let why = read(other).unwrap_err().to_string();
        assert!(why.contains("NaN is no direction"), "{why}");
    }
}
