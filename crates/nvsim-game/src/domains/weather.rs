// SPDX-License-Identifier: GPL-3.0-only

//! The weather.

pub use nvsim_weather::{WeatherCommand as Command, WeatherEvent as Event};

use nvsim_conditions::Question;
use nvsim_core::{Access, Change};
use nvsim_items::stores::luck::{HOME, LUCK};
use nvsim_script::capabilities::Asker;
use nvsim_weather::forms::weather::{Class, Weather};
use nvsim_weather::{Around, WeatherSection, Weathers, shown_for};

use super::quests::yes;
use crate::Parts;
use crate::parts::{Kept, Phase};

/// The seed of the game, which `nvsim-weather` does not know itself.
struct Luck;

impl Around<crate::Event> for Luck {
    fn access(&self, access: Access) -> Access {
        access.reads(LUCK)
    }

    fn seed(&self, change: &Change<'_, crate::Event>) -> u64 {
        change.read(LUCK).get(HOME).map_or(0, |luck| luck.seed)
    }
}

/// The weather for whoever the question is about, as a script on them would hear of it.
fn weather<'a>(
    change: &'a Change<'_, crate::Event>,
    question: &Question,
) -> Option<(nvdata_resolve::FormId, &'a Weather)> {
    let asker = Asker {
        on: question.on,
        acting: question.asked.target,
    };
    let weather = shown_for(change, asker)?.on?;
    Some((weather, change.forms().get::<Weather>(weather)?))
}

/// Whether the weather has this class: claim C35 of `specs/weather/weather-climate-and-day.md`.
fn is(change: &Change<'_, crate::Event>, question: &Question, class: Class) -> f32 {
    yes(weather(change, question).is_some_and(|(_, weather)| weather.is(class)))
}

