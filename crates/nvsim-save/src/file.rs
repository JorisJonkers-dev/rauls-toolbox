// SPDX-License-Identifier: GPL-3.0-only

//! The save file: a head that lists the sections, and their bodies.

use std::collections::{BTreeMap, BTreeSet};

use nvbase_digest::Sha256;
use nvbase_schema::{Contract, ReadPolicy};
use nvdata_resolve::{FormKey, LocalId, PluginKey};

use crate::bytes::{length, quoted};
use crate::upgrade::brought_up;
use crate::{
    Damage, LeftOut, Part, SaveCard, SaveError, SaveSection, Section, SectionId, SectionReader,
    SectionWriter, SessionKeys,
};

/// The first bytes of every save.
const MAGIC: [u8; 8] = *b"NVENSAVE";

/// Where the head starts: after the first bytes, the version and the length of the head.
const HEAD: usize = MAGIC.len() + 4 + 4;

/// What a list of saves can show, and what a load compares with the present game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveHeader {
    /// Whose save it is and what the player knows it by. A save of version 1 has none, and neither has a copy of the state that
    /// goes to another machine.
    pub card: Option<SaveCard>,
    /// The plugins, in their order.
    pub plugins: Vec<PluginKey>,
    /// The number of the last tick that was made. The simulation goes on from the section [`SectionId::CORE`], not
    /// from this number.
    pub tick: u64,
}

impl SaveHeader {
    /// The head of a save with these plugins, after this tick. It says nothing about whose it is.
    #[must_use]
    pub const fn new(plugins: Vec<PluginKey>, tick: u64) -> Self {
        Self {
            card: None,
            plugins,
            tick,
        }
    }
}

/// A save file.
///
/// It holds every section once, in the order of their names, so the same state always gives the same bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveFile {
    /// Which game this is.
    pub header: SaveHeader,
    sections: BTreeMap<SectionId, Section>,
}

impl Contract for SaveFile {
    const NAME: &'static str = "save file";
    /// Version 1 had the digest of the launch plan at the start of its head, which nobody read, and no card.
    const CURRENT: u32 = 2;
    const POLICY: ReadPolicy = ReadPolicy::AllSince(1);
}

impl SaveFile {
    /// The most bytes of a save, 1 GiB. A larger one is neither written nor read.
    pub const MAX_BYTES: usize = 1 << 30;

    /// The most bytes of the head, 16 MiB: the plugins and the list of sections. In memory a list of short names takes
    /// many times the bytes it has in the file.
    pub const MAX_HEAD_BYTES: usize = 1 << 24;

    /// A save without a section.
    #[must_use]
    pub const fn new(header: SaveHeader) -> Self {
        Self {
            header,
            sections: BTreeMap::new(),
        }
    }

    /// Writes the section of `S`. It replaces the one that is there.
    ///
    /// # Errors
    ///
    /// The error of [`SaveSection::write`]. Then this save is as it was.
    pub fn put<S: SaveSection>(
        &mut self,
        state: &S::State,
        keys: &SessionKeys<'_>,
    ) -> Result<(), SaveError> {
        self.write::<S>(state, *keys, SectionWriter::default())?;
        Ok(())
    }

    /// The same as [`SaveFile::put`]. The key of every form of a plugin that the section names goes into `named` too,
    /// so a load can tell what is left in a section that holds only what sleeps.
    ///
    /// # Errors
    ///
    /// Like [`SaveFile::put`].
    pub fn put_noting<S: SaveSection>(
        &mut self,
        state: &S::State,
        keys: &SessionKeys<'_>,
        named: &mut BTreeSet<FormKey>,
    ) -> Result<(), SaveError> {
        let noted = self.write::<S>(state, *keys, SectionWriter::noting())?;
        named.extend(noted.unwrap_or_default());
        Ok(())
    }

    /// Writes the section with `out` and gives what that noted.
    fn write<S: SaveSection>(
        &mut self,
        state: &S::State,
        keys: SessionKeys<'_>,
        mut out: SectionWriter,
    ) -> Result<Option<BTreeSet<FormKey>>, SaveError> {
        S::write(state, &keys, &mut out)?;
        let noted = out.noted();
        self.insert(Section::new(S::ID, S::VERSION, out.into_bytes()));
        Ok(noted)
    }

    /// Reads the section of `S`, or gives `None` when the save has none. An older version goes through
    /// [`SaveSection::UPGRADES`] first. That is done on a copy: the section in this save stays as it is.
    ///
    /// # Errors
    ///
    /// [`SaveError::Version`] when the section is newer than this program, and [`SaveError::Damaged`] when it cannot be
    /// read or was not read to its end.
    pub fn get<S: SaveSection>(
        &self,
        keys: &SessionKeys<'_>,
    ) -> Result<Option<S::State>, SaveError> {
        self.get_noting::<S>(keys, &mut BTreeSet::new())
    }

