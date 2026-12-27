// SPDX-License-Identifier: GPL-3.0-only

//! Which materials there are, and what one has to know to lay them on a model.

/// What a material belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Group {
    /// Walls and roofs, outside and inside.
    Walls,
    /// What one walks and drives on.
    Ground,
    /// Metal, wood of poles, glass and rubber.
    Things,
    /// Cloth and leather.
    Cloth,
    /// Thin layers that lie on another material: lines on a road, dirt at the foot of a wall. Between their marks one
    /// sees what is below.
    Layers,
}

/// What the alpha of the colour picture is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Through {
    /// Nothing: it is 1 everywhere.
    No,
    /// It is 0 or 1 but for the edges. A shape tests it against a half.
    Holes,
    /// It mixes with what is behind.
    Mixed,
}

/// Whether the tile goes on on the other side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Repeats {
    /// To the right and down.
    Both,
    /// To the right only. The upper and the lower edge are ends.
    Across,
}

/// What a material is like before it is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Facts {
    /// The name of its files.
    pub name: &'static str,
    /// What it belongs to.
    pub group: Group,
    /// How many metres one tile covers, across and down.
    pub metres: [f32; 2],
    /// The picture is so many parts wide and so many high.
    pub shape: [u32; 2],
    /// The colour of the paint, the cloth or the brick when nobody asks for another one.
    pub colour: [u8; 3],
    /// What the alpha of the colours is for.
    pub through: Through,
    /// Whether it goes on on the other side.
    pub repeats: Repeats,
}

