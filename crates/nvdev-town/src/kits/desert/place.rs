// SPDX-License-Identifier: GPL-3.0-only

//! Where everything stands. Each kind has a rule that says how well a place suits it: how near a wash is, how steep and how
//! sandy the ground is, whether rock lies there. So plants stand together where they really do, and between them it is bare.

use std::f32::consts::{PI, TAU};

use super::shape::{Dice, unit};
use crate::kit::{Map, Name, Space, State, Town, sine_and_cosine, turned};
use crate::map::noise::{noise, smooth};
use crate::map::{Desert, Holds};

use State::{Kept, Ruined, Worn};

/// A place that is asked for a plant or a stone.
struct Here {
    at: [f32; 2],
    desert: Desert,
    /// How many metres the ground rises to the east and to the south for each metre.
    slope: [f32; 2],
    steep: f32,
}

impl Here {
    fn new(map: &Map, at: [f32; 2]) -> Self {
        let [x, z] = at;
        let slope = [
            (map.height(x + 1.5, z) - map.height(x - 1.5, z)) / 3.0,
            (map.height(x, z + 1.5) - map.height(x, z - 1.5)) / 3.0,
        ];
        Self {
            at,
            desert: map.desert(x, z),
            slope,
            steep: (slope[0] * slope[0] + slope[1] * slope[1]).sqrt(),
        }
    }

    /// Patches of so many metres that only some kinds know.
    fn patch(&self, wide: f32, seed: u32) -> f32 {
        noise(self.at.map(|n| n / wide), seed)
    }

    /// 1 beside a wash, and less the farther it is.
    fn banks(&self, far: f32) -> f32 {
        smooth(self.desert.wash, 0.6, 2.0) * (1.0 - smooth(self.desert.wash, 3.0, far))
    }

    /// 1 where neither water nor sand moves, and where one can stand.
    fn firm(&self) -> f32 {
        smooth(self.desert.wash, 1.5, 4.0)
            * (1.0 - smooth(self.desert.dunes, 0.02, 0.20))
            * (1.0 - smooth(self.steep, 0.30, 0.50))
    }

    /// 1 where one sees small things from the town or a road, or from a place to which one walks: the large wash and the rocks.
    /// Farther out what is sown is enough.
    fn seen(&self) -> f32 {
        let near = 1.0 - smooth(self.desert.from_town, 40.0, 70.0);
        let wash = 1.0 - smooth(self.desert.wash, 5.0, 16.0);
        near.max(wash).max(smooth(self.desert.rock, 0.05, 0.2))
    }

    /// Among the rocks and on the rubble of a mountain.
    fn stony(&self) -> f32 {
        smooth(self.desert.rock, 0.08, 0.4).max(smooth(self.desert.table, -55.0, -20.0))
            * (1.0 - smooth(self.desert.table, -6.0, -3.0))
    }
}

/// How one kind is spread.
struct Rule {
    /// What it is, more often what is named more often.
    kinds: &'static [(&'static str, State)],
    /// One place is tried in each square of so many metres.
    apart: f32,
    /// How far from the town and its roads it goes, from the first to the second.
    from: [f32; 2],
    /// How much room it needs around it.
    room: f32,
    scale: [f32; 2],
    /// Whether it lies on the slope and does not stand upright.
    lies: bool,
    suits: fn(&Here) -> f32,
}

