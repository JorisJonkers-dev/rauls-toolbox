// SPDX-License-Identifier: GPL-3.0-only
//! What the sections of a tree mean.
//!
//! The types below are the table of what is described: each field has the number of its section in front of it. Shares are
//! from 0 to 1 where the program that made the trees shows per cent. An `Option` is a section that older files do not
//! have (C5).
//!
//! What is described of most sections is the name that the program shows for it. How exactly a tree grows from the
//! numbers is not: the words here say what such a name means and no more (C9).

use crate::curve::Curve;
use crate::fields::{Block, Fields, Of, Rest, blocks, split};
use crate::section::{self, Section};
use crate::{Result, TreeError};

/// A section that is in the file and in none of the fields: its meaning is not described, it is where it should not be, or
/// it says a second time what can be said only once. The first one counts then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftOut {
    /// Its number.
    pub number: u32,
    /// Where it starts in the file.
    pub at: usize,
}

impl From<Section> for LeftOut {
    fn from(section: Section) -> Self {
        let Section { number, at, .. } = section;
        Self { number, at }
    }
}

/// The description of a tree, with everything in it that has no meaning yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tree {
    /// How the tree grows and looks.
    pub parts: Parts,
    /// What is not in [`Self::parts`]. Every file has some of these.
    pub left_out: Vec<LeftOut>,
}

impl Tree {
    /// Reads a whole file.
    ///
    /// # Errors
    /// When the bytes are no such file or are damaged, or when something is missing that every tree has. The error says
    /// where.
    pub fn read(bytes: &[u8]) -> Result<Self> {
        Self::of(section::read(bytes)?)
    }

    /// The same for sections that are read already. How many there are of each is not compared again with what the file
    /// says, except for the pictures.
    ///
    /// # Errors
    /// As [`Self::read`].
    pub fn of(sections: Vec<Section>) -> Result<Self> {
        let mut left_out = Vec::new();
        let parts = Parts::fields(sections, (0, 0), &mut left_out)?;
        Ok(Self { parts, left_out })
    }
}

/// The number of something else in the file, as it stands there. It may be the number of nothing, so it is not given out:
/// [`LeafMesh::triangles`] and [`LeafMeshes::of`] look for what it names.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Number(pub(crate) i32);

impl Number {
    /// The thing with this number, when they are counted from 0 (C12).
    fn of<T>(self, things: &[T]) -> Option<(usize, &T)> {
        let place = usize::try_from(self.0).ok()?;
        Some((place, things.get(place)?))
    }
}

/// One thing after the other, in the order of the file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Each<T>(pub Vec<T>);

impl<T: Fields> Of for Each<T> {
    fn of(section: Section, rest: &mut Rest) -> Result<Self> {
        let block = (section.number, section.at);
        let parts = split(section.inside).into_iter();
        let parts = parts.map(|part| T::fields(part, block, rest));
        parts.collect::<Result<_>>().map(Self)
    }
}

