// SPDX-License-Identifier: GPL-3.0-only

//! Places in a game that are worth a look, found by counting and never by a name: where most things stand around a mark of
//! the map, the rooms with the most things, and where the player stands first.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::f32::consts::TAU;

use bevy::math::{Quat, Vec3};
use nvdata_resolve::FormId;
use nvengine_assets::AssetSource;
use nvengine_world::axes::{to_bevy, to_plugin};
use nvsim_core::{Forms, Projection};
use nvsim_world::Space;
use nvsim_world::forms::cell::CellForm;
use nvsim_world::forms::reference::{ReferenceForm, all, find};
use nvsim_world::rows::reference::ReferenceRow;

use crate::guide::Stop;
use crate::rays::{Hit, Lands, Scenery, Shapes};
use crate::views::form;

/// The base object of a mark on the map. `[hypothesis]`: a game without it has only rooms here.
const MARK: u32 = 0x10;
/// The reference that is the player before a game begins, `[hypothesis]`. Without it there is one place less.
const PLAYER: u32 = 0x14;
/// How high the eyes of somebody are above the ground, in metres.
const EYES: f32 = 1.7;
/// How far away something counts as around a place, in metres.
const AROUND: f32 = 80.0;
/// Two places are at least so far from each other.
const APART: f32 = 400.0;
/// Nothing in the middle of a view outside is nearer than this.
const FREE: f32 = 4.0;
/// The side of the squares in which things are kept, so that not all are looked at for each place.
const SQUARE: f32 = 40.0;
/// How many ways to look are tried, and how many of them a view has to each side of its middle.
const WAYS: u8 = 24;
const BESIDE: usize = 3;
/// How far up they are looked along, in radians, from the lowest.
const UPS: [f32; 5] = [-0.38, -0.17, 0.0, 0.17, 0.38];

/// Why somebody goes there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// The player stands there first.
    Start,
    /// There is a mark of the map.
    Mark(FormId),
    /// It is a room with many things.
    Room,
    /// Somebody said where.
    Asked,
}

/// A place that was found.
#[derive(Debug, Clone, Copy)]
pub struct Place {
    pub why: Why,
    pub stop: Stop,
    /// How many things with a model are around it, or in the room.
    pub things: usize,
}

impl Place {
    /// A place that somebody named.
    pub const fn asked(stop: Stop) -> Self {
        Self {
            why: Why::Asked,
            stop,
            things: 0,
        }
    }
}

/// A place as somebody writes it: a worldspace or a room, and a place in it in the unit of a plugin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct At {
    pub space: FormId,
    pub place: [f32; 3],
    /// Where to look, in degrees clockwise from the north. Without it: where most things are.
    pub look: Option<f32>,
    /// How far up, in degrees.
    pub up: f32,
    /// The weather there, instead of the one that the game chooses.
    pub weather: Option<FormId>,
}

/// The number of a record as tools write it: two digits for the plugin, then six.
pub fn number(id: &str) -> Option<FormId> {
    let id = u32::from_str_radix(id, 16).ok()?;
    FormId::from_parts(id >> 24, id & 0xff_ffff).ok()
}

impl At {
    /// The number of a worldspace or of a room, and the place of the eyes in there.
    pub fn of(id: &str, at: [&str; 3]) -> Option<Self> {
        let mut numbers = [0.0; 3];
        for (number, text) in numbers.iter_mut().zip(at) {
            *number = text
                .parse()
                .ok()
                .filter(|number: &f32| number.is_finite())?;
        }
        Some(Self {
            space: number(id)?,
            place: numbers,
            look: None,
            up: 0.0,
            weather: None,
        })
    }

    /// The place in this game.
    pub fn stop(self, finder: &mut Finder<'_>, hour: f32) -> Result<Stop, String> {
        let mut stop = self.there(finder.forms, hour)?;
        if self.look.is_none() {
            stop.looks_at = stop.eye + self.lifted(finder.way(stop.space, stop.eye)) * 10.0;
        }
        Ok(stop)
    }

    /// The place in this game. Who does not say where to look looks to the north.
    pub fn there(self, forms: Forms<'_>, hour: f32) -> Result<Stop, String> {
        let space = match cells_of(forms, self.space) {
            [true, _] => Space::Inside(self.space),
            [_, true] => Space::World(self.space),
            _ => {
                let id = self.space;
                return Err(format!("{id} is no worldspace with cells, and no room"));
            }
        };
        let eye = to_bevy(self.place);
        let look = self.look.unwrap_or_default();
        let way = self.lifted(Quat::from_rotation_y(-look.to_radians()) * Vec3::NEG_Z);
        Ok(Stop {
            eye,
            looks_at: eye + way * 10.0,
            lens: None,
            space,
            hour,
            weather: self.weather,
        })
    }

