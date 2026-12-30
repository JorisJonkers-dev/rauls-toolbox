// SPDX-License-Identifier: GPL-3.0-only
//! What the readers of `nvdata` make of the bytes of one file, in words of this program: the errors of the readers can
//! quote a file, so each becomes one of the reasons here.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::LazyLock;

use nvdata_bsa::lod_error::Error as ArchiveError;
use nvdata_dds::{BlockKind, DdsError, Layout, Sides, Texture, mip_count};
use nvdata_esm::Plugin;
use nvdata_esm::container::visit_records;
use nvdata_nif::figure::Figure;
use nvdata_nif::joints::JointedBones;
use nvdata_nif::model::{LeftOut, Model, ModelError, ModelPart, Why};
use nvdata_nif::motion::Motion;
use nvdata_nif::particles::{Particles, SystemKind};
use nvdata_nif::solid::SolidModel;
use nvdata_nif::{NifError, NifFile};
use nvdata_records::{Game, Schema};
use nvdata_testkit::game_data::RootKind;

use super::kinds::{self, Kind};
use super::{blocks, bones, menus_faces_trees as others, moving, particles};

pub const EMPTY: &str = "it has no bytes";
pub const UNREADABLE: &str = "it cannot be read from the disk";
pub const PANICKED: &str = "the reader panicked";
pub const TOO_LARGE: &str = "it is larger than any file that is read";
pub const CUT_OFF: &str = "it is cut off";
pub const OTHER_FORMAT: &str = "it is of another format";
const HIDDEN: &str = "the file hides it";
const NOTHING: &str = "there is nothing in it";

/// What was left out of a file that was read, by what it is and why, with how many times.
pub type Left = BTreeMap<(&'static str, &'static str), u64>;

/// How the parts of a model look and what its particles are, by what they have, with how many of them have it, or how a
/// texture is stored. Nothing of it was left out.
pub type Parts = BTreeMap<(&'static str, &'static str), u64>;

/// How far a reader got with a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// It was read, but for this, and its parts look so.
    Read(Left, Parts),
    /// Nothing of it was read.
    Refused(&'static str),
}

impl Outcome {
    pub const fn refused(why: &'static str) -> Self {
        Self::Refused(why)
    }

    fn of(result: Result<Left, &'static str>) -> Self {
        result.map_or_else(Self::Refused, |left| Self::Read(left, Parts::new()))
    }
}

/// Whether something was left out that nobody misses.
pub fn is_no_loss(why: &str) -> bool {
    [HIDDEN, NOTHING].contains(&why)
}

/// It gets the bytes of a file, its root and its name.
type Reader = fn(&[u8], RootKind, &str) -> Outcome;

/// The reader for files of this kind. The archives have none here: their index is read before.
pub fn of(kind: Kind) -> Option<Reader> {
    if kind == kinds::MENU {
        return Some(|bytes, _, _| Outcome::of(others::menu(bytes)));
    }
    Some(match kind.extension {
        "nif" => |bytes, _, name| match model(bytes, name) {
            Ok((left, parts)) => Outcome::Read(left, parts),
            Err(why) => Outcome::Refused(why),
        },
        "kf" => |bytes, _, _| Outcome::of(animation(bytes)),
        "dds" => |bytes, _, _| match texture(bytes) {
            Ok((left, rows)) => Outcome::Read(left, rows),
            Err(why) => Outcome::Refused(why),
        },
        "esm" | "esp" => |bytes, root, _| Outcome::of(plugin(bytes, root)),
        "egm" => |bytes, _, _| Outcome::of(others::face("egm", bytes)),
        "egt" => |bytes, _, _| Outcome::of(others::face("egt", bytes)),
        "tri" => |bytes, _, _| Outcome::of(others::face("tri", bytes)),
        "ctl" => |bytes, _, _| Outcome::of(others::face("ctl", bytes)),
        "spt" => |bytes, _, _| Outcome::of(others::tree(bytes)),
        "fnt" => |bytes, _, _| Outcome::of(others::font(bytes)),
        "tex" => |bytes, _, _| Outcome::of(others::letters(bytes)),
        _ => return None,
    })
}

