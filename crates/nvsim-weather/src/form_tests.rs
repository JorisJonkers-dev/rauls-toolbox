// SPDX-License-Identifier: GPL-3.0-only

//! What the forms of this crate read out of made-up records, and how a changed one is saved.

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_core::{ChangeableForm, Form, FormFault, Forms, Precision, StateHash};
use nvsim_save::{Packed, SectionId, SessionKeys};
use nvsim_testkit::Plugins;

use crate::Chance;
use crate::forms::cell::CellWeather;
use crate::forms::climate::Climate;
use crate::forms::region::{Region, RegionSound, RegionWeathers};
use crate::forms::weather::{Class, ColorKind, Fog, SoundKind, TimeOfDay, Weather};
use crate::forms::worldspace::{WorldWeather, has_the_climate};
use crate::testing::{climate, listed, of, region, table, weather};

const FINE: u32 = 0x10;
const RAIN: u32 = 0x11;

fn plugin(records: &[RecordSpec]) -> Plugins {
    Plugins::new(&[("Base.esm", &[], records)])
}

/// The form `local` of these records, of which none is damaged.
fn read<F: Form + Clone>(records: &[RecordSpec], local: u32) -> F {
    let (table, problems) = table(&plugin(records));
    assert_eq!(problems, []);
    Forms::new(&table).get::<F>(of(local)).unwrap().clone()
}

#[test]
fn a_weather_with_four_times_and_one_with_six_give_the_same_kind_of_form() {
    let screens = |mut record: RecordSpec, times: u8| {
        for time in 0..times {
            record = record.sub(
                &[time, b'I', b'A', b'D'],
                &(0x20 + u32::from(time)).to_le_bytes(),
            );
        }
        record
    };
    let records = [
        screens(weather(FINE, 4, 1), 4),
        screens(weather(RAIN, 6, 4), 6),
    ];
    let four: Weather = read(&records, FINE);
    let six: Weather = read(&records, RAIN);
    let greens = |weather: &Weather| weather.colors[ColorKind::Sunlight as usize].map(|at| at[1]);
    assert_eq!(greens(&six), [0, 1, 2, 3, 4, 5]);
    // The day stands for noon, and the night for midnight.
    assert_eq!(greens(&four), [0, 1, 2, 3, 1, 3]);
    assert_eq!(four.clouds[3].colors.map(|at| at[1]), [0, 1, 2, 3, 1, 3]);
    assert_eq!(six.clouds[3].colors[TimeOfDay::Noon as usize], [3, 4, 7]);
    let screens = |weather: &Weather| weather.screens.map(|screen| screen.unwrap());
    assert_eq!(screens(&six), [0x20, 0x21, 0x22, 0x23, 0x24, 0x25].map(of));
    assert_eq!(screens(&four), [0x20, 0x21, 0x22, 0x23, 0x21, 0x23].map(of));
}

#[test]
fn a_weather_has_its_wind_its_fog_its_class_and_what_falls() {
    let sound = |named: u32, kind: u32| [named.to_le_bytes(), kind.to_le_bytes()].concat();
    let record = weather(RAIN, 6, 4)
        .sub(b"DNAM", b"sky\\low.dds\0")
        .sub(b"BNAM", b"\0")
        .sub(b"ONAM", &[9, 8, 7, 6])
        .sub(b"MODL", b"sky\\rain.nif\0")
        .sub(b"SNAM", &sound(0x30, 1))
        .sub(b"SNAM", &sound(0, 1))
        .sub(b"SNAM", &sound(0x31, 3));
    let rain: Weather = read(&[record], RAIN);
    assert_eq!((rain.wind, rain.change, rain.class), (40, 30, 4));
    assert!(rain.is(Class::Rainy) && !rain.is(Class::Snow));
    assert_eq!(rain.ticks_to_come(60), 60);
    assert_eq!((rain.sun_glare, rain.sun_harm), (40, 50));
    assert_eq!((rain.falling.begins, rain.lightning.ends), (60, 90));
    assert_eq!(
        (rain.lightning_often, rain.lightning_color),
        (100, [1, 2, 3])
    );
    let night = Fog {
        near: 3.0,
        far: 4.0,
        power: 6.0,
    };
    assert_eq!(rain.fog_by_night, night);
    assert_eq!(
        rain.clouds.each_ref().map(|layer| layer.speed),
        [9, 8, 7, 6]
    );
    assert_eq!(rain.clouds[0].picture.as_deref(), Some("sky\\low.dds"));
    assert_eq!(rain.clouds[3].picture, None);
    assert_eq!(rain.falls.as_deref(), Some("sky\\rain.nif"));
    let sounds = [
        (of(0x30), SoundKind::Falling),
        (of(0x31), SoundKind::Thunder),
    ];
    assert_eq!(rain.sounds, sounds);
}

