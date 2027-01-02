// SPDX-License-Identifier: GPL-3.0-only

//! The kit of houses: walls, roofs, porches and floors on the grid of four feet, from which three plans are built.
//!
//! [`plans`] says what stands where. The pieces of the kit are those that the plans ask for, each made once.

#![allow(
    clippy::many_single_char_names,
    clippy::similar_names,
    clippy::too_many_lines,
    reason = "corners are a, b, c and d at x, y and z, a carpenter says foot and head, and a piece is one list of its boards"
)]

mod inside;
mod masonry;
mod openings;
pub(super) mod plans;
mod porch;
mod roof;
mod rooms;
mod small;
mod timber;
mod walls;

use std::collections::BTreeSet;

use crate::kit::{
    Budget, Frame, Kind, Kit, MODULE, Map, Material, Name, Part, Piece, STOREY, Socket, State,
    Surface, Town, With, turned,
};
use inside::Finish;
use openings::Glass;
use roof::Slope;
use timber::{Dice, Heap};

/// The kit.
#[must_use]
pub fn kit() -> &'static dyn Kit {
    &Houses
}

/// How high the floor of a house is above the ground: 18 inches.
const FLOOR: f32 = 0.4572;

struct Houses;

impl Kit for Houses {
    fn name(&self) -> &'static str {
        "houses"
    }

    fn ids(&self) -> u32 {
        0x01_0000
    }

    fn pieces(&self, with: &With) -> Vec<Piece> {
        let map = Map::tamarisk();
        let all = plans::houses(&map);
        let specs = all
            .iter()
            .flat_map(|house| house.parts.iter().chain(&house.room));
        let specs: BTreeSet<Spec> = specs.map(|(spec, _)| *spec).collect();
        specs.into_iter().map(|spec| spec.make(with.seed)).collect()
    }

    fn place(&self, map: &Map, town: &mut Town) {
        for house in plans::houses(map) {
            house.put(town);
        }
    }

    fn budget(&self) -> Budget {
        Budget {
            triangles: 110_000,
            drawn: 450,
            texture_mib: 130,
        }
    }
}

/// The colours of a house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Paint {
    /// In the name of a piece.
    word: &'static str,
    body: [u8; 3],
    trim: [u8; 3],
    door: [u8; 3],
    roof: [u8; 3],
}

impl Paint {
    const fn body(&self, state: State) -> Surface {
        Surface::new(Material::PaintedBoards, state).colour(self.body)
    }

    const fn trim(&self, state: State) -> Surface {
        Surface::new(Material::PaintedBoards, state)
            .colour(self.trim)
            .seed(2)
    }

    const fn door(&self, state: State) -> Surface {
        Surface::new(Material::PaintedBoards, seldom(state))
            .colour(self.door)
            .seed(4)
    }

    const fn roof(&self, state: State) -> Surface {
        Surface::new(Material::Shingles, state).colour(self.roof)
    }
}

/// The paints of the town. Each was bright once, and the sun took most of it.
const PAINTS: [Paint; 7] = [
    paint(
        "sage",
        [158, 176, 158],
        [214, 206, 184],
        [122, 62, 48],
        [104, 98, 90],
    ),
    paint(
        "cream",
        [206, 192, 154],
        [214, 206, 184],
        [70, 92, 94],
        [98, 84, 74],
    ),
    paint(
        "rose",
        [188, 150, 134],
        [214, 206, 184],
        [82, 96, 78],
        [104, 98, 90],
    ),
    paint(
        "blue",
        [140, 160, 172],
        [214, 206, 184],
        [150, 110, 56],
        [88, 90, 92],
    ),
    paint(
        "mustard",
        [186, 158, 100],
        [214, 206, 184],
        [92, 66, 50],
        [98, 84, 74],
    ),
    paint(
        "white",
        [204, 200, 188],
        [150, 160, 150],
        [86, 104, 88],
        [88, 90, 92],
    ),
    paint(
        "burnt",
        [58, 50, 45],
        [66, 58, 52],
        [50, 42, 38],
        [52, 48, 46],
    ),
];

const fn paint(
    word: &'static str,
    body: [u8; 3],
    trim: [u8; 3],
    door: [u8; 3],
    roof: [u8; 3],
) -> Paint {
    Paint {
        word,
        body,
        trim,
        door,
        roof,
    }
}

/// The state of what one sees little of. It has two states only: each surface is two more pictures on the card.
const fn seldom(state: State) -> State {
    match state {
        State::Kept | State::Worn => State::Worn,
        State::Broken | State::Ruined => State::Broken,
    }
}

/// Wood without paint: laths, decks, rafters, planks over a window. In a low light it is also the dark behind things.
const fn bare_wood(state: State) -> Surface {
    Surface::new(Material::BareBoards, seldom(state)).seed(3)
}