/// Why the index of an archive does not read.
pub const fn archive_class(error: &ArchiveError) -> &'static str {
    match error {
        ArchiveError::NotAnArchive => OTHER_FORMAT,
        ArchiveError::UnsupportedVersion(_) => "it is of another version",
        ArchiveError::Unsupported(what) | ArchiveError::Malformed(what) => what,
        ArchiveError::Truncated { .. } => CUT_OFF,
        ArchiveError::TooLarge { .. } => TOO_LARGE,
        ArchiveError::Decompress => "it does not unpack",
        ArchiveError::Io(_) => UNREADABLE,
    }
}

/// Why a file does not come out of its archive.
pub const fn packed_class(error: &ArchiveError) -> &'static str {
    match error {
        ArchiveError::TooLarge { .. } => TOO_LARGE,
        ArchiveError::Io(_) => UNREADABLE,
        _ => "it does not come out of its archive",
    }
}

fn nif_class(error: &NifError) -> &'static str {
    match error {
        NifError::Truncated { .. } | NifError::BlocksOverrun { .. } => CUT_OFF,
        NifError::BadMagic => OTHER_FORMAT,
        NifError::UnsupportedVersion(_) | NifError::UnsupportedEndian(_) => {
            "it is of another version"
        }
        NifError::InBlock { error, .. } => nif_class(error),
        NifError::Inconsistent(what) => what,
        _ => "its blocks do not fit into it",
    }
}

fn model_class(error: &ModelError) -> &'static str {
    match error {
        ModelError::File(error) => nif_class(error),
        ModelError::LaterGame(_) => "it is of a later game",
        ModelError::Block { what, .. } => what,
    }
}

const fn why(why: Why) -> &'static str {
    match why {
        Why::Unknown => "no reader knows the type",
        Why::Skin => "bones move it",
        Why::Hidden => HIDDEN,
        Why::Empty => NOTHING,
        Why::Movement => "it makes a part move",
        Why::Physics => "it is solid",
        Why::Property => "it says how something looks",
        Why::Damaged => "it says how something looks or moves, and is damaged",
        Why::Broken(_) => "some of its triangles have a corner that is no number",
        Why::Ragdoll => "it is the body of a bone",
        Why::Region => "nothing bumps into it",
        Why::Joint => "it holds two bodies together",
        Why::Place => "it is mirrored or stretched",
        Why::Packed => "its points are packed in an unknown way",
        Why::Scale => "its tree has a scale",
    }
}

/// What several readers left out of the blocks of one file, each block once.
struct Blocks<'a> {
    file: &'a NifFile,
    told: HashSet<usize>,
    left: Left,
    /// Whether the particles were read. The other readers name a system of particles as something unknown.
    with_particles: bool,
}

impl<'a> Blocks<'a> {
    fn of(file: &'a NifFile) -> Self {
        Self {
            file,
            told: HashSet::new(),
            left: Left::new(),
            with_particles: false,
        }
    }

    fn kind(&self, block: usize) -> (&'static str, bool) {
        let index = usize::from(self.file.blocks[block].type_index);
        let kind = self.file.header.block_types.get(index);
        blocks::known(kind.map_or(b"", Vec::as_slice))
    }

    fn tell(&mut self, block: usize, why: &'static str) {
        if self.told.insert(block) {
            let (kind, _) = self.kind(block);
            *self.left.entry((kind, why)).or_insert(0) += 1;
        }
    }

    /// Takes what a reader left out, but for what another reader has.
    fn take(&mut self, left_out: &[LeftOut], another: &[Why]) {
        for one in left_out.iter().filter(|one| !another.contains(&one.why)) {
            let read = self.with_particles && one.why == Why::Unknown && is_of_particles(&one.kind);
            if !read {
                self.tell(one.block, why(one.why));
            }
        }
    }

