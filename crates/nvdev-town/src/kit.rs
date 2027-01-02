// SPDX-License-Identifier: GPL-3.0-only

//! The words that a kit is written in. A kit gives [pieces](Piece) and [puts](Kit::place) them on the [`Map`].
//!
//! Everything is in metres. A piece looks along -Z. Its origin is a corner on the grid: the piece goes from there along +X
//! for its width, up along +Y, and its outside face is at Z 0, so its thickness goes along +Z.

use nvdev_materials::Order;

pub use crate::map::{Holds, Lot, Map, Spot, Street, View, Weather};
pub use crate::write::{Placed, Put, Space, Town, problems};
pub use nvdev_materials::Kind as Material;

/// The grid: 4 feet, three spaces between studs.
pub const MODULE: f32 = 1.2192;
/// From one floor to the next: 9 feet.
pub const STOREY: f32 = 2.7432;
/// How many ids a kit has, from [`Kit::ids`] on.
pub const IDS: u32 = 0x1_0000;

/// How far something has come down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum State {
    /// Old, and somebody looks after it.
    Kept,
    /// Nobody does any more.
    Worn,
    /// Parts of it are missing.
    Broken,
    /// It is a ruin.
    Ruined,
}

impl State {
    /// Every state, from the best to the worst.
    pub const ALL: [Self; 4] = [Self::Kept, Self::Worn, Self::Broken, Self::Ruined];

    /// The wear of its materials, from 0 to 1.
    #[must_use]
    pub const fn wear(self) -> f32 {
        match self {
            Self::Kept => 0.15,
            Self::Worn => 0.4,
            Self::Broken => 0.7,
            Self::Ruined => 0.95,
        }
    }

    /// Its word in the name of a file.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Kept => "kept",
            Self::Worn => "worn",
            Self::Broken => "broken",
            Self::Ruined => "ruined",
        }
    }
}

/// A kit: pieces that fit each other, and where they stand in the town. `src/kits/<name>/mod.rs` has
/// `pub fn kit() -> &'static dyn Kit`, and the build finds it.
pub trait Kit: Sync {
    /// The name of its folder.
    fn name(&self) -> &'static str;
    /// The first of its [`IDS`] ids.
    fn ids(&self) -> u32;
    /// Its pieces, each in every state that it has.
    fn pieces(&self, with: &With) -> Vec<Piece>;
    /// Puts them into the town. It reads the map only, and never another kit.
    fn place(&self, map: &Map, town: &mut Town);
    /// What it may cost in the worst view.
    fn budget(&self) -> Budget;
    /// Files of its own, each with its path in the folder of the game, such as `meshes\town\people\skeleton.nif`, and its
    /// bytes. They go into the archive as they are: a skeleton, an animation, the files of a face, a picture that no material
    /// makes. The path has the folder of the kit in it, so two kits never have one path.
    fn files(&self) -> Vec<(String, Vec<u8>)> {
        Vec::new()
    }
    /// The bodies of people. Only the kit `people` answers.
    fn bodies(&self) -> Option<&dyn Bodies> {
        None
    }
    /// One of `parts` parts of the kit, for a test that is too slow with the whole kit: the pieces of all the parts
    /// together are the pieces of the kit, and each part answers for itself as the kit does. Nothing: the kit is not
    /// divided. The build writes a test for each part of a kit whose folder holds a file `test-parts` with the number
    /// of its parts, so a kit that is divided but does not answer here fails its test.
    fn part(&self, _number: usize, _parts: usize) -> Option<Box<dyn Kit>> {
        None
    }
    /// What is wrong with one of its pieces, over what [`problems`] asks of every piece. Only the tests ask.
    #[cfg(test)]
    fn sound_piece(&self, _piece: &Piece) -> Vec<String> {
        Vec::new()
    }
}

/// What a kit is given when it makes its pieces.
#[derive(Clone, Copy)]
pub struct With<'a> {
    /// The seed of the town.
    pub seed: u32,
    /// The bodies on which clothes lie.
    pub bodies: &'a dyn Bodies,
}

