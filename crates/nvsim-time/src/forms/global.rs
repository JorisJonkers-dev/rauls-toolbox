// SPDX-License-Identifier: GPL-3.0-only

//! The globals of the plugins that show the time. What they hold in play belongs to another domain.

use nvdata_records::Value;
use nvdata_resolve::FormId;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormRecord, Forms};

use crate::{Clock, Moment, Scale, TimeGlobal};

const NAME: [u8; 4] = *b"EDID";
const NUMBER: [u8; 4] = *b"FLTV";

/// A global.
#[derive(Debug, Clone, PartialEq)]
struct Global {
    /// What it shows of the clock. Nearly all show nothing.
    shows: Option<TimeGlobal>,
    /// The number that it starts with.
    starts_at: f32,
}

impl Form for Global {
    const KIND: FormKind = FormKind::new(*b"GLOB");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let shows = match record.value(NAME)? {
            Some(Value::Text(name)) => TimeGlobal::called(&name),
            _ => None,
        };
        let starts_at = match record.value(NUMBER)? {
            Some(Value::Float32(number)) => number,
            _ => 0.0,
        };
        Ok(Self { shows, starts_at })
    }
}

/// Adds the kinds of this file. The build calls it.
pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Global>();
}

/// The globals that show a part of the clock, in the order of their ids. Two can show the same, when two plugins each
/// have one with that name.
pub fn shown(forms: Forms<'_>) -> impl Iterator<Item = (FormId, TimeGlobal)> {
    let all = forms.ids_of::<Global>();
    all.filter_map(move |id| Some((id, forms.get::<Global>(id)?.shows?)))
}

/// The clock with which a new game starts: at the hour and with the time scale of the globals, because a global starts
/// with the number of its plugin. `[documented]`, claim C1 of `specs/world/time-and-cell-reset.md` and claim C17 of
/// `specs/script/language-variables-and-values.md`.
///
/// Where there is no such global, or its number is no hour or no scale, the clock is that of [`Clock::default`]. The
/// date is always that of the first day, whatever the other globals say: a [`Moment`] cannot lie before it. That day comes
/// from whoever starts the game, with [`begin_on`](crate::stores::clock::begin_on).
pub(crate) fn first_clock(forms: Forms<'_>) -> Clock {
    let number = |shows| {
        let (id, _) = shown(forms).find(|(_, shown)| *shown == shows)?;
        forms.get::<Global>(id).map(|global| global.starts_at)
    };
    let now = number(TimeGlobal::Hour).and_then(|hour| Moment::default().after_hours(hour));
    let scale = number(TimeGlobal::Scale).and_then(|scale| Scale::new(scale).ok());
    Clock {
        now: now.unwrap_or_default(),
        scale: scale.unwrap_or_default(),
        ..Clock::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Game;
    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_testkit::id;
    use nvsim_testkit::script::a_global;

    fn named(local: u32, name: &str, number: f32) -> RecordSpec {
        a_global(local, b'f', number).sub(b"EDID", format!("{name}\0").as_bytes())
    }

    /// The hour and the scale with which a game with these globals starts.
    fn first(records: &[RecordSpec]) -> (f32, f32) {
        let clock = Game::of(&[("Base.esm", &[], records)]).clock();
        (clock.now().hour(), clock.scale().get())
    }

    #[test]
    fn a_game_starts_at_the_hour_and_with_the_scale_of_its_plugins() {
        let (hour, scale) = (TimeGlobal::Hour.name(), TimeGlobal::Scale.name());
        assert_eq!(first(&[]), (0.0, 30.0));
        let two = [named(0x30, hour, 8.5), named(0x31, scale, 12.0)];
        assert_eq!(first(&two), (8.5, 12.0));
        let none = [named(0x30, hour, -1.0), named(0x31, scale, f32::NAN)];
        assert_eq!(first(&none), (0.0, 30.0));
        // The one with the lowest id counts, however its name is written.
        let hours = [
            named(0x33, hour, 9.0),
            named(0x32, &hour.to_lowercase(), 7.0),
            named(0x31, "MadeUp", 5.0),
        ];
        assert_eq!(first(&hours), (7.0, 30.0));
    }

    #[test]
    fn the_globals_that_show_the_time_are_found_by_their_names() {
        let all = (0x30..).zip(TimeGlobal::ALL);
        let mut records: Vec<_> = all
            .clone()
            .map(|(local, shows)| named(local, shows.name(), 0.0))
            .collect();
        records.push(named(0x40, "MadeUp", 0.0));
        records.push(a_global(0x41, b'f', 0.0));
        let game = Game::of(&[("Base.esm", &[], &records)]);
        let found: Vec<_> = shown(game.sim.world().stores().forms()).collect();
        let expected: Vec<_> = all.map(|(local, shows)| (id(0, local), shows)).collect();
        assert_eq!(found, expected);
    }
}
