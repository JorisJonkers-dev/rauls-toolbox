// SPDX-License-Identifier: GPL-3.0-only

//! Scripts read and set the weather, with the rows of the catalogue and the bodies and the bridge of this crate.

use std::cell::RefCell;
use std::sync::mpsc::channel;

use nvdata_script::{Capability, Catalogue};
use nvsim_core::Origin;
use nvsim_script::capabilities::{NullLog, WITH_A_TRAIT};
use nvsim_script::{BindProblem, BodyCtx, FunctionTable, Players, Value};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{CellPlace, Position};

use crate::forms::climate::Climate;
use crate::stores::held::HELD;
use crate::testing::{
    ANN, BOB, CANDLE, CHILD, COLD, DUST, EAST, FINE, Game, LAMP, MILD, NIGHT, NORTH, OTHER, RAIN,
    ROOM, SNOW, TORN, WORLD, YARD, of,
};
use crate::{ScriptWeather, WeatherEvent};

/// The rows of the game with the bodies of this crate.
fn functions() -> FunctionTable {
    let mut table = FunctionTable::new(Catalogue::builtin().unwrap(), &WITH_A_TRAIT);
    crate::functions::register(&mut table);
    table
}

/// A call as a script writes it: the name, and the arguments.
type Call = (&'static str, Vec<Value>);

fn form(local: u32) -> Value {
    Value::Form(Some(of(local)))
}

fn text(path: &str) -> Value {
    Value::Text(path.to_owned())
}

const fn int(number: i64) -> Value {
    Value::Int(number)
}

const NONE: Value = Value::Form(None);

/// Makes these calls in one tick, for a script on a reference and for a player. Gives what each got and what was said.
fn run(
    game: &mut Game,
    on: Option<u32>,
    acting: Option<u32>,
    calls: Vec<Call>,
) -> (Vec<Result<Value, String>>, Vec<WeatherEvent>) {
    let (tell, hear) = channel();
    let said = game.after(move |change| {
        let (table, script) = (functions(), of(0xF00));
        let origin = Origin::Script(script);
        let players = Players::new(acting.map(of), Vec::new());
        let change = RefCell::new(change.for_script(script));
        for (name, args) in &calls {
            let (mut weather, mut log) = (ScriptWeather::new(&change), NullLog);
            let mut ctx = BodyCtx::new(&mut log, &origin).with_players(&players);
            if let Some(on) = on {
                ctx = ctx.on(of(on));
            }
            let got = table.call(&mut ctx.with_weather(&mut weather), name, args);
            tell.send(got.map_err(|why| why.to_string())).unwrap();
        }
    });
    (hear.try_iter().collect(), said)
}

/// The same for a script that runs on nobody and for nobody, when none of the calls is refused.
fn all(game: &mut Game, calls: Vec<Call>) -> Vec<Value> {
    let got = run(game, None, None, calls).0;
    got.into_iter().map(Result::unwrap).collect()
}

/// What one function gives on this reference and for this player.
fn ask(game: &mut Game, on: Option<u32>, acting: Option<u32>, name: &'static str) -> Value {
    let mut got = run(game, on, acting, vec![(name, Vec::new())]).0;
    got.remove(0).unwrap()
}

#[test]
fn every_row_about_the_weather_has_its_body_here_and_every_body_its_row() {
    let table = functions();
    let mut count = 0;
    for row in table.catalogue().functions() {
        let is_here = row.needs.contains(&Capability::Weather);
        assert_eq!(table.is_built(&row.name), is_here, "{}", row.name);
        count += usize::from(is_here);
    }
    assert_eq!(count, 52);
    let problems = table.problems();
    let mut others = problems.iter();
    let is_expected = |problem: &BindProblem| matches!(problem, BindProblem::RowWithoutBody(_));
    assert!(others.all(is_expected), "{problems:?}");
}

/// The arguments of a function: a form and some numbers.
fn whom(of_: u32, numbers: &[i64]) -> Vec<Value> {
    let numbers = numbers.iter().map(|number| int(*number));
    std::iter::once(form(of_)).chain(numbers).collect()
}

/// Reads a value, sets it and reads it again. `names` are the two functions, `args` what both of them get before the value,
/// and `values` the one that is there and the one that comes.
fn sets(game: &mut Game, names: [&'static str; 2], args: &[Value], values: [Value; 2]) {
    let ([get, set], [before, to]) = (names, values);
    let mut with = args.to_vec();
    with.push(to.clone());
    let calls = vec![(get, args.to_vec()), (set, with), (get, args.to_vec())];
    let got = all(game, calls);
    assert_eq!((&got[0], &got[2]), (&before, &to), "{get}");
    // A page says of each whether it gives the value too.
    assert!(got[1] == to || got[1] == Value::Nothing, "{set}");
}

#[test]
fn what_a_script_sets_of_a_weather_it_reads_again() {
    let mut game = Game::new(1);
    let numbers = [
        // A speed of clouds in steps of 1/2550, a share in steps of 1/255, the class, a colour and a distance.
        (0, 0.0, 0.1, 0.1),
        (4, 10.0 / 255.0, 1.0, 1.0),
        (7, 50.0 / 255.0, 9.0, 1.0),
        (13, 1.0, 4.0, 4.0),
        (14, 1_002_003.0, 128_032_224.0, 128_032_224.0),
        (15, 1.0, -2.5, -2.5),
        (20, 6.0, 0.25, 0.25),
    ];
    for (number, before, to, after) in numbers {
        let args = whom(FINE, &[number]);
        let with = [&args[..], &[Value::Float(to)]].concat();
        let calls = vec![
            ("GetWeatherTraitNumeric", args.clone()),
            ("SetWeatherTraitNumeric", with),
            ("GetWeatherTraitNumeric", args),
        ];
        let expected = [before, after, after].map(Value::Float);
        assert_eq!(all(&mut game, calls), expected, "number {number}");
    }
    let (game, none) = (&mut game, || text(""));
    let names = ["GetWeatherRGBColor", "SetWeatherRGBColor"];
    let (day, to) = (whom(FINE, &[4, 1]), int(9_255_008));
    sets(game, names, &day, [int(4_001_007), to]);
    let names = ["GetWeatherImageSpaceMod", "SetWeatherImageSpaceMod"];
    sets(game, names, &whom(FINE, &[5]), [NONE, form(MILD)]);
    let names = ["GetWeatherTexture", "SetWeatherTexture"];
    sets(game, names, &whom(FINE, &[3]), [none(), text("sky/high")]);
    let names = [
        "GetWeatherPrecipitationModel",
        "SetWeatherPrecipitationModel",
    ];
    sets(game, names, &whom(RAIN, &[]), [none(), text("sky/drops")]);

    // The third number of a colour is a layer of clouds, and a modifier that is left out is none.
    let of_layer = |more: &[i64]| whom(FINE, &[&[2, 0], more].concat());
    let calls = vec![
        ("SetWeatherRGBColor", of_layer(&[5, 1])),
        ("GetWeatherRGBColor", of_layer(&[1])),
        ("GetWeatherRGBColor", of_layer(&[])),
        ("SetWeatherImageSpaceMod", whom(FINE, &[5])),
    ];
    assert_eq!(all(game, calls), [int(5), int(5), int(2_000_007), NONE]);
}

#[test]
fn what_a_script_sets_of_a_climate_a_region_or_a_place_it_reads_again() {
    let (game, none) = (&mut Game::new(1), || text(""));
    let names = ["GetClimateTraitNumeric", "SetClimateTraitNumeric"];
    sets(game, names, &whom(MILD, &[2]), [int(1080), int(1050)]);
    sets(game, names, &whom(COLD, &[4]), [int(255), int(7)]);
    sets(game, names, &whom(MILD, &[6]), [int(3), int(12)]);
    let names = ["GetClimateNightSkyModel", "SetClimateNightSkyModel"];
    sets(game, names, &whom(MILD, &[]), [none(), text("sky/night")]);
    let names = ["GetClimateSunTexture", "SetClimateSunTexture"];
    sets(game, names, &whom(MILD, &[]), [none(), text("sky/sun")]);
    let names = ["GetClimateSunGlareTexture", "SetClimateSunGlareTexture"];
    sets(game, names, &whom(MILD, &[]), [none(), text("sky/glare")]);
    let names = ["GetWorldspaceClimate", "SetWorldspaceClimate"];
    sets(game, names, &whom(WORLD, &[]), [form(MILD), form(COLD)]);
    let names = ["GetCellClimate", "SetCellClimate"];
    sets(game, names, &whom(ROOM, &[]), [NONE, form(COLD)]);
    let names = ["GetRegionWeatherPriority", "SetRegionWeatherPriority"];
    sets(game, names, &whom(NORTH, &[]), [int(10), int(100)]);
    let names = ["GetRegionWeatherOverride", "SetRegionWeatherOverride"];
    sets(game, names, &whom(NORTH, &[]), [int(0), int(1)]);
}

#[test]
fn a_script_changes_which_weathers_a_climate_and_a_region_list() {
    let mut game = Game::new(1);
    let of_mild = |place: i64| vec![form(MILD), int(place)];
    let got = all(
        &mut game,
        vec![
            ("GetClimateNumWeatherTypes", vec![form(MILD)]),
            ("GetClimateNthWeatherType", of_mild(1)),
            ("GetClimateNthWeatherChance", of_mild(1)),
            ("GetClimateNthWeatherGlobal", of_mild(1)),
            ("GetClimateNthWeatherGlobal", of_mild(0)),
            ("GetClimateNthWeatherType", of_mild(2)),
            ("GetClimateNthWeatherChance", of_mild(-1)),
            // A new one comes to the end, and one that is there gets the new chance and no global.
            (
                "ClimateAddWeatherType",
                vec![form(MILD), form(SNOW), int(40), form(NIGHT)],
            ),
            (
                "ClimateAddWeatherType",
                vec![form(MILD), form(RAIN), int(5)],
            ),
            ("GetClimateNthWeatherGlobal", of_mild(2)),
            ("GetClimateNthWeatherChance", of_mild(1)),
            ("GetClimateNthWeatherGlobal", of_mild(1)),
            ("ClimateRemoveWeatherType", vec![form(MILD), form(FINE)]),
            ("ClimateRemoveWeatherType", vec![form(MILD), form(FINE)]),
            ("GetClimateNumWeatherTypes", vec![form(MILD)]),
        ],
    );
    let expected = [
        int(2),
        form(RAIN),
        int(10),
        form(NIGHT),
        NONE,
        NONE,
        int(0),
        int(1),
        int(1),
        form(NIGHT),
        int(5),
        NONE,
        int(1),
        int(0),
        int(2),
    ];
    assert_eq!(got, expected);
    let of_east = || vec![form(EAST), int(0)];
    let got = all(
        &mut game,
        vec![
            ("IsWeatherInRegion", vec![form(EAST), form(DUST)]),
            ("RemoveRegionWeather", vec![form(EAST), form(DUST)]),
            ("IsWeatherInRegion", vec![form(EAST), form(DUST)]),
            ("AddRegionWeather", vec![form(EAST), form(SNOW), int(70)]),
            ("GetNthRegionWeatherType", of_east()),
            ("GetNthRegionWeatherChance", of_east()),
            ("GetNthRegionWeatherGlobal", of_east()),
            ("ClearRegionWeathers", vec![form(EAST)]),
            ("GetNthRegionWeatherType", of_east()),
        ],
    );
    let nothing = Value::Nothing;
    let expected = [
        int(1),
        nothing.clone(),
        int(0),
        nothing.clone(),
        form(SNOW),
        int(70),
        NONE,
        nothing,
        NONE,
    ];
    assert_eq!(got, expected);
    // What no plugin has leaves the list with the first change, and the rest of it stays.
    let of_torn = |place: i64| vec![form(TORN), int(place)];
    let got = all(
        &mut game,
        vec![
            ("GetClimateNumWeatherTypes", vec![form(TORN)]),
            (
                "ClimateAddWeatherType",
                vec![form(TORN), form(RAIN), int(5)],
            ),
            ("GetClimateNumWeatherTypes", vec![form(TORN)]),
            ("GetClimateNthWeatherType", of_torn(0)),
            ("GetClimateNthWeatherGlobal", of_torn(0)),
            ("GetClimateNthWeatherType", of_torn(1)),
        ],
    );
    let expected = [int(2), int(1), int(2), form(FINE), NONE, form(RAIN)];
    assert_eq!(got, expected);
    // The list that a script changed is the one that counts where a player is.
    game.stand(ANN, WORLD, 1);
    assert_eq!(game.on(ANN), of(RAIN), "the other region has the weather");
}

#[test]
fn one_worldspace_two_regions_and_a_script_that_forces_a_weather_and_lets_it_go() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 1);
    game.stand(BOB, WORLD, 2);
    let both = |game: &mut Game| {
        [ANN, BOB].map(|player| ask(game, Some(player), None, "GetCurrentWeather"))
    };
    assert_eq!(both(&mut game), [form(DUST), form(RAIN)]);
    let snow = vec![("SetWeather", vec![form(SNOW)])];
    assert_eq!(
        run(&mut game, Some(LAMP), Some(ANN), snow).0,
        [Ok(Value::Nothing)]
    );
    assert_eq!(both(&mut game), [form(SNOW), form(SNOW)]);
    let outgoing = [ANN, BOB].map(|one| ask(&mut game, Some(one), None, "GetOutgoingWeather"));
    assert_eq!(outgoing, [form(DUST), form(RAIN)]);
    game.pass(100.0);
    game.run(2000);
    assert_eq!(both(&mut game), [form(SNOW), form(SNOW)]);
    assert_eq!(ask(&mut game, Some(ANN), None, "GetOutgoingWeather"), NONE);
    all(&mut game, vec![("RefreshCurrentClimate", Vec::new())]);
    assert_eq!(both(&mut game), [form(DUST), form(RAIN)]);
    assert!(game.sim.world().stores().get(HELD).is_empty());
}