impl With<'static> {
    /// With the stand-in bodies: tubes that go round, on the same bones.
    #[must_use]
    pub fn plain() -> Self {
        Self {
            seed: 1,
            bodies: &crate::write::Tubes,
        }
    }
}

/// One thing that is made once and stands in many places.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// What it is called.
    pub name: Name,
    /// What it is in the plugin.
    pub kind: Kind,
    /// What is seen of it.
    pub near: Vec<Part>,
    /// What is seen from afar. Empty: nothing.
    pub far: Vec<Part>,
    /// What one bumps into.
    pub solid: Vec<Solid>,
    /// Where other things belong on it.
    pub sockets: Vec<Socket>,
    /// How the wind moves it.
    pub sways: Option<Sway>,
}

impl Piece {
    /// Something that stands still, without anything yet.
    #[must_use]
    pub const fn new(name: Name) -> Self {
        Self {
            name,
            kind: Kind::Static,
            near: Vec::new(),
            far: Vec::new(),
            solid: Vec::new(),
            sockets: Vec::new(),
            sways: None,
        }
    }

    /// How many triangles are drawn when somebody is near it.
    #[must_use]
    pub fn triangles(&self) -> usize {
        self.near.iter().map(|part| part.triangles.len()).sum()
    }

    /// The place on it with this name.
    #[must_use]
    pub fn socket(&self, name: &str) -> Option<Frame> {
        let socket = self.sockets.iter().find(|socket| socket.name == name);
        socket.map(|socket| socket.at)
    }
}

/// What a piece is called: `<what>_<width in modules>[_<variant>]` of a kit, in a state.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Name {
    /// The folder of its kit.
    pub kit: &'static str,
    /// Such as `wall_2_window`: small letters, digits and `_`.
    pub piece: String,
    /// Its state.
    pub state: State,
}

impl Name {
    /// The name of a piece of a kit.
    #[must_use]
    pub fn new(kit: &'static str, piece: &str, state: State) -> Self {
        Self {
            kit,
            piece: piece.to_owned(),
            state,
        }
    }

    /// Where its model is in the folder of the game.
    #[must_use]
    pub fn file(&self) -> String {
        format!(r"meshes\town\{}\{}.nif", self.kit, self.stem())
    }

    /// Where its far model is.
    #[must_use]
    pub fn far_file(&self) -> String {
        format!(r"meshes\town\{}\{}_far.nif", self.kit, self.stem())
    }

    /// Its editor id: `TownHousesWall2WindowWorn`.
    #[must_use]
    pub fn editor_id(&self) -> String {
        let words = [self.kit, &self.piece, self.state.word()];
        let words = words.iter().flat_map(|word| word.split('_'));
        words.fold("Town".to_owned(), |id, word| {
            let (first, rest) = word.split_at(word.len().min(1));
            id + &first.to_ascii_uppercase() + rest
        })
    }

    fn stem(&self) -> String {
        format!("{}_{}", self.piece, self.state.word())
    }
}

/// What a piece is in the plugin.
#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// It stands still.
    Static,
    /// A door that opens. [`Town::leads`] says where to.
    Door,
    /// It gives light.
    Lamp(Lamp),
    /// A container that holds things.
    Holds,
    /// Somebody can sit or lie on it.
    Seat,
    /// Somebody can take it along.
    Taken,
    /// The physics moves it.
    Pushed,
    /// A tree, a bush or grass.
    Plant(Plant),
    /// The body of a person without a head.
    Body {
        /// Of a woman.
        female: bool,
    },
    /// The head of a person.
    Head {
        /// Of a woman.
        female: bool,
    },
    /// Hair or a beard.
    Hair,
    /// Eyes.
    Eyes,
    /// Clothes.
    Worn {
        /// Where on the body it is.
        covers: Covers,
        /// 1 on the skin, 2 shirt and trousers, 3 coat, apron and belt, 4 hat, scarf and goggles.
        layer: u8,
    },
}

/// The light of a lamp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    /// Its colour as a screen has it.
    pub colour: [u8; 3],
    /// How far it reaches.
    pub radius: f32,
    /// Whether it goes on and off by itself.
    pub flickers: bool,
    /// Whether it burns at all. A third of the lamps of the town are dead.
    pub burns: bool,
}

