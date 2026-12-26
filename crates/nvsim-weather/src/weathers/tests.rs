// SPDX-License-Identifier: GPL-3.0-only

use nvbase_digest::Sha256;
use nvsim_core::{ChangeableForm, Refusal};
use nvsim_script::stores::globals::set_global;

use super::*;
use crate::commands::order::{Command, Order};
use crate::forms::region::RegionWeathers;
use crate::stores::change_time::set_change_time;
use crate::stores::given::give_climate;
use crate::testing::{
    ANN, BOB, CHILD, COLD, DUST, EAST, Event, FINE, Game, MILD, NIGHT, NORTH, OTHER, RAIN, ROOM,
    SNOW, WORLD, YARD, of,
};

/// Changes a form as a script does.
fn edit<F: ChangeableForm + Clone>(
    game: &mut Game,
    form: u32,
    how: impl Fn(&mut F) + Send + Sync + 'static,
) -> Vec<WeatherEvent> {
    game.after(move |change| {
        let mut changed = change.forms().get::<F>(of(form)).unwrap().clone();
        how(&mut changed);
        change.change_form(of(form), changed).unwrap();
    })
}

fn weathers(region: &mut Region) -> &mut RegionWeathers {
    region.weathers.as_mut().unwrap()
}

/// Gives an order for the worldspace of Ann, and makes one tick.
fn order(game: &mut Game, order: Order) -> Vec<WeatherEvent> {
    let player = of(ANN);
    game.after(move |change| Command { player, order }.apply(change).unwrap())
}

/// Makes ticks until no change goes on.
fn settle(game: &mut Game) {
    game.run(3 * 1800);
}

#[test]
fn the_weather_of_a_place_comes_from_its_regions_and_then_from_its_climate() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 0);
    let shown = game.shown(ANN);
    let of_climate = |climate| Some(Source::Climate(of(climate)));
    // Rain does not count, because its global holds 0.
    assert_eq!((shown.source, shown.on), (of_climate(MILD), Some(of(FINE))));
    assert_eq!((shown.space, shown.cell), (of(WORLD), None));
    // This cell is in two regions, and the one with the higher priority counts.
    game.stand(BOB, WORLD, 1);
    let shown = game.shown(BOB);
    let of_region = |region| Some(Source::Region(of(region)));
    assert_eq!((shown.source, shown.on), (of_region(EAST), Some(of(DUST))));
    assert_eq!(shown.climate, Some(of(MILD)));
    // The third worldspace has a climate of its own and takes that of the first.
    game.stand(ANN, CHILD, 0);
    assert_eq!(game.shown(ANN).source, of_climate(MILD));
    // A room that behaves like the outside has the climate that it names.
    game.put(ANN, CellPlace::Room(of(YARD)));
    let shown = game.shown(ANN);
    assert_eq!((shown.source, shown.is_outside), (of_climate(COLD), true));
    // A cell that no plugin has is under the climate of its worldspace.
    game.stand(ANN, OTHER, 99);
    assert_eq!(game.shown(ANN).source, of_climate(COLD));
}

#[test]
fn of_two_regions_the_higher_priority_counts_then_the_mark_and_then_the_lower_id() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 1);
    let region = |game: &Game| match game.shown(ANN).source {
        Some(Source::Region(region)) => region,
        source => panic!("{source:?}"),
    };
    assert_eq!(region(&game), of(EAST));
    edit(&mut game, NORTH, |region| weathers(region).priority = 21);
    assert_eq!(region(&game), of(NORTH));
    edit(&mut game, EAST, |region| weathers(region).priority = 21);
    assert_eq!(region(&game), of(NORTH));
    edit(&mut game, EAST, |region| weathers(region).overrides = true);
    assert_eq!(region(&game), of(EAST));
    // One from which nothing can come is passed over.
    edit(&mut game, EAST, |region| weathers(region).all.clear());
    assert_eq!(region(&game), of(NORTH));
    edit(&mut game, NORTH, |region: &mut Region| {
        region.weathers = None;
    });
    assert_eq!(game.shown(ANN).source, Some(Source::Climate(of(MILD))));
}

