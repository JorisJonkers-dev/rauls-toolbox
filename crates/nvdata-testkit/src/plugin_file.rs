// SPDX-License-Identifier: GPL-3.0-only

//! Whole plugin files for the tests of the container reader: a header record, then groups (nested ones included),
//! records with subrecords, subrecords longer than 65 535 bytes behind a size marker, and compressed record bodies,
//! also with a missing or a wrong checksum.
//!
//! Every name, id and byte is made up, and the bytes come from a seeded generator, so a test names a seed and gets the
//! same file every time. The record types are real type names (a fact about the format); nothing else is. The
//! smaller generators of [`crate::plugin`] and [`crate::plugin_builder`] write a header only, or a header and script
//! records; this one writes the structure the container reader walks.
//!
//! The generator does not use the reader's crate: it writes the layout itself, so that a test that reads what it
//! wrote compares two implementations.

use crate::rng::Rng;

/// The flag bit of a compressed record.
const COMPRESSED: u32 = 0x0004_0000;
/// The flag bit of a master file.
const MASTER: u32 = 0x1;

/// How the data of a record is stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Body {
    /// Not compressed.
    Plain,
    /// Compressed, with a correct Adler-32.
    Zlib,
    /// Compressed, and the stream ends after the last deflate block: no Adler-32.
    ZlibNoTrailer,
    /// Compressed, with an Adler-32 that is not the checksum of the data.
    ZlibWrongTrailer,
}

/// One subrecord.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubSpec {
    /// The signature.
    pub sig: [u8; 4],
    /// The data.
    pub data: Vec<u8>,
    /// Written behind a size marker even when the data would fit 16 bits.
    pub extended: bool,
}

impl SubSpec {
    /// A subrecord with these bytes.
    #[must_use]
    pub fn new(sig: &[u8; 4], data: &[u8]) -> Self {
        Self {
            sig: *sig,
            data: data.to_vec(),
            extended: false,
        }
    }
}

/// One record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordSpec {
    /// The record type.
    pub sig: [u8; 4],
    /// The form id as the file stores it.
    pub form_id: u32,
    /// The flags, besides the compressed bit that `body` sets.
    pub flags: u32,
    /// The subrecords.
    pub subs: Vec<SubSpec>,
    /// How the data is stored.
    pub body: Body,
}

impl RecordSpec {
    /// A record of this type and id with no subrecords, stored plain.
    #[must_use]
    pub fn new(sig: &[u8; 4], form_id: u32) -> Self {
        Self {
            sig: *sig,
            form_id,
            flags: 0,
            subs: Vec::new(),
            body: Body::Plain,
        }
    }

    /// Adds a subrecord.
    #[must_use]
    pub fn sub(mut self, sig: &[u8; 4], data: &[u8]) -> Self {
        self.subs.push(SubSpec::new(sig, data));
        self
    }

    /// Sets how the data is stored.
    #[must_use]
    pub fn body(mut self, body: Body) -> Self {
        self.body = body;
        self
    }
}

/// One group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSpec {
    /// The label.
    pub label: [u8; 4],
    /// The type.
    pub kind: i32,
    /// What it holds.
    pub entries: Vec<Entry>,
}

impl GroupSpec {
    /// A top group of the records of one type.
    #[must_use]
    pub fn top(label: &[u8; 4]) -> Self {
        Self {
            label: *label,
            kind: 0,
            entries: Vec::new(),
        }
    }

    /// A group of this type and label.
    #[must_use]
    pub fn new(kind: i32, label: [u8; 4]) -> Self {
        Self {
            label,
            kind,
            entries: Vec::new(),
        }
    }

    /// Adds a record.
    #[must_use]
    pub fn record(mut self, record: RecordSpec) -> Self {
        self.entries.push(Entry::Record(record));
        self
    }

    /// Adds a group.
    #[must_use]
    pub fn group(mut self, group: GroupSpec) -> Self {
        self.entries.push(Entry::Group(group));
        self
    }
}

/// A record or a group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// A record.
    Record(RecordSpec),
    /// A group.
    Group(GroupSpec),
}

/// A whole plugin file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginFile {
    master_flag: bool,
    masters: Vec<String>,
    overridden: Vec<u32>,
    entries: Vec<Entry>,
}

impl PluginFile {
    /// A plugin with no masters, no records and no master flag.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the master flag of the header record.
    #[must_use]
    pub fn master_flag(mut self, set: bool) -> Self {
        self.master_flag = set;
        self
    }

    /// Adds a master name to the header.
    #[must_use]
    pub fn master(mut self, name: &str) -> Self {
        self.masters.push(name.to_owned());
        self
    }

    /// Adds a form id to the `ONAM` list of the header.
    #[must_use]
    pub fn overrides(mut self, form_id: u32) -> Self {
        self.overridden.push(form_id);
        self
    }

    /// Adds a top-level group.
    #[must_use]
    pub fn group(mut self, group: GroupSpec) -> Self {
        self.entries.push(Entry::Group(group));
        self
    }