blocks! {
    /// All parts of a tree.
    Parts {
        /// The trunk, the branches and the leaves.
        1000 growth: Growth,
        /// How it is lit.
        8000 light: Light,
        /// How it gets simpler with the distance.
        9000 detail: Detail,
        /// Where leaves, fronds and pictures of the whole tree are in the picture that they share.
        10000 shared_picture: Pieces,
        /// Which branches the wind moves.
        11000 wind: Wind,
        /// Its solid parts.
        12000 solids: Option<Solids>,
        /// Leaves like those of a palm.
        13000 fronds: Fronds,
        /// How the bark goes round each level.
        15000 bark_turns: Each<BarkTurn>,
        /// How each level gets wider at its foot.
        16000 flares: Option<Each<Flare>>,
        /// The number for chance of the flares.
        16013 flare_seed: Option<i32>,
        /// The share of the way over which leaves change from one detail to the next, halved.
        16014 leaf_transition: Option<f32>,
        /// The shadow that the tree throws on itself.
        18000 own_shadow: Option<OwnShadow>,
        /// The file of the picture that leaves and fronds share.
        20000 shared_file: Option<SharedFile>,
        /// How much the leaves nod in the wind.
        21000 leaf_rock: Option<f32>,
        /// How much the leaves tremble in the wind.
        21001 leaf_rustle: Option<f32>,
        /// Whether higher levels bend along.
        22000 bends_on: Option<bool>,
        /// Where fronds grow.
        25000 frond_rules: Option<FrondRules>,
        /// How rough each level is.
        26000 surfaces: Option<Surfaces>,
        /// The ground that branches do not go through.
        27000 floor: Option<Floor>,
        /// How the light goes over the leaves.
        28000 leaf_light: Option<LeafLight>,
        /// Clusters of branches.
        29000 cluster: Option<Cluster>,
        /// How strong each kind of light is.
        30000 light_strengths: Option<LightStrengths>,
        /// The roots.
        40000 roots: Option<Roots>,
        /// How each picture of each level lies on it: the seven of the first level, then those of the next.
        50000 picture_places: Option<PicturePlaces>,
        /// The files of all pictures.
        60000 pictures: Option<Pictures>,
        /// Leaves that are meshes.
        71000 leaf_meshes: Option<LeafMeshes>,
        /// Which leaf has which mesh.
        72000 leaf_forms: Option<LeafForms>,
        /// The way that each capsule of [`Self::solids`] points, in the same order.
        73000 capsule_turns: Option<CapsuleTurns>,
        /// How the whole tree is turned.
        74000 turn: Option<Turn>,
        /// How branches and fronds fade with the distance.
        75000 fading: Option<Fading>,
    }

    /// The trunk, the branches and the leaves.
    Growth {
        /// The wood.
        1002 wood: Wood,
        /// The leaves.
        1004 leaves: Leaves,
    }

    /// The whole tree and its levels.
    Wood {
        /// The file of the picture of the bark.
        2000 bark: String,
        /// The distance from which the tree is as simple as it gets.
        2001 far: f32,
        /// The distance up to which it is whole.
        2003 near: f32,
        /// In older files only. Its meaning is not described.
        2004 older: Option<i32>,
        /// The number for chance.
        2005 seed: i32,
        /// How high the tree is.
        2006 size: f32,
        /// How far chance may move that.
        2007 size_variance: f32,
        /// The levels, the trunk first.
        1014 levels: Levels,
    }

    /// The levels of a tree.
    Levels {
        /// The trunk, the branches on it, the branches on those, and at last the leaves. A palm has one for its fronds.
        1016 list: Vec<Level>,
    }

    /// One level of a tree. For the leaves only some of the fields have a meaning.
    Level {
        /// How crooked a branch is.
        6000 disturbance: Curve,
        /// How much it is drawn down, or up below 0.
        6001 gravity: Curve,
        /// How easily the wind bends it.
        6002 flexibility: Curve,
        /// The same along the branch.
        6003 flexibility_along: Curve,
        /// How long it is. For leaves: how far they are from their branch.
        6004 length: Curve,
        /// How thick it is.
        6005 radius: Curve,
        /// The same along the branch.
        6006 radius_along: Curve,
        /// The angle to the branch that it grows from, in degrees.
        6007 start_angle: Curve,
        /// How many corners a cut through it has.
        6008 sides: i32,
        /// Of how many pieces it is made along its length.
        6009 pieces: i32,
        /// Where on it the first of the next level grows.
        6010 next_first: f32,
        /// Where on it the last of the next level grows.
        6011 next_last: f32,
        /// How many of the next level grow on it.
        6012 next_count: f32,
        /// How often the picture goes round it.
        6013 tiles_round: f32,
        /// How often the picture goes along it.
        6014 tiles_along: f32,
        /// Whether the number round it is one for the whole branch, not for a length.
        6015 tiles_round_whole: bool,
        /// The same along it.
        6016 tiles_along_whole: bool,
        /// How much it is drawn down along the branch.
        6017 gravity_along: Curve,
    }

    /// The leaves.
    Leaves {
        /// How far out blossoms start.
        3000 blossom_from: f32,
        /// On how many levels from the outside there are blossoms.
        3001 blossom_depth: i32,
        /// Which share of the leaves is blossoms there.
        3002 blossom_share: f32,
        /// How far leaves may be in each other.
        3007 tolerance: f32,
        /// What leaves keep clear of: 0 nothing, 1 their branch, 2 the tree.
        3008 keeps_clear: i32,
        /// Whether inner leaves are darker.
        3009 darker_inside: bool,
        /// How much.
        3010 darker_by: f32,
        /// The kinds of leaf.
        1009 kinds: LeafKinds,
    }

    /// The kinds of leaf.
    LeafKinds {
        /// One for each picture.
        1007 list: Vec<LeafKind>,
    }

    /// One kind of leaf.
    LeafKind {
        /// Whether it is a blossom.
        4000 blossom: bool,
        /// The colour that its picture is multiplied by: red, green, blue.
        4001 colour: [f32; 3],
        /// How far chance may turn it.
        4002 turn_variance: f32,
        /// The file of its picture.
        4003 picture: String,
        /// The point of the picture that is on the branch.
        4004 origin: [f32; 3],
        /// How wide and how high it is.
        4005 size: [f32; 3],
    }

    /// How a tree is lit.
    Light {
        /// 0 when the light on the branches changes, 1 when it is worked out once.
        8002 branches_static: i32,
        /// The branches: what they throw back, the light that is everywhere, gloss and own light, each as red, green and
        /// blue; then how sharp the gloss is.
        8003 branches: [f32; 13],
        /// As for the branches.
        8004 leaves_static: i32,
        /// As for the branches.
        8005 leaves: [f32; 13],
        /// How much chance changes the light of a leaf.
        8006 leaf_adjust: f32,
        /// Bit 0: uses the lamps. Bit 1: works out shadows.
        8007 leaf_style: i32,
        /// As for the branches.
        8008 fronds_static: i32,
        /// As for the branches.
        8009 fronds: [f32; 13],
    }

    /// How a tree gets simpler with the distance.
    Detail {
        /// How leaves change from one detail to the next: 0 at once, 1 softly, 3 never.
        9002 transition: i32,
        /// How far around a leaf others are taken together.
        9003 leaf_radius: f32,
        /// How that goes on with the detail.
        9004 leaf_exponent: f32,
        /// How much larger leaves get when there are fewer.
        9009 leaf_growth: f32,
        /// The steps.
        9005 steps: Steps,
    }

    /// The steps of detail.
    Steps {
        /// How many there are for the branches.
        9007 branch_steps: i32,
        /// The share of the wood that is left in the last step.
        9008 branch_least: f32,
        /// The share of the leaves that is left out from one step to the next.
        9010 leaf_reduction: f32,
        /// How many steps there are for the leaves.
        9011 leaf_steps: i32,
        /// The share of the wood that is there in the first step.
        9012 branch_most: f32,
        /// How much chance has a part in which branches stay.
        9013 branch_fuzziness: f32,
        /// The share of the branches that stays in any case.
        9014 branch_retention: f32,
    }

    /// Pieces of a picture. Each is four corners of two numbers.
    Pieces {
        /// One for each kind of leaf.
        10002 leaves: Each<[f32; 8]>,
        /// The tree as a whole, seen from all around.
        10003 all_around: Each<[f32; 8]>,
        /// One for each kind of frond.
        10004 fronds: Each<[f32; 8]>,
    }

    /// Which branches the wind moves.
    Wind {
        /// The first level that it moves.
        11002 from_level: i32,
    }

    /// Leaves like those of a palm.
    Fronds {
        /// The level that they grow on.
        13002 level: i32,
        /// 0 for flat blades, 1 for a profile that is drawn along the branch.
        13003 form: i32,
        /// How many blades each has.
        13004 blades: i32,
        /// The profile.
        13005 profile: Curve,
        /// How many points the profile gets.
        13006 profile_points: i32,
        /// Whether there are any.
        13007 enabled: bool,
        /// How many steps of detail there are.
        13009 steps: i32,
        /// The share that is there in the first step.
        13010 most: f32,
        /// The share that is left in the last step.
        13011 least: f32,
        /// How much chance has a part in which of them stay.
        13012 fuzziness: f32,
        /// The share that stays in any case.
        13013 retention: f32,
        /// The least number of pieces along the length.
        14007 least_pieces: i32,
        /// The least number of points of the profile.
        14008 least_points: i32,
        /// The kinds of frond.
        14000 kinds: Vec<FrondKind>,
    }

    /// One kind of frond.
    FrondKind {
        /// The file of its picture.
        14002 picture: String,
        /// How large it is.
        14004 size: f32,
        /// The least angle that it is turned by.
        14005 least_angle: f32,
        /// The largest angle that it is turned by.
        14006 most_angle: f32,
    }

    /// How the bark goes round a level.
    BarkTurn {
        /// Whether each branch starts elsewhere on the picture.
        15002 random_start: bool,
        /// How often the picture turns round the branch along its length.
        15003 twist: f32,
    }

    /// How a level gets wider at its foot.
    Flare {
        /// How close together the pieces are at the foot.
        16002 packing: f32,
        /// How many flares there are.
        16003 count: i32,
        /// How evenly they are spread.
        16004 balance: f32,
        /// How wide each of them is.
        16005 influence: f32,
        /// How far chance may move that.
        16006 influence_variance: f32,
        /// How their form falls off to the sides.
        16007 radial_exponent: f32,
        /// How far they stand out.
        16008 radial_distance: f32,
        /// How far chance may move that.
        16009 radial_distance_variance: f32,
        /// How far up they go.
        16010 length_distance: f32,
        /// How far chance may move that.
        16011 length_distance_variance: f32,
        /// How their form falls off to the top.
        16012 length_exponent: f32,
    }

    /// The shadow that a tree throws on itself.
    OwnShadow {
        /// The file of its picture.
        18005 picture: String,
    }

    /// The picture that leaves and fronds share.
    SharedFile {
        /// Its name.
        20002 picture: String,
    }

    /// Where fronds grow.
    FrondRules {
        /// How far out they start.
        25002 from: f32,
        /// On how many levels.
        25003 depth: i32,
        /// What is above that: 0 fronds, 1 branches without them, 2 nothing.
        25004 above: i32,
        /// What is below that, with the same numbers.
        25005 below: i32,
        /// Of how many pieces each is made.
        25006 pieces: i32,
        /// Whether that number counts.
        25007 own_pieces: bool,
    }

    /// How rough each level is.
    Surfaces {
        /// One for each level.
        26002 list: Vec<Surface>,
    }

    /// How rough a level is, and how it forks. The forks and [`Self::next_along`] of the first branches are at the trunk.
    Surface {
        /// How rough it is.
        26004 roughness: f32,
        /// The share of the pieces along the length that the last step of detail keeps.
        26005 keeps_pieces: f32,
        /// The share of the corners round it that the last step of detail keeps.
        26006 keeps_sides: f32,
        /// How far out branches grow.
        26007 from: f32,
        /// On how many levels.
        26008 depth: i32,
        /// Whether it forks.
        26009 forks: bool,
        /// Which of the two arms is the larger one.
        26010 fork_bias: f32,
        /// The angle of the arms.
        26011 fork_angle: f32,
        /// How often it forks.
        26012 fork_limit: i32,
        /// The form of a cut through it.
        26013 cut: Curve,
        /// How the light is bent at the seam, over the way round.
        26014 seam_normals: Curve,
        /// How often the roughness changes along it.
        26015 along_frequency: f32,
        /// How often the roughness changes round it.
        26016 round_frequency: f32,
        /// How far chance may move the roughness.
        26017 roughness_variance: f32,
        /// The roughness along it.
        26018 roughness_along: Curve,
        /// How many branches grow where along it.
        26019 next_along: Curve,
        /// How the light is bent at the seam along it. A trunk has none.
        26020 seam_bias: Option<Curve>,
        /// How gnarled it is.
        26021 gnarl: f32,
        /// The same along it.
        26022 gnarl_along: Curve,
        /// Whether all branches are rough in the same way. A trunk has none.
        26023 alike: Option<bool>,
    }

    /// The ground that branches do not go through.
    Floor {
        /// Whether there is one.
        27002 enabled: bool,
        /// How high it is.
        27003 height: f32,
        /// The first level that it holds up.
        27004 level: i32,
        /// How softly branches bend away.
        27005 exponent: f32,
        /// One less the share that bends.
        27006 bias: f32,
    }

    /// How the light goes over the leaves.
    LeafLight {
        /// Whether all leaves are lit as one ball.
        28002 smooth: bool,
        /// How much.
        28003 smoothness: f32,
        /// On how many levels inner leaves are darker.
        28004 darker_depth: i32,
    }

    /// Clusters of branches.
    Cluster {
        /// The first level with branches that can be seen.
        29002 first_seen: i32,
    }

    /// How strong each kind of light is.
    LightStrengths {
        /// On branches.
        30002 branches: f32,
        /// On fronds.
        30003 fronds: f32,
        /// On leaves.
        30004 leaves: f32,
        /// On all of them.
        30005 all: f32,
        /// The light that is everywhere.
        30006 ambient: f32,
        /// The dark side of the tree as a picture.
        30007 picture_dark: f32,
        /// The light that is everywhere on the tree as a picture.
        30008 picture_ambient: f32,
        /// The bright side of the tree as a picture.
        30009 picture_bright: f32,
    }

    /// The roots.
    Roots {
        /// The level that they grow like.
        40002 level: i32,
        /// Where the first one grows.
        40003 first: f32,
        /// Where the last one grows.
        40004 last: f32,
        /// How many there are.
        40005 count: f32,
        /// How they grow.
        40006 growth: RootGrowth,
        /// What the other levels have in the blocks 15000, 16000 and 26000.
        40007 surface: RootSurface,
    }

    /// How roots grow.
    RootGrowth {
        /// As a level of the tree.
        1016 level: Level,
    }

    /// How the pictures lie on the levels.
    PicturePlaces {
        /// Seven for each level, in the order of [`Layers`].
        50002 list: Vec<PicturePlace>,
    }

    /// How one picture lies on one level.
    PicturePlace {
        /// How often it goes round.
        50004 tiles_round: f32,
        /// How often it goes along.
        50005 tiles_along: f32,
        /// Whether the number round is one for the whole branch, not for a length.
        50006 tiles_round_whole: bool,
        /// The same along.
        50007 tiles_along_whole: bool,
        /// How often it turns round the branch along its length.
        50008 twist: f32,
        /// Whether each branch starts elsewhere on it.
        50009 random_start: bool,
        /// How far it is moved along.
        50010 along_offset: f32,
        /// Whether it ends at its left and right side.
        50011 clamp_round: bool,
        /// Whether it ends at its bottom and top.
        50012 clamp_along: bool,
        /// The left side of the part that is used.
        50013 left: f32,
        /// The right side of it.
        50014 right: f32,
        /// The bottom of it.
        50015 bottom: f32,
        /// The top of it.
        50016 top: f32,
        /// How far it is moved round.
        50017 round_offset: f32,
        /// Whether it lies as the first picture of the level.
        50018 as_first: bool,
    }

    /// The files of the pictures of one thing. An empty name is none.
    Layers {
        /// Its colours.
        70002 colours: String,
        /// Small detail over them.
        70003 detail: String,
        /// Which way the surface looks.
        70004 normals: String,
        /// How high the surface is.
        70005 heights: String,
        /// How it shines.
        70006 gloss: String,
        /// Free for a game.
        70007 own_1: String,
        /// Free for a game.
        70008 own_2: String,
    }

    /// Leaves that are meshes.
    LeafMeshes {
        /// One for each mesh.
        71002 list: Vec<LeafMesh>,
    }

    /// The mesh of a leaf.
    LeafMesh {
        /// Its name.
        71003 name: String,
        /// Its vertices.
        71005 vertices: Vec<LeafVertex>,
        /// Three vertices for each triangle. [`Self::triangles`] says which.
        71013 corners: Vec<Number>,
    }

    /// One vertex of the mesh of a leaf.
    LeafVertex {
        /// Where it is.
        71006 place: [f32; 3],
        /// Which way the surface looks there.
        71007 normal: [f32; 3],
        /// The way of the picture to the right.
        71008 tangent: [f32; 3],
        /// The way of the picture up.
        71009 binormal: [f32; 3],
        /// The point of the picture.
        71010 texture: [f32; 2],
    }

    /// Which leaf has which mesh.
    LeafForms {
        /// One for each kind of leaf.
        7000 list: Vec<LeafForm>,
    }

    /// The form of one kind of leaf.
    LeafForm {
        /// Whether it is a mesh.
        72001 is_mesh: bool,
        /// Which one. [`LeafMeshes::of`] finds it.
        72003 mesh: Number,
        /// How much it hangs down.
        72005 hang: f32,
        /// How it is turned.
        72006 turn: f32,
    }

    /// The way that capsules point.
    CapsuleTurns {
        /// One for each capsule.
        73002 list: Vec<CapsuleTurn>,
    }

    /// The way that a capsule points. Turned by 60 round z it stands upright.
    CapsuleTurn {
        /// Round x, in degrees.
        73004 x: f32,
        /// Round y, in degrees.
        73005 y: f32,
        /// Round z, in degrees.
        73006 z: f32,
    }

    /// How a tree is turned.
    Turn {
        /// The angle, in degrees.
        74002 angle: f32,
    }

    /// How branches and fronds fade with the distance.
    Fading {
        /// Over which distance branches do.
        75002 branches: f32,
        /// Over which distance fronds do.
        75003 fronds: f32,
        /// Whether fronds with a profile do too.
        75004 profiles: bool,
        /// The share of the way over which the tree becomes a picture, halved.
        75005 picture_transition: f32,
    }
}