#[test]
fn a_script_means_the_weather_where_it_runs() {
    let mut game = Game::new(1);
    let asks = |game: &mut Game, on: Option<u32>, acting: Option<u32>| {
        ask(game, on, acting, "GetCurrentClimate")
    };
    assert_eq!(asks(&mut game, Some(LAMP), Some(ANN)), NONE, "nobody plays");
    game.stand(ANN, OTHER, 0);
    game.stand(BOB, WORLD, 2);
    let (ann, bob) = (form(COLD), form(MILD));
    for (on, acting, whose) in [
        (Some(ANN), Some(BOB), &ann),
        (Some(BOB), None, &bob),
        (Some(LAMP), None, &bob),
        // A reference counts more than the player who caused the script, when somebody is where it is.
        (Some(LAMP), Some(ANN), &bob),
        (Some(CANDLE), Some(BOB), &bob),
        (Some(CANDLE), None, &ann),
        (None, Some(BOB), &bob),
        (None, None, &ann),
    ] {
        assert_eq!(asks(&mut game, on, acting), *whose, "{on:x?} {acting:x?}");
    }
    // Two in one worldspace: the one who caused it, and else the nearest.
    let weather = |game: &mut Game, acting| ask(game, Some(LAMP), acting, "GetCurrentWeather");
    game.stand(ANN, WORLD, 1);
    game.after(|change| {
        for (player, x) in [(ANN, 5000.0), (BOB, 8500.0)] {
            let at = Position::new([x, 0.0, 0.0]).unwrap();
            change.write(POSITIONS).insert(of(player), at);
        }
    });
    game.run(2000);
    assert_eq!(weather(&mut game, None), form(RAIN));
    assert_eq!(weather(&mut game, Some(ANN)), form(DUST));
    // In a room a script hears the weather of the last place outside.
    game.put(BOB, CellPlace::Room(of(ROOM)));
    assert_eq!(
        ask(&mut game, Some(CANDLE), None, "GetCurrentWeather"),
        form(RAIN)
    );
}

