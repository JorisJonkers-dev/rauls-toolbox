// SPDX-License-Identifier: GPL-3.0-only
//! The file as it is stored: sections with a number, one after the other and one in the other.
//!
//! A section has no length. How long it is follows from its number, so a number that is not described ends the reading
//! (C2). A block is a section that has others inside, up to one that ends it (C4).

use crate::{MAX_DEPTH, MAX_SECTIONS, Result, TreeError};

/// The number of the first section.
const FIRST: u32 = 1000;
const MAGIC: &[u8] = b"__IdvSpt_02_";

/// One section, with what is inside of it if it is a block. The end of a block is not in the list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Section {
    /// Its number, which says what it is.
    pub number: u32,
    /// What it holds itself.
    pub value: Value,
    /// The sections inside of it.
    pub inside: Vec<Section>,
    /// Where it starts in the file. Not written.
    pub at: usize,
}

/// What a section holds.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Value {
    /// Nothing: it only marks a place.
    #[default]
    Mark,
    /// One byte, for most a switch.
    Byte(u8),
    /// A whole number.
    Int(i32),
    /// As many numbers as its section number says.
    Floats(Vec<f32>),
    /// A text, or a curve that is written as a text.
    Text(Vec<u8>),
    /// Pieces of a picture: four corners of two numbers each.
    Quads(Vec<[f32; 8]>),
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Mark,
    Byte,
    Int,
    Floats(usize),
    Text,
    Quads,
}

impl Kind {
    fn fits(self, value: &Value) -> bool {
        match (self, value) {
            (Self::Floats(count), Value::Floats(numbers)) => numbers.len() == count,
            (Self::Mark, Value::Mark)
            | (Self::Byte, Value::Byte(_))
            | (Self::Int, Value::Int(_))
            | (Self::Text, Value::Text(_))
            | (Self::Quads, Value::Quads(_)) => true,
            _ => false,
        }
    }
}

/// What the sections hold that are described, by their numbers in order (C3).
pub(crate) const KINDS: [(Kind, &[u32]); 13] = [
    (
        Kind::Text,
        &[
            1000, 2000, 4003, 6000, 6001, 6002, 6003, 6004, 6005, 6006, 6007, 6017, 13005, 14002,
            18005, 20002, 26013, 26014, 26018, 26019, 26020, 26022, 60006, 70002, 70003, 70004,
            70005, 70006, 70007, 70008, 71003,
        ],
    ),
    (
        Kind::Mark,
        &[
            1001, 1002, 1003, 1004, 1005, 1007, 1008, 1009, 1010, 1011, 1012, 1015, 1016, 1017,
            7000, 7001, 8000, 8001, 9000, 9001, 9005, 9006, 10000, 10001, 11000, 11001, 12000,
            12001, 13000, 13001, 14000, 14001, 15000, 15001, 16000, 16001, 18000, 18001, 19000,
            19001, 20000, 20001, 25000, 25001, 26000, 26001, 26002, 26003, 27000, 27001, 28000,
            28001, 29000, 29001, 30000, 30001, 40000, 40001, 40006, 40007, 40008, 50000, 50001,
            50002, 50003, 60000, 60001, 60002, 60003, 60004, 60005, 60009, 70000, 70001, 71000,
            71002, 71005, 71011, 71014, 71015, 72000, 72004, 73000, 73001, 73002, 73003, 74000,
            74001, 75000, 75001,
        ],
    ),
    (
        Kind::Byte,
        &[
            2002, 3003, 3006, 3009, 4000, 5006, 6015, 6016, 13007, 15002, 20003, 20004, 22000,
            25007, 26009, 26023, 27002, 28002, 50006, 50007, 50009, 50011, 50012, 50018, 72001,
            75004,
        ],
    ),
    (
        Kind::Int,
        &[
            1006, 1014, 2004, 2005, 3001, 3008, 6008, 6009, 8002, 8004, 8007, 8008, 9002, 9007,
            9011, 11002, 13002, 13003, 13004, 13006, 13008, 13009, 14007, 14008, 16003, 16013,
            19002, 25003, 25004, 25005, 25006, 26008, 26012, 27004, 28004, 29002, 40002, 60007,
            60008, 71001, 71004, 71012, 71013, 72003,
        ],
    ),
    (
        Kind::Floats(1),
        &[
            2001, 2003, 2006, 2007, 3000, 3002, 3004, 3005, 3007, 3010, 4002, 4007, 5005, 6010,
            6011, 6012, 6013, 6014, 8006, 9003, 9004, 9008, 9009, 9010, 9012, 9013, 9014, 13010,
            13011, 13012, 13013, 14003, 14004, 14005, 14006, 15003, 16002, 16004, 16005, 16006,
            16007, 16008, 16009, 16010, 16011, 16012, 16014, 21000, 21001, 23002, 23003, 25002,
            26004, 26005, 26006, 26007, 26010, 26011, 26015, 26016, 26017, 26021, 27003, 27005,
            27006, 28003, 30002, 30003, 30004, 30005, 30006, 30007, 30008, 30009, 40003, 40004,
            40005, 50004, 50005, 50008, 50010, 50013, 50014, 50015, 50016, 50017, 72005, 72006,
            73004, 73005, 73006, 74002, 75002, 75003, 75005,
        ],
    ),
    (Kind::Floats(2), &[71010]),
    (
        Kind::Floats(3),
        &[
            4001, 4004, 4005, 4006, 5000, 5001, 5002, 5003, 5004, 18002, 18003, 18004, 71006,
            71007, 71008, 71009,
        ],
    ),
    (Kind::Floats(4), &[12002]),
    (Kind::Floats(5), &[12003]),
    (Kind::Floats(6), &[12004]),
    (Kind::Floats(8), &[20005]),
    (Kind::Floats(13), &[8003, 8005, 8009]),
    (Kind::Quads, &[10002, 10003, 10004]),
];

