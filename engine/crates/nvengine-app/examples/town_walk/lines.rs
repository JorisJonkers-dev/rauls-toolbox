// SPDX-License-Identifier: GPL-3.0-only

//! The lines beside a picture of a game: where it is, what stands there, what of it is drawn and what is not, and what the
//! picture consists of. They have counts, kinds and numbers of records, and no text of the game.

use std::collections::{BTreeMap, HashSet};
use std::f32::consts::PI;
use std::fmt::{Display, Write as _};
use std::path::Path;
use std::time::Duration;

use bevy::ecs::world::World;
use bevy::math::Vec3;
use nvengine_actors::FilesOfPeople;
use nvengine_assets::{AssetError, AssetReport};
use nvengine_loop::RunningGame;
use nvengine_places::far::FarLand;
use nvengine_render::place::{CoverState, LampState, PlaceFrame};
use nvengine_render::{Scene, Sky};
use nvengine_render_wgpu::Work;
use nvengine_sky::WeatherNow;
use nvengine_world::axes::to_plugin;
use nvengine_world::{Near, Spot};
use nvsim_core::Projection;
use nvsim_time::stores::clock::clock_in;
use nvsim_world::forms::reference::all;
use nvsim_world::rows::reference::{ReferenceRow, Unseen};

use crate::album::Pixels;
use crate::numbers::Numbers;
use crate::pictures::clock;
use crate::places::{Place, Why};

/// How far from the camera a lamp counts, in metres, and how many of them the text has.
const NEAR_LAMP: f32 = 15.0;
const LAMPS: usize = 4;

/// What the game has around the camera.
#[derive(Debug, Default)]
pub struct Around {
    /// Things that have a model.
    with_model: usize,
    /// People and creatures that are on, who are put together from many models, and how many of them have none.
    people: [usize; 2],
    /// Things that are on and whose object names none, by its kind.
    without: BTreeMap<String, usize>,
    /// Things that are on and of whose object nobody reads what it looks like, by its kind.
    unread: BTreeMap<String, usize>,
    /// Things that are on and whose model is missing or refused.
    not_shown: usize,
    /// Those that are switched off.
    off: usize,
}

impl Around {
    pub fn of(world: &World) -> Self {
        let mut around = Self::default();
        let stores = world.resource::<RunningGame>().world().stores();
        let forms = stores.forms();
        let near = world.resource::<Near>();
        let files = world.resource::<FilesOfPeople>();
        let report = world.resource::<AssetReport>();
        let wrong: HashSet<_> = report
            .problems()
            .map(|problem| plain(&problem.path))
            .collect();
        for (id, one) in all(forms) {
            let Some(space) = one.space else { continue };
            let spot = Spot::of(space, one.position.xyz());
            if spot.is_none() || !near.shows(spot) {
                continue;
            }
            // What switches another thing can itself be switched by a third one, and the simulation knows them all.
            let row = ReferenceRow::row_beside(id, &one.position, stores);
            if row.is_disabled {
                around.off += 1;
                continue;
            }
            if let Some(model) = &row.model {
                around.with_model += 1;
                around.not_shown += usize::from(wrong.contains(&plain(model)));
            }
            let (counts, kind) = match row.unseen(forms) {
                Some(Unseen::NoModel(kind)) => (&mut around.without, kind.to_string()),
                Some(Unseen::NotRead(kind)) => (&mut around.unread, kind.to_string()),
                Some(Unseen::NoObject) => (&mut around.unread, "????".to_owned()),
                Some(Unseen::Somebody) => {
                    around.people[0] += 1;
                    around.people[1] += usize::from(files.of(id).is_none());
                    continue;
                }
                // The scene has them as plants.
                Some(Unseen::Tree) | None => continue,
            };
            *counts.entry(kind).or_default() += 1;
        }
        around
    }
}

/// A path as the report has it.
fn plain(path: &str) -> String {
    path.to_lowercase().replace('\\', "/")
}

/// The kind of what is wrong with a file, without the path or the text of it.
fn kind(error: &AssetError) -> &'static str {
    match error {
        AssetError::Missing => "missing",
        AssetError::Path(_) => "not a path",
        AssetError::Read(_) => "not readable",
        AssetError::TooLarge => "too large",
        AssetError::Archive(_) => "archive",
        AssetError::NoConverter(_) => "no reader",
        AssetError::Format(_) => "format",
        AssetError::Crashed => "crashed",
    }
}