    /// The same as [`SaveFile::get`]. The number of every form made in play that the section names goes into `named`
    /// too, so a load that has read all sections knows which numbers are still in use.
    ///
    /// # Errors
    ///
    /// Like [`SaveFile::get`].
    pub fn get_noting<S: SaveSection>(
        &self,
        keys: &SessionKeys<'_>,
        named: &mut BTreeSet<LocalId>,
    ) -> Result<Option<S::State>, SaveError> {
        const {
            assert!(
                S::VERSION as usize == S::UPGRADES.len() + 1,
                "a section has one step for every version after the first"
            );
        }
        let Some(section) = self.section(&S::ID) else {
            return Ok(None);
        };
        let part = Part::Section(S::ID);
        let body = brought_up(&part, section.version(), section.body(), S::UPGRADES, *keys)?;
        let mut input = SectionReader::new(part, &body);
        let state = S::read(&mut input, keys)?;
        input.finish()?;
        named.append(&mut input.made_in_play);
        Ok(Some(state))
    }

    /// Puts a section in as it is, such as one that [`SaveFile::take_unknown`] gave, and returns the one it replaces.
    pub fn insert(&mut self, section: Section) -> Option<Section> {
        self.sections.insert(section.owner().clone(), section)
    }

    /// Takes the section with this name out.
    pub fn take(&mut self, id: &SectionId) -> Option<Section> {
        self.sections.remove(id)
    }

    /// The section with this name.
    #[must_use]
    pub fn section(&self, id: &SectionId) -> Option<&Section> {
        self.sections.get(id)
    }

    /// All sections, in the order of their names.
    pub fn sections(&self) -> impl ExactSizeIterator<Item = &Section> {
        self.sections.values()
    }

    /// Takes out the sections whose owner is not among `known`. A game that goes on from this save keeps them and puts
    /// them into its next one with [`SaveFile::insert`]. So a save survives a program that lacks a part.
    pub fn take_unknown(&mut self, known: &[SectionId]) -> Vec<Section> {
        self.sections
            .extract_if(.., |owner, _| !known.contains(owner))
            .map(|(_, section)| section)
            .collect()
    }

    /// The bytes of the file.
    ///
    /// # Errors
    ///
    /// [`SaveError::TooLarge`] when there are more than [`SaveFile::MAX_BYTES`], or more than
    /// [`SaveFile::MAX_HEAD_BYTES`] in the head.
    pub fn to_bytes(&self) -> Result<Vec<u8>, SaveError> {
        let mut head = SectionWriter::default();
        head.bool(self.header.card.is_some());
        if let Some(card) = &self.header.card {
            card.write(&mut head)?;
        }
        head.u64(self.header.tick);
        head.list(&self.header.plugins, |head, plugin| {
            head.text(plugin.as_str())
        })?;
        head.list(self.sections.values(), |head, section| {
            head.text(section.owner().as_str())?;
            head.u32(section.version());
            head.u32(length(section.body().len())?);
            head.raw(Sha256::of(section.body()).as_bytes());
            Ok(())
        })?;
        let head = head.into_bytes();
        allowed_head(head.len())?;

        let bodies: usize = self.sections().map(|section| section.body().len()).sum();
        let size = HEAD + head.len() + nvbase_digest::LEN + bodies;
        let mut bytes = Vec::with_capacity(allowed(size)?);
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&Self::CURRENT.to_le_bytes());
        bytes.extend_from_slice(&length(head.len())?.to_le_bytes());
        bytes.extend_from_slice(&head);
        bytes.extend_from_slice(Sha256::of(&bytes).as_bytes());
        for section in self.sections() {
            bytes.extend_from_slice(section.body());
        }
        Ok(bytes)
    }

    /// Reads a file. What it accepts of the present version, [`SaveFile::to_bytes`] writes again byte for byte. An older one
    /// is written in the present version.
    ///
    /// # Errors
    ///
    /// [`SaveError::NotASave`] when the bytes begin like something else, [`SaveError::Version`] when a newer program
    /// wrote them, [`SaveError::TooLarge`], and [`SaveError::Damaged`] with the part when one byte is not what was
    /// written.
    pub fn read(bytes: &[u8]) -> Result<Self, SaveError> {
        Self::read_without(bytes, &[])
    }

    /// Reads a file like [`SaveFile::read`], also when some of the sections `without` are damaged. Those are then not
    /// among the sections, and [`SaveFile::left_out`] has them with their bytes as they were found. One that is whole is
    /// read like any other.
    ///
    /// Whether a game can go on without a section is not known here.
    ///
    /// # Errors
    ///
    /// Like [`SaveFile::read`], for everything but these sections.
    pub fn read_without(bytes: &[u8], without: &[SectionId]) -> Result<Self, SaveError> {
        allowed(bytes.len())?;
        let Parts {
            header,
            listed,
            mut bodies,
        } = Parts::read(bytes)?;
        let mut sections = BTreeMap::new();
        let mut left_out = Vec::new();
        for Listed {
            owner,
            version,
            length,
            digest,
        } in listed
        {
            let (body, rest) = bodies.split_at(length.min(bodies.len()));
            bodies = rest;
            let damage = if body.len() < length {
                Damage::Short
            } else if Sha256::of(body) != digest {
                Damage::Digest
            } else {
                sections.insert(owner.clone(), Section::new(owner, version, body.to_vec()));
                continue;
            };
            if !without.contains(&owner) {
                let part = Part::Section(owner);
                return Err(SaveError::Damaged { part, damage });
            }
            left_out.push(LeftOut::new(owner, version, digest, body));
        }
        SectionReader::new(Part::End, bodies).finish()?;
        let mut save = Self { header, sections };
        save.check_left_out(without)?;
        save.add_left_out(left_out)?;
        Ok(save)
    }
}

