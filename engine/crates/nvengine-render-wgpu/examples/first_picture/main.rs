// SPDX-License-Identifier: GPL-3.0-only

//! Opens a window on a made-up world under the real sky. No game and no file of one is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine-render-wgpu --example first_picture`. With words
//! after `--` it writes a picture to a file; [`HELP`] has them.

mod clock;
mod file;
mod fly;
mod label;
mod lit;
mod moon;
mod people;
mod turned;
mod words;
mod world;

use std::path::Path;
use std::process::ExitCode;

use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, AppExit, Update};
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Local, ResMut};
use bevy::math::Vec3;
use bevy::window::Window;
use bevy::winit::WinitPlugin;
use clock::Clock;
use file::{Ahead, From, View};
use nvengine_loop::{RunningGame, Stage};
use nvengine_render_wgpu::{Target, adapter};
use nvengine_settings::Settings;
use nvengine_sky::{Civil, PLACES};
use nvengine_testkit::MadeUpWorld;
use nvengine_testkit::places::{Hills, Room, Size, Street, street};
use nvsim_core::CommandSource;
use people::People;

/// The world as this program shows it.
fn made() -> MadeUpWorld {
    let world = MadeUpWorld::of(&[&Hills, &Street, &Room]).size(Size {
        cells_around: 8,
        pixels: 512,
    });
    world
        .and("Turned.esp", turned::corner())
        .and("Lit.esp", lit::plugin())
        .with_files(people::files())
        .with_files(lit::files())
}

const HELP: &str = "\
Without words: a window.
picture <file.png> [<place> [<date> [<time> [<ahead>]]]] [<more>]  the world and the sky
map     <file.png> [<place> [<date> [<time>]]]            the whole sky
moons   <file.png> [<year>]                               the moon on each day of a year
A place is las-vegas or washington, a date is 2281-10-19, a time is 13:00 (the standard time of the
place), and ahead is sun, moon, or degrees from north over the east. More are any of these, with other
numbers: up=20 (degrees), wide=50 (degrees from the lower edge to the upper one), sun=5 and moon=5 (times
the real size), stars=200 and milky-way=100 (percent), lens=1 (the moon through a lens, in a corner),
real=0 (the plain sky), from=room, from=house and from=cellar (rooms with lamps), from=80,-60 (a place on
the hills, metres to the east and to the north of the street), and people=stand, walk, run, all, plain
(without a skin), forty or room (three in a room).";

fn main() -> ExitCode {
    let Some(adapter) = adapter() else {
        eprintln!(
            "There is nothing to draw with: no graphics driver for Vulkan, DirectX 12 or Metal was found."
        );
        return ExitCode::FAILURE;
    };
    println!("Drawing with {adapter}.");
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.is_empty() {
        return window();
    }
    match to_file(&words) {
        Some(Ok(())) => ExitCode::SUCCESS,
        Some(Err(error)) => {
            eprintln!("The file cannot be written: {error}");
            ExitCode::FAILURE
        }
        None => {
            eprintln!("{HELP}");
            ExitCode::FAILURE
        }
    }
}

/// Does what the words say, or nothing when they are not understood.
fn to_file(words: &[String]) -> Option<std::io::Result<()>> {
    let (more, words): (Vec<&String>, Vec<&String>) =
        words.iter().partition(|word| word.contains('='));
    let word = |number: usize, or: &'static str| words.get(number).map_or(or, |word| word.as_str());
    let file = Path::new(words.get(1)?);
    if word(0, "") == "moons" {
        let year = word(2, "2281").parse().ok()?;
        Civil::new(year, 1, 1, 0.0).ok()?;
        return Some(file::moons(file, year));
    }
    let clock = Clock {
        place: PLACES
            .iter()
            .position(|place| place.0 == word(2, PLACES[0].0))?,
        civil: civil(word(3, "2281-10-19"), word(4, "13:00"))?,
    };
    match word(0, "") {
        "picture" => {
            let ahead = match word(5, "180") {
                "sun" => Ahead::Sun,
                "moon" => Ahead::Moon,
                degrees => Ahead::Side(degrees.parse().ok()?),
            };
            let mut view = View::new(ahead);
            for word in &more {
                let (name, number) = word.split_once('=')?;
                if name == "from" {
                    view.from = match number {
                        "room" => From::Room,
                        "house" => From::House,
                        "cellar" => From::Cellar,
                        metres => From::Hills(two(metres)?.into()),
                    };
                    continue;
                }
                if name == "people" {
                    view.people = People::named(number)?;
                    continue;
                }
                view.set(name, number.parse().ok()?)?;
            }
            Some(file::picture(file, clock, &view))
        }
        "map" => Some(file::map(file, clock)),
        _ => None,
    }
}

/// Two numbers with a comma between them. The second one is 0 when it is not there.
fn two(word: &str) -> Option<[f32; 2]> {
    let (one, other) = word.split_once(',').unwrap_or((word, "0"));
    Some([one.parse().ok()?, other.parse().ok()?])
}

fn civil(date: &str, time: &str) -> Option<Civil> {
    let mut date = date.splitn(3, '-');
    let year = date.next()?.parse().ok()?;
    let mut number = || date.next()?.parse().ok();
    let (month, day) = (number()?, number()?);
    let (hours, minutes) = time.split_once(':')?;
    let number = |word: &str| word.parse::<u8>().ok().map(f64::from);
    let seconds = number(hours)? * 3600.0 + number(minutes)? * 60.0;
    Civil::new(year, month, day, seconds).ok()
}

fn window() -> ExitCode {
    println!(
        "W, A, S, D, Q and E fly, Shift flies faster, the right mouse button turns, Escape closes."
    );
    println!(
        "{}\nI goes into a room, then into two with lamps, and out again.",
        clock::KEYS
    );
    let window = Window {
        title: "A made-up world".to_owned(),
        ..Window::default()
    };
    let mut app = App::new();
    app.add_plugins((AccessibilityPlugin, WinitPlugin::default()));
    let _folder = world::show(&mut app, Target::Window(Box::new(window)), &made(), &Street);
    label::add(&mut app);
    clock::real(&mut app.world_mut().resource_mut::<Settings>(), true);
    let start = Clock {
        place: 0,
        civil: civil("2281-10-19", "13:00").expect("it is a date"),
    };
    // Somebody is in both rooms from the start. So their lamps are there in the frame in which the camera comes in.
    let mut game = app.world_mut().resource_mut::<RunningGame>();
    for room in [lit::house(), lit::cellar()] {
        lit::somebody_comes_in(&mut game, room);
    }
    app.insert_resource(start).add_systems(
        Update,
        (fly::fly, fly::go_in, clock::run, push, people::go)
            .chain()
            .in_set(Stage::Input),
    );
    match app.run() {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

/// Moves the red box a little in every tick, up and down. The picture shows it between its last two
/// places, so it goes smoothly however many pictures there are in a second.
fn push(mut game: ResMut<'_, RunningGame>, mut last: Local<'_, u64>) {
    let tick = game.next_tick().0;
    if std::mem::replace(&mut *last, tick) == tick {
        return;
    }
    // There and back in 120 ticks, which are two seconds.
    let part = u8::try_from(tick % 120).expect("it is below 120");
    let angle = f32::from(part) / 120.0 * std::f32::consts::TAU;
    let up = Vec3::Y * (1.0 - angle.cos()) / 2.0;
    let command = street::BOX.moved_to(street::BOX.middle + up);
    game.send(CommandSource::Lab, command)
        .expect("there is a number left");
}