#[test]
fn one_weather_goes_over_into_the_next_and_a_second_one_waits() {
    let mut game = Game::new(1);
    assert_eq!(game.stand(ANN, WORLD, 0), []);
    let (player, fine, rain) = (of(ANN), Some(of(FINE)), Some(of(RAIN)));
    // The player walks into the region with rain, which comes in one second.
    edit(&mut game, RAIN, |rain: &mut Weather| rain.change = 30);
    let began = began::Event {
        player,
        weather: rain,
        from: fine,
    };
    assert_eq!(game.stand(ANN, WORLD, 2), [began.into()]);
    let shown = game.shown(ANN);
    assert_eq!((shown.on, shown.from, shown.lasts), (rain, fine, 60));
    assert_eq!(shown.share(), 0.0);
    game.run(15);
    assert_eq!(game.shown(ANN).share(), 0.25);
    // Dust would come here. The change that has begun is completed first.
    game.stand(ANN, WORLD, 1);
    let shown = game.shown(ANN);
    assert_eq!(
        (shown.on, shown.source),
        (rain, Some(Source::Region(of(EAST))))
    );
    let ended = ended::Event {
        player,
        weather: rain,
        from: fine,
    };
    assert_eq!(game.run(44), [ended.into()]);
    assert_eq!((game.shown(ANN).from, game.shown(ANN).share()), (None, 1.0));
    let dust = began::Event {
        player,
        weather: Some(of(DUST)),
        from: rain,
    };
    assert_eq!(game.run(1), [dust.into()]);
}

#[test]
fn a_script_sets_how_long_every_change_takes_and_takes_it_back() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 0);
    game.after(|change| set_change_time(change, 2));
    game.stand(ANN, WORLD, 2);
    assert_eq!(game.shown(ANN).lasts, 120);
    settle(&mut game);
    game.after(|change| set_change_time(change, 0));
    game.stand(ANN, WORLD, 1);
    // 30 seconds divided by 30, which is what each weather here says.
    assert_eq!(game.shown(ANN).lasts, 60);
    assert!(game.sim.world().stores().get(CHANGE_TIME).is_empty());
    edit(&mut game, FINE, |fine: &mut Weather| fine.change = 0);
    settle(&mut game);
    game.stand(ANN, WORLD, 0);
    assert_eq!(game.shown(ANN).lasts, 1800);
}

#[test]
fn two_players_in_two_worlds_have_two_weathers_and_both_machines_have_one_hash() {
    let [mut host, mut guest] = [Game::new(5), Game::new(5)];
    let mut seen = Vec::new();
    for game in [&mut host, &mut guest] {
        game.stand(ANN, WORLD, 0);
        game.stand(BOB, OTHER, 0);
        for _ in 0..200 {
            game.pass(1.0);
            game.run(20);
        }
        let snows = [of(SNOW), of(DUST)];
        assert!(game.on(ANN) == of(FINE) && snows.contains(&game.on(BOB)));
        seen.push((game.shown(ANN), game.shown(BOB), game.hash()));
    }
    assert_eq!(seen[0], seen[1]);
}

/// The weather that a player has after each hour of a year, as a digest.
fn year(seed: u64) -> Sha256 {
    let mut game = Game::new(seed);
    game.stand(ANN, OTHER, 0);
    let mut all = Vec::new();
    for _ in 0..365 * 24 {
        game.pass(1.0);
        game.run(3);
        let shown = game.shown(ANN);
        all.extend(game.on(ANN).local().get().to_le_bytes());
        all.extend(shown.passed.to_le_bytes());
        all.extend(shown.wind.to_le_bytes());
    }
    Sha256::of(&all)
}

/// The digest is written down here, so that a system on which another weather comes is found.
#[test]
fn a_seed_gives_the_same_weathers_for_a_year_on_every_system() {
    let written = "1c34cb5d873bc95678948ecf9447c282ce6047103550f78c36a9eb66778e7ff7";
    assert_eq!(year(3).to_string(), written);
    assert_ne!(year(4), year(3));
}

#[test]
fn a_weather_comes_as_often_as_its_chance_is_a_part_of_all() {
    let mut game = Game::new(9);
    game.stand(ANN, WORLD, 0);
    // The climate gives a new weather once in a day. Rain has a quarter while its global is on.
    game.after(|change| set_global(change, of(NIGHT), 50.0).unwrap());
    let (mut rain, mut winds) = (0, BTreeMap::new());
    let stores = game.sim.world().stores();
    let forms = stores.forms();
    let list = &forms.get::<Climate>(of(MILD)).unwrap().weathers;
    for stretch in 0..4000 {
        let draw = Draw::of(9, Source::Climate(of(MILD)), stretch);
        let weather = draw.weather(list, forms, stores.get(GLOBALS));
        rain += u32::from(weather == Some(of(RAIN)));
        *winds.entry(draw.wind().to_bits()).or_insert(0) += 1;
    }
    assert!((900..1100).contains(&rain), "{rain}");
    // The wind blows to each whole degree about as often as to another.
    let is_degree = |wind: f32| (-179.0..=180.0).contains(&wind) && wind.fract() == 0.0;
    assert!(winds.keys().all(|wind| is_degree(f32::from_bits(*wind))));
    assert!(winds.len() > 350 && winds.values().all(|times| *times < 40));
}