const RULES: &[Rule] = &[
    // The rocks come first: what grows there stands between them.
    Rule {
        kinds: &[("heap_1", Kept), ("heap_2", Kept)],
        apart: 13.0,
        from: [16.0, 330.0],
        room: 4.2,
        scale: [0.8, 1.5],
        lies: true,
        suits: |here| smooth(here.desert.rock, 0.42, 0.75),
    },
    Rule {
        kinds: &[
            ("boulder_1", Kept),
            ("boulder_2", Kept),
            ("boulder_1", Worn),
            ("boulder_2", Worn),
        ],
        apart: 12.0,
        from: [14.0, 330.0],
        room: 2.0,
        scale: [0.7, 1.5],
        lies: true,
        suits: |here| 0.7 * smooth(here.desert.rock, 0.12, 0.5),
    },
    Rule {
        kinds: &[("ledge", Kept), ("ledge", Worn)],
        apart: 29.0,
        from: [16.0, 230.0],
        room: 3.6,
        scale: [0.8, 1.25],
        lies: true,
        suits: |here| {
            let out = smooth(here.patch(38.0, 301), 0.62, 0.74);
            let level = 1.0 - smooth(here.steep, 0.05, 0.12);
            0.9 * out * level * here.firm() * (1.0 - smooth(here.desert.rock, 0.1, 0.3))
        },
    },
    Rule {
        kinds: &[("stones_1", Kept), ("stones_1", Worn)],
        apart: 7.0,
        from: [12.0, 150.0],
        room: 0.0,
        scale: [0.8, 1.6],
        lies: true,
        suits: |here| {
            let bars = 1.0 - smooth(here.desert.wash, -0.5, 2.5);
            (0.65 * smooth(here.desert.rock, 0.04, 0.35)).max(0.16 * bars)
        },
    },
    // The large plants keep a distance to each other.
    Rule {
        kinds: &[
            ("joshua_1", Kept),
            ("joshua_2", Kept),
            ("joshua_2", Kept),
            ("joshua_3", Kept),
            ("joshua_2", Ruined),
        ],
        apart: 19.6,
        from: [9.0, 200.0],
        room: 3.0,
        scale: [0.82, 1.22],
        lies: false,
        suits: |here| {
            let grove = smooth(here.patch(85.0, 311), 0.48, 0.66);
            (0.015 + 0.62 * grove) * here.firm() * (1.0 - smooth(here.steep, 0.12, 0.3))
        },
    },
    Rule {
        kinds: &[("log", Ruined)],
        apart: 55.0,
        from: [10.0, 130.0],
        room: 2.0,
        scale: [0.9, 1.15],
        lies: true,
        suits: |here| 0.6 * smooth(here.patch(85.0, 311), 0.48, 0.66) * here.firm(),
    },
    Rule {
        kinds: &[
            ("yucca_1", Kept),
            ("yucca_2", Kept),
            ("yucca_3", Kept),
            ("yucca_2", Ruined),
        ],
        apart: 11.0,
        from: [6.0, 170.0],
        room: 1.1,
        scale: [0.8, 1.2],
        lies: false,
        suits: |here| {
            let grove = smooth(here.patch(60.0, 321), 0.50, 0.70);
            (0.03 + 0.42 * grove) * here.firm() * here.seen()
        },
    },
    Rule {
        kinds: &[
            ("creosote_3", Kept),
            ("creosote_2", Kept),
            ("creosote_2", Kept),
            ("creosote_2", Ruined),
        ],
        apart: 5.8,
        from: [4.0, 130.0],
        room: 1.3,
        scale: [0.75, 1.2],
        lies: false,
        suits: |here| {
            let flat = 0.10 * here.firm() * smooth(here.patch(33.0, 331), 0.35, 0.6);
            here.seen() * (0.55 * here.banks(9.0)).max(flat)
        },
    },
    // Cactuses: on stony ground, and each kind in gardens of its own.
    Rule {
        kinds: &[
            ("cholla_1", Kept),
            ("cholla_2", Kept),
            ("cholla_3", Kept),
            ("cholla_2", Kept),
            ("cholla_2", Ruined),
        ],
        apart: 4.4,
        from: [5.0, 150.0],
        room: 0.7,
        scale: [0.8, 1.25],
        lies: false,
        suits: |here| {
            let garden = smooth(here.patch(42.0, 341), 0.66, 0.76);
            0.50 * garden * here.firm() * here.seen()
        },
    },
    Rule {
        kinds: &[
            ("barrel_1", Kept),
            ("barrel_2", Kept),
            ("barrel_2", Kept),
            ("barrel_3", Kept),
            ("barrel_2", Ruined),
        ],
        apart: 6.0,
        from: [5.0, 200.0],
        room: 0.5,
        scale: [0.8, 1.2],
        lies: false,
        suits: |here| {
            let some = smooth(here.patch(28.0, 351), 0.50, 0.70);
            some * here.seen() * (0.34 * here.stony()).max(0.10 * here.firm())
        },
    },
    Rule {
        kinds: &[
            ("pear_1", Kept),
            ("pear_2", Kept),
            ("pear_3", Kept),
            ("pear_2", Ruined),
            ("beavertail_1", Kept),
            ("beavertail_2", Kept),
            ("beavertail_3", Kept),
            ("beavertail_2", Ruined),
        ],
        apart: 6.0,
        from: [4.0, 150.0],
        room: 0.8,
        scale: [0.8, 1.2],
        lies: false,
        suits: |here| {
            let some = smooth(here.patch(24.0, 361), 0.52, 0.70);
            some * here.seen() * (0.30 * here.stony()).max(0.13 * here.firm())
        },
    },
    Rule {
        kinds: &[
            ("burrobush_1", Kept),
            ("burrobush_2", Kept),
            ("burrobush_3", Kept),
            ("burrobush_2", Kept),
            ("burrobush_2", Ruined),
            ("creosote_1", Kept),
        ],
        apart: 3.0,
        from: [2.5, 45.0],
        room: 0.35,
        scale: [0.8, 1.25],
        lies: false,
        suits: |here| {
            let some = smooth(here.patch(15.0, 371), 0.35, 0.65);
            here.seen() * (0.25 * here.banks(7.0)).max(0.18 * some * here.firm())
        },
    },
];