/// What grows, or once grew.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    /// Grass and weeds that stand on the land by the thousand, or one tree or bush that is placed.
    pub sown: bool,
    /// How far its upper end goes in a wind of 10 metres a second.
    pub gives: f32,
    /// Whether it grows on the gravel below the cliffs as well as on the scrub, when it is sown.
    pub on_gravel: bool,
}

/// Some triangles with one surface.
///
/// The points, the directions and the places in the picture have the same number of entries, and so do the tints when there
/// are any. A triangle goes round against the clock, seen from its front.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// What it is made of.
    pub surface: Surface,
    /// Its points.
    pub at: Vec<[f32; 3]>,
    /// Where the surface faces at each point, one long.
    pub normals: Vec<[f32; 3]>,
    /// Where each point is in the picture: 1 is a whole tile, to the right and down.
    pub uv: Vec<[f32; 2]>,
    /// Dirt and shade at each point, which the colour is multiplied with; the last number is how solid it is. Empty: white.
    /// A part that is not solid everywhere is a film: it is mixed with what is behind it.
    pub tint: Vec<[u8; 4]>,
    /// The numbers of the points of each triangle.
    pub triangles: Vec<[u32; 3]>,
    /// What moves its points, for what lies on a body.
    pub skin: Option<Skin>,
}

impl Part {
    /// Without a triangle yet.
    #[must_use]
    pub const fn new(surface: Surface) -> Self {
        Self {
            surface,
            at: Vec::new(),
            normals: Vec::new(),
            uv: Vec::new(),
            tint: Vec::new(),
            triangles: Vec::new(),
            skin: None,
        }
    }

    /// What is wrong with it, if something is: `write` refuses it then.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        let points = self.at.len();
        let lists = [
            ("normals", self.normals.len()),
            ("uv", self.uv.len()),
            (
                "tint",
                if self.tint.is_empty() {
                    points
                } else {
                    self.tint.len()
                },
            ),
            (
                "weights",
                self.skin.as_ref().map_or(points, |skin| skin.weights.len()),
            ),
        ];
        if let Some((name, count)) = lists.into_iter().find(|(_, count)| *count != points) {
            return Some(format!("{points} points and {count} {name}"));
        }
        if self.triangles.is_empty() {
            return Some("no triangle".to_owned());
        }
        let numbers = self.triangles.iter().flatten();
        if let Some(number) = numbers.max().filter(|number| **number as usize >= points) {
            return Some(format!("a triangle with point {number} of {points}"));
        }
        let all = self.at.iter().chain(&self.normals).flatten();
        if !all.chain(self.uv.iter().flatten()).all(|n| n.is_finite()) {
            return Some("a number that is none".to_owned());
        }
        let long = |n: &[f32; 3]| n.iter().map(|part| part * part).sum::<f32>();
        if self.normals.iter().any(|n| (long(n) - 1.0).abs() > 0.02) {
            return Some("a normal that is not one long".to_owned());
        }
        let skin = self.skin.as_ref()?;
        let sound = skin.weights.iter().all(|four| {
            let sum: f32 = four.iter().map(|(_, weight)| weight).sum();
            (sum - 1.0).abs() < 0.01
                && four
                    .iter()
                    .all(|(bone, weight)| *weight == 0.0 || usize::from(*bone) < skin.bones.len())
        });
        (!sound).then(|| "weights that are not 1 together, or a bone that is not there".to_owned())
    }
}

/// One order of `nvdev-materials`. Each different one is made once, however many parts have it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Surface {
    /// The material.
    pub kind: Material,
    /// From 0, cared for, to 1, a ruin.
    pub wear: f32,
    /// Another one gives other cracks and stains.
    pub seed: u32,
    /// The colour of the paint, the cloth or the brick. None: that of the material.
    pub colour: Option<[u8; 3]>,
    /// Whether it gives light, as a tube or a lit window does.
    pub glows: bool,
}