/// Gutters, pipes and flashings.
const fn zinc(state: State) -> Surface {
    Surface::new(Material::Galvanised, seldom(state))
}

/// Hooks, wires, grates and hinges.
const fn rust(state: State) -> Surface {
    Surface::new(Material::Rust, seldom(state))
}

/// Knobs, slots and plates of old brass.
const fn brass(state: State) -> Surface {
    Surface::new(Material::Steel, seldom(state)).colour([150, 122, 72])
}

/// Plaster that was white once, on ceilings and in kitchens.
const fn whitewash(state: State) -> Surface {
    Surface::new(Material::Plaster, state).colour([200, 194, 170])
}

/// How steep a roof is, and how far it goes: that of the plans A and C, and that of plan B.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Pitch {
    Steep,
    Low,
}

impl Pitch {
    const fn slope(self) -> Slope {
        match self {
            Self::Steep => Slope {
                pitch: 0.5,
                run: 3.0 * MODULE,
            },
            Self::Low => Slope {
                pitch: 1.0 / 3.0,
                run: 3.5 * MODULE,
            },
        }
    }

    const fn word(self) -> &'static str {
        match self {
            Self::Steep => "steep",
            Self::Low => "low",
        }
    }

    /// How many modules a gable is wide.
    const fn modules(self) -> u8 {
        match self {
            Self::Steep => 6,
            Self::Low => 7,
        }
    }
}

/// What a piece is. Numbers are modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum What {
    Wall(u8),
    Window(Glass),
    Doorway,
    /// The leaf of an outer door: one that opens, or one that is nailed shut.
    Leaf {
        opens: bool,
    },
    /// So many storeys high.
    Corner(u8),
    /// The board between two storeys.
    Belt,
    Gable(Pitch),
    Roof(Pitch),
    /// Over a gable, on the +X side or on the other.
    RoofEnd(Pitch, bool),
    /// Two modules, or half of one.
    Ridge(Pitch, bool),
    Rafters(Pitch),
    Gutter(Pitch),
    /// From a gutter so many storeys high.
    Downpipe(Pitch, u8),
    Foundation {
        modules: u8,
        vent: bool,
    },
    FoundationCorner,
    /// Up to the floor of a house, or to that of a porch.
    Steps {
        porch: bool,
    },
    /// Beside a house with so many storeys.
    Chimney(Pitch, u8),
    /// So wide, and closed at its two ends or not.
    PorchFloor(u8, [bool; 2]),
    PorchPost,
    /// So many halves of a module.
    PorchRail(u8),
    PorchRoof(u8),
    PorchSide {
        right: bool,
    },
    Shutters,
    Awning,
    Cooler,
    Antenna,
    Vent,
    Letters,
    Planter,
    Hose,
    Fallen,
    Inside(Inside),
}

/// What a piece of the inside is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Inside {
    Wall(Finish, u8),
    Window(Finish, Glass),
    Doorway {
        finish: Finish,
        outer: bool,
    },
    /// So wide, and two modules deep.
    Floor(Finish, u8),
    Ceiling(u8),
    Fireplace,
    Rubble,
    /// The light at a window, by the quarters of a turn that its wall has in the town.
    Daylight {
        quarter: u8,
    },
}

/// Where the light of the sun goes at two in the afternoon: to the north and the east, and down.
const SUN: [f32; 3] = [0.52, -0.66, -0.54];

impl What {
    /// Whether it is wood of a wall, on which the weather leaves its marks.
    const fn is_wall(self) -> bool {
        matches!(
            self,
            Self::Wall(_) | Self::Window(_) | Self::Doorway | Self::Corner(_)
        )
    }
}

impl Inside {
    fn word(self) -> String {
        match self {
            Self::Wall(finish, modules) => format!("inner_wall_{modules}_{}", finish.word()),
            Self::Window(finish, glass) => {
                format!("inner_wall_2_{}_window_{}", finish.word(), glass.word())
            }
            Self::Doorway { finish, outer } => {
                let which = if outer { "out" } else { "door" };
                format!("inner_wall_1_{}_{which}", finish.word())
            }
            Self::Floor(finish, modules) => format!("floor_{modules}x2_{}", finish.word()),
            Self::Ceiling(modules) => format!("ceiling_{modules}x2"),
            Self::Fireplace => "fireplace_2".to_owned(),
            Self::Rubble => "rubble".to_owned(),
            Self::Daylight { quarter } => format!("daylight_{quarter}"),
        }
    }