impl LeafMesh {
    /// The places in [`Self::vertices`] of the three corners of each triangle. None when a corner is a vertex that is not
    /// there, or the last triangle has fewer than three.
    #[must_use]
    pub fn triangles(&self) -> Option<Vec<[usize; 3]>> {
        let (triangles, []) = self.corners.as_chunks::<3>() else {
            return None;
        };
        let place = |corner: Number| Some(corner.of(&self.vertices)?.0);
        let triangles = triangles.iter();
        let triangles = triangles.map(|&[a, b, c]| Some([place(a)?, place(b)?, place(c)?]));
        triangles.collect()
    }
}

impl LeafMeshes {
    /// The mesh of a kind of leaf. None when the leaf is flat or names a mesh that is not there.
    #[must_use]
    pub fn of(&self, form: &LeafForm) -> Option<&LeafMesh> {
        let named = form.mesh.of(&self.list).filter(|_| form.is_mesh);
        named.map(|(_, mesh)| mesh)
    }
}

/// The solid parts of a tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Solids(pub Vec<Solid>);

/// One solid part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Solid {
    /// A ball.
    Ball {
        /// Its middle.
        place: [f32; 3],
        /// Its radius.
        radius: f32,
    },
    /// A capsule. [`CapsuleTurn`] says where it points.
    Capsule {
        /// Where it is.
        place: [f32; 3],
        /// Its radius.
        radius: f32,
        /// How long it is.
        length: f32,
    },
    /// A box between two corners.
    Cuboid([[f32; 3]; 2]),
}