impl Surface {
    /// A material as worn as something in this state.
    #[must_use]
    pub const fn new(kind: Material, state: State) -> Self {
        Self {
            kind,
            wear: state.wear(),
            seed: 1,
            colour: None,
            glows: false,
        }
    }

    /// With this seed.
    #[must_use]
    pub const fn seed(self, seed: u32) -> Self {
        Self { seed, ..self }
    }

    /// In this colour.
    #[must_use]
    pub const fn colour(self, colour: [u8; 3]) -> Self {
        Self {
            colour: Some(colour),
            ..self
        }
    }

    /// Giving light.
    #[must_use]
    pub const fn glows(self) -> Self {
        Self {
            glows: true,
            ..self
        }
    }

    /// The place in the picture of a point that is so many metres to the right and down on the surface.
    #[must_use]
    pub const fn uv(&self, right: f32, down: f32) -> [f32; 2] {
        let [across, along] = self.kind.facts().metres;
        [right / across, down / along]
    }

    /// The order for its pictures, with so many pixels along the longer side.
    #[must_use]
    pub const fn order(&self, size: u32) -> Order {
        let order = Order::new(self.kind)
            .wear(self.wear)
            .seed(self.seed)
            .size(size);
        match self.colour {
            Some(colour) => order.colour(colour),
            None => order,
        }
    }
}

/// What moves the points of a part.
#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    /// The names of the bones: those of [`Body::bones`].
    pub bones: Vec<&'static str>,
    /// For each point four places in `bones` with their weights, which are 1 together.
    pub weights: Vec<[(u8, f32); 4]>,
}

/// What one bumps into.
#[derive(Debug, Clone, PartialEq)]
pub enum Solid {
    /// A box.
    Box {
        /// Its middle.
        centre: [f32; 3],
        /// Half of its sides.
        half: [f32; 3],
        /// Its turn about the axis that points up: see [`Frame::yaw`].
        yaw: f32,
    },
    /// The smallest shape without a hollow around these points.
    Hull(Vec<[f32; 3]>),
    /// Points and triangles, for stairs, a bent road or the land.
    Mesh(Vec<[f32; 3]>, Vec<[u32; 3]>),
}

impl Solid {
    /// What is wrong with it, if something is: `write` refuses it then.
    #[must_use]
    pub fn problem(&self) -> Option<String> {
        const MOST: usize = u16::MAX as usize;
        let (numbers, points): (&[f32], &[[f32; 3]]) = match self {
            Self::Box { half, yaw, .. } if half.iter().any(|n| *n < 0.0) || !yaw.is_finite() => {
                return Some("a solid box with a side or a turn that is none".to_owned());
            }
            Self::Box { centre, half, .. } => (centre, std::slice::from_ref(half)),
            Self::Hull(points) | Self::Mesh(points, _) => (&[], points),
        };
        if !numbers
            .iter()
            .chain(points.iter().flatten())
            .all(|n| n.is_finite())
        {
            return Some("a solid with a number that is none".to_owned());
        }
        if points.is_empty() {
            return Some("a solid without a point".to_owned());
        }
        let Self::Mesh(points, triangles) = self else {
            return None;
        };
        let [count, faces] = [points.len(), triangles.len()];
        if faces == 0 || count > MOST || faces > MOST {
            return Some(format!(
                "a solid mesh with {count} points and {faces} triangles"
            ));
        }
        let number = triangles.iter().flatten().max();
        let number = number.filter(|number| **number as usize >= count);
        number.map(|number| format!("a solid mesh with point {number} of {count}"))
    }
}

/// A place on a piece where something else belongs: `door`, `lamp`, `wire_0`, `seat`, `next`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Socket {
    /// What belongs there.
    pub name: &'static str,
    /// Where it is on the piece.
    pub at: Frame,
}

/// A place and a turn about the axis that points up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Frame {
    /// The place.
    pub at: [f32; 3],
    /// The turn in radians, against the clock when seen from above: 0 looks to the north, a quarter to the west.
    pub yaw: f32,
}

impl Frame {
    /// There, looking to the north.
    #[must_use]
    pub const fn at(x: f32, y: f32, z: f32) -> Self {
        Self {
            at: [x, y, z],
            yaw: 0.0,
        }
    }