#[test]
fn a_damaged_weather_is_told_and_costs_that_weather_only() {
    let damaged = RecordSpec::new(b"WTHR", FINE).sub(b"NAM0", &[0; 4 * 50]);
    let records = [
        damaged,
        weather(RAIN, 6, 4),
        climate(0x40, &[(FINE, 5, 0), (RAIN, 5, 0)], [0; 6]),
    ];
    let (table, problems) = table(&plugin(&records));
    assert_eq!(problems.len(), 1);
    let FormFault::Record { record, error, .. } = &problems[0].fault else {
        panic!("{problems:?}")
    };
    assert_eq!(record.local, of(FINE).local());
    assert_eq!(
        error.to_string(),
        "NAM0 has 50 colours, which are neither 4 nor 6 in each of its 10 rows"
    );
    let forms = Forms::new(&table);
    assert!(forms.get::<Weather>(of(FINE)).is_none());
    assert!(forms.get::<Weather>(of(RAIN)).is_some());
    assert!(forms.get::<Climate>(of(0x40)).is_some());
}

#[test]
fn a_climate_has_weathers_the_times_of_the_sun_and_moons() {
    let list = [(FINE, 10, 0), (0, 50, 0), (RAIN, -3, 0x50)];
    let record = climate(0x40, &list, [36, 48, 105, 120, 255, 0xC3])
        .sub(b"FNAM", b"sky\\sun.dds\0")
        .sub(b"MODL", b"sky\\stars.nif\0");
    let climate: Climate = read(&[record], 0x40);
    let one = |weather, chance, global| Chance {
        weather: of(weather),
        chance,
        global,
    };
    // An entry without a weather is left out, and less than never is never.
    let weathers = [one(FINE, 10, None), one(RAIN, 0, Some(of(0x50)))];
    assert_eq!(climate.weathers, weathers);
    // The second time that sets is the example of the page: 1050 minutes is half past five in the afternoon.
    assert_eq!(climate.sun_times, [360, 480, 1050, 1200]);
    assert_eq!((climate.moons, climate.days_of_a_phase), (3, 3));
    assert_eq!(climate.sun.as_deref(), Some("sky\\sun.dds"));
    assert_eq!((climate.glare, climate.volatility), (None, 255));
    let hours = [0, 1, 128, 254, 255].map(|volatility| {
        let climate = Climate {
            volatility,
            ..Climate::default()
        };
        climate.hours_of_a_weather()
    });
    assert_eq!(hours, [24, 24, 12, 1, 1]);
}

#[test]
fn a_region_has_weathers_with_a_priority_and_sounds() {
    let sounds = [
        0x60_u32.to_le_bytes(),
        5_u32.to_le_bytes(),
        0.5_f32.to_le_bytes(),
    ]
    .concat();
    let about_sounds = [7, 0, 0, 0, 1, 90, 0, 0];
    let records = [
        RecordSpec::new(b"REGN", 0x41)
            .sub(b"RDAT", &about_sounds)
            .sub(b"RDSD", &sounds)
            .sub(b"RDAT", &[3, 0, 0, 0, 0, 20, 0, 0])
            .sub(b"RDWT", &listed(&[(FINE, 10, 0)])),
        RecordSpec::new(b"REGN", 0x42).sub(b"RDAT", &about_sounds),
        region(0x43, 7, true, &[]),
    ];
    let first: Region = read(&records, 0x41);
    let weathers = first.weathers.unwrap();
    assert_eq!((weathers.priority, weathers.overrides), (20, false));
    assert_eq!(weathers.all[0].weather, of(FINE));
    let heard = RegionSound {
        sound: of(0x60),
        classes: 5,
        chance: 0.5,
    };
    assert_eq!(first.sounds, [heard]);
    assert_eq!(read::<Region>(&records, 0x42), Region::default());
    let third: Region = read(&records, 0x43);
    let weathers = Some(RegionWeathers {
        priority: 7,
        overrides: true,
        all: Vec::new(),
    });
    assert_eq!(third.weathers, weathers);
}