impl Of for Solids {
    fn of(section: Section, rest: &mut Rest) -> Result<Self> {
        let mut list = Vec::new();
        for section in section.inside {
            list.push(match section.number {
                12002 => {
                    let [x, y, z, radius] = Of::of(section, rest)?;
                    let place = [x, y, z];
                    Solid::Ball { place, radius }
                }
                12003 => {
                    let [x, y, z, radius, length] = Of::of(section, rest)?;
                    let place = [x, y, z];
                    Solid::Capsule {
                        place,
                        radius,
                        length,
                    }
                }
                12004 => {
                    let [x, y, z, to_x, to_y, to_z] = Of::of(section, rest)?;
                    Solid::Cuboid([[x, y, z], [to_x, to_y, to_z]])
                }
                _ => {
                    rest.push(section.into());
                    continue;
                }
            });
        }
        Ok(Self(list))
    }
}

/// What the other levels have in blocks of their own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RootSurface {
    /// How the bark goes round them.
    pub bark_turn: BarkTurn,
    /// How they get wider at their foot.
    pub flare: Flare,
    /// How rough they are.
    pub surface: Surface,
}

impl Of for RootSurface {
    fn of(section: Section, rest: &mut Rest) -> Result<Self> {
        let block: Block = (section.number, section.at);
        let (bark_turn, others): (Vec<_>, Vec<_>) = section
            .inside
            .into_iter()
            .partition(|one| one.number / 1000 == 15);
        let (flare, surface): (Vec<_>, Vec<_>) =
            others.into_iter().partition(|one| one.number / 1000 == 16);
        Ok(Self {
            bark_turn: Fields::fields(bark_turn, block, rest)?,
            flare: Fields::fields(flare, block, rest)?,
            surface: Fields::fields(surface, block, rest)?,
        })
    }
}

