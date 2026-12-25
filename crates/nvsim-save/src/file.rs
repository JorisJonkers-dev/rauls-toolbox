// SPDX-License-Identifier: GPL-3.0-only

//! The save file: a head that lists the sections, and their bodies.

use std::collections::{BTreeMap, BTreeSet};

use nvbase_digest::Sha256;
use nvbase_schema::{Contract, ReadPolicy};
use nvdata_resolve::{FormKey, LocalId, PluginKey};

use crate::bytes::{length, quoted};
use crate::{
    Damage, Part, SaveError, SaveSection, Section, SectionId, SectionReader, SectionWriter,
    SessionKeys,
};

/// The first bytes of every save.
const MAGIC: [u8; 8] = *b"NVENSAVE";

/// Where the head starts: after the first bytes, the version and the length of the head.
const HEAD: usize = MAGIC.len() + 4 + 4;

/// What a list of saves can show, and what a load compares with the present game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveHeader {
    /// The digest of the launch plan with which the game ran.
    pub plan_digest: Sha256,
    /// The plugins, in their order.
    pub plugins: Vec<PluginKey>,
    /// The number of the last tick that was made. The simulation goes on from the section [`SectionId::CORE`], not
    /// from this number.
    pub tick: u64,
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
    const CURRENT: u32 = 1;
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

    /// Reads the section of `S`, or gives `None` when the save has none.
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
        let Some(section) = self.section(&S::ID) else {
            return Ok(None);
        };
        let part = || Part::Section(S::ID);
        ReadPolicy::AllSince(1)
            .steps_behind(section.version(), S::VERSION)
            .map_err(|refused| SaveError::Version {
                part: part(),
                refused,
            })?;
        let mut input = SectionReader::new(part(), section.body());
        let state = S::read(section.version(), &mut input, keys)?;
        input.finish()?;
        named.append(&mut input.made_in_play);
        Ok(Some(state))
    }

    /// Puts a section in as it is, such as one that [`SaveFile::take_unknown`] gave, and returns the one it replaces.
    pub fn insert(&mut self, section: Section) -> Option<Section> {
        self.sections.insert(section.owner().clone(), section)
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
        head.raw(self.header.plan_digest.as_bytes());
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

    /// Reads a file. What it accepts, [`SaveFile::to_bytes`] writes again byte for byte.
    ///
    /// # Errors
    ///
    /// [`SaveError::NotASave`] when the bytes begin like something else, [`SaveError::Version`] when a newer program
    /// wrote them, [`SaveError::TooLarge`], and [`SaveError::Damaged`] with the part when one byte is not what was
    /// written.
    pub fn read(bytes: &[u8]) -> Result<Self, SaveError> {
        allowed(bytes.len())?;
        let after_magic = bytes.strip_prefix(&MAGIC).ok_or(SaveError::NotASave)?;
        let mut file = SectionReader::new(Part::Head, after_magic);
        let version = file.u32()?;
        Self::accept(version).map_err(|refused| SaveError::Version {
            part: Part::Head,
            refused,
        })?;
        let head = file.bytes()?;
        allowed_head(head.len())?;
        let written = Sha256::from(file.array()?);
        check(Part::Head, &bytes[..HEAD + head.len()], written)?;

        let mut head = SectionReader::new(Part::Head, head);
        let header = SaveHeader {
            plan_digest: head.array()?.into(),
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

        let mut sections = BTreeMap::new();
        let mut bodies = file.rest();
        for Listed {
            owner,
            version,
            length,
            digest,
        } in listed
        {
            let part = Part::Section(owner.clone());
            let Some((body, rest)) = bodies.split_at_checked(length) else {
                let damage = Damage::Short;
                return Err(SaveError::Damaged { part, damage });
            };
            check(part, body, digest)?;
            bodies = rest;
            sections.insert(owner.clone(), Section::new(owner, version, body.to_vec()));
        }
        SectionReader::new(Part::End, bodies).finish()?;
        Ok(Self { header, sections })
    }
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
mod tests {
    use super::*;
    use crate::fixtures::{Journey, Stop, any_save, any_stops, order, sample, seeds};
    use nvdata_resolve::LoadOrder;
    use proptest::collection::vec;
    use proptest::prelude::*;
    use proptest::sample::Index;

    fn damaged(part: Part, damage: Damage) -> SaveError {
        SaveError::Damaged { part, damage }
    }

    fn section(id: &'static str) -> Part {
        Part::Section(SectionId::new(id))
    }

    /// Where the head ends, and the parts after it with the place where each ends.
    fn layout(save: &SaveFile, bytes: &[u8]) -> (usize, Vec<(Part, usize)>) {
        let bodies: usize = save.sections().map(|section| section.body().len()).sum();
        let head = bytes.len() - bodies;
        let mut end = head;
        let parts = save.sections().map(|section| {
            end += section.body().len();
            (Part::Section(section.owner().clone()), end)
        });
        (head, parts.collect())
    }

    /// The part whose bytes hold the place `at`.
    fn part_at(save: &SaveFile, bytes: &[u8], at: usize) -> Part {
        let (head, parts) = layout(save, bytes);
        if at < head {
            return Part::Head;
        }
        let part = parts.into_iter().find(|(_, end)| at < *end);
        part.expect("a place in the file").0
    }

    /// Whether the error of a changed byte at `at` names the part that holds it.
    fn names_the_part(error: &SaveError, save: &SaveFile, bytes: &[u8], at: usize) -> bool {
        match error {
            SaveError::NotASave => at < MAGIC.len(),
            SaveError::Version { part, .. } => {
                *part == Part::Head && (MAGIC.len()..MAGIC.len() + 4).contains(&at)
            }
            SaveError::Damaged { part, .. } => *part == part_at(save, bytes, at),
            _ => false,
        }
    }

    #[test]
    fn a_file_begins_with_its_name_and_its_version() {
        let bytes = sample().to_bytes().unwrap();
        assert_eq!(bytes[..12], *b"NVENSAVE\x01\0\0\0");
    }

    /// The committed save of version 1 holds [`sample`]. When this test fails, saves that players have can no longer be
    /// read: a change of the layout needs a new version beside this one. `UPDATE_GOLDEN=1` writes the file anew, which
    /// is right only while no release has written version 1.
    #[test]
    fn a_save_of_version_1_is_read_and_written_as_ever() {
        use std::fmt::Write as _;
        let mut text = String::new();
        for line in sample().to_bytes().unwrap().chunks(32) {
            for byte in line {
                write!(text, "{byte:02x}").unwrap();
            }
            text.push('\n');
        }
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/saves/version-1.hex");
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::write(path, &text).unwrap();
        }
        let committed = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
        assert_eq!(committed, text);
        let digits: Vec<u8> = committed.bytes().filter(|byte| *byte != b'\n').collect();
        let bytes: Vec<u8> = digits
            .chunks(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect();
        assert_eq!(SaveFile::read(&bytes).unwrap(), sample());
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

    #[test]
    fn a_changed_byte_is_found_wherever_it_is() {
        let save = sample();
        let bytes = save.to_bytes().unwrap();
        for at in 0..bytes.len() {
            for change in [1, 0x80, 0xFF] {
                let mut other = bytes.clone();
                other[at] ^= change;
                let error = SaveFile::read(&other).expect_err("a changed byte");
                assert!(names_the_part(&error, &save, &bytes, at), "{at}: {error}");
            }
        }
    }

    #[test]
    fn a_file_that_was_cut_off_names_the_part_in_which_it_ends() {
        let save = sample();
        let bytes = save.to_bytes().unwrap();
        for end in 0..bytes.len() {
            let expected = if end < MAGIC.len() {
                SaveError::NotASave
            } else {
                damaged(part_at(&save, &bytes, end), Damage::Short)
            };
            assert_eq!(SaveFile::read(&bytes[..end]), Err(expected), "{end}");
        }
    }

    #[test]
    fn a_section_with_a_wrong_digest_is_refused_by_name() {
        let mut bytes = sample().to_bytes().unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        let error = SaveFile::read(&bytes).unwrap_err();
        assert_eq!(error, damaged(section("weather-of-a-mod"), Damage::Digest));
        assert_eq!(
            error.to_string(),
            "the section `weather-of-a-mod` of the save cannot be read: its bytes were changed after it was written"
        );
    }

    #[test]
    fn bytes_after_the_last_section_are_refused() {
        let mut bytes = sample().to_bytes().unwrap();
        bytes.extend([0, 0]);
        assert_eq!(
            SaveFile::read(&bytes),
            Err(damaged(Part::End, Damage::TooMuch(2)))
        );
    }

    #[test]
    fn an_unknown_section_is_carried_along_byte_for_byte() {
        let stranger = SectionId::new("weather-of-a-mod");
        let mut old = SaveFile::read(&sample().to_bytes().unwrap()).unwrap();
        let before = old.section(&stranger).unwrap().clone();
        let carried = old.take_unknown(&[SectionId::CORE, Journey::ID]);
        assert_eq!(old.sections().len(), 1);

        // The next save of a program that does not know the section, with another load order.
        let order = LoadOrder::from_names(["Other.esm"]).unwrap();
        let mut next = SaveFile::new(SaveHeader {
            plugins: order.iter().cloned().collect(),
            ..old.header
        });
        next.put::<Journey>(&vec![], &SessionKeys::new(&order))
            .unwrap();
        for section in carried {
            assert_eq!(next.insert(section), None);
        }
        let next = SaveFile::read(&next.to_bytes().unwrap()).unwrap();
        assert_eq!(next.section(&stranger), Some(&before));
    }

    /// The door of the only stop in `save`, read by a game with these plugins.
    fn door(save: &SaveFile, plugins: &[&str]) -> Result<u64, SaveError> {
        let order = LoadOrder::from_names(plugins).unwrap();
        let stops = save.get::<Journey>(&SessionKeys::new(&order))?;
        Ok(stops.expect("a journey")[0].door.as_u64())
    }

    #[test]
    fn a_section_that_was_carried_along_names_its_forms_by_itself() {
        // Written with one load order, carried through a save with another one, and read with a third.
        let mut old = sample();
        let carried = old.take_unknown(&[]);
        let mut next = SaveFile::new(SaveHeader {
            plugins: Vec::new(),
            ..old.header
        });
        for section in carried {
            next.insert(section);
        }
        let next = SaveFile::read(&next.to_bytes().unwrap()).unwrap();
        assert_eq!(
            door(&next, &["New.esm", "Lamps.esp", "Base.esm", "doors.ESP"]),
            Ok(0x0300_0801)
        );
    }

    #[test]
    fn a_section_that_its_owner_refuses_is_named() {
        let error = door(&sample(), &["Base.esm"]).unwrap_err();
        assert!(
            error.to_string().starts_with("the section `journey`"),
            "{error}"
        );
        assert!(error.to_string().contains("Doors.esp:000801"), "{error}");
    }

    #[test]
    fn a_section_tells_which_forms_made_in_play_it_names() {
        let (order, mut save) = (order(), sample());
        let keys = SessionKeys::new(&order);
        let [four, nine] = [4, 9].map(|number| LocalId::new(number).unwrap());
        let mut named = BTreeSet::from([four]);
        let stops = save.get_noting::<Journey>(&keys, &mut named);
        assert_eq!(stops, save.get::<Journey>(&keys));
        assert_eq!(
            named,
            [four, nine].into(),
            "forms of plugins are not among them"
        );

        // One that is refused tells nothing.
        let mut body = save.section(&Journey::ID).unwrap().body().to_vec();
        body.push(0);
        save.insert(Section::new(Journey::ID, 3, body));
        let mut named = BTreeSet::new();
        save.get_noting::<Journey>(&keys, &mut named).unwrap_err();
        assert_eq!(named, [].into());
    }

    #[test]
    fn a_section_that_is_written_tells_which_forms_of_plugins_it_names() {
        let order = order();
        let keys = SessionKeys::new(&order);
        let mut save = sample();
        let stops = save.get::<Journey>(&keys).unwrap().unwrap();
        let mut named = BTreeSet::new();
        save.put_noting::<Journey>(&stops, &keys, &mut named)
            .unwrap();
        assert_eq!(save, sample());
        let named: Vec<_> = named.iter().map(ToString::to_string).collect();
        // Not the one that was made in play, and the door only once.
        let expected = ["Doors.esp:000801", "Doors.esp:000802", "Lamps.esp:FFFFFF"];
        assert_eq!(named, expected);

        // One that cannot be written tells nothing.
        let small = LoadOrder::from_names(["Base.esm"]).unwrap();
        let mut named = BTreeSet::new();
        save.put_noting::<Journey>(&stops, &SessionKeys::new(&small), &mut named)
            .unwrap_err();
        assert_eq!((named, save), (BTreeSet::new(), sample()));
    }

    #[test]
    fn a_section_that_is_not_there_is_none() {
        let mut save = sample();
        save.take_unknown(&[]);
        assert!(matches!(
            save.get::<Journey>(&SessionKeys::new(&order())),
            Ok(None)
        ));
    }

    #[test]
    fn a_section_of_a_newer_program_is_refused_with_both_versions() {
        for (version, accepted) in [(0, false), (3, true), (4, false)] {
            let mut save = sample();
            let body = save.section(&Journey::ID).unwrap().body().to_vec();
            save.insert(Section::new(Journey::ID, version, body));
            match save.get::<Journey>(&SessionKeys::new(&order())) {
                Ok(_) => assert!(accepted, "{version}"),
                Err(SaveError::Version { part, refused }) => {
                    assert!(!accepted, "{version}");
                    assert_eq!(part, section("journey"));
                    assert_eq!((refused.found, refused.current), (version, 3));
                }
                Err(other) => panic!("{version}: {other}"),
            }
        }
    }

    #[test]
    fn a_section_of_an_older_program_is_read_by_its_version() {
        let order = order();
        let keys = SessionKeys::new(&order);
        let mut save = sample();
        let mut stops = save.get::<Journey>(&keys).unwrap().unwrap();
        stops[0].items.clear();
        save.put::<Journey>(&stops, &keys).unwrap();
        // Without the count of the items, which the older version did not have.
        let body = save.section(&Journey::ID).unwrap().body();
        let body = body[..body.len() - 4].to_vec();
        save.insert(Section::new(Journey::ID, 2, body));
        assert_eq!(save.get::<Journey>(&keys), Ok(Some(stops)));
    }

    #[test]
    fn a_section_that_is_not_read_to_its_end_is_refused() {
        let mut save = sample();
        let mut body = save.section(&Journey::ID).unwrap().body().to_vec();
        body.push(0);
        save.insert(Section::new(Journey::ID, 3, body));
        let state = save.get::<Journey>(&SessionKeys::new(&order()));
        assert_eq!(state, Err(damaged(section("journey"), Damage::TooMuch(1))));
    }

    #[test]
    fn a_state_that_cannot_be_written_leaves_the_save_as_it_was() {
        let small = LoadOrder::from_names(["Base.esm"]).unwrap();
        let mut save = sample();
        let stops: Vec<Stop> = save
            .get::<Journey>(&SessionKeys::new(&order()))
            .unwrap()
            .unwrap();
        let error = save.put::<Journey>(&stops, &SessionKeys::new(&small));
        assert_eq!(error, Err(SaveError::UnknownForm { id: stops[0].door }));
        assert_eq!(save, sample());
    }

    #[test]
    fn a_file_beyond_the_limit_is_refused() {
        // The memory is never touched, so the system never provides it.
        let bytes = vec![0; SaveFile::MAX_BYTES + 1];
        assert_eq!(SaveFile::read(&bytes), Err(SaveError::TooLarge));
        assert_eq!(allowed(SaveFile::MAX_BYTES), Ok(SaveFile::MAX_BYTES));
    }

    /// A file with this head, a right digest and nothing after it.
    fn with_head(head: &[u8]) -> Vec<u8> {
        let mut bytes = [&MAGIC[..], &1_u32.to_le_bytes()].concat();
        bytes.extend(u32::try_from(head.len()).unwrap().to_le_bytes());
        bytes.extend(head);
        bytes.extend(Sha256::of(&bytes).as_bytes());
        bytes
    }

    #[test]
    fn a_head_beyond_its_limit_is_neither_read_nor_written() {
        let most = SaveFile::MAX_HEAD_BYTES;
        assert_eq!(
            SaveFile::read(&with_head(&vec![0; most + 1])),
            Err(SaveError::TooLarge)
        );
        // At the limit it is read, and what it says is refused.
        assert!(matches!(
            SaveFile::read(&with_head(&vec![0; most])),
            Err(SaveError::Damaged { .. })
        ));
        let mut save = sample();
        let long = format!("{}.esp", "a".repeat(most));
        save.header.plugins = vec![PluginKey::new(&long).unwrap()];
        assert_eq!(save.to_bytes(), Err(SaveError::TooLarge));
    }

    #[test]
    fn sections_out_of_order_or_twice_are_refused() {
        for (first, second, accepted) in [("a", "b", true), ("b", "a", false), ("a", "a", false)] {
            let mut head = SectionWriter::default();
            head.raw(&[0; 32]);
            head.u64(1);
            head.list([""; 0], |_, _| Ok(())).unwrap();
            head.list([first, second], |head, name| {
                head.text(name)?;
                head.u32(1);
                head.u32(0);
                head.raw(Sha256::of(b"").as_bytes());
                Ok(())
            })
            .unwrap();
            let read = SaveFile::read(&with_head(&head.into_bytes()));
            assert_eq!(read.is_ok(), accepted, "{first} {second}: {read:?}");
        }
    }

    proptest! {
        #[test]
        fn what_is_written_reads_back(save in any_save()) {
            let bytes = save.to_bytes().unwrap();
            let read = SaveFile::read(&bytes).unwrap();
            prop_assert_eq!(&read, &save);
            prop_assert_eq!(read.to_bytes().unwrap(), bytes);
        }

        #[test]
        fn a_state_comes_back_as_it_was(stops in any_stops()) {
            let order = order();
            let keys = SessionKeys::new(&order);
            let mut save = sample();
            save.put::<Journey>(&stops, &keys).unwrap();
            prop_assert_eq!(save.get::<Journey>(&keys).unwrap(), Some(stops));
        }

        #[test]
        fn a_changed_byte_is_refused_and_its_part_is_named(
            save in any_save(),
            at in any::<Index>(),
            change in 1_u8..,
        ) {
            let bytes = save.to_bytes().unwrap();
            let at = at.index(bytes.len());
            let mut other = bytes.clone();
            other[at] ^= change;
            let error = SaveFile::read(&other).expect_err("a changed byte");
            prop_assert!(names_the_part(&error, &save, &bytes, at), "{at}: {error}");
        }

        #[test]
        fn no_bytes_make_the_reader_panic(
            bytes in vec(any::<u8>(), 0..200),
            head in any::<bool>(),
        ) {
            let bytes = if head { with_head(&bytes) } else { bytes };
            if let Ok(save) = SaveFile::read(&bytes) {
                prop_assert_eq!(save.to_bytes().unwrap(), bytes);
            }
        }

        #[test]
        fn no_body_makes_a_section_panic(body in vec(prop_oneof![0_u8..4, any::<u8>()], 0..200)) {
            let mut save = sample();
            save.insert(Section::new(Journey::ID, Journey::VERSION, body));
            let _ = save.get::<Journey>(&SessionKeys::new(&order()));
        }
    }
}