/// A file whose head was read.
struct Parts<'a> {
    header: SaveHeader,
    listed: Vec<Listed>,
    /// The bytes after the head.
    bodies: &'a [u8],
}

impl<'a> Parts<'a> {
    fn read(bytes: &'a [u8]) -> Result<Self, SaveError> {
        let after_magic = bytes.strip_prefix(&MAGIC).ok_or(SaveError::NotASave)?;
        let mut file = SectionReader::new(Part::Head, after_magic);
        let version = file.u32()?;
        SaveFile::accept(version).map_err(|refused| SaveError::Version {
            part: Part::Head,
            refused,
        })?;
        let head = file.bytes()?;
        allowed_head(head.len())?;
        let written = Sha256::from(file.array()?);
        check(Part::Head, &bytes[..HEAD + head.len()], written)?;

        let mut head = SectionReader::new(Part::Head, head);
        let card = if version == 1 {
            // The digest of the launch plan. Everything after it is as in version 2 after the card.
            head.array::<{ nvbase_digest::LEN }>()?;
            None
        } else {
            let has_card = head.bool()?;
            has_card.then(|| SaveCard::read(&mut head)).transpose()?
        };
        let header = SaveHeader {
            card,
            tick: head.u64()?,
            plugins: head.list(SectionReader::plugin)?,
        };
        let mut before: Option<SectionId> = None;
        let listed = head.list(|head| {
            let listed = Listed::read(head)?;
            // One order and no section twice, so that a file is written again as it was read.
            if before
                .as_ref()
                .is_some_and(|before| *before >= listed.owner)
            {
                return Err(head.wrong(format!(
                    "the section `{}` is not in its place",
                    listed.owner
                )));
            }
            before = Some(listed.owner.clone());
            Ok(listed)
        })?;
        head.finish()?;
        Ok(Self {
            header,
            listed,
            bodies: file.rest(),
        })
    }
}

/// What the first bytes of a file say.
#[derive(Debug, PartialEq, Eq)]
pub enum Head {
    /// The head.
    Read(SaveHeader),
    /// The head is longer, and with so many bytes it can be read.
    Needs(usize),
}

/// Reads the head of a file from its first bytes. The whole file has `size` bytes, so one that was cut off is seen here; whether
/// the bytes of its sections are right is not.
pub fn head_of(first: &[u8], size: u64) -> Result<Head, SaveError> {
    if first.starts_with(&MAGIC)
        && let Some(length) = first.get(HEAD - 4..HEAD)
    {
        let length = length
            .iter()
            .rev()
            .fold(0, |all, byte| all << 8 | usize::from(*byte));
        allowed_head(length)?;
        let needs = HEAD + length + nvbase_digest::LEN;
        if needs > first.len() && u64::try_from(needs).is_ok_and(|needs| needs <= size) {
            return Ok(Head::Needs(needs));
        }
    }
    let Parts {
        header,
        listed,
        bodies,
    } = Parts::read(first)?;
    let before = u64::try_from(first.len() - bodies.len()).unwrap_or(u64::MAX);
    let mut left = size.saturating_sub(before);
    for Listed { owner, length, .. } in listed {
        let length = u64::try_from(length).unwrap_or(u64::MAX);
        left = left.checked_sub(length).ok_or(SaveError::Damaged {
            part: Part::Section(owner),
            damage: Damage::Short,
        })?;
    }
    if left > 0 {
        return Err(SaveError::Damaged {
            part: Part::End,
            damage: Damage::TooMuch(usize::try_from(left).unwrap_or(usize::MAX)),
        });
    }
    Ok(Head::Read(header))
}

/// What the head says about a section.
struct Listed {
    owner: SectionId,
    version: u32,
    length: usize,
    digest: Sha256,
}