fn kind(number: u32) -> Option<Kind> {
    let mut kinds = KINDS.iter();
    kinds.find_map(|(kind, numbers)| numbers.binary_search(&number).is_ok().then_some(*kind))
}

/// The section that ends a block. None when it is no block.
pub(crate) fn end_of(block: u32) -> Option<u32> {
    match block {
        9005 | 7000 | 8000 | 9000 | 10000 | 11000 | 12000 | 13000 | 14000 | 15000 | 16000
        | 18000 | 19000 | 20000 | 25000 | 26000 | 26002 | 27000 | 28000 | 29000 | 30000 | 40000
        | 40006 | 40007 | 50000 | 50002 | 60000 | 70000 | 73000 | 73002 | 74000 | 75000 | 1000
        | 1002 | 1004 | 1007 | 1009 | 1011 | 1014 | 1016 => Some(block + 1),
        71000 => Some(71015),
        71002 => Some(71014),
        71005 => Some(71011),
        72000 => Some(72004),
        _ => None,
    }
}

/// The section that ends one block and starts the next.
const END_AND_BLOCK: u32 = 40007;

/// Sections that say how many there are of another one beside them. [`LEVELS`] says how many are inside of it.
const COUNTS: [(u32, u32); 5] = [
    (1006, 1007),
    (13008, 14000),
    (71001, 71002),
    (71004, 71005),
    (71012, 71013),
];
const LEVELS: (u32, u32) = (1014, 1016);

/// Whether a section only says how many there are of others.
pub(crate) fn is_count(number: u32) -> bool {
    COUNTS.iter().any(|(count, _)| *count == number)
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn take(&mut self, needed: usize) -> Result<&[u8]> {
        let at = self.at;
        let end = at.checked_add(needed);
        let bytes = end.and_then(|end| self.data.get(at..end));
        let bytes = bytes.ok_or(TreeError::Truncated { at, needed })?;
        self.at += needed;
        Ok(bytes)
    }

    fn word(&mut self) -> Result<[u8; 4]> {
        let mut out = [0; 4];
        out.copy_from_slice(self.take(4)?);
        Ok(out)
    }

    fn floats<const N: usize>(&mut self) -> Result<[f32; N]> {
        let mut out = [0.0; N];
        for number in &mut out {
            *number = f32::from_le_bytes(self.word()?);
        }
        Ok(out)
    }

    /// A count of things of `size` bytes each that follow it.
    fn count(&mut self, what: &'static str, size: usize) -> Result<usize> {
        let count = u32::from_le_bytes(self.word()?);
        let room = (self.data.len() - self.at) / size;
        let fits = usize::try_from(count).ok().filter(|count| *count <= room);
        fits.ok_or(TreeError::BadCount {
            what,
            count,
            at: self.at,
            room,
        })
    }

    fn value(&mut self, kind: Kind) -> Result<Value> {
        Ok(match kind {
            Kind::Mark => Value::Mark,
            Kind::Byte => Value::Byte(self.take(1)?[0]),
            Kind::Int => Value::Int(i32::from_le_bytes(self.word()?)),
            Kind::Floats(count) => {
                let numbers = (0..count).map(|_| Ok(self.floats::<1>()?[0]));
                Value::Floats(numbers.collect::<Result<_>>()?)
            }
            Kind::Text => {
                let letters = self.count("letters", 1)?;
                Value::Text(self.take(letters)?.to_vec())
            }
            Kind::Quads => {
                let quads = self.count("pieces of a picture", 32)?;
                Value::Quads((0..quads).map(|_| self.floats()).collect::<Result<_>>()?)
            }
        })
    }
}

