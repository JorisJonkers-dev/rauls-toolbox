// SPDX-License-Identifier: GPL-3.0-only

//! Where everything of the town is: streets, lots, poles, spots and views. The streets and the lots are on the grid of
//! [`MODULE`](crate::kit::MODULE).

pub(crate) mod city;
mod desert;
mod land;
pub(crate) mod noise;
mod road;
mod tamarisk;

use crate::kit::{Frame, State};

pub use desert::Desert;
pub use land::{Ground, STEP};

/// The town as a plan. A kit reads it and puts its pieces there.
#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    streets: Vec<Street>,
    lots: Vec<Lot>,
    poles: Vec<Frame>,
    branch: Vec<Frame>,
    spots: Vec<(Spot, Frame)>,
    views: Vec<View>,
}

impl Map {
    /// The height of the water in the sinkhole.
    pub const WATER: f32 = -2.4;

    /// Tamarisk Junction.
    #[must_use]
    pub fn tamarisk() -> Self {
        tamarisk::map()
    }

    /// How high the ground is on which things stand. The lots are at 0, and the sinkhole goes below [`Map::WATER`].
    ///
    /// On a street it is the height of the road or of the walk: a road is highest in its middle, a kerb is 0.14 metres high,
    /// and a walk rises to 0.04 metres. Beside the county road lies a ditch, but not where the road stop and Alder Street
    /// open to it.
    ///
    /// The land that is [drawn](Map::drawn) lies 0.34 metres lower than the lots below a street, so that the road can have
    /// its thickness: up to 7.3 metres from the middle of a street of the town and 3.7 from that of the county road. From
    /// there it rises to the height of the lots within 1.8 metres.
    #[must_use]
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let street = road::height(x, z).or_else(|| city::height(x, z));
        street.unwrap_or_else(|| land::height(x, z))
    }

    /// The height of a point of the land as it is drawn, in steps of 8 units of a plugin, by its number to the east and to
    /// the north on a grid of [`STEP`].
    #[must_use]
    pub fn drawn(&self, east: i16, north: i16) -> i16 {
        land::drawn(east, north)
    }

    /// How high the land is at such a point before its height is rounded, in metres. A street that covers it does not count.
    #[must_use]
    pub fn exact(&self, east: i16, north: i16) -> f32 {
        land::exact(east, north)
    }

    /// How high the land would be at a place without a grid, in metres: with the crests of the dunes, for which its squares are
    /// too wide.
    #[must_use]
    pub fn rule(&self, x: f32, z: f32) -> f32 {
        land::rule(x, z)
    }

    /// The crests of the dunes, each as a line of places that are so many metres apart.
    #[must_use]
    pub fn crests(&self, apart: f32) -> Vec<Vec<[f32; 2]>> {
        desert::crests(apart)
    }

    /// Whether a street covers such a point, so that the land is drawn lower there.
    #[must_use]
    pub fn below_a_street(&self, east: i16, north: i16) -> bool {
        land::below_a_street(east, north)
    }

    /// How the ground looks there.
    #[must_use]
    pub fn ground(&self, x: f32, z: f32) -> Ground {
        land::ground(x, z)
    }

    /// How far a place is from the lots and the roads, in metres.
    #[must_use]
    pub fn from_town(&self, x: f32, z: f32) -> f32 {
        land::from_town([x, z])
    }

    /// What the desert around the town is there.
    #[must_use]
    pub fn desert(&self, x: f32, z: f32) -> Desert {
        land::desert(x, z)
    }

    /// How many table mountains stand in the desert.
    pub const TABLES: u8 = desert::TABLES;

    /// Where the middle of a table mountain is, to the east and to the south, and how high it is.
    #[must_use]
    pub fn table(&self, number: u8) -> [f32; 3] {
        desert::table(number)
    }

    /// How far inside the edge of that mountain a place is, in metres: below 0 beside it. None far from it.
    #[must_use]
    pub fn in_table(&self, number: u8, x: f32, z: f32) -> Option<f32> {
        desert::inside(number, [x, z])
    }

    /// The streets.
    #[must_use]
    pub fn streets(&self) -> &[Street] {
        &self.streets
    }

    /// The lots: 1 to 16 of the houses, 17 the filling station, 18 the diner, 19 the water tower.
    #[must_use]
    pub fn lots(&self) -> &[Lot] {
        &self.lots
    }

    /// The line of poles along the county road from the west to the east, so a wire joins two neighbours. A crossarm lies
    /// along the X of its frame.
    #[must_use]
    pub fn pole_line(&self) -> &[Frame] {
        &self.poles
    }

    /// The line that leaves it and goes north along Alder Street. Its first pole is one of [`Map::pole_line`].
    #[must_use]
    pub fn pole_branch(&self) -> &[Frame] {
        &self.branch
    }

    /// The places for things of one kind.
    #[must_use]
    pub fn spots(&self, of: Spot) -> Vec<Frame> {
        let all = self.spots.iter().filter(|(spot, _)| *spot == of);
        all.map(|(_, frame)| *frame).collect()
    }

    /// The views, in the order of the tour.
    #[must_use]
    pub fn views(&self) -> &[View] {
        &self.views
    }

    /// The lot with this number.
    #[must_use]
    pub fn lot(&self, number: u8) -> Option<&Lot> {
        self.lots.iter().find(|lot| lot.number == number)
    }
}