    /// Adds a top-level record (after the header; real files hold groups there, a reader does not care).
    #[must_use]
    pub fn record(mut self, record: RecordSpec) -> Self {
        self.entries.push(Entry::Record(record));
        self
    }

    /// The number the header's `HEDR` field holds: every record and group but the header record.
    #[must_use]
    pub fn counted(&self) -> u32 {
        fn count(entries: &[Entry]) -> u32 {
            entries
                .iter()
                .map(|entry| match entry {
                    Entry::Record(_) => 1,
                    Entry::Group(group) => 1 + count(&group.entries),
                })
                .sum()
        }
        count(&self.entries)
    }

    /// The bytes of the file.
    ///
    /// # Panics
    /// When a size does not fit its field: a test asked for a file the format cannot hold.
    #[must_use]
    pub fn build(&self) -> Vec<u8> {
        let mut header_data = Vec::new();
        let mut hedr = Vec::new();
        hedr.extend_from_slice(&1.34_f32.to_le_bytes());
        hedr.extend_from_slice(&self.counted().to_le_bytes());
        hedr.extend_from_slice(&0x800_u32.to_le_bytes());
        push_sub(&mut header_data, *b"HEDR", &hedr, false);
        push_sub(&mut header_data, *b"CNAM", b"tester\0", false);
        for master in &self.masters {
            let mut name = master.as_bytes().to_vec();
            name.push(0);
            push_sub(&mut header_data, *b"MAST", &name, false);
            push_sub(&mut header_data, *b"DATA", &0_u64.to_le_bytes(), false);
        }
        if !self.overridden.is_empty() {
            let list: Vec<u8> = self
                .overridden
                .iter()
                .flat_map(|id| id.to_le_bytes())
                .collect();
            push_sub(&mut header_data, *b"ONAM", &list, false);
        }
        let mut out = Vec::new();
        push_record_header(
            &mut out,
            *b"TES4",
            header_data.len(),
            if self.master_flag { MASTER } else { 0 },
            0,
        );
        out.extend_from_slice(&header_data);
        write_entries(&self.entries, &mut out);
        out
    }
}

fn push_sub(out: &mut Vec<u8>, sig: [u8; 4], data: &[u8], extended: bool) {
    match u16::try_from(data.len()) {
        Ok(small) if !extended => {
            out.extend_from_slice(&sig);
            out.extend_from_slice(&small.to_le_bytes());
        }
        _ => {
            out.extend_from_slice(b"XXXX");
            out.extend_from_slice(&4_u16.to_le_bytes());
            out.extend_from_slice(&u32::try_from(data.len()).expect("fits").to_le_bytes());
            out.extend_from_slice(&sig);
            out.extend_from_slice(&0_u16.to_le_bytes());
        }
    }
    out.extend_from_slice(data);
}

