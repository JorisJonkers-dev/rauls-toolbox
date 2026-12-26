// SPDX-License-Identifier: GPL-3.0-only
//! What the readers of `nvdata` make of the bytes of one file, in words of this program: the errors of the readers can
//! quote a file, so each becomes one of the reasons here.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::LazyLock;

use nvdata_bsa::lod_error::Error as ArchiveError;
use nvdata_dds::DdsError;
use nvdata_esm::Plugin;
use nvdata_esm::container::visit_records;
use nvdata_nif::figure::Figure;
use nvdata_nif::model::{LeftOut, Model, ModelError, ModelPart, Why};
use nvdata_nif::motion::Motion;
use nvdata_nif::solid::SolidModel;
use nvdata_nif::{NifError, NifFile};
use nvdata_records::{Game, Schema};
use nvdata_testkit::game_data::RootKind;

use super::kinds::{self, Kind};
use super::{blocks, menus_faces_trees as others};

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

/// How the parts of a model look, by what they have, with how many of them have it. Nothing of it was left out.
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

type Reader = fn(&[u8], RootKind) -> Outcome;

/// The reader for files of this kind. The archives have none here: their index is read before.
pub fn of(kind: Kind) -> Option<Reader> {
    if kind == kinds::MENU {
        return Some(|bytes, _| Outcome::of(others::menu(bytes)));
    }
    Some(match kind.extension {
        "nif" => |bytes, _| match model(bytes) {
            Ok((left, parts)) => Outcome::Read(left, parts),
            Err(why) => Outcome::Refused(why),
        },
        "kf" => |bytes, _| Outcome::of(animation(bytes)),
        "dds" => |bytes, _| Outcome::of(texture(bytes)),
        "esm" | "esp" => |bytes, root| Outcome::of(plugin(bytes, root)),
        "egm" => |bytes, _| Outcome::of(others::face("egm", bytes)),
        "egt" => |bytes, _| Outcome::of(others::face("egt", bytes)),
        "tri" => |bytes, _| Outcome::of(others::face("tri", bytes)),
        "ctl" => |bytes, _| Outcome::of(others::face("ctl", bytes)),
        "spt" => |bytes, _| Outcome::of(others::tree(bytes)),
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
}

impl<'a> Blocks<'a> {
    fn of(file: &'a NifFile) -> Self {
        Self {
            file,
            told: HashSet::new(),
            left: Left::new(),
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
            self.tell(one.block, why(one.why));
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

/// Reads what is drawn of a model, its skins, its solid shapes and its animations, and counts how its parts look. A
/// model is refused when nothing of it can be drawn; the others only make it one that is read in part.
fn model(bytes: &[u8]) -> Result<(Left, Parts), &'static str> {
    let file = NifFile::read_ignoring_trailing_bytes(bytes).map_err(|error| nif_class(&error))?;
    let drawn = Model::of(&file).map_err(|error| model_class(&error))?;
    let mut left = Blocks::of(&file);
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
    match Motion::of(&file) {
        Ok(motion) => {
            if !motion.sequences.is_empty() {
                left.know("NiControllerManager");
            }
            left.take(&motion.left_out, &[]);
        }
        Err(error) => left.without("the animations of a model", &error),
    }
    match SolidModel::of(&file) {
        Ok(solid) => left.take(&solid.left_out, &[]),
        Err(error) => left.without("the solid shapes of a model", &error),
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
    Ok((left.finish(), count(parts)))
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
        DdsError::BadDimensions { .. } => "it is too large or has no size",
        DdsError::BadMipCount { .. } => "it says that it has more levels than its size allows",
        _ => "it does not fit into itself",
    }
}

fn texture(bytes: &[u8]) -> Result<Left, &'static str> {
    /// Where the header says that the file has six sides, and the bit for it. `[documented]`: the member
    /// `dwCaps2` of the structure `DDS_HEADER`, Microsoft.
    const SIDES: (usize, u8) = (113, 0x02);
    /// Where the header says how many levels there are. `[documented]`: its member `dwMipMapCount`.
    const LEVELS: std::ops::Range<usize> = 28..32;
    match nvdata_dds::read_texture_header(bytes) {
        Ok(_) => {}
        // Those are read by another function, and only their largest level.
        Err(DdsError::Dx10Header) => {
            nvdata_dds::decode_image(bytes).map_err(|error| dds_class(&error))?;
            let levels = bytes.get(LEVELS).and_then(|four| four.try_into().ok());
            let smaller = levels.is_some_and(|four| u32::from_le_bytes(four) > 1);
            let rest = (("the smaller levels", "it has the newer header"), 1);
            return Ok(smaller.then_some(rest).into_iter().collect());
        }
        Err(error) => return Err(dds_class(&error)),
    }
    let six = bytes.get(SIDES.0).is_some_and(|byte| byte & SIDES.1 != 0);
    let rest = (("five of the six sides", "only the first side is read"), 1);
    Ok(six.then_some(rest).into_iter().collect())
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