#[test]
fn a_cell_names_its_regions_and_a_worldspace_its_climate_or_that_of_its_parent() {
    let world = |local: u32, climate: u32, parent: u32, flags: u16| {
        RecordSpec::new(b"WRLD", local)
            .sub(b"CNAM", &climate.to_le_bytes())
            .sub(b"WNAM", &parent.to_le_bytes())
            .sub(b"PNAM", &flags.to_le_bytes())
    };
    let records = [
        RecordSpec::new(b"CELL", 0x70)
            .sub(b"DATA", &[0x81])
            .sub(
                b"XCLR",
                &[0x41_u32.to_le_bytes(), 0x42_u32.to_le_bytes()].concat(),
            )
            .sub(b"XCCM", &0x40_u32.to_le_bytes()),
        RecordSpec::new(b"CELL", 0x71).sub(b"DATA", &[1]),
        world(1, 0x40, 0, 0),
        world(2, 0x44, 1, 0x10),
        world(3, 0x44, 1, 0x0F),
        // Two that are parents of each other.
        world(4, 0, 5, 0x10),
        world(5, 0, 4, 0x10),
    ];
    let cell: CellWeather = read(&records, 0x70);
    assert_eq!(cell.regions, [of(0x41), of(0x42)]);
    assert_eq!((cell.climate, cell.is_like_outside), (Some(of(0x40)), true));
    assert_eq!(read::<CellWeather>(&records, 0x71), CellWeather::default());
    let own: WorldWeather = read(&records, 3);
    assert_eq!((own.climate, own.climate_of), (Some(of(0x44)), None));
    let (table, _) = table(&plugin(&records));
    let counts = |world| has_the_climate(Forms::new(&table), of(world));
    assert_eq!([counts(1), counts(2), counts(3)], [of(1), of(1), of(3)]);
    assert_eq!([counts(4), counts(5)], [of(5), of(4)]);
}

/// Writes a form, reads it again, and gives whether both have one hash.
fn comes_back<F: ChangeableForm + PartialEq + std::fmt::Debug>(form: &F, plugins: &Plugins) {
    let keys = SessionKeys::new(plugins.order());
    let packed = Packed::new(1, |out| form.write(&keys, out)).unwrap();
    let opened = packed.open(SectionId::new("test"), &[], keys, |input| {
        F::read(input, &keys)
    });
    let again = opened.unwrap().value;
    assert_eq!(&again, form);
    let hash = |form: &F| {
        let mut hash = StateHash::new(Precision::Exact);
        form.hash_state(&mut hash);
        hash.finish()
    };
    assert_eq!(hash(&again), hash(form));
}

#[test]
fn a_changed_form_comes_back_from_a_save() {
    let records = [weather(RAIN, 6, 4)];
    let plugins = plugin(&records);
    let mut rain: Weather = read(&records, RAIN);
    rain.sounds = vec![(of(RAIN), SoundKind::Wind), (of(RAIN), SoundKind::Plain)];
    rain.clouds[1].picture = Some("a.dds".into());
    rain.screens[4] = Some(of(RAIN));
    comes_back(&rain, &plugins);
    let entry = Chance {
        weather: of(RAIN),
        chance: 30,
        global: Some(of(RAIN)),
    };
    let climate = Climate {
        weathers: vec![
            entry,
            Chance {
                global: None,
                ..entry
            },
        ],
        night_sky: Some("b.nif".into()),
        sun_times: [1, 2, 3, 1439],
        volatility: 9,
        moons: 2,
        days_of_a_phase: 5,
        ..Climate::default()
    };
    comes_back(&climate, &plugins);
    let weathers = RegionWeathers {
        priority: 3,
        overrides: true,
        all: vec![entry],
    };
    let region = Region {
        weathers: Some(weathers),
        sounds: vec![RegionSound {
            sound: of(RAIN),
            classes: 3,
            chance: 0.25,
        }],
    };
    comes_back(&region, &plugins);
    comes_back(&Region::default(), &plugins);
}

#[test]
fn a_damaged_save_of_a_form_is_an_error_and_asks_for_no_memory() {
    let records = [weather(RAIN, 6, 4)];
    let plugins = plugin(&records);
    let keys = SessionKeys::new(plugins.order());
    let packed = Packed::new(1, |out| {
        out.u32(u32::MAX);
        Ok(())
    });
    let opened = packed
        .unwrap()
        .open(SectionId::new("test"), &[], keys, |input| {
            Climate::read(input, &keys)
        });
    assert!(opened.is_err());
}