#[test]
fn a_global_decides_at_once_whether_a_weather_can_be_on() {
    let mut game = Game::new(1);
    edit(&mut game, MILD, |climate: &mut Climate| {
        climate.weathers[0].chance = 0;
    });
    game.stand(ANN, WORLD, 0);
    assert_eq!(game.shown(ANN).on, None);
    game.after(|change| set_global(change, of(NIGHT), 1.0).unwrap());
    // Rain comes in the same tick, over a sky without a weather.
    assert_eq!((game.on(ANN), game.shown(ANN).from), (of(RAIN), None));
    settle(&mut game);
    game.after(|change| set_global(change, of(NIGHT), 0.0).unwrap());
    let shown = game.shown(ANN);
    assert_eq!(
        (shown.on, shown.from, shown.lasts),
        (None, Some(of(RAIN)), 1800)
    );
    assert_eq!((shown.source, shown.wind), (None, 0.0));
}

#[test]
fn what_a_script_holds_is_for_the_whole_worldspace_until_it_is_let_go() {
    let mut game = Game::new(1);
    // One worldspace, and each player in a region of it.
    game.stand(ANN, WORLD, 1);
    game.stand(BOB, WORLD, 2);
    let of_regions = (of(DUST), of(RAIN));
    assert_eq!((game.on(ANN), game.on(BOB)), of_regions);
    let wind = (game.shown(ANN).wind, game.shown(BOB).wind);
    order(&mut game, Order::Weather(of(SNOW)));
    let both = |game: &Game| [game.shown(ANN), game.shown(BOB)];
    for (shown, from) in both(&game).iter().zip([DUST, RAIN]) {
        assert_eq!((shown.on, shown.from), (Some(of(SNOW)), Some(of(from))));
        assert_eq!(shown.source, Some(Source::Script));
    }
    // The wind and the climate are as before.
    assert_eq!((game.shown(ANN).wind, game.shown(BOB).wind), wind);
    // Neither days nor another region take it away, and another worldspace knows nothing of it.
    settle(&mut game);
    for _ in 0..5 {
        game.pass(24.0);
        game.run(200);
    }
    game.stand(BOB, WORLD, 1);
    assert_eq!((game.on(ANN), game.on(BOB)), (of(SNOW), of(SNOW)));
    order(&mut game, Order::Wind(450.0));
    game.stand(BOB, OTHER, 0);
    assert_ne!(game.shown(BOB).source, Some(Source::Script));
    assert_eq!(game.shown(ANN).wind, 90.0);
    game.stand(BOB, WORLD, 2);
    assert_eq!((game.on(BOB), game.shown(BOB).wind), (of(SNOW), 90.0));
    // Let go, each has the weather of their region again, and at once.
    let said = order(&mut game, Order::LetGo);
    assert_eq!(said.len(), 4);
    assert_eq!((game.on(ANN), game.on(BOB)), of_regions);
    assert!(both(&game).iter().all(|shown| shown.lasts == 0));
    assert!(game.sim.world().stores().get(HELD).is_empty());
    assert_eq!(game.run(300), []);
}

#[test]
fn a_climate_that_is_held_wins_over_the_regions() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 2);
    order(&mut game, Order::Climate(Some(of(COLD))));
    let shown = game.shown(ANN);
    let cold = Source::Climate(of(COLD));
    assert_eq!((shown.climate, shown.source), (Some(of(COLD)), Some(cold)));
    settle(&mut game);
    // To let go of the weather leaves the climate.
    order(&mut game, Order::LetGo);
    assert_eq!(game.shown(ANN).source, Some(cold));
    order(&mut game, Order::Climate(None));
    assert_eq!(game.shown(ANN).source, Some(Source::Region(of(NORTH))));
}

#[test]
fn a_script_gives_a_climate_to_a_worldspace_or_a_cell() {
    let mut game = Game::new(1);
    game.stand(ANN, CHILD, 0);
    // The third worldspace takes its climate from the first, so that is the one that counts.
    game.after(|change| give_climate(change, of(CHILD), of(COLD)).unwrap());
    assert_eq!(game.shown(ANN).climate, Some(of(MILD)));
    game.after(|change| give_climate(change, of(WORLD), of(COLD)).unwrap());
    assert_eq!(game.shown(ANN).climate, Some(of(COLD)));
    game.stand(ANN, WORLD, 2);
    game.after(|change| give_climate(change, of(0x62), of(MILD)).unwrap());
    assert_eq!(game.shown(ANN).climate, Some(of(MILD)));
    // The plugin says nothing about the weather of this cell.
    game.stand(ANN, WORLD, 0);
    assert_eq!(game.shown(ANN).cell, None);
    game.after(|change| give_climate(change, of(0x60), of(MILD)).unwrap());
    let shown = game.shown(ANN);
    assert_eq!(
        (shown.cell, shown.climate),
        (Some(of(0x60)), Some(of(MILD)))
    );
    let reasons: Vec<String> = [(of(WORLD), of(RAIN)), (of(RAIN), of(MILD))]
        .into_iter()
        .map(|(place, climate)| {
            let (told, hears) = std::sync::mpsc::channel();
            game.after(move |change: &mut Change<'_, Event>| {
                let done = give_climate(change, place, climate);
                told.send(done.unwrap_err().to_string()).unwrap();
            });
            hears.recv().unwrap()
        })
        .collect();
    assert!(reasons[0].contains("there is no climate"), "{reasons:?}");
    assert!(
        reasons[1].contains("no worldspace and no cell"),
        "{reasons:?}"
    );
}