    /// Says that a reader took all that blocks of this type have.
    fn know(&mut self, kind: &str) {
        let blocks = 0..self.file.blocks.len();
        let known: Vec<usize> = blocks.filter(|at| self.kind(*at).0 == kind).collect();
        self.told.extend(known);
    }

    /// A reader that got nothing of the file, although another one did.
    fn without(&mut self, what: &'static str, error: &ModelError) {
        *self.left.entry((what, model_class(error))).or_insert(0) += 1;
    }

    /// Adds the blocks of types that no reader looks into. No reader says that it left out these.
    fn finish(mut self) -> Left {
        for block in 0..self.file.blocks.len() {
            if !self.kind(block).1 {
                self.tell(block, "no reader asks for it");
            }
        }
        self.left
    }
}

/// The places of the textures of a part, by what each holds (claim C15 of `specs/nif/surfaces.md`).
const SLOTS: [&str; 6] = [
    "the colours",
    "the directions with the gloss",
    "the glow, the skin or the hair",
    "the height",
    "the surroundings",
    "the mask of the surroundings",
];

/// The nodes that can turn with the camera.
const TURNING: [&str; 2] = ["NiBillboardNode", "BSValueNode"];

/// Counts what the parts have. A part counts once for each thing, and the names are those of the program that reads.
fn count<'a>(parts: impl Iterator<Item = &'a ModelPart>) -> Parts {
    let mut all = Parts::new();
    for part in parts {
        let mut has = BTreeSet::from([("a part", "every one that is read")]);
        if let Some(surface) = &part.surface {
            has.extend(
                surface
                    .blocks()
                    .into_iter()
                    .map(|kind| ("a property", kind)),
            );
            let flags = surface.shader.iter().flat_map(|shader| shader.flags.iter());
            let flags = flags.map(|flag| flag.name().unwrap_or("one without a known meaning"));
            has.extend(flags.map(|name| ("a flag of the shader", name)));
        }
        let slots = SLOTS.into_iter().enumerate();
        let slots = slots.filter(|(slot, _)| part.texture(*slot).is_some());
        has.extend(slots.map(|(_, what)| ("a texture", what)));
        let others = [
            (part.billboard.is_some(), "it turns with the camera"),
            (
                part.tangents.is_some(),
                "it has the directions of its texture",
            ),
        ];
        let others = others.into_iter().filter(|(there, _)| *there);
        has.extend(others.map(|(_, what)| ("a part", what)));
        for what in has {
            *all.entry(what).or_insert(0) += 1;
        }
    }
    all
}

/// Whether a block is one that only the reader of particles knows.
fn is_of_particles(kind: &str) -> bool {
    let mut systems = SystemKind::ALL.iter();
    kind == "BSMasterParticleSystem" || systems.any(|one| one.block() == kind)
}