    /// The same turned to this.
    #[must_use]
    pub const fn yaw(self, yaw: f32) -> Self {
        Self { yaw, ..self }
    }

    /// Where something is in the town that is at `inner` on a thing that stands here.
    #[must_use]
    pub fn on(&self, inner: Self) -> Self {
        let [x, y, z] = turned(inner.at, self.yaw);
        Self {
            at: [self.at[0] + x, self.at[1] + y, self.at[2] + z],
            yaw: self.yaw + inner.yaw,
        }
    }
}

/// A point turned about the axis that points up. The numbers are the same on every system.
#[must_use]
pub fn turned([x, y, z]: [f32; 3], yaw: f32) -> [f32; 3] {
    let [sine, cosine] = sine_and_cosine(yaw);
    [x * cosine + z * sine, y, z * cosine - x * sine]
}

/// The sine and the cosine of an angle in radians, with the same bits on every system: those of the standard library are not.
/// They are exact at the quarters, so a piece in a quarter turn stays on the grid.
#[must_use]
pub fn sine_and_cosine(angle: f32) -> [f32; 2] {
    use std::f64::consts::FRAC_PI_2;
    let quarters = (f64::from(angle) / FRAC_PI_2 * 1e6).round() / 1e6;
    let whole = quarters.round();
    let rest = (quarters - whole) * FRAC_PI_2;
    let square = rest * rest;
    let series = |mut term: f64, first: f64| {
        let (mut sum, mut number) = (term, first);
        for _ in 0..7 {
            term *= -square / (number * (number + 1.0));
            sum += term;
            number += 2.0;
        }
        sum
    };
    let (sine, cosine) = (series(rest, 2.0), series(1.0, 1.0));
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "one of 0, 1, 2 and 3"
    )]
    let quarter = whole.rem_euclid(4.0) as u8;
    let both = match quarter {
        0 => [sine, cosine],
        1 => [cosine, -sine],
        2 => [-sine, -cosine],
        _ => [-cosine, sine],
    };
    #[allow(clippy::cast_possible_truncation, reason = "less exact is enough")]
    both.map(|number| number as f32)
}

/// How the wind moves a piece.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sway {
    /// Cloth: what is as high as this point stays, and the rest swings.
    Cloth {
        /// Where it is fastened.
        fastened: [f32; 3],
    },
    /// It hangs from a point and swings as a whole.
    Hangs {
        /// The point.
        from: [f32; 3],
    },
    /// A wire or a line between two points: its middle swings.
    Line {
        /// The points.
        ends: [[f32; 3]; 2],
    },
}

/// Parts of a body that clothes take, as the bits of the field `biped_flags` of the layouts `armo.json` and `clot.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Covers(pub u32);

impl Covers {
    /// Nothing.
    pub const NONE: Self = Self(0);
    /// The head.
    pub const HEAD: Self = Self(1);
    /// The hair.
    pub const HAIR: Self = Self(1 << 1);
    /// The body from the neck to the feet. The format has no word for the legs alone.
    pub const UPPER_BODY: Self = Self(1 << 2);
    /// The left hand.
    pub const LEFT_HAND: Self = Self(1 << 3);
    /// The right hand.
    pub const RIGHT_HAND: Self = Self(1 << 4);
    /// The back, for a bag.
    pub const BACK: Self = Self(1 << 7);
    /// Around the neck.
    pub const NECKLACE: Self = Self(1 << 8);
    /// Around the head.
    pub const HEADBAND: Self = Self(1 << 9);
    /// On the head.
    pub const HAT: Self = Self(1 << 10);
    /// Glasses.
    pub const EYE_GLASSES: Self = Self(1 << 11);
    /// Before the face.
    pub const MASK: Self = Self(1 << 14);
    /// Something over the body.
    pub const OVER_1: Self = Self(1 << 17);
    /// Something else over the body.
    pub const OVER_2: Self = Self(1 << 18);
    /// A third thing over the body.
    pub const OVER_3: Self = Self(1 << 19);