#[test]
fn whoever_comes_to_somebody_sees_the_change_that_goes_on_there() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 0);
    game.stand(ANN, WORLD, 2);
    game.run(20);
    // Bob comes from another worldspace, and Ann has seen the change for so many ticks.
    game.stand(BOB, WORLD, 2);
    assert_eq!(game.shown(BOB), game.shown(ANN));
    assert_eq!(game.shown(BOB).passed, 21);
    // Whoever comes to a place in which nobody is finds what everybody else would have had there.
    let mut alone = Game::new(1);
    alone.pass(1000.0);
    alone.stand(ANN, OTHER, 0);
    let mut lived = Game::new(1);
    lived.stand(ANN, OTHER, 0);
    for _ in 0..1000 {
        lived.pass(1.0);
    }
    settle(&mut lived);
    assert_eq!(lived.shown(ANN), alone.shown(ANN));
}

#[test]
fn in_a_room_the_weather_of_the_last_place_goes_on_and_nobody_is_under_it() {
    let mut game = Game::new(1);
    // Whoever begins in a room has no weather.
    game.put(BOB, CellPlace::Room(of(ROOM)));
    let shown = game.shown(BOB);
    assert_eq!(
        (shown.on, shown.climate, shown.is_outside),
        (None, None, false)
    );
    game.stand(ANN, WORLD, 2);
    game.put(ANN, CellPlace::Room(of(ROOM)));
    let shown = game.shown(ANN);
    assert_eq!((shown.on, shown.is_outside), (Some(of(RAIN)), false));
    assert_eq!((shown.space, shown.climate), (of(WORLD), Some(of(MILD))));
    // It changes while the player is inside.
    edit(&mut game, NORTH, |region| weathers(region).all.clear());
    settle(&mut game);
    assert_eq!(game.on(ANN), of(FINE));
    assert_eq!(game.stand(ANN, WORLD, 0), []);
    // Whoever is gone has no weather.
    game.after(|change| {
        change.write(CENTRES).remove(of(ANN));
    });
    assert!(game.sim.world().stores().get(SHOWN).get(of(ANN)).is_none());
}

#[test]
fn an_order_that_names_nothing_is_refused_with_the_reason() {
    let mut game = Game::new(1);
    game.stand(ANN, WORLD, 0);
    let orders = [
        (of(BOB), Order::LetGo, "there is no player"),
        (of(ANN), Order::Weather(of(MILD)), "there is no weather"),
        (
            of(ANN),
            Order::Climate(Some(of(RAIN))),
            "there is no climate",
        ),
        (of(ANN), Order::Wind(f32::NAN), "NaN is no direction"),
    ];
    let hash = |game: &Game| game.sim.world().stores().get(HELD).len();
    for (player, order, reason) in orders {
        game.after(move |change| {
            let Err(Refusal::Impossible { reason: told }) =
                (Command { player, order }).apply(change)
            else {
                panic!("{order:?} is not refused")
            };
            assert!(told.contains(reason), "{told}");
        });
        assert_eq!(hash(&game), 0);
    }
}

/// The ticket allows 10 microseconds for this system in a tick. Four players stand in regions here, and in every tenth
/// tick an hour of the game passes, so that changes go on. The number is that of the whole tick.
#[test]
#[ignore = "it measures: cargo nextest run -p nvsim-weather what_a_tick_costs --run-ignored all --no-capture"]
fn what_a_tick_costs() {
    let mut game = Game::new(3);
    for (player, x) in [(ANN, 1), (BOB, 2), (0x802, 1), (0x803, 0)] {
        game.stand(player, WORLD, x);
    }
    let start = std::time::Instant::now();
    let ticks = 100_000_u32;
    for _ in 0..ticks / 10 {
        game.pass(1.0);
        game.run(9);
    }
    let each = start.elapsed() / ticks;
    println!("{each:?} for a tick");
    // A slow machine does not fail it, and a tick that takes a hundred times as long does.
    assert!(each < std::time::Duration::from_millis(1), "{each:?}");
}