impl Listed {
    fn read(head: &mut SectionReader<'_>) -> Result<Self, SaveError> {
        let name = head.text()?;
        Ok(Self {
            owner: SectionId::from_file(name).ok_or_else(|| {
                head.wrong(format!("{} is not the name of a section", quoted(name)))
            })?,
            version: head.u32()?,
            length: head.u32()? as usize,
            digest: head.array()?.into(),
        })
    }
}

/// Gives the size of a file back, unless it is too large.
fn allowed(size: usize) -> Result<usize, SaveError> {
    if size > SaveFile::MAX_BYTES {
        Err(SaveError::TooLarge)
    } else {
        Ok(size)
    }
}

fn allowed_head(size: usize) -> Result<(), SaveError> {
    if size > SaveFile::MAX_HEAD_BYTES {
        Err(SaveError::TooLarge)
    } else {
        Ok(())
    }
}

fn check(part: Part, bytes: &[u8], written: Sha256) -> Result<(), SaveError> {
    if Sha256::of(bytes) == written {
        Ok(())
    } else {
        let damage = Damage::Digest;
        Err(SaveError::Damaged { part, damage })
    }
}

#[cfg(test)]
mod tests;

/// The tests that read committed files.
#[cfg(test)]
mod committed_tests {
    use std::fmt::Write as _;

    use super::*;
    use crate::fixtures::{sample, sample_with_card, seeds};

    /// The save of version 1, as the program wrote it that made version 1. It holds [`sample`]. Nothing writes it again.
    const VERSION_1: &str = include_str!("../saves/version-1.hex");

    fn bytes_of(digits: &str) -> Vec<u8> {
        let digits: Vec<u8> = digits.bytes().filter(u8::is_ascii_hexdigit).collect();
        let pairs = digits.chunks(2).map(|pair| {
            let pair = std::str::from_utf8(pair).unwrap();
            u8::from_str_radix(pair, 16).unwrap()
        });
        pairs.collect()
    }

    /// The committed save of the present version holds [`sample_with_card`]. When this test fails, saves that players have can no
    /// longer be read: a change of the layout needs a new version beside this one. `UPDATE_GOLDEN=1` writes the file anew,
    /// which is right only while no release has written version 2.
    #[test]
    fn a_save_of_version_2_is_read_and_written_as_ever() {
        let mut text = String::new();
        for line in sample_with_card().to_bytes().unwrap().chunks(32) {
            for byte in line {
                write!(text, "{byte:02x}").unwrap();
            }
            text.push('\n');
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/saves/version-2.hex");
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(path, &text).unwrap();
        }
        let committed = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        assert_eq!(committed, text);
        assert_eq!(
            SaveFile::read(&bytes_of(&committed)).unwrap(),
            sample_with_card()
        );
    }

    #[test]
    fn a_save_of_version_1_is_read_and_goes_on_as_version_2() {
        let bytes = bytes_of(VERSION_1);
        assert_eq!(bytes[8..12], [1, 0, 0, 0]);
        let save = SaveFile::read(&bytes).unwrap();
        assert_eq!(save, sample());
        let written = save.to_bytes().unwrap();
        assert_eq!(written[8..12], [2, 0, 0, 0]);
        assert_eq!(SaveFile::read(&written).unwrap(), save);
    }

    /// Nobody reads what stands there, and a changed byte is damage all the same.
    #[test]
    fn a_changed_byte_in_the_digest_of_a_plan_is_damage() {
        let bytes = bytes_of(VERSION_1);
        for at in HEAD..HEAD + nvbase_digest::LEN {
            let mut other = bytes.clone();
            other[at] ^= 1;
            let error = SaveFile::read(&other).unwrap_err();
            let (part, damage) = (Part::Head, Damage::Digest);
            assert_eq!(error, SaveError::Damaged { part, damage }, "{at}");
        }
    }

    #[test]
    fn a_newer_version_is_refused_with_its_number() {
        let mut bytes = sample().to_bytes().unwrap();
        bytes[8] = 3;
        match SaveFile::read(&bytes) {
            Err(SaveError::Version { part, refused }) => {
                assert_eq!((part, refused.found), (Part::Head, 3));
            }
            other => panic!("{other:?}"),
        }
    }

    /// The inputs from which fuzzing starts are made here and nowhere else. `UPDATE_GOLDEN=1` writes them.
    #[test]
    fn the_committed_fuzz_seeds_are_the_generated_ones() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/seeds");
        for (name, bytes) in seeds() {
            let path = folder.join(name);
            if std::env::var_os("UPDATE_GOLDEN").is_some() {
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(&path, &bytes).unwrap();
            }
            assert!(std::fs::read(&path).unwrap() == bytes, "{name}");
        }
    }
}