/// Reads what is drawn of a model, its skins, its solid shapes, the bodies on its bones, its animations and its particles, and
/// counts how its parts look, what its particles are, what moves in the wind and how the bones of a skeleton hold together. A
/// model is refused when nothing of it can be drawn; the others only make it one that is read in part.
fn model(bytes: &[u8], name: &str) -> Result<(Left, Parts), &'static str> {
    let file = NifFile::read_ignoring_trailing_bytes(bytes).map_err(|error| nif_class(&error))?;
    let drawn = Model::of(&file).map_err(|error| model_class(&error))?;
    let mut left = Blocks::of(&file);
    let read = match Particles::of(&file) {
        Ok(read) => {
            left.with_particles = true;
            read
        }
        Err(error) => {
            left.without("the particles of a model", &error);
            Particles::default()
        }
    };
    // What has a skin is read by another reader, when that one takes the file.
    let mut another: &[Why] = &[Why::Physics, Why::Skin];
    let mut figure = Figure::default();
    if drawn.left_out.iter().any(|one| one.why == Why::Skin) {
        match Figure::of(&file) {
            Ok(read) => figure = read,
            Err(error) if drawn.parts.is_empty() => return Err(model_class(&error)),
            Err(error) => {
                left.without("the skins of a model", &error);
                another = &[Why::Physics];
            }
        }
    }
    let (motion, solid) = (Motion::of(&file), SolidModel::of(&file));
    match &motion {
        Ok(motion) => {
            if !motion.sequences.is_empty() {
                left.know("NiControllerManager");
            }
            left.take(&motion.left_out, &[]);
        }
        Err(error) => left.without("the animations of a model", error),
    }
    let jointed = JointedBones::of(&file);
    // The bodies of bones have a reader of their own.
    let bones: &[Why] = if jointed.is_ok() {
        &[Why::Ragdoll]
    } else {
        &[]
    };
    match &solid {
        Ok(solid) => left.take(&solid.left_out, bones),
        Err(error) => left.without("the solid shapes of a model", error),
    }
    match &jointed {
        Ok(jointed) => {
            left.take(&jointed.left_out, &[]);
            let kinds = jointed.joints.iter().map(|joint| joint.kind.block());
            for kind in kinds.chain(["bhkBlendCollisionObject"]) {
                left.know(kind);
            }
        }
        Err(error) => left.without("the bodies on the bones of a model", error),
    }
    left.take(&drawn.left_out, another);
    // What turns with the camera is read by the other reader. This one looks at parts that are hidden too, so what is
    // damaged in them is said when the file has a skin.
    figure
        .left_out
        .retain(|one| !TURNING.contains(&left.kind(one.block).0));
    left.take(&figure.left_out, &[Why::Physics]);
    let skinned = figure.parts.iter();
    let skinned = skinned.filter(|part| part.skin.is_some() && !part.hidden);
    let parts = drawn.parts.iter().chain(skinned.map(|part| &part.part));
    // What the reader of particles itself does not know is said. A mesh that particles leave can have bones, and its
    // skin was read above.
    left.with_particles = false;
    left.take(&read.left_out, &[Why::Skin]);
    let mut all = count(parts.clone());
    particles::count(&read, &mut all);
    particles::rows(parts, &read, &mut all);
    let (solid, motion) = (solid.as_ref().ok(), motion.as_ref().ok());
    moving::count(name, &file, solid, motion, &mut all);
    if let (Ok(jointed), Ok(bones)) = (&jointed, Figure::of(&file)) {
        bones::count(name, jointed, &bones, &mut all);
    }
    Ok((left.finish(), all))
}

fn animation(bytes: &[u8]) -> Result<Left, &'static str> {
    let file = NifFile::read_ignoring_trailing_bytes(bytes).map_err(|error| nif_class(&error))?;
    let motion = Motion::of(&file).map_err(|error| model_class(&error))?;
    if motion.sequences.is_empty() {
        return Err("there is no animation in it");
    }
    let mut left = Blocks::of(&file);
    left.take(&motion.left_out, &[]);
    Ok(left.finish())
}

const fn dds_class(error: &DdsError) -> &'static str {
    match error {
        DdsError::Truncated { .. } => CUT_OFF,
        DdsError::BadHeader { .. } => "its header does not say what it has to",
        DdsError::UnsupportedDxgiFormat(_)
        | DdsError::UnsupportedFormat(_)
        | DdsError::UnsupportedPixelLayout { .. } => "its pixels are stored in an unknown way",
        DdsError::UnsupportedShape(_) => "it is neither flat nor a cube",
        DdsError::BadDimensions { .. } => "it is too large or has no size",
        DdsError::BadMipCount { .. } => "it says that it has more levels than its size allows",
        _ => "it does not fit into itself",
    }
}