macro_rules! kinds {
    ($($(#[$text:meta])* $kind:ident: $name:literal, $group:ident, [$across:expr, $down:expr], $shape:expr, $colour:expr, $through:ident, $repeats:ident;)*) => {
        /// A material. The text says which way it lies: "along" is to the right in the picture.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Kind {
            $($(#[$text])* $kind,)*
        }

        impl Kind {
            /// Every material: walls, ground, things, cloth, layers, and then what came later.
            pub const ALL: &'static [Self] = &[$(Self::$kind,)*];

            /// What the material is like before it is made.
            #[must_use]
            pub const fn facts(self) -> Facts {
                match self {
                    $(Self::$kind => Facts {
                        name: $name,
                        group: Group::$group,
                        metres: [$across, $down],
                        shape: $shape,
                        colour: $colour,
                        through: Through::$through,
                        repeats: Repeats::$repeats,
                    },)*
                }
            }
        }
    };
}

/// An inch in metres. The sizes of what stands in an American town are whole inches.
pub(crate) const INCH: f32 = 0.0254;

kinds! {
    /// Bevel siding, along: boards that lie over each other, 5 inches of each to be seen. The paint comes off in flakes.
    PaintedBoards: "painted-boards", Walls, [80.0 * INCH, 80.0 * INCH], [1, 1], [203, 205, 190], No, Both;
    /// Rough boards beside each other, along, without paint: grey, split, with rusty nails.
    BareBoards: "bare-boards", Walls, [80.0 * INCH, 80.0 * INCH], [1, 1], [139, 126, 110], No, Both;
    /// Boards of several widths nailed over a window, along. The gaps between them are holes.
    NailedBoards: "nailed-boards", Walls, [48.0 * INCH, 48.0 * INCH], [1, 1], [150, 126, 97], Holes, Both;
    /// A wall of bricks, 8 inches long and three rows in 8 inches, with mortar that is washed out.
    Brick: "brick", Walls, [64.0 * INCH, 64.0 * INCH], [1, 1], [142, 92, 74], No, Both;
    /// Rough plaster outside. With much wear it has come off in places, down to the laths.
    Stucco: "stucco", Walls, [96.0 * INCH, 96.0 * INCH], [1, 1], [205, 185, 154], No, Both;
    /// Smooth painted plaster inside, with cracks, stains, and holes down to the laths.
    Plaster: "plaster", Walls, [96.0 * INCH, 96.0 * INCH], [1, 1], [186, 193, 172], No, Both;
    /// Printed paper on a wall, with stains. It hangs down in strips where it is old.
    Wallpaper: "wallpaper", Walls, [82.0 * INCH, 82.0 * INCH], [1, 1], [196, 182, 142], No, Both;
    /// Glazed tiles of 4 1/4 inches, some cracked and some gone.
    WallTiles: "wall-tiles", Walls, [68.0 * INCH, 68.0 * INCH], [1, 1], [170, 203, 190], No, Both;
    /// Sheets of corrugated steel whose waves run down, with rust from the screws and the laps.
    CorrugatedMetal: "corrugated-metal", Walls, [96.0 * INCH, 96.0 * INCH], [1, 1], [158, 162, 160], No, Both;
    /// Asphalt shingles, 5 inches of each row to be seen and three tabs in a yard.
    Shingles: "shingles", Walls, [60.0 * INCH, 60.0 * INCH], [1, 1], [108, 101, 93], No, Both;
    /// A floor of narrow strips of oak, along, worn grey where people walked.
    WoodenFloor: "wooden-floor", Walls, [72.0 * INCH, 72.0 * INCH], [1, 1], [130, 98, 68], No, Both;
    /// Floor tiles of 9 inches in two colours, like the board of a game.
    CheckedFloor: "checked-floor", Walls, [72.0 * INCH, 72.0 * INCH], [1, 1], [146, 60, 50], No, Both;

    /// The road: grey asphalt with stones, cracks, sealed cracks and patches. It is as wide as a lane, which runs down.
    Asphalt: "asphalt", Ground, [144.0 * INCH, 144.0 * INCH], [1, 1], [130, 125, 117], No, Both;
    /// The pavement for people: slabs of 5 feet with joints, cracks and stains.
    Slabs: "slabs", Ground, [120.0 * INCH, 120.0 * INCH], [1, 1], [168, 162, 150], No, Both;
    /// A kerb, along. The upper 6 of its 15 inches are its top, the next 6 its face, and the lowest 3 the gutter.
    Kerb: "kerb", Ground, [120.0 * INCH, 15.0 * INCH], [8, 1], [170, 164, 152], No, Across;
    /// Plain concrete with the marks of the boards it was poured in, for footings, islands and walls.
    Concrete: "concrete", Ground, [96.0 * INCH, 96.0 * INCH], [1, 1], [160, 154, 143], No, Both;
    /// Loose stones with dust between them.
    Gravel: "gravel", Ground, [2.0, 2.0], [1, 1], [150, 134, 113], No, Both;
    /// Hard earth that dried and split, with small stones.
    DryEarth: "dry-earth", Ground, [3.0, 3.0], [1, 1], [160, 128, 96], No, Both;
    /// Sand that the wind left, with ripples.
    Sand: "sand", Ground, [3.0, 3.0], [1, 1], [187, 156, 118], No, Both;

    /// The paint of a car: bleached, chipped, with rust that eats below it.
    CarPaint: "car-paint", Things, [1.0, 1.0], [1, 1], [92, 128, 132], No, Both;
    /// Steel with thick paint, for doors, pumps and signs: chips with rusty edges, and runs of rust.
    PaintedMetal: "painted-metal", Things, [1.0, 1.0], [1, 1], [178, 58, 44], No, Both;
    /// Steel that is nothing but rust.
    Rust: "rust", Things, [1.0, 1.0], [1, 1], [118, 68, 42], No, Both;
    /// Bare steel, brushed along, with scratches, stains and a little rust.
    Steel: "steel", Things, [0.5, 0.5], [1, 1], [151, 150, 146], No, Both;
    /// Steel with zinc on it, for poles of lamps: large crystals, white bloom, and rust with much wear.
    Galvanised: "galvanised", Things, [0.5, 0.5], [1, 1], [152, 157, 158], No, Both;
    /// The wood of a pole, which runs down: dark with creosote, split, bleached.
    PoleWood: "pole-wood", Things, [0.8, 1.6], [1, 2], [104, 82, 62], No, Both;
    /// A pane with dirt, runs of water and dust in the corners. Its alpha is small where it is clean.
    Glass: "glass", Things, [1.0, 1.0], [1, 1], [150, 160, 152], Mixed, Both;
    /// Old rubber: grey with weather, with fine cracks.
    Rubber: "rubber", Things, [0.5, 0.5], [1, 1], [56, 54, 52], No, Both;

    /// Blue twill with white threads below. A seam with two rows of stitches runs down at the left edge.
    Denim: "denim", Cloth, [0.4, 0.4], [1, 1], [66, 80, 104], No, Both;
    /// Thin plain cloth of a shirt, with folds and stains.
    Cotton: "cotton", Cloth, [0.4, 0.4], [1, 1], [190, 180, 158], No, Both;
    /// Thick cloth with hair on it, for coats and hats.
    Wool: "wool", Cloth, [0.4, 0.4], [1, 1], [104, 92, 76], No, Both;
    /// Coarse strong cloth, for tents, awnings and bags.
    Canvas: "canvas", Cloth, [0.4, 0.4], [1, 1], [142, 130, 96], No, Both;
    /// Leather with its grain, folds, and light places where it is rubbed.
    Leather: "leather", Cloth, [0.4, 0.4], [1, 1], [102, 66, 40], No, Both;

    /// Two solid lines of 4 inches with 4 inches between them, down the middle of 18 inches of road.
    DoubleLine: "double-line", Layers, [18.0 * INCH, 144.0 * INCH], [1, 8], [203, 155, 48], Mixed, Both;
    /// One solid line of 4 inches, down the middle of 18 inches of road.
    SingleLine: "single-line", Layers, [18.0 * INCH, 144.0 * INCH], [1, 8], [208, 204, 190], Mixed, Both;
    /// Dirt at the foot of a wall, along: splashes of earth that get fewer upwards.
    FootDirt: "foot-dirt", Layers, [4.0, 1.0], [4, 1], [112, 90, 66], Mixed, Across;
    /// Rust that ran down from an edge or a screw above. It begins at the upper edge.
    RustRuns: "rust-runs", Layers, [2.0, 2.0], [1, 1], [122, 66, 34], Mixed, Across;
    /// Dirty water that ran down from a sill or a roof. It begins at the upper edge.
    WaterRuns: "water-runs", Layers, [2.0, 2.0], [1, 1], [58, 50, 42], Mixed, Across;

    // The number of a material is a part of its seed, so what came later is at the end: the others look as they did.
    /// Rock of the desert with the dark film of its age. With little wear it is one mass with a coarse grain, as a boulder is;
    /// with much it lies in beds, along, of which hard ones stand out and soft ones are washed back.
    Rock: "rock", Ground, [4.0, 4.0], [1, 1], [172, 136, 104], No, Both;
    /// Mud that a flood left, dried and split into plates whose edges curl up.
    CrackedMud: "cracked-mud", Ground, [2.5, 2.5], [1, 1], [188, 164, 134], No, Both;
}