/// A street. Between its kerbs a street of the town is 9 modules wide, then come the strip and the walk of 5 feet each; the
/// county road has two lanes of 12 feet, shoulders of 6 feet and no kerb.
#[derive(Debug, Clone, PartialEq)]
pub struct Street {
    /// Its name on the sign.
    pub name: &'static str,
    /// The county road, without kerbs and walks.
    pub county: bool,
    /// The points of its middle, to the east and to the south.
    pub line: Vec<[f32; 2]>,
    /// Its state at the junction. The further from there, the worse.
    pub state: State,
}

/// A piece of land with something on it.
#[derive(Debug, Clone, PartialEq)]
pub struct Lot {
    /// Its number.
    pub number: u8,
    /// What is on it.
    pub holds: Holds,
    /// Its corner in the north-west: the smallest X and the smallest Z.
    pub corner: [f32; 2],
    /// How far it goes to the east and to the south.
    pub size: [f32; 2],
    /// The middle of the side at the street. It looks to the street, so the lot is on its +Z side.
    pub front: Frame,
    /// How far it has come down.
    pub state: State,
}

/// What is on a lot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holds {
    /// A house. Of the one on lot 12 the foundation and the chimney are left, and the one on lot 15 has burnt.
    House {
        /// `A`, `B` or `C`.
        plan: char,
        /// Whether it can be entered.
        open: bool,
    },
    /// The diner.
    Diner,
    /// The filling station.
    Station,
    /// The water tower.
    Tower,
    /// A playground.
    Playground,
    /// Nothing but what lies around.
    Empty,
}

/// What belongs in a place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Spot {
    /// A street light on a pole of its own. It looks to the street.
    Light,
    /// A sign for the traffic. It looks to who comes.
    Sign,
    /// A car that nobody will drive again.
    Wreck,
    /// A bench.
    Bench,
    /// Somebody.
    Person,
    /// A large board on the road. It looks to who comes.
    Billboard,
    /// A tree, dead or not.
    Tree,
}

/// A picture of the town.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// Its name in `views.json`.
    pub name: &'static str,
    /// Where the eye is. In the open its height counts from the ground.
    pub eye: [f32; 3],
    /// What it looks at, measured the same way.
    pub looks_at: [f32; 3],
    /// The hour of the day.
    pub hour: f32,
    /// The weather.
    pub weather: Weather,
    /// The inner room in which it is, and None in the open.
    pub room: Option<&'static str>,
    /// What is to be seen on it.
    pub shows: &'static str,
}

/// The weathers of the views.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weather {
    /// A clear sky.
    Clear,
    /// Thin haze.
    Haze,
    /// Clouds everywhere.
    Overcast,
    /// Dust in the wind.
    Dust,
    /// Rain.
    Rain,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{MODULE, turned};

    #[test]
    fn the_lots_are_on_the_grid_and_do_not_lie_over_each_other() {
        let map = Map::tamarisk();
        assert_eq!(map.lots().len(), 19);
        for (number, lot) in (1..).zip(map.lots()) {
            assert_eq!(lot.number, number);
            for length in lot.corner.iter().chain(&lot.size) {
                let modules = length / MODULE;
                assert!((modules - modules.round()).abs() < 1e-3, "lot {number}");
            }
            for other in &map.lots()[usize::from(number)..] {
                let apart = (0..2).any(|n| {
                    lot.corner[n] + lot.size[n] < other.corner[n] + 0.01
                        || other.corner[n] + other.size[n] < lot.corner[n] + 0.01
                });
                assert!(apart, "lots {number} and {}", other.number);
            }
        }
    }

    #[test]
    fn a_lot_lies_behind_its_front() {
        for lot in Map::tamarisk().lots() {
            let [x, _, z] = lot.front.at;
            let [in_x, _, in_z] = turned([0.0, 0.0, 1.0], lot.front.yaw);
            let inside = |x: f32, z: f32| {
                (lot.corner[0]..=lot.corner[0] + lot.size[0]).contains(&x)
                    && (lot.corner[1]..=lot.corner[1] + lot.size[1]).contains(&z)
            };
            assert!(inside(x + in_x, z + in_z), "lot {}", lot.number);
            assert!(!inside(x - in_x, z - in_z), "lot {}", lot.number);
        }
    }

    #[test]
    fn nothing_stands_on_a_road() {
        let map = Map::tamarisk();
        let half = 4.5 * MODULE;
        let things = [Spot::Light, Spot::Sign, Spot::Tree, Spot::Bench].map(|of| map.spots(of));
        let all = things.iter().flatten().chain(&map.poles);
        for frame in all.chain(&map.branch) {
            let [x, _, z] = frame.at;
            for street in map.streets() {
                let [[ax, az], [bx, bz]] = [street.line[0], street.line[1]];
                let beside_x = x > ax.min(bx) - half && x < ax.max(bx) + half;
                let beside_z = z > az.min(bz) - half && z < az.max(bz) + half;
                assert!(!(beside_x && beside_z), "{frame:?} on {}", street.name);
            }
        }
    }

    #[test]
    fn the_branch_begins_at_a_pole_of_the_line() {
        let map = Map::tamarisk();
        assert!(map.pole_line().contains(&map.pole_branch()[0]));
    }

    #[test]
    fn there_are_nineteen_views_with_names_of_their_own() {
        let map = Map::tamarisk();
        let mut names: Vec<_> = map.views().iter().map(|view| view.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 19);
    }
}