/// How a texture is stored, how large it is and what follows from that. A row is there once when it is true.
fn texture(bytes: &[u8]) -> Result<(Left, Parts), &'static str> {
    let texture = Texture::read(bytes).map_err(|error| dds_class(&error))?;
    let header = texture.header();
    let mut rows = vec![
        ("it is stored as", stored_as(&header.layout)),
        (
            "its longer side has",
            longer_side(header.width.max(header.height)),
        ),
        (
            "it has",
            match header.mip_count {
                1 => "its largest size alone",
                all if all == mip_count(header.width, header.height) => "every smaller size",
                _ => "some of the smaller sizes",
            },
        ),
    ];
    if matches!(header.layout, Layout::Block(_)) && !header.has_whole_blocks() {
        rows.push(("the engine unpacks it", "a side is no multiple of four"));
    }
    let mut left = Left::new();
    match texture.sides() {
        Sides::One => {}
        Sides::Six if texture.stored(5).is_ok() => rows.push(("it has", "six sides")),
        Sides::Six | Sides::Missing(_) => {
            left.insert(("some of the six sides", "the file does not have them"), 1);
        }
    }
    Ok((left, rows.into_iter().map(|row| (row, 1)).collect()))
}

const fn stored_as(layout: &Layout) -> &'static str {
    match layout {
        Layout::Block(BlockKind::Bc1) => "BC1 (DXT1)",
        Layout::Block(BlockKind::Bc2) => "BC2 (DXT3)",
        Layout::Block(BlockKind::Bc3) => "BC3 (DXT5)",
        Layout::Block(BlockKind::Bc4) => "BC4, one channel",
        Layout::Block(BlockKind::Bc4Signed) => "BC4 with a sign, one channel",
        Layout::Block(BlockKind::Bc5) => "BC5, two channels",
        Layout::Block(BlockKind::Bc5Signed) => "BC5 with a sign, two channels",
        Layout::Block(BlockKind::Bc7) => "BC7",
        Layout::Masked(masks) if masks.is_grey() => "grey without blocks",
        Layout::Masked(masks) if masks.red == 0 => "alpha alone without blocks",
        Layout::Masked(masks) => match masks.bits {
            8 => "one channel of 8 bits without blocks",
            16 => "colours of 16 bits without blocks",
            24 => "colours of 24 bits without blocks",
            _ => "colours of 32 bits without blocks",
        },
    }
}

const fn longer_side(pixels: u32) -> &'static str {
    match pixels {
        0..=256 => "up to 256 pixels",
        257..=512 => "up to 512 pixels",
        513..=1024 => "up to 1,024 pixels",
        1025..=2048 => "up to 2,048 pixels",
        2049..=4096 => "up to 4,096 pixels",
        4097..=8192 => "up to 8,192 pixels",
        _ => "more than 8,192 pixels",
    }
}

/// Whether the records of a plugin can be found, and which are of a type for which there is no layout. What is in the
/// records is the work of another test of the lane.
fn plugin(bytes: &[u8], root: RootKind) -> Result<Left, &'static str> {
    // The layouts of New Vegas and those of Fallout 3.
    static LAYOUTS: LazyLock<[Schema; 2]> = LazyLock::new(|| {
        [Game::FalloutNewVegas, Game::Fallout3]
            .map(|game| Schema::builtin(game).expect("the shipped layouts load"))
    });
    let plugin = Plugin::parse(bytes).map_err(|_| "its records and groups do not fit into it")?;
    let schema = &LAYOUTS[usize::from(root == RootKind::Fallout3)];
    let mut left = Left::new();
    visit_records(plugin.nodes(), &mut |record, _| {
        // The first record of every plugin says what the file is, and is read without a layout.
        let known = |sig: &[u8; 4]| sig == b"TES4" || schema.records.contains_key(sig);
        if !known(&record.header.sig) {
            let row = ("a record", "there is no layout for its type");
            *left.entry(row).or_insert(0) += 1;
        }
    });
    Ok(left)
}