    /// This way, so many degrees over the horizon as somebody asked for.
    fn lifted(self, way: Vec3) -> Vec3 {
        if self.up == 0.0 {
            return way;
        }
        let level = Vec3::new(way.x, 0.0, way.z).normalize_or(Vec3::NEG_Z);
        Quat::from_axis_angle(level.cross(Vec3::Y), self.up.to_radians()) * level
    }
}

/// Whether this is a room, and whether it is a worldspace that has cells.
fn cells_of(forms: Forms<'_>, id: FormId) -> [bool; 2] {
    let spaces = || {
        forms
            .ids_of::<CellForm>()
            .filter_map(|cell| Some(forms.get::<CellForm>(cell)?.space))
    };
    [Space::Inside(id), Space::World(id)].map(|space| spaces().any(|one| one == space))
}

/// The things that have a model, by where they are.
struct Things {
    squares: HashMap<(Space, [i32; 2]), Vec<Vec3>>,
    rooms: BTreeMap<FormId, usize>,
}

fn square(place: Vec3) -> [i32; 2] {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a worldspace is some kilometres wide"
    )]
    [place.x, place.z].map(|way| (way / SQUARE).floor() as i32)
}

/// Whether a reference is there when the game begins, as far as its own record says.
pub fn is_on(forms: Forms<'_>, one: &ReferenceForm) -> bool {
    one.parent.map_or(!one.is_disabled, |parent| {
        let above = find(forms, parent.reference);
        above.is_none_or(|above| above.is_disabled == parent.is_opposite)
    })
}

impl Things {
    fn of(forms: Forms<'_>) -> Self {
        let mut things = Self {
            squares: HashMap::new(),
            rooms: BTreeMap::new(),
        };
        for (id, one) in all(forms).filter(|(_, one)| is_on(forms, one)) {
            let row = ReferenceRow::row(id, &one.position, forms);
            let (Some(space), Some(_)) = (one.space, row.model) else {
                continue;
            };
            let place = to_bevy(one.position.xyz());
            let squares = things.squares.entry((space, square(place)));
            squares.or_default().push(place);
            if let Space::Inside(room) = space {
                *things.rooms.entry(room).or_default() += 1;
            }
        }
        things
    }

    /// Those that are nearer to a place than this.
    fn near(&self, space: Space, place: Vec3, far: f32) -> impl Iterator<Item = Vec3> {
        let [from, to] = [-far, far].map(|way| square(place + Vec3::new(way, 0.0, way)));
        let squares = (from[0]..=to[0]).flat_map(move |x| (from[1]..=to[1]).map(move |z| [x, z]));
        let found = squares.filter_map(move |at| self.squares.get(&(space, at)));
        let found = found.flatten().copied();
        found.filter(move |thing| thing.distance_squared(place) < far * far)
    }
}

/// The place where somebody comes out of a door, with the space.
fn exits(forms: Forms<'_>) -> Vec<(Space, [f32; 3])> {
    let doors = all(forms).filter_map(|(_, one)| {
        let door = one.door.as_ref()?;
        Some((find(forms, door.to)?.space?, door.at.xyz()))
    });
    doors.collect()
}

/// What is known of a game while places are looked for.
pub struct Finder<'a> {
    forms: Forms<'a>,
    files: &'a AssetSource,
    things: Things,
    lands: Lands,
    exits: Vec<(Space, [f32; 3])>,
    shapes: Shapes,
}

/// What somebody sees from a place, best to worst.
#[derive(Debug, Clone, Copy)]
struct View {
    eye: Vec3,
    way: Vec3,
    worth: f32,
}

impl<'a> Finder<'a> {
    pub fn new(forms: Forms<'a>, files: &'a AssetSource) -> Self {
        Self {
            forms,
            files,
            things: Things::of(forms),
            lands: Lands::of(forms),
            exits: exits(forms),
            shapes: Shapes::default(),
        }
    }

    /// What is in this direction from there, the nearest first.
    pub fn everything(&mut self, space: Space, eye: Vec3, way: Vec3) -> Vec<Hit> {
        self.scenery(space, eye, 150.0).everything(eye, way)
    }