    fn shape(self, heap: &mut Heap, dice: &mut Dice, paint: &Paint, state: State) {
        match self {
            Self::Wall(finish, modules) => inside::wall(heap, dice, paint, finish, state, modules),
            Self::Window(finish, glass) => inside::window(heap, dice, paint, finish, state, glass),
            Self::Doorway { finish, outer } => {
                inside::doorway(heap, dice, paint, finish, state, outer);
            }
            Self::Floor(finish, modules) => inside::floor(heap, dice, finish, state, modules),
            Self::Ceiling(modules) => inside::ceiling(heap, dice, state, modules),
            Self::Fireplace => inside::fireplace(heap, dice, paint, state),
            Self::Rubble => inside::rubble(heap, dice, state),
            Self::Daylight { quarter } => {
                let turn = -f32::from(quarter) * std::f32::consts::FRAC_PI_2;
                inside::daylight(heap, dice, turned(SUN, turn));
            }
        }
    }
}

/// An order for a piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Spec {
    what: What,
    /// Its number in [`PAINTS`].
    paint: u8,
    state: State,
    /// Another number breaks other boards.
    variant: u8,
    /// Whether it is wood in a storey above the first one, where no rain splashes from the ground.
    above: bool,
}

impl Spec {
    fn name(self) -> Name {
        let side = |right: bool| if right { "right" } else { "left" };
        let what = match self.what {
            What::Wall(modules) => format!("wall_{modules}"),
            What::Window(glass) => format!("wall_2_window_{}", glass.word()),
            What::Doorway => "wall_1_door".to_owned(),
            What::Leaf { opens: true } => "door_leaf".to_owned(),
            What::Leaf { opens: false } => "door_leaf_shut".to_owned(),
            What::Corner(storeys) => format!("corner_out_{storeys}"),
            What::Belt => "belt_2".to_owned(),
            What::Gable(pitch) => format!("gable_{}", pitch.modules()),
            What::Roof(pitch) => format!("roof_2_{}", pitch.word()),
            What::RoofEnd(pitch, right) => format!("roof_end_{}_{}", pitch.word(), side(right)),
            What::Ridge(pitch, false) => format!("roof_ridge_2_{}", pitch.word()),
            What::Ridge(pitch, true) => format!("roof_ridge_end_{}", pitch.word()),
            What::Rafters(pitch) => format!("rafters_2_{}", pitch.word()),
            What::Gutter(pitch) => format!("gutter_2_{}", pitch.word()),
            What::Downpipe(pitch, storeys) => format!("downpipe_{}_{storeys}", pitch.word()),
            What::Foundation { modules, vent } => {
                format!("foundation_{modules}{}", if vent { "_vent" } else { "" })
            }
            What::FoundationCorner => "foundation_corner".to_owned(),
            What::Steps { porch: true } => "steps_1_porch".to_owned(),
            What::Steps { porch: false } => "steps_1".to_owned(),
            What::Chimney(pitch, storeys) => format!("chimney_{}_{storeys}", pitch.word()),
            What::PorchFloor(modules, [left, right]) => {
                let end = |closed: bool| if closed { "end" } else { "on" };
                format!("porch_{modules}_{}_{}", end(left), end(right))
            }
            What::PorchPost => "porch_post".to_owned(),
            What::PorchRail(halves) => format!("porch_rail_{halves}_halves"),
            What::PorchRoof(modules) => format!("porch_roof_{modules}"),
            What::PorchSide { right } => format!("porch_side_{}", side(right)),
            What::Shutters => "shutters_2".to_owned(),
            What::Awning => "awning_2".to_owned(),
            What::Cooler => "cooler_2".to_owned(),
            What::Antenna => "antenna".to_owned(),
            What::Vent => "roof_pipe".to_owned(),
            What::Letters => "letters".to_owned(),
            What::Planter => "planter_2".to_owned(),
            What::Hose => "hose".to_owned(),
            What::Fallen => "fallen_2".to_owned(),
            What::Inside(inside) => inside.word(),
        };
        let colour = PAINTS[usize::from(self.paint)].word;
        let above = if self.above { "_above" } else { "" };
        let word = format!("{what}{above}_{colour}_{}", self.variant);
        Name::new("houses", &word, self.state)
    }

    fn make(self, seed: u32) -> Piece {
        let name = self.name();
        let mut dice = Dice::new(&name.piece, seed);
        let mut piece = Piece::new(name);
        let mut heap = Heap::default();
        self.shape(&mut heap, &mut dice);
        if self.what.is_wall() {
            walls::weathered(&mut heap, !self.above, false, 21 + u32::from(self.variant));
        }
        match self.what {
            What::Leaf { opens: true } => piece.kind = Kind::Door,
            What::Inside(Inside::Daylight { .. }) => piece.kind = Kind::Lamp(inside::DAY),
            _ => {}
        }
        if self.what == What::Doorway {
            piece.sockets.push(Socket {
                name: "door",
                at: Frame {
                    at: openings::HINGE,
                    yaw: 0.0,
                },
            });
        }
        piece.far = self.far();
        piece.solid = heap.solid;
        piece.near = heap.parts;
        // A pane of which nothing is left.
        piece.near.retain(|part| !part.triangles.is_empty());
        for part in &mut piece.near {
            part.tint.resize(part.at.len(), [255; 4]);
        }
        piece
    }