/// The files that could not be used so far, by their ending and what is wrong.
fn problems(world: &World) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    let report = world.resource::<AssetReport>().problems();
    let far = world.resource::<FarLand>().problems().iter();
    for problem in report.chain(far) {
        let ending = Path::new(&problem.path).extension();
        let ending = ending.map_or_else(String::new, |ending| {
            ending.to_string_lossy().to_lowercase()
        });
        let name = format!("{ending} {}", kind(&problem.reason));
        *counts.entry(name).or_default() += 1;
    }
    counts
}

fn listed(counts: &BTreeMap<String, usize>) -> String {
    if counts.is_empty() {
        return "none".to_owned();
    }
    let all: Vec<_> = counts
        .iter()
        .map(|(name, count)| format!("{count} {name}"))
        .collect();
    all.join(", ")
}

/// The memory that the program has now and had at most, in MiB. Only Linux says it.
fn memory() -> Option<[u64; 2]> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    let of = |name: &str| {
        let line = text.lines().find_map(|line| line.strip_prefix(name))?;
        let number = line.split_whitespace().next()?.parse::<u64>().ok()?;
        Some(number / 1024)
    };
    Some([of("VmRSS:")?, of("VmHWM:")?])
}

/// The lines beside a picture.
pub struct Lines<'a> {
    pub name: &'a str,
    pub place: &'a Place,
    pub pixels: Pixels,
    pub around: Around,
    pub costs: Numbers,
    pub work: Work,
    /// How many pages of textures the graphics card has, and how many textures lie on them.
    pub pages: [usize; 2],
    /// How long it took until all files were there.
    pub came_after: Duration,
}

impl Lines<'_> {
    pub fn write(&self, world: &World) -> String {
        let mut text = Text::default();
        self.says_where(&mut text, world);
        self.says_what(&mut text, world);
        self.says_how(&mut text);
        text.0
    }

    /// The place and the time.
    fn says_where(&self, text: &mut Text, world: &World) {
        let stop = &self.place.stop;
        let [x, y, z] = to_plugin(stop.eye);
        let ahead = stop.looks_at - stop.eye;
        let look = ahead.x.atan2(-ahead.z).to_degrees().rem_euclid(360.0);
        text.line("picture", self.name);
        let what = stop.space_name();
        text.line(
            "place",
            format!("{what}, {x:.0} {y:.0} {z:.0}, looks to {look:.0} degrees"),
        );
        let things = self.place.things;
        let why = match self.place.why {
            Why::Start => format!("where the player stands first, with {things} things around it"),
            Why::Mark(id) => format!("mark {id} of the map, with {things} things around it"),
            Why::Room => format!("a room with {things} things"),
            Why::Asked => "it was asked for".to_owned(),
        };
        text.line("found as", why);
        text.line("hour", clock(stop.hour));
        if let Some(sky) = &world.resource::<Sky>().0 {
            let date = clock_in(world.resource::<RunningGame>().world().stores()).date();
            let (day, month, year) = (date.day, date.month + 1, date.year);
            let up = sky.sun.direction.y.clamp(-1.0, 1.0).asin().to_degrees();
            text.line(
                "sun",
                format!("{up:.0} degrees over the horizon on day {day} of month {month} in {year}"),
            );
        }
        let now = world.resource::<WeatherNow>().0.iter();
        let now = now.map(|(id, time, share)| format!("{share:.2} of {id} by {time:?}"));
        text.line("weather", now.collect::<Vec<_>>().join(", "));
        if let Some(screen) = &world.resource::<Scene>().frame().place.screen {
            let CoverState { colour, share } = &screen.tint;
            text.line(
                "colours of the place",
                format!(
                    "saturation {:.2}, contrast {:.2} around {:.2}, brightness {:.2}, {share:.2} of the tint {colour:.2}",
                    screen.saturation, screen.contrast, screen.contrast_middle, screen.brightness
                ),
            );
        }
        says_light(text, &world.resource::<Scene>().frame().place, stop.eye);
    }

    /// What stands there, and what the scene has of it.
    fn says_what(&self, text: &mut Text, world: &World) {
        let around = &self.around;
        let [with_model, not_shown, off] = [around.with_model, around.not_shown, around.off];
        text.line("things with a model in the near cells", with_model);
        text.line("of them with a missing or refused model", not_shown);
        let [people, plain] = around.people;
        text.line(
            "people and creatures",
            format!("{people}, and {plain} of them have no files"),
        );
        let [without, unread] = [&around.without, &around.unread].map(listed);
        text.line("things whose record names no model, by kind", without);
        text.line("things of a kind that nobody reads", unread);
        text.line("things that are switched off", off);
        let frame = world.resource::<Scene>().frame();
        let there = [
            ("things", frame.meshes.keys().len()),
            ("people", frame.figures.keys().len()),
            ("cells of land", frame.ground.keys().len()),
            ("lamps", frame.place.lamps.keys().len()),
            ("waters", frame.place.waters.keys().len()),
            ("cells with grass", frame.place.grasses.keys().len()),
            ("cells with trees", frame.place.trees.keys().len()),
            ("emitters", frame.place.emitters.keys().len()),
            ("blocks of far land", frame.place.far_land.keys().len()),
            ("blocks of far things", frame.place.far_things.keys().len()),
            ("blocks of far trees", frame.place.far_trees.keys().len()),
        ];
        let there = there.map(|(name, count)| format!("{count} {name}"));
        text.line("in the scene", there.join(", "));
        text.line("files that cannot be used so far", listed(&problems(world)));
    }

    /// The picture and what it cost.
    fn says_how(&self, text: &mut Text) {
        let Pixels {
            magenta,
            black,
            white,
            mean,
            spread,
        } = self.pixels;
        text.line(
            "pixels",
            format!("{magenta:.3} % magenta, {black:.1} % black, {white:.1} % white"),
        );
        text.line(
            "brightness",
            format!("mean {mean:.1}, spread {spread:.1} of 255"),
        );
        let costs = &self.costs;
        text.line(
            "a frame",
            format!(
                "{:.2} ms, one of a hundred {:.2} ms",
                costs.frame, costs.slow
            ),
        );
        text.line(
            "each by itself",
            format!(
                "the game {:.2} ms, drawing {:.2} ms, the card {:.2} ms",
                costs.game, costs.drawing, costs.card
            ),
        );
        text.line(
            "drawn",
            format!(
                "{} objects, {} triangles, {:.0} MiB of textures",
                costs.drawn, costs.triangles, costs.textures
            ),
        );
        let Work {
            picture,
            before,
            shadows,
            mixed,
        } = self.work;
        text.line(
            "draw calls",
            format!("{picture} for the picture, {before} before it, {shadows} for shadows, {mixed} for what is mixed"),
        );
        let [pages, textures] = self.pages;
        text.line("textures", format!("{textures} on {pages} pages"));
        let seconds = self.came_after.as_secs_f64();
        text.line("until everything was there", format!("{seconds:.1} s"));
        if let Some([now, most]) = memory() {
            text.line("memory", format!("{now} MiB, at most {most} MiB so far"));
        }
        let marks = self.pixels.marks();
        if !marks.is_empty() {
            text.line("LOOK AT THIS", marks.join(", "));
        }
    }
}