    fn scenery(&mut self, space: Space, middle: Vec3, reach: f32) -> Scenery<'_> {
        let shapes = &mut self.shapes;
        Scenery::around(
            self.forms,
            self.files,
            shapes,
            &self.lands,
            space,
            middle,
            reach,
        )
    }

    /// The best view that somebody has who stands at one of these places, given by the feet, in metres.
    fn best(&mut self, space: Space, middle: Vec3, feet: &[Vec3]) -> Option<View> {
        let is_inside = matches!(space, Space::Inside(_));
        let scenery = self.scenery(space, middle, AROUND);
        let views = feet
            .iter()
            .filter_map(|feet| view(&scenery, *feet, is_inside));
        let best = views.max_by(|one, other| one.worth.total_cmp(&other.worth));
        best.filter(|view| view.worth > 0.0)
    }

    /// The places around a mark at which somebody can stand: where the doors let one out, a few steps from there, and on the
    /// land around it.
    fn feet(&self, space: Space, middle: Vec3) -> Vec<Vec3> {
        let of_this = self.exits.iter().filter(|(of, _)| *of == space);
        let mut doors: Vec<_> = of_this
            .map(|(_, exit)| to_bevy(*exit))
            .filter(|exit| exit.distance(middle) < AROUND)
            .collect();
        doors.sort_by(|one, other| one.distance(middle).total_cmp(&other.distance(middle)));
        doors.truncate(4);
        let on_land = |place: Vec3| {
            let [x, y, _] = to_plugin(place);
            let height = self.lands.height(space, [x, y])?;
            Some(to_bevy([x, y, height]))
        };
        let around = |middle: Vec3, far: f32| {
            let ways = (0..8_u8).map(|way| f32::from(way) * std::f32::consts::FRAC_PI_4);
            ways.map(move |turn| middle + Quat::from_rotation_y(turn) * Vec3::NEG_Z * far)
        };
        let mut feet: Vec<_> = [12.0, 30.0, 55.0]
            .into_iter()
            .flat_map(|far| around(middle, far))
            .filter_map(on_land)
            .collect();
        for door in &doors {
            // Beside a door the land is only the ground when it is about as high.
            let near = around(*door, 6.0).filter_map(on_land);
            feet.extend(near.filter(|place| (place.y - door.y).abs() < 1.0));
        }
        feet.extend(doors);
        feet
    }

    /// Where to look from there without a way.
    pub fn way(&mut self, space: Space, eye: Vec3) -> Vec3 {
        let best = self.best(space, eye, &[eye - Vec3::Y * EYES]);
        best.map_or(Vec3::NEG_Z, |view| view.way)
    }

    /// Up to so many places: where the player stands first, then in turn the marks of the map and the rooms, those with the
    /// most things first. Of three places two are outside. Each has the next of these hours.
    pub fn places(&mut self, count: usize, hours: &[f32]) -> Vec<Place> {
        let forms = self.forms;
        let mut found = Vec::new();
        let add = |found: &mut Vec<Place>, why, space, view: View, things| {
            let hour = hours.get(found.len() % hours.len().max(1)).copied();
            let stop = Stop {
                eye: view.eye,
                looks_at: view.eye + view.way * 10.0,
                lens: None,
                space,
                hour: hour.unwrap_or(10.0),
                weather: None,
            };
            found.push(Place { why, stop, things });
        };

        let start = form(PLAYER).ok().and_then(|id| find(forms, id));
        if let Some((space, at)) = start.and_then(|player| Some((player.space?, player.position))) {
            let feet = to_bevy(at.xyz());
            let things = self.things.near(space, feet, AROUND).count();
            if let Some(view) = self.best(space, feet, &[feet]) {
                add(&mut found, Why::Start, space, view, things);
            }
        }

        let mut outside = self.marks().into_iter();
        let rooms = self.things.rooms.iter();
        let mut rooms: Vec<_> = rooms.map(|(id, count)| (*count, *id)).collect();
        rooms.sort_by_key(|(count, id)| (Reverse(*count), *id));
        let mut rooms = rooms.into_iter();
        let mut taken: Vec<(Space, Vec3)> = Vec::new();
        let mut turn = 0;
        while found.len() < count && (outside.len() > 0 || rooms.len() > 0) {
            if (turn % 3 == 2 || outside.len() == 0)
                && let Some((things, room)) = rooms.next()
            {
                let space = Space::Inside(room);
                let feet = self.exits.iter().filter(|(of, _)| *of == space);
                let feet: Vec<_> = feet.map(|(_, at)| to_bevy(*at)).take(6).collect();
                let Some(first) = feet.first() else { continue };
                if let Some(view) = self.best(space, *first, &feet) {
                    add(&mut found, Why::Room, space, view, things);
                    turn += 1;
                }
                continue;
            }
            let Some((things, id, space, middle)) = outside.next() else {
                continue;
            };
            let is_near =
                |(of, other): &(Space, Vec3)| *of == space && other.distance(middle) < APART;
            if taken.iter().any(is_near) {
                continue;
            }
            let feet = self.feet(space, middle);
            if let Some(view) = self.best(space, middle, &feet) {
                taken.push((space, middle));
                add(&mut found, Why::Mark(id), space, view, things);
                turn += 1;
            }
        }
        found.truncate(count);
        found
    }

    /// The marks of the large worldspaces in turn, in each of them those with the most things around them first. Large is one with
    /// half as many marks as the one with the most, so two games that are played as one are both looked at.
    fn marks(&self) -> Vec<(usize, FormId, Space, Vec3)> {
        let mark = form(MARK).ok();
        let marks: Vec<_> = all(self.forms)
            .filter(|(_, one)| Some(one.base) == mark)
            .filter_map(|(id, one)| Some((id, one.space?, to_bevy(one.position.xyz()))))
            .collect();
        let mut worlds: BTreeMap<Space, usize> = BTreeMap::new();
        for (_, space, _) in &marks {
            *worlds.entry(*space).or_default() += 1;
        }
        let most = worlds.values().copied().max().unwrap_or_default();
        worlds.retain(|_, count| *count * 2 >= most);
        let of_large = marks
            .into_iter()
            .filter(|(_, space, _)| worlds.contains_key(space));
        let count = |space, middle| self.things.near(space, middle, AROUND).count();
        let mut marks: Vec<_> = of_large
            .map(|(id, space, middle)| (count(space, middle), id, space, middle))
            .collect();
        marks.sort_by_key(|(count, id, ..)| (Reverse(*count), *id));
        let mut turns: BTreeMap<Space, usize> = BTreeMap::new();
        let mut marks: Vec<_> = marks
            .into_iter()
            .map(|mark| {
                let turn = turns.entry(mark.2).or_default();
                *turn += 1;
                (*turn, mark)
            })
            .collect();
        marks.sort_by_key(|(turn, (_, _, space, _))| (*turn, *space));
        marks.into_iter().map(|(_, mark)| mark).collect()
    }
}