/// Where nothing may stand any more: the middle of each thing and how much room it needs.
struct Taken(Vec<([f32; 2], f32)>);

impl Taken {
    fn has(&self, at: [f32; 2], room: f32) -> bool {
        self.0.iter().any(|(other, wide)| {
            let away = [at[0] - other[0], at[1] - other[1]];
            let least = room + wide;
            away[0] * away[0] + away[1] * away[1] < least * least
        })
    }
}

/// How far the lowest ground around a thing is below the plane on which it lies: so far one of its sides would be in the air.
fn hangs(map: &Map, here: &Here, reach: f32) -> f32 {
    let middle = map.height(here.at[0], here.at[1]);
    let mut most = 0.0_f32;
    for n in 0..16_u8 {
        let [sine, cosine] = sine_and_cosine(f32::from(n) * TAU / 8.0);
        let far = if n < 8 { reach } else { 0.5 * reach };
        let [x, z] = [cosine * far, sine * far];
        let plane = middle + here.slope[0] * x + here.slope[1] * z;
        most = most.max(plane - map.height(here.at[0] + x, here.at[1] + z));
    }
    most
}

/// The turn about X and Z that lays a thing on a slope when it is turned to `yaw`.
fn laid(slope: [f32; 2], yaw: f32) -> [f32; 3] {
    let up = turned(unit([-slope[0], 1.0, -slope[1]]), -yaw);
    // For angles as small as these the series of the arc sine has two numbers.
    let angle = |sine: f32| sine + sine * sine * sine / 6.0;
    let about_z = angle(-up[0]);
    [angle(up[2] / (1.0 - up[0] * up[0]).sqrt()), yaw, about_z]
}

/// Where the pieces stand that are made for one place: among the dunes, and in the middle of the land.
pub(super) const CRESTS: [f32; 2] = [226.0, 112.0];
pub(super) const BEYOND: [f32; 2] = [0.0, -175.0];

/// The land from its west to its east and from its north to its south, as far as anything is put there.
const LAND: [[f32; 2]; 2] = [[-400.0, 400.0], [-560.0, 224.0]];