/// Hands the parts of this domain over. The build calls it.
pub fn register(parts: &mut Parts) {
    nvsim_weather::functions::register(&mut parts.functions);
    nvsim_weather::forms::register(&mut parts.kinds);
    parts.stores.push(nvsim_weather::stores::register);
    parts.systems_from.push((Phase::Near, |given| {
        Some(Box::new(Weathers::new(Luck, given.forms)))
    }));
    // GetWindSpeed (147) and GetCurrentWeatherPercent (148) have no answer, because no page says in which unit they are.
    parts.answer([
        ("IsRaining", 62, |change, question| {
            Ok(is(change, question, Class::Rainy))
        }),
        ("IsSnowing", 75, |change, question| {
            Ok(is(change, question, Class::Snow))
        }),
        ("GetIsCurrentWeather", 149, |change, question| {
            let named = question.parameters[0].form;
            let on = weather(change, question).map(|(id, _)| id);
            Ok(yes(on.is_some() && on == named))
        }),
        ("IsPleasant", 266, |change, question| {
            Ok(is(change, question, Class::Pleasant))
        }),
        ("IsCloudy", 267, |change, question| {
            Ok(is(change, question, Class::Cloudy))
        }),
    ]);
    parts.sections.push(Kept {
        // It names the bodies of the players, and one of a character is a form that was made in play.
        comes_last: true,
        ..Kept::of::<WeatherSection>()
    });
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use nvdata_resolve::FormId;
    use nvdata_script::Catalogue;
    use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
    use nvsim_conditions::{Asked, Parameter};
    use nvsim_core::{Precision, SimSystem, SystemId};
    use nvsim_items::commands::seed;
    use nvsim_save::SaveFile;
    use nvsim_script::capabilities::WITH_A_TRAIT;
    use nvsim_script::commands::set_global;
    use nvsim_script::stores::globals::GLOBALS;
    use nvsim_script::vm::rules::GAME_MODE;
    use nvsim_script::{FunctionTable, ScriptCommand};
    use nvsim_testkit::records::{WORLD, healthy, joins};
    use nvsim_testkit::script::{
        Arg, Line, On, Part, Script, a_global, global, num, op, scripted, set_global as put,
    };
    use nvsim_testkit::{CellSpec, Plugins, cell, id, placed, worldspace};
    use nvsim_weather::stores::shown::{SHOWN, Shown};

    use super::*;
    use crate::parts::Answers;
    use crate::testing::{lab, setup};
    use crate::{Event as Any, Simulation};

    const FINE: u32 = 0x10;
    const RAIN: u32 = 0x11;
    const SNOW: u32 = 0x12;
    const DUST: u32 = 0x13;
    /// What the lamp shall do, and whether it says that it is night.
    const ORDER: u32 = 0x30;
    const NIGHT: u32 = 0x31;
    const CLIMATE: u32 = 0x40;
    const PERSON: u32 = 0x50;
    const LAMP: u32 = 0x60;

    /// The functions that the lamp calls. No page gives their numbers, so these are made up.
    const CALLED: [&str; 3] = ["SetWeather", "RefreshCurrentClimate", "IsNight"];
    const FIRST: u16 = 0xFF60;

    fn functions() -> FunctionTable {
        let catalogue = Catalogue::builtin().unwrap();
        let mut groups = catalogue.groups().to_vec();
        for row in groups.iter_mut().flat_map(|group| &mut group.functions) {
            let place = (u32::from(FIRST)..).zip(CALLED);
            let mut place = place.filter(|(_, name)| *name == row.name);
            row.opcode = place.next().map(|(number, _)| number);
        }
        let mut table = FunctionTable::new(Catalogue::from_groups(groups), &WITH_A_TRAIT);
        nvsim_weather::functions::register(&mut table);
        table
    }

    fn weather(local: u32, class: u8) -> RecordSpec {
        // The change takes 30 seconds divided by 30.
        let mut data = [0; 15];
        (data[3], data[11]) = (30, class);
        RecordSpec::new(b"WTHR", local)
            .sub(b"NAM0", &[0; 4 * 60])
            .sub(b"FNAM", &[0; 24])
            .sub(b"DATA", &data)
    }

    fn entry(weather: u32) -> Vec<u8> {
        [weather, 100, 0].map(u32::to_le_bytes).concat()
    }

    /// A worldspace of three cells, with another region in the first and in the last one. In the first is a lamp.
    fn plugins(more: impl IntoIterator<Item = RecordSpec>) -> Plugins {
        let region = |local, weather| {
            let head = [3, 0, 0, 0, 0, 50, 0, 0];
            let region = RecordSpec::new(b"REGN", local);
            region.sub(b"RDAT", &head).sub(b"RDWT", &entry(weather))
        };
        let is = |number| vec![global(ORDER), num(number), op("==")];
        let done = || put(ORDER, [num("0")]);
        let dust = vec![Arg::Ref(On::Form(DUST))];
        let night = Part::Call(On::Own, FIRST + 2, Vec::new());
        let block = [
            Line::If(is("1")),
            Line::Call(On::Own, FIRST, dust),
            done(),
            Line::ElseIf(is("2")),
            Line::Call(On::Own, FIRST + 1, Vec::new()),
            done(),
            Line::EndIf,
            put(NIGHT, [night]),
        ];
        let climate = RecordSpec::new(b"CLMT", CLIMATE);
        let climate = climate.sub(b"WLST", &entry(FINE));
        let records = [
            weather(FINE, 1),
            weather(RAIN, 4),
            weather(SNOW, 8),
            weather(DUST, 2),
            climate.sub(b"TNAM", &[36, 48, 108, 120, 0, 3]),
            region(0x41, RAIN),
            region(0x42, SNOW),
            a_global(ORDER, b'f', 0.0),
            a_global(NIGHT, b'f', 5.0),
            Script::new().block(GAME_MODE, block).record(0x20),
            scripted(7, 0x20),
            healthy(RecordSpec::new(b"NPC_", PERSON), 100),
        ];
        let mut file = PluginFile::new();
        for record in records.into_iter().chain(more) {
            file = file.group(GroupSpec::top(&record.sig).record(record));
        }
        let field = |x: u8, region: Option<u32>, things| {
            let cell = cell(0x1100 + u32::from(x), Some([x.into(), 0]));
            let regions = region.map(u32::to_le_bytes);
            CellSpec::new(
                regions.iter().fold(cell, |cell, it| cell.sub(b"XCLR", it)),
                things,
            )
        };
        let lamp = placed(LAMP, 7, [100.0, 0.0, 0.0]);
        let cells = vec![
            field(0, Some(0x41), vec![lamp]),
            field(1, None, Vec::new()),
            field(2, Some(0x42), Vec::new()),
        ];
        let world = RecordSpec::new(b"WRLD", WORLD).sub(b"CNAM", &CLIMATE.to_le_bytes());
        let stand_in = CellSpec::new(RecordSpec::new(b"CELL", WORLD + 1), Vec::new());
        Plugins::from_files(&[("Base.esm", file.group(worldspace(world, stand_in, cells)))])
    }

    /// A game of these plugins that is played with commands.
    struct Played {
        game: Simulation,
        seq: u64,
    }

    impl Played {
        fn start(plugins: &Plugins, systems: Vec<Box<dyn SimSystem<Any>>>) -> (Self, Vec<String>) {
            let mut setup = setup(plugins);
            setup.systems = systems;
            let started = Simulation::start_with(functions(), setup, |it| plugins.open(it));
            let (game, problems) = started.unwrap();
            let problems = problems.iter().map(ToString::to_string).collect();
            (Self { game, seq: 0 }, problems)
        }

        fn send(&mut self, command: impl Into<crate::Command>) {
            self.seq += 1;
            lab::send(&mut self.game, self.seq, command.into());
            self.game.sim_mut().run(1, |_| ());
        }

        fn set(&mut self, local: u32, number: f64) {
            let global = id(0, local);
            self.send(ScriptCommand::from(set_global::Command { global, number }));
        }

        fn ticks(&mut self, count: u32) {
            self.game.sim_mut().run(count, |_| ());
        }

        /// What each player has over them, in the order of their bodies.
        fn shown(&self) -> Vec<Shown> {
            let shown = self.game.sim().world().stores().get(SHOWN).iter();
            shown.map(|(_, shown)| *shown).collect()
        }

        fn on(&self) -> Vec<FormId> {
            self.shown().iter().map(|shown| shown.on.unwrap()).collect()
        }

        fn global(&self, local: u32) -> f32 {
            let globals = self.game.sim().world().stores().get(GLOBALS);
            *globals.get(id(0, local)).unwrap()
        }
    }

    fn two_players(plugins: &Plugins) -> Played {
        let (mut played, problems) = Played::start(plugins, Vec::new());
        assert_eq!(problems, Vec::<String>::new());
        played.send(nvsim_items::ItemCommand::from(seed::Command { seed: 77 }));
        played.send(joins(0, PERSON, [500.0, 500.0, 0.0]));
        played.send(joins(1, PERSON, [2.0 * 4096.0 + 500.0, 500.0, 0.0]));
        played.ticks(1);
        played
    }

    #[test]
    fn a_script_forces_a_weather_for_everybody_in_the_worldspace_and_a_save_keeps_the_change() {
        let plugins = plugins([]);
        let mut played = two_players(&plugins);
        let of_regions = [RAIN, SNOW].map(|local| id(0, local));
        assert_eq!(played.on(), of_regions);
        played.set(ORDER, 1.0);
        played.ticks(20);
        assert_eq!(played.on(), [id(0, DUST); 2]);
        assert!(played.shown().iter().all(|shown| shown.passed > 0));

        let bytes = played.game.save().unwrap().to_bytes().unwrap();
        let mut again = Played::start(&plugins, Vec::new()).0;
        again.game.load(SaveFile::read(&bytes).unwrap()).unwrap();
        again.seq = played.seq;
        let hash = |played: &Played| played.game.sim().world().hash(Precision::Exact);
        for tick in 0..150 {
            assert_eq!(hash(&again), hash(&played), "tick {tick}");
            // The change is over after a second, and then the script lets it go.
            for one in [&mut played, &mut again] {
                if tick == 100 {
                    one.set(ORDER, 2.0);
                } else {
                    one.ticks(1);
                }
            }
        }
        assert_eq!(again.on(), of_regions);
        assert_eq!(again.global(NIGHT), 1.0, "a game begins at midnight");
        let pass = nvsim_time::commands::pass::Command { hours: 12.0 };
        again.send(nvsim_time::TimeCommand::from(pass));
        again.ticks(2);
        assert_eq!(again.global(NIGHT), 0.0);
    }

    #[test]
    fn a_damaged_weather_is_named_when_the_game_starts_and_costs_that_weather_only() {
        let damaged = RecordSpec::new(b"WTHR", 0x14).sub(b"NAM0", &[0; 4 * 50]);
        let (mut played, problems) = Played::start(&plugins([damaged]), Vec::new());
        let [problem] = &problems[..] else {
            panic!("{problems:?}")
        };
        assert!(
            problem.contains("000014") && problem.contains("50 colours"),
            "{problem}"
        );
        played.send(joins(0, PERSON, [5000.0, 500.0, 0.0]));
        played.ticks(1);
        assert_eq!(played.on(), [id(0, FINE)]);
    }

    /// The number of the function, and the weather that it names.
    type Question_ = (u16, u32);

    /// Asks some questions in every tick, as a condition on a reference does.
    struct Asks {
        answers: Answers,
        questions: Vec<Question_>,
        on: Option<FormId>,
        got: Arc<Mutex<Vec<f32>>>,
    }

    impl SimSystem<Any> for Asks {
        fn id(&self) -> SystemId {
            SystemId("asks")
        }

        fn access(&self) -> Access {
            Access::new().runs_scripts()
        }

        fn run(&self, change: &mut Change<'_, Any>) {
            let answers = self.questions.iter().map(|(function, named)| {
                let named = Parameter {
                    raw: *named,
                    form: Some(id(0, *named)),
                };
                let question = Question {
                    function: *function,
                    parameters: [named, Parameter::default()],
                    on: self.on,
                    asked: Asked::default(),
                };
                self.answers[function](change, &question).unwrap()
            });
            *self.got.lock().unwrap() = answers.collect();
        }
    }

    #[test]
    fn a_condition_asks_for_the_weather_that_is_on() {
        let questions = vec![
            (62, 0),
            (75, 0),
            (266, 0),
            (267, 0),
            (149, RAIN),
            (149, SNOW),
        ];
        let got = Arc::default();
        let asks = Asks {
            answers: Parts::of_every_domain().answers,
            questions,
            on: Some(id(0, LAMP)),
            got: Arc::clone(&got),
        };
        let mut played = Played::start(&plugins([]), vec![Box::new(asks)]).0;
        let answers = || got.lock().unwrap().clone();
        played.ticks(2);
        assert_eq!(answers(), [0.0; 6], "nobody plays");
        played.send(joins(0, PERSON, [500.0, 500.0, 0.0]));
        played.ticks(1);
        assert_eq!(answers(), [1.0, 0.0, 0.0, 0.0, 1.0, 0.0], "it rains");
        played.set(ORDER, 1.0);
        played.ticks(2);
        assert_eq!(
            answers(),
            [0.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            "a cloudy one comes"
        );
        assert!(!Parts::of_every_domain().answers.contains_key(&147));
    }
}