    /// Both.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether it has all of the other one.
    #[must_use]
    pub const fn has(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether the two have something in common, so that nobody can wear both.
    #[must_use]
    pub const fn meets(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

/// What a kit may cost in the worst view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// Triangles.
    pub triangles: u32,
    /// Objects that are drawn.
    pub drawn: u32,
    /// Its pictures in the memory of the card.
    pub texture_mib: u32,
}

/// Somebody who lives in the town.
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    /// The name.
    pub name: &'static str,
    /// The race, by its editor id.
    pub race: &'static str,
    /// A woman.
    pub female: bool,
    /// In years.
    pub age: f32,
    /// From 0, thin, to 1, heavy.
    pub weight: f32,
    /// The face.
    pub face: Face,
    /// The piece of the hair.
    pub hair: &'static str,
    /// The colour of the hair.
    pub hair_colour: [u8; 3],
    /// The piece of the eyes.
    pub eyes: &'static str,
    /// The pieces of the clothes.
    pub wears: Vec<&'static str>,
    /// What the person is doing.
    pub does: Does,
}

/// How far a face goes along each shape and colour that the head has: 50, 30 and 50 numbers, as the layout `npc_.json` says.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    /// Shapes that are the same on both sides: [`Face::SHAPES`].
    pub shape: Vec<f32>,
    /// Shapes that differ between the sides: [`Face::UNEVEN`].
    pub shape_uneven: Vec<f32>,
    /// Colours of the skin: [`Face::COLOURS`].
    pub colour: Vec<f32>,
}

impl Face {
    /// How many shapes are the same on both sides.
    pub const SHAPES: usize = 50;
    /// How many shapes differ between the sides.
    pub const UNEVEN: usize = 30;
    /// How many colours there are.
    pub const COLOURS: usize = 50;
}

impl Default for Face {
    /// The face of the head as it is.
    fn default() -> Self {
        Self {
            shape: vec![0.0; Self::SHAPES],
            shape_uneven: vec![0.0; Self::UNEVEN],
            colour: vec![0.0; Self::COLOURS],
        }
    }
}

/// What somebody is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Does {
    /// Stands with the weight on one leg.
    Stands,
    /// Sits on what is there.
    Sits,
    /// Leans against what is behind.
    Leans,
    /// Goes to a place and back.
    Walks {
        /// To the east and to the south.
        to: [f32; 2],
    },
    /// Works with the hands.
    Works,
}

/// Who can make bodies: the kit `people`, or the stand-in of [`With::plain`].
pub trait Bodies: Sync {
    /// The body of a man or a woman; the weight goes from 0, thin, to 1, heavy.
    fn body(&self, female: bool, weight: f32) -> Body;
}

/// A bone at rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bone {
    /// Its name.
    pub name: &'static str,
    /// The number of the bone that it hangs on. The first one hangs on none.
    pub on: Option<u8>,
    /// Where it begins, in the space of the body.
    pub at: [f32; 3],
}

/// A body as clothes see it: it stands on the ground at 0, 0, looks along -Z and has its arms down.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    /// Its skin, with the weights of the bones.
    pub surface: Part,
    /// Its bones, each after the one that it hangs on, in the order of [`Skin::bones`].
    pub bones: Vec<Bone>,
}