/// Reads a whole file.
///
/// # Errors
/// When the bytes are no such file, end too early, have a section that is not described, or have blocks that do not
/// fit into each other. The error says where.
pub fn read(bytes: &[u8]) -> Result<Vec<Section>> {
    let magic = [&FIRST.to_le_bytes(), &[12, 0, 0, 0], MAGIC].concat();
    if !bytes.starts_with(&magic) {
        return Err(TreeError::BadMagic);
    }
    let mut reader = Reader { data: bytes, at: 0 };
    // The sections of the innermost open block, and the blocks around it with theirs.
    let mut inside = Vec::new();
    let mut open: Vec<(Section, Vec<Section>)> = Vec::new();
    let (mut count, mut after) = (0, 0);
    while reader.at < bytes.len() {
        let at = reader.at;
        if count == MAX_SECTIONS {
            return Err(TreeError::TooManySections { at });
        }
        count += 1;
        let number = u32::from_le_bytes(reader.word()?);
        let kind = kind(number).ok_or(TreeError::UnknownSection { number, at, after })?;
        after = number;
        let is_end = ends(number);
        if is_end {
            let innermost = open.last().map(|(block, _)| block.number);
            if innermost.and_then(end_of) != Some(number) {
                let open = innermost;
                return Err(TreeError::WrongEnd { number, at, open });
            }
            if let Some((mut block, around)) = open.pop() {
                block.inside = std::mem::replace(&mut inside, around);
                check_counts(&block)?;
                inside.push(block);
            }
        }
        if is_end && number != END_AND_BLOCK {
            continue;
        }
        let section = Section {
            number,
            value: reader.value(kind)?,
            inside: Vec::new(),
            at,
        };
        if end_of(number).is_none() {
            inside.push(section);
        } else if open.len() == MAX_DEPTH {
            return Err(TreeError::TooDeep { at });
        } else {
            open.push((section, std::mem::take(&mut inside)));
        }
    }
    match open.pop() {
        Some((Section { number, at, .. }, _)) => Err(TreeError::NotClosed { number, at }),
        None => Ok(inside),
    }
}

/// Whether a section with this number ends a block.
fn ends(number: u32) -> bool {
    // An end is one more than its block, but for four of them.
    let block = match number {
        71015 => 71000,
        71014 => 71002,
        71011 => 71005,
        72004 => 72000,
        _ => number.wrapping_sub(1),
    };
    end_of(block) == Some(number)
}

fn check_counts(block: &Section) -> Result<()> {
    // Counted once and not again for each section that says a number, of which a file may have very many.
    let how_many = |counted: u32| block.inside.iter().filter(|s| s.number == counted).count();
    let agree = |one: &Section, found: usize| match one.value {
        Value::Int(said) if usize::try_from(said) != Ok(found) => Err(TreeError::Disagree {
            number: one.number,
            said,
            found,
            at: one.at,
        }),
        _ => Ok(()),
    };
    if block.number == LEVELS.0 {
        agree(block, how_many(LEVELS.1))?;
    }
    for (count, counted) in COUNTS {
        let found = how_many(counted);
        let mut counts = block.inside.iter().filter(|s| s.number == count);
        counts.try_for_each(|one| agree(one, found))?;
    }
    Ok(())
}

/// Writes a file. What [`read`] gave comes back byte for byte.
///
/// # Errors
/// When a section that was made in code holds another kind of value than its number says, or has others inside and is no
/// block. What [`read`] refuses is refused with the same error, and the place in the file that it would have been.
pub fn write(sections: &[Section]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    put(&mut out, sections, &mut Vec::new())?;
    read(&out)?;
    Ok(out)
}

/// `open` are the blocks around the sections, as many as there may be: a deeper one is refused before this goes into it.
fn put(out: &mut Vec<u8>, sections: &[Section], open: &mut Vec<u32>) -> Result<()> {
    let put_len = |out: &mut Vec<u8>, len: usize| {
        let len = u32::try_from(len).unwrap_or(u32::MAX);
        out.extend_from_slice(&len.to_le_bytes());
    };
    let mut before = None;
    for section in sections {
        let Section { number, .. } = *section;
        let (at, end) = (out.len(), end_of(number));
        // A number that is not described is left to the reader, which knows the section in front of it.
        let fits = kind(number).is_none_or(|kind| kind.fits(&section.value));
        if !fits || (end.is_none() && !section.inside.is_empty()) {
            return Err(TreeError::WrongKind { number, at });
        }
        if number == END_AND_BLOCK && before.and_then(end_of) != Some(number) {
            let open = open.last().copied();
            return Err(TreeError::WrongEnd { number, at, open });
        }
        if end.is_some() && open.len() == MAX_DEPTH {
            return Err(TreeError::TooDeep { at });
        }
        before = Some(number);
        out.extend_from_slice(&number.to_le_bytes());
        match &section.value {
            Value::Mark => {}
            Value::Byte(byte) => out.push(*byte),
            Value::Int(number) => out.extend_from_slice(&number.to_le_bytes()),
            Value::Floats(numbers) => {
                out.extend(numbers.iter().flat_map(|number| number.to_le_bytes()));
            }
            Value::Text(text) => {
                put_len(out, text.len());
                out.extend_from_slice(text);
            }
            Value::Quads(quads) => {
                put_len(out, quads.len());
                let numbers = quads.as_flattened().iter();
                out.extend(numbers.flat_map(|number| number.to_le_bytes()));
            }
        }
        if let Some(end) = end {
            open.push(number);
            put(out, &section.inside, open)?;
            open.pop();
            if end != END_AND_BLOCK {
                out.extend_from_slice(&end.to_le_bytes());
            }
        }
    }
    Ok(())
}