/// Lines, each with a name and a value.
#[derive(Default)]
struct Text(String);

impl Text {
    fn line(&mut self, name: &str, value: impl Display) {
        let _ = writeln!(self.0, "{name}: {value}");
    }
}

/// The light that the files give a place, so that one can tell a dark place from a lamp that gives no light. Each is said as what
/// a white surface shows under it, where 1 is the white of the screen.
fn says_light(text: &mut Text, place: &PlaceFrame, eye: Vec3) {
    if let Some(light) = &place.light {
        let around = light.around / LampState::WHITE;
        let direct = light.direct / (PI * LampState::WHITE);
        text.line(
            "light of the place",
            format!("{around:.3} from all sides, {direct:.3} from one side"),
        );
    }
    if let Some(fog) = &place.fog {
        let (colour, near, far) = (fog.colour, fog.near, fog.far);
        text.line(
            "fog",
            format!("{colour:.2} from {near:.0} to {far:.0} metres"),
        );
    }
    let lamps = place.lamps.keys().filter_map(|id| place.lamps.current(id));
    let far = |lamp: &LampState| lamp.place.distance(eye);
    let mut lamps: Vec<_> = lamps.filter(|lamp| far(lamp) < NEAR_LAMP).collect();
    lamps.sort_by(|one, other| far(one).total_cmp(&far(other)));
    let one = |lamp: &&LampState| {
        let (colour, radius, exponent) = (lamp.colour, lamp.radius, lamp.exponent);
        format!(
            "{colour:.2} up to {radius:.1} m with the exponent {exponent:.2}, {:.1} m away",
            far(lamp)
        )
    };
    let named: Vec<_> = lamps.iter().take(LAMPS).map(one).collect();
    text.line(
        &format!("lamps within {NEAR_LAMP:.0} metres"),
        format!("{}: {}", lamps.len(), named.join("; ")),
    );
}