#[test]
fn a_script_holds_the_climate_the_wind_and_the_time_of_a_change() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 0);
    let wind = |game: &mut Game| ask(game, None, None, "GetWindDirection");
    let (climate, before) = (
        |game: &mut Game| ask(game, None, None, "GetCurrentClimate"),
        wind(&mut game),
    );
    let got = all(&mut game, vec![("SetCurrentClimate", vec![form(COLD)])]);
    assert_eq!((got, climate(&mut game)), (vec![form(COLD)], form(COLD)));
    all(&mut game, vec![("ForceClimate", Vec::new())]);
    assert_eq!(climate(&mut game), form(MILD));
    all(&mut game, vec![("ForceClimate", vec![form(COLD)])]);
    assert_eq!(climate(&mut game), form(COLD));
    all(
        &mut game,
        vec![("SetWindDirection", vec![Value::Float(-90.0)])],
    );
    assert!(before != Value::Float(-90.0) && wind(&mut game) == Value::Float(-90.0));
    all(&mut game, vec![("RefreshCurrentClimate", Vec::new())]);
    assert_ne!(wind(&mut game), Value::Float(-90.0));
    // Two real seconds for a change.
    all(
        &mut game,
        vec![("SetWeatherTransitionTimeOverride", vec![int(2)])],
    );
    all(&mut game, vec![("SetWeather", vec![form(RAIN)])]);
    let lasts = game.shown(ANN).lasts;
    assert_eq!(
        lasts,
        2 * nvsim_core::TickClock::default().per_second().get()
    );
}