fn push_record_header(out: &mut Vec<u8>, sig: [u8; 4], size: usize, flags: u32, form_id: u32) {
    out.extend_from_slice(&sig);
    out.extend_from_slice(&u32::try_from(size).expect("record fits").to_le_bytes());
    out.extend_from_slice(&flags.to_le_bytes());
    out.extend_from_slice(&form_id.to_le_bytes());
    out.extend_from_slice(&0_u32.to_le_bytes());
    out.extend_from_slice(&15_u16.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
}

fn write_entries(entries: &[Entry], out: &mut Vec<u8>) {
    for entry in entries {
        match entry {
            Entry::Record(record) => write_record(record, out),
            Entry::Group(group) => {
                let start = out.len();
                out.extend_from_slice(b"GRUP");
                out.extend_from_slice(&[0; 4]);
                out.extend_from_slice(&group.label);
                out.extend_from_slice(&group.kind.to_le_bytes());
                out.extend_from_slice(&[0; 8]);
                write_entries(&group.entries, out);
                let size = u32::try_from(out.len() - start).expect("group fits");
                out[start + 4..start + 8].copy_from_slice(&size.to_le_bytes());
            }
        }
    }
}

fn write_record(record: &RecordSpec, out: &mut Vec<u8>) {
    let mut plain = Vec::new();
    for sub in &record.subs {
        push_sub(&mut plain, sub.sig, &sub.data, sub.extended);
    }
    let (flags, data) = match record.body {
        Body::Plain => (record.flags, plain),
        compressed => {
            let mut stream = miniz_oxide::deflate::compress_to_vec_zlib(&plain, 6);
            match compressed {
                Body::ZlibNoTrailer => stream.truncate(stream.len() - 4),
                Body::ZlibWrongTrailer => {
                    let last = stream.len() - 1;
                    stream[last] ^= 0x5A;
                }
                _ => {}
            }
            let mut data = u32::try_from(plain.len())
                .expect("fits")
                .to_le_bytes()
                .to_vec();
            data.extend_from_slice(&stream);
            (record.flags | COMPRESSED, data)
        }
    };
    push_record_header(out, record.sig, data.len(), flags, record.form_id);
    out.extend_from_slice(&data);
}

/// Made-up record types, group labels and subrecord signatures the random generator picks from.
const RECORD_TYPES: [&[u8; 4]; 5] = [b"GLOB", b"MISC", b"NPC_", b"WEAP", b"QUST"];
const SUB_TYPES: [&[u8; 4]; 6] = [b"EDID", b"DATA", b"FULL", b"MODL", b"SCRI", b"CNTO"];

fn random_record(rng: &mut Rng, sig: [u8; 4], form_id: u32) -> RecordSpec {
    let mut record = RecordSpec::new(&sig, form_id);
    for _ in 0..rng.below(5) {
        let sub_sig = SUB_TYPES[rng.below(6) as usize];
        let len = match rng.below(20) {
            0 => 0,
            1 => 65_535,
            2 => 70_000 + rng.below(3000) as usize,
            _ => rng.below(60) as usize,
        };
        let data: Vec<u8> = (0..len)
            .map(|_| u8::try_from(rng.below(256)).unwrap_or(0))
            .collect();
        let mut sub = SubSpec::new(sub_sig, &data);
        // A marker in front of a subrecord that would have fitted: kept as it is by a rewrite.
        sub.extended = len > 0xFFFF || rng.below(25) == 0;
        record.subs.push(sub);
    }
    record.flags = if rng.below(8) == 0 { 0x20 } else { 0 };
    record.body = match rng.below(10) {
        0..=5 => Body::Plain,
        6..=7 => Body::Zlib,
        8 => Body::ZlibNoTrailer,
        _ => Body::ZlibWrongTrailer,
    };
    record
}

fn next_form_id(rng: &mut Rng, next: &mut u32) -> u32 {
    *next += 1;
    let top = match rng.below(4) {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 9,
    };
    (top << 24) | *next
}

/// A random plugin for `seed`: `groups` top groups of records, one of them a chain of nested groups (cell children,
/// temporary references) when `groups` is above 2. The form ids are made up, and some use a master index past the
/// masters of the file, as a damaged file can.
#[must_use]
pub fn generated(seed: u64, groups: u32) -> Vec<u8> {
    let mut rng = Rng::new(seed);
    let mut file = PluginFile::new()
        .master_flag(rng.below(2) == 0)
        .master("MadeUpBase.esm")
        .master("MadeUpPatch.esp");
    let mut next_id = 0x800_u32;
    for index in 0..groups {
        let sig = RECORD_TYPES[(index % 5) as usize];
        let mut group = GroupSpec::top(sig);
        for _ in 0..rng.below(6) {
            let form_id = next_form_id(&mut rng, &mut next_id);
            group = group.record(random_record(&mut rng, *sig, form_id));
        }
        file = file.group(group);
    }
    if groups > 2 {
        let cell_id = next_form_id(&mut rng, &mut next_id);
        let (first, second) = (
            next_form_id(&mut rng, &mut next_id),
            next_form_id(&mut rng, &mut next_id),
        );
        let temporary = GroupSpec::new(9, cell_id.to_le_bytes())
            .record(random_record(&mut rng, *b"REFR", first))
            .record(random_record(&mut rng, *b"REFR", second));
        let children = GroupSpec::new(6, cell_id.to_le_bytes()).group(temporary);
        let block = GroupSpec::new(2, 0_i32.to_le_bytes())
            .record(random_record(&mut rng, *b"CELL", cell_id))
            .group(children);
        file = file.group(GroupSpec::top(b"CELL").group(block));
    }
    if rng.below(2) == 0 {
        file = file.overrides(0x0100_0801);
    }
    file.build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_with_nothing_is_the_header_record_alone() {
        let bytes = PluginFile::new().build();
        assert_eq!(&bytes[..4], b"TES4");
        let size = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        assert_eq!(bytes.len(), 24 + size);
    }

    #[test]
    fn the_counted_records_are_every_record_and_group_but_the_header() {
        let file = PluginFile::new().group(
            GroupSpec::top(b"GLOB")
                .record(RecordSpec::new(b"GLOB", 1))
                .group(GroupSpec::new(6, [0; 4]).record(RecordSpec::new(b"REFR", 2))),
        );
        assert_eq!(file.counted(), 4);
    }

    #[test]
    fn the_same_seed_gives_the_same_bytes_and_other_seeds_other_bytes() {
        assert_eq!(generated(3, 4), generated(3, 4));
        assert_ne!(generated(3, 4), generated(4, 4));
    }

    #[test]
    fn a_big_subrecord_has_a_size_marker_and_a_compressed_body_is_flagged() {
        let big = RecordSpec::new(b"MISC", 1)
            .sub(b"DATA", &vec![7; 70_000])
            .body(Body::Zlib);
        let bytes = PluginFile::new().record(big).build();
        let header_len = 24 + u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let flags = u32::from_le_bytes(bytes[header_len + 8..header_len + 12].try_into().unwrap());
        assert_eq!(flags & COMPRESSED, COMPRESSED);
    }
}