pub(super) fn everything(map: &Map, town: &mut Town) {
    for (piece, [x, z], _) in (0..Map::TABLES).flat_map(|table| super::cliff::cliffs(map, table)) {
        let name = Name::new("desert", &piece, Kept);
        town.put_free(&name, [x, 0.0, z], [0.0; 3], 1.0, Space::Open);
    }
    for (piece, [x, z]) in [("crests", CRESTS), ("beyond", BEYOND)] {
        let name = Name::new("desert", piece, Kept);
        town.put_free(&name, [x, 0.0, z], [0.0; 3], 1.0, Space::Open);
    }
    let mut taken = Taken(Vec::new());
    for (rule, seed) in RULES.iter().zip(500_u32..) {
        let mut dice = Dice::new(seed);
        let [[west, east], [north, south]] = LAND;
        let mut z = north;
        while z < south {
            let mut x = west;
            while x < east {
                let at = [x + dice.part() * rule.apart, z + dice.part() * rule.apart];
                x += rule.apart;
                let [wants, which, turn, size] =
                    [dice.part(), dice.part(), dice.part(), dice.part()];
                // Asking for the desert takes longer than this, so what is too near or too far is left out first.
                let from = map.from_town(at[0], at[1]);
                if at[0] > east
                    || at[1] > south
                    || from < rule.from[0]
                    || from > rule.from[1]
                    || taken.has(at, rule.room)
                {
                    continue;
                }
                let here = Here::new(map, at);
                if wants >= (rule.suits)(&here) {
                    continue;
                }
                let kinds = rule.kinds;
                #[allow(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    clippy::cast_precision_loss,
                    reason = "a number below ten"
                )]
                let which = ((which * kinds.len() as f32) as usize).min(kinds.len() - 1);
                let (piece, state) = kinds[which];
                let scale = rule.scale[0] + (rule.scale[1] - rule.scale[0]) * size;
                // The tilt of a barrel cactus is to the south, whichever it is.
                let yaw = if piece.starts_with("barrel") {
                    0.5 * (turn - 0.5)
                } else {
                    turn * TAU
                };
                // Where the ground bends a wide thing sinks in a little, and where it bends more nothing lies.
                let sinks = if rule.lies {
                    let reach = (1.1 * rule.room).max(3.2) * scale;
                    (hangs(map, &here, reach) - 0.15).max(0.0)
                } else {
                    0.0
                };
                if sinks > 0.24 * rule.room * scale {
                    continue;
                }
                let turn = if rule.lies {
                    laid(here.slope, yaw)
                } else {
                    [0.0, yaw, 0.0]
                };
                // What is wide sinks in until its lowest side is on the ground.
                let reach = 0.35 * rule.room.max(0.3) * here.steep;
                let high = map.height(at[0], at[1]) - if rule.lies { 0.02 + sinks } else { reach };
                let name = Name::new("desert", piece, state);
                town.put_free(&name, [at[0], high, at[1]], turn, scale, Space::Open);
                if rule.room > 0.0 {
                    taken.0.push((at, rule.room * scale));
                }
            }
            z += rule.apart;
        }
    }
    by_hand(map, town);
}

/// What lies where it does for a reason that no rule knows: sand on the road beside the dunes, and bushes that rolled until
/// something held them.
fn by_hand(map: &Map, town: &mut Town) {
    let mut put = |piece: &str, state: State, [x, z]: [f32; 2], yaw: f32, scale: f32| {
        let name = Name::new("desert", piece, state);
        let high = map.height(x, z);
        town.put_free(&name, [x, high, z], [0.0, yaw, 0.0], scale, Space::Open);
    };
    for ([x, z], yaw, scale) in [
        ([158.0, 2.6], 0.12, 0.8),
        ([171.0, 1.0], -0.10, 1.15),
        ([176.5, -2.2], 0.25, 0.8),
        ([197.0, 1.8], 0.05, 1.3),
        ([205.0, 0.4], 2.9, 1.0),
    ] {
        put("drift", Worn, [x, z], yaw, scale);
    }
    for ([x, z], yaw) in [
        ([-62.4, 9.3], 0.1),
        ([65.7, 8.9], 0.4),
        ([-65.8, -9.4], 3.0),
    ] {
        put("tumbleweeds", Worn, [x, z], yaw, 1.0);
    }
    // The wind comes from the west, so they lie behind the lots on that side, where a fence still stands.
    let west = map.lots().iter().filter(|lot| lot.corner[0] < 0.0);
    let fenced = west.filter(|lot| matches!(lot.holds, Holds::House { .. }) && lot.state != Ruined);
    for (lot, n) in fenced.zip(0_u8..) {
        let along = 3.2 + 4.1 * f32::from(n % 3);
        let at = [lot.corner[0] - 0.62, lot.corner[1] + along];
        let yaw = 0.5 * PI + if n % 2 == 0 { 0.08 } else { PI - 0.06 };
        put("tumbleweeds", Worn, at, yaw, 0.92);
    }
}