    fn shape(self, heap: &mut Heap, dice: &mut Dice) {
        let paint = &PAINTS[usize::from(self.paint)];
        let state = self.state;
        let high = |storeys: u8| f32::from(storeys) * STOREY;
        match self.what {
            What::Wall(modules) => walls::wall(heap, dice, paint, state, f32::from(modules)),
            What::Window(glass) => openings::wall(heap, dice, paint, state, glass),
            What::Doorway => openings::doorway(heap, dice, paint, state),
            What::Leaf { opens } => openings::leaf(heap, dice, paint, state, opens),
            What::Corner(storeys) => walls::corner(heap, dice, paint, state, high(storeys)),
            What::Belt => walls::belt(heap, dice, paint, state),
            What::Gable(pitch) => walls::gable(heap, dice, paint, state, pitch.slope()),
            What::Roof(pitch) => roof::slope(heap, dice, paint, state, pitch.slope()),
            What::RoofEnd(pitch, right) => {
                roof::end(heap, dice, paint, state, pitch.slope(), right);
            }
            What::Ridge(pitch, end) => {
                let long = if end { 2.0 * roof::RAKE } else { 2.0 * MODULE };
                roof::ridge(heap, dice, paint, state, pitch.slope().pitch, long);
            }
            What::Rafters(pitch) => roof::rafters(heap, dice, state, pitch.slope()),
            What::Gutter(pitch) => roof::gutter(heap, dice, state, pitch.slope()),
            What::Downpipe(pitch, storeys) => {
                roof::downpipe(heap, dice, state, FLOOR + high(storeys), pitch.slope());
            }
            What::Foundation { modules, vent } => {
                masonry::foundation(heap, dice, paint, state, modules, vent);
            }
            What::FoundationCorner => masonry::corner(heap, state),
            What::Steps { porch } => {
                let to = if porch { porch::TOP } else { FLOOR - 0.03 };
                masonry::steps(heap, dice, state, to);
            }
            What::Chimney(pitch, storeys) => {
                let top = FLOOR + high(storeys) + pitch.slope().ridge() + 0.55;
                masonry::chimney(heap, dice, state, top);
            }
            What::PorchFloor(modules, sides) => {
                porch::floor(heap, dice, paint, state, modules, sides);
            }
            What::PorchPost => porch::post(heap, dice, paint, state),
            What::PorchRail(halves) => {
                porch::rail(heap, dice, paint, state, f32::from(halves) / 2.0);
            }
            What::PorchRoof(modules) => porch::roof(heap, dice, paint, state, modules),
            What::PorchSide { right } => porch::cheek(heap, dice, paint, state, right),
            What::Shutters => small::shutters(heap, dice, paint, state),
            What::Awning => small::awning(heap, dice, paint, state),
            What::Cooler => small::cooler(heap, dice, state),
            What::Antenna => small::antenna(heap, dice, state),
            What::Vent => small::vent(heap, dice, state),
            What::Letters => small::letters(heap, dice, state),
            What::Planter => small::planter(heap, dice, paint, state),
            What::Hose => small::hose(heap, dice, state),
            What::Fallen => small::fallen(heap, dice, paint, state),
            What::Inside(inside) => inside.shape(heap, dice, paint, state),
        }
    }

    /// What is seen of it from the other end of the town. Small things have nothing.
    fn far(self) -> Vec<Part> {
        let paint = &PAINTS[usize::from(self.paint)];
        let state = self.state;
        match self.what {
            What::Wall(modules) => walls::far(paint, state, f32::from(modules) * MODULE, &[]),
            What::Window(_) => walls::far(paint, state, 2.0 * MODULE, &[openings::WINDOW]),
            What::Doorway => walls::far(paint, state, MODULE, &[openings::DOOR]),
            What::Roof(pitch) => roof::far(paint, state, pitch.slope(), [0.0, 2.0 * MODULE]),
            What::RoofEnd(pitch, right) => {
                let x = if right {
                    [0.0, roof::RAKE]
                } else {
                    [-roof::RAKE, 0.0]
                };
                roof::far(paint, state, pitch.slope(), x)
            }
            What::Gable(pitch) => walls::far_gable(paint, state, pitch.slope()),
            What::Foundation { modules, .. } => masonry::far(state, modules),
            What::Chimney(pitch, storeys) => {
                let top = FLOOR + f32::from(storeys) * STOREY + pitch.slope().ridge() + 0.55;
                masonry::far_chimney(state, top)
            }
            What::PorchRoof(modules) => porch::far(state, modules),
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