#[test]
fn a_flash_is_seen_only_outside_and_while_it_rains() {
    let mut game = Game::new(1);
    let flash = |game: &mut Game| {
        let said = run(
            game,
            Some(ANN),
            None,
            vec![("TriggerLightningFX", Vec::new())],
        )
        .1;
        let flashes = said.into_iter().filter_map(|event| match event {
            WeatherEvent::Flash(flash) => Some(flash.space),
            _ => None,
        });
        flashes.collect::<Vec<_>>()
    };
    assert_eq!(flash(&mut game), [], "nobody plays");
    game.stand(ANN, WORLD, 2);
    assert_eq!(
        (game.on(ANN), flash(&mut game)),
        (of(RAIN), vec![of(WORLD)])
    );
    game.put(ANN, CellPlace::Room(of(ROOM)));
    assert_eq!(flash(&mut game), []);
    game.put(ANN, CellPlace::Room(of(YARD)));
    assert_eq!(flash(&mut game), [], "it snows or there is dust");
}

#[test]
fn a_script_asks_for_the_night_and_the_moon_by_a_climate() {
    let mut game = Game::new(1);
    let night = |game: &mut Game| {
        all(
            game,
            vec![
                ("IsNight", Vec::new()),
                ("BloodyTears", vec![form(COLD)]),
                ("GetMoonPhase", Vec::new()),
            ],
        )
    };
    // Nobody plays, so no climate counts. A climate that the script names is asked all the same.
    let hour = |game: &Game| nvsim_time::stores::clock::clock_in(game.sim.world().stores()).now();
    let at_start = night(&mut game);
    assert_eq!((&at_start[0], &at_start[2]), (&int(0), &int(0)));
    game.stand(ANN, WORLD, 0);
    let mut seen = Vec::new();
    for _ in 0..48 {
        game.pass(0.5);
        let (now, forms) = (hour(&game), game.sim.world().stores().forms());
        let by = |climate: u32| forms.get::<Climate>(of(climate)).unwrap();
        let expected = [
            int(by(MILD).is_night(now).into()),
            int(by(COLD).is_night(now).into()),
            int(by(MILD).moon_phase(now).into()),
        ];
        assert_eq!(night(&mut game), expected);
        seen.push((expected[0].clone(), expected[1].clone()));
    }
    let has = |one: i64, other: i64| seen.contains(&(int(one), int(other)));
    assert!(has(1, 1) && has(0, 0) && has(0, 1) && has(1, 0), "{seen:?}");
}