/// The best view from there, or nothing when nobody can stand there.
fn view(scenery: &Scenery<'_>, feet: Vec3, is_inside: bool) -> Option<View> {
    // Somebody stands on what is there, which can be a floor above the land.
    let above = feet + Vec3::Y * 1.2;
    let below = scenery.first(above, Vec3::NEG_Y)?;
    let feet = above - Vec3::Y * below.far;
    let eye = feet + Vec3::Y * EYES;
    let over = scenery.first(eye, Vec3::Y).map(|hit| hit.far);
    let is_free = match over {
        Some(far) => is_inside && far > 0.4,
        None => true,
    };
    if !is_free {
        return None;
    }
    let rays: Vec<Vec<Option<Hit>>> = (0..WAYS)
        .map(|way| {
            let turn = f32::from(way) / f32::from(WAYS) * TAU;
            let up = UPS.map(|up| Quat::from_rotation_y(turn) * Quat::from_rotation_x(up));
            let rays = up.map(|turn| scenery.first(eye, turn * Vec3::NEG_Z));
            rays.into_iter().collect()
        })
        .collect();
    let least = if is_inside { 2.5 } else { FREE };
    let views = (0..WAYS).map(|way| {
        let worth = worth(&rays, usize::from(way), least, is_inside);
        let turn = f32::from(way) / f32::from(WAYS) * TAU;
        let way = Quat::from_rotation_y(turn) * Vec3::NEG_Z;
        View { eye, way, worth }
    });
    views.max_by(|one, other| one.worth.total_cmp(&other.worth))
}

/// How much there is to be seen when one looks that way. Nothing in the middle may be close, and outside a third of it is the
/// sky or far away.
fn worth(rays: &[Vec<Option<Hit>>], way: usize, least: f32, is_inside: bool) -> f32 {
    let mut sum = 0.0;
    let mut open = 0_u8;
    let mut all = 0_u8;
    let mut seen = BTreeSet::new();
    for beside in 0..=2 * BESIDE {
        let ray = (way + rays.len() + beside - BESIDE) % rays.len();
        let is_middle = beside.abs_diff(BESIDE) * 2 <= BESIDE;
        for (up, hit) in rays[ray].iter().enumerate() {
            all += 1;
            let Some(hit) = hit else {
                open += 1;
                sum += if is_inside { -0.5 } else { 0.2 };
                continue;
            };
            // The lowest row sees the ground before the feet.
            let is_close = hit.far < least && hit.thing.is_some() && up > 0;
            if is_close && is_middle {
                return -1.0;
            }
            open += u8::from(hit.far > 20.0);
            sum += match hit.far {
                _ if is_close => -1.0,
                _ if hit.thing.is_none() => 0.3,
                far if far < 50.0 => 1.0,
                _ => 0.5,
            };
            seen.extend(hit.thing);
        }
    }
    if !is_inside && open * 3 < all {
        return -1.0;
    }
    #[expect(clippy::cast_precision_loss, reason = "there are a few dozen")]
    let things = seen.len() as f32;
    sum + things * 0.7
}