impl Body {
    /// The numbers of the triangles that lie below clothes with this cover, so that nobody has to draw them. An edge of
    /// skin stays at the neck and at the wrists.
    #[must_use]
    pub fn covered(&self, by: Covers) -> Vec<u32> {
        let Some(skin) = &self.surface.skin else {
            return Vec::new();
        };
        let slot = |point: u32| {
            let four = &skin.weights[point as usize];
            let first = four.iter().copied();
            let (bone, _) = first.fold((0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
            slot_of(skin.bones[usize::from(bone)])
        };
        let hidden = self.surface.triangles.iter().zip(0..);
        let hidden = hidden.filter(|(corners, _)| {
            corners
                .iter()
                .all(|one| slot(*one).is_some_and(|slot| by.has(slot)))
        });
        hidden.map(|(_, number)| number).collect()
    }

    /// The weights of the skin that is nearest to a point, for clothes that lie over it.
    #[must_use]
    pub fn weights_at(&self, point: [f32; 3]) -> [(u8, f32); 4] {
        let Some(skin) = &self.surface.skin else {
            return [(0, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)];
        };
        let far = |at: &[f32; 3]| (0..3).map(|n| (at[n] - point[n]).powi(2)).sum::<f32>();
        // The mean of the three nearest points, each as much as it is near, so that cloth does not follow single corners.
        let mut near = [(f32::MAX, 0); 3];
        for (number, at) in self.surface.at.iter().enumerate() {
            let one = (far(at), number);
            if one.0 < near[2].0 {
                near[2] = one;
                near.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
        }
        let mut sums: Vec<(u8, f32)> = Vec::new();
        for (distance, number) in near
            .into_iter()
            .filter(|(distance, _)| *distance < f32::MAX)
        {
            for (bone, weight) in skin.weights[number] {
                let weight = weight / (distance + 1e-6);
                match sums.iter_mut().find(|(other, _)| *other == bone) {
                    Some((_, sum)) => *sum += weight,
                    None => sums.push((bone, weight)),
                }
            }
        }
        sums.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        sums.resize(4, (0, 0.0));
        let all: f32 = sums.iter().map(|(_, weight)| weight).sum();
        std::array::from_fn(|n| (sums[n].0, sums[n].1 / all))
    }
}

/// Which slot a bone belongs to, by its name. No clothes hide the neck.
fn slot_of(bone: &str) -> Option<Covers> {
    match bone {
        bone if bone.contains("Head") => Some(Covers::HEAD),
        bone if bone.contains("Neck") => None,
        bone if bone.contains("Left Hand") => Some(Covers::LEFT_HAND),
        bone if bone.contains("Right Hand") => Some(Covers::RIGHT_HAND),
        _ => Some(Covers::UPPER_BODY),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_gives_its_files_and_its_editor_id() {
        let name = Name::new("houses", "wall_2_window", State::Worn);
        assert_eq!(name.file(), r"meshes\town\houses\wall_2_window_worn.nif");
        assert_eq!(
            name.far_file(),
            r"meshes\town\houses\wall_2_window_worn_far.nif"
        );
        assert_eq!(name.editor_id(), "TownHousesWall2WindowWorn");
    }

    #[test]
    fn a_quarter_turn_is_exact_and_the_rest_is_near() {
        use std::f32::consts::{FRAC_PI_2, PI};
        assert_eq!(turned([1.0, 2.0, 0.0], FRAC_PI_2), [0.0, 2.0, -1.0]);
        assert_eq!(turned([1.0, 2.0, 0.0], PI), [-1.0, 2.0, 0.0]);
        assert_eq!(turned([1.0, 2.0, 3.0], 0.0), [1.0, 2.0, 3.0]);
        for step in -40_i8..40 {
            let angle = f32::from(step) * 0.21;
            let [sine, cosine] = sine_and_cosine(angle);
            assert!((sine - angle.sin()).abs() < 2e-6, "{angle}");
            assert!((cosine - angle.cos()).abs() < 2e-6, "{angle}");
        }
    }

    #[test]
    fn a_thing_on_a_turned_thing_is_where_it_belongs() {
        let house = Frame::at(10.0, 0.5, 20.0).yaw(std::f32::consts::PI);
        let door = house.on(Frame::at(2.0, 1.0, -3.0));
        assert_eq!(door.at, [8.0, 1.5, 23.0]);
    }

    #[test]
    fn a_solid_with_something_wrong_says_what() {
        let said = |solid: Solid| solid.problem().unwrap_or_default();
        let mesh = |count: usize, faces: usize, last: u32| {
            said(Solid::Mesh(
                vec![[0.0; 3]; count],
                vec![[0, 1, last]; faces],
            ))
        };
        assert_eq!(mesh(3, 1, 2), "");
        assert_eq!(mesh(3, 1, 3), "a solid mesh with point 3 of 3");
        assert_eq!(mesh(65_535, 65_535, 65_534), "");
        let many = "a solid mesh with 65536 points and 1 triangles";
        assert_eq!(mesh(65_536, 1, 2), many);
        let many = "a solid mesh with 3 points and 65536 triangles";
        assert_eq!(mesh(3, 65_536, 2), many);
        assert_eq!(mesh(3, 0, 2), "a solid mesh with 3 points and 0 triangles");

        let long = |half: f32, yaw: f32| {
            let half = [1.0, half, 1.0];
            let centre = [0.0; 3];
            said(Solid::Box { centre, half, yaw })
        };
        assert_eq!(long(1.0, 0.5), "");
        let side = "a solid box with a side or a turn that is none";
        assert_eq!(long(-1.0, 0.0), side);
        assert_eq!(long(1.0, f32::NAN), side);
        assert_eq!(long(f32::NAN, 0.0), "a solid with a number that is none");

        let hull = |points: Vec<[f32; 3]>| said(Solid::Hull(points));
        assert_eq!(hull(vec![[1.0; 3]]), "");
        assert_eq!(hull(Vec::new()), "a solid without a point");
        assert_eq!(
            hull(vec![[f32::INFINITY; 3]]),
            "a solid with a number that is none"
        );
    }

    #[test]
    fn a_part_with_something_wrong_says_what() {
        let sound = Part {
            at: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uv: vec![[0.0; 2]; 3],
            triangles: vec![[0, 1, 2]],
            ..Part::new(Surface::new(Material::Brick, State::Worn))
        };
        assert_eq!(sound.problem(), None);
        let wrong = |change: fn(&mut Part)| {
            let mut part = sound.clone();
            change(&mut part);
            part.problem().unwrap_or_default()
        };
        assert_eq!(wrong(|part| part.triangles.clear()), "no triangle");
        assert_eq!(
            wrong(|part| part.triangles[0][2] = 3),
            "a triangle with point 3 of 3"
        );
        assert_eq!(wrong(|part| part.uv.truncate(2)), "3 points and 2 uv");
        assert_eq!(
            wrong(|part| part.tint.push([255; 4])),
            "3 points and 1 tint"
        );
        assert_eq!(
            wrong(|part| part.at[0][1] = f32::NAN),
            "a number that is none"
        );
        assert_eq!(
            wrong(|part| part.normals[1] = [0.0; 3]),
            "a normal that is not one long"
        );
        let skin = |bone: u8| {
            Some(Skin {
                bones: vec!["Hip"],
                weights: vec![[(bone, 1.0), (0, 0.0), (0, 0.0), (0, 0.0)]; 3],
            })
        };
        let mut part = sound.clone();
        part.skin = skin(0);
        assert_eq!(part.problem(), None);
        part.skin = skin(1);
        assert!(part.problem().is_some());
    }

    #[test]
    fn clothes_hide_what_lies_below_them_and_move_as_it_does() {
        let body = With::plain().bodies.body(false, 0.5);
        assert_eq!(body.surface.problem(), None);
        assert_eq!(body.covered(Covers::NONE), Vec::<u32>::new());
        let all = body.surface.triangles.len();
        let below = body.covered(Covers::UPPER_BODY).len();
        assert!(below > all / 3 && below < all, "{below} of {all}");

        let bone = |name: &str| {
            let found = body.bones.iter().position(|bone| bone.name == name);
            u8::try_from(found.expect("the bone is there")).expect("there are few bones")
        };
        let [first, ..] = body.weights_at([0.0, 1.7, -0.2]);
        assert_eq!(first.0, bone("Head"));
        let sum: f32 = body
            .weights_at([0.1, 0.5, 0.0])
            .iter()
            .map(|(_, weight)| weight)
            .sum();
        assert!((sum - 1.0).abs() < 1e-5);
    }

    #[test]
    fn covers_say_what_can_be_worn_together() {
        let coat = Covers::OVER_1.and(Covers::BACK);
        assert!(coat.has(Covers::BACK) && !coat.has(Covers::HAT));
        assert!(coat.meets(Covers::OVER_1) && !coat.meets(Covers::UPPER_BODY));
    }
}