#[test]
fn what_is_not_there_is_refused_with_the_reason_and_nothing_is_changed() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 0);
    let calls = vec![
        ("GetWeatherTraitNumeric", vec![form(MILD), int(4)]),
        (
            "SetWeatherTraitNumeric",
            vec![form(FINE), int(21), Value::Float(1.0)],
        ),
        ("GetWeatherRGBColor", vec![form(FINE), int(10), int(0)]),
        (
            "GetWeatherRGBColor",
            vec![form(FINE), int(2), int(0), int(4)],
        ),
        ("SetWeatherTexture", vec![form(FINE), int(-1), text("sky")]),
        (
            "SetWeatherImageSpaceMod",
            vec![form(FINE), int(0), form(0xABC)],
        ),
        ("GetClimateTraitNumeric", vec![form(MILD), int(7)]),
        (
            "ClimateAddWeatherType",
            vec![form(MILD), form(0xABC), int(1)],
        ),
        ("AddRegionWeather", vec![form(EAST), form(MILD), int(1)]),
        (
            "ClimateAddWeatherType",
            vec![form(MILD), form(FINE), int(1), form(0xABC)],
        ),
        (
            "AddRegionWeather",
            vec![form(EAST), form(FINE), int(1), form(RAIN)],
        ),
        ("SetRegionWeatherPriority", vec![form(MILD), int(1)]),
        ("SetWeather", vec![form(MILD)]),
        ("ForceClimate", vec![form(FINE)]),
        ("SetWorldspaceClimate", vec![form(CHILD), form(FINE)]),
        ("GetCellClimate", vec![form(MILD)]),
        ("SetWindDirection", vec![Value::Float(f64::NAN)]),
        ("SetWeather", vec![NONE]),
        ("IsNight", vec![form(FINE)]),
    ];
    let mut other = Game::new(1);
    other.stand(ANN, WORLD, 0);
    other.run(1);
    let (got, said) = run(&mut game, None, None, calls);
    let why: Vec<_> = got.into_iter().map(Result::unwrap_err).collect();
    let expected = [
        "there is no weather with the id 00000040",
        "a weather has no number 21",
        "there is no kind of colour 10",
        "there is no layer of clouds 4",
        "there is no layer of clouds -1",
        "there is no form with the id 00000ABC",
        "a climate has no number 7",
        "there is no weather with the id 00000ABC",
        "there is no weather with the id 00000040",
        "there is no global with the id 00000ABC",
        "there is no global with the id 00000011",
        "there is no region with the id 00000040",
        "there is no weather with the id 00000040",
        "there is no climate with the id 00000010",
        "there is no climate with the id 00000010",
        "there is no worldspace and no cell with the id 00000040",
        "NaN is no direction",
        "the script names no weather",
        "there is no climate with the id 00000010",
    ];
    for (why, expected) in why.iter().zip(expected) {
        assert!(why.contains(expected), "{why}: not {expected}");
    }
    assert_eq!((said, game.hash()), (Vec::new(), other.hash()));
}