/// The files of all pictures of a tree.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pictures {
    /// Of the trunk and the branches.
    pub bark: Vec<Layers>,
    /// Of each kind of leaf.
    pub leaves: Vec<Layers>,
    /// Of each kind of frond.
    pub fronds: Vec<Layers>,
    /// Of the picture that leaves and fronds share.
    pub shared: Vec<Layers>,
    /// Of the pictures of the whole tree, when they are in files of their own.
    pub all_around: Vec<Layers>,
    /// The file of the shadow that the tree throws on itself.
    pub own_shadow: Option<String>,
}

impl Of for Pictures {
    fn of(section: Section, rest: &mut Rest) -> Result<Self> {
        let mut lists: [Vec<Layers>; 5] = Default::default();
        let mut own_shadow = None;
        // Which list the next pictures are for, and how many leaves and fronds the file says there are.
        let mut list = 0;
        let mut said: Vec<(u32, i32, usize)> = Vec::new();
        for section in section.inside {
            let Section { number, at, .. } = section;
            match number {
                60002..=60005 => list = usize::try_from(number - 60002).unwrap_or(0),
                60009 => list = 4,
                60007 | 60008 => said.push((number, Of::of(section, rest)?, at)),
                60006 if own_shadow.is_none() => own_shadow = Some(Of::of(section, rest)?),
                70000 => lists[list].push(Of::of(section, rest)?),
                _ => rest.push(section.into()),
            }
        }
        for (number, said, at) in said {
            let found = lists[if number == 60007 { 1 } else { 2 }].len();
            if usize::try_from(said) != Ok(found) {
                return Err(TreeError::Disagree {
                    number,
                    said,
                    found,
                    at,
                });
            }
        }
        let [bark, leaves, fronds, shared, all_around] = lists;
        Ok(Self {
            bark,
            leaves,
            fronds,
            shared,
            all_around,
            own_shadow,
        })
    }
}
