// SPDX-License-Identifier: GPL-3.0-only

//! The values of a message as bytes: little-endian numbers, and the length before every list and every text.

use std::fmt;

use nvbase_digest::Sha256;

/// Bytes that are no message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Malformed {
    /// How many bytes were read before that was clear.
    pub at: usize,
    /// What is wrong.
    pub problem: &'static str,
}

impl fmt::Display for Malformed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, at byte {}", self.problem, self.at)
    }
}

impl std::error::Error for Malformed {}

/// Something that is over a limit of the protocol, so the other side would refuse it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooLarge {
    /// What it is.
    pub what: &'static str,
    /// How many there are.
    pub len: usize,
    /// How many are allowed.
    pub most: usize,
}

impl fmt::Display for TooLarge {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { what, len, most } = self;
        write!(f, "{len} {what}, and {most} are allowed")
    }
}

impl std::error::Error for TooLarge {}

/// Writes the values of a message. Whatever is over a limit is an error here, so nothing is sent that nobody reads.
#[derive(Debug, Default)]
pub struct Writer {
    bytes: Vec<u8>,
}

impl Writer {
    pub fn u8(&mut self, value: u8) {
        self.bytes.push(value);
    }

    pub fn u16(&mut self, value: u16) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn u32(&mut self, value: u32) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn u64(&mut self, value: u64) {
        self.bytes.extend_from_slice(&value.to_le_bytes());
    }

    pub fn bool(&mut self, value: bool) {
        self.u8(u8::from(value));
    }

    pub fn digest(&mut self, value: &Sha256) {
        self.bytes.extend_from_slice(value.as_bytes());
    }

    pub fn bytes(&mut self, what: &'static str, value: &[u8], most: usize) -> Result<(), TooLarge> {
        self.count(what, value.len(), most)?;
        self.bytes.extend_from_slice(value);
        Ok(())
    }

    pub fn list<T>(
        &mut self,
        what: &'static str,
        items: &[T],
        most: usize,
        mut each: impl FnMut(&mut Self, &T) -> Result<(), TooLarge>,
    ) -> Result<(), TooLarge> {
        self.count(what, items.len(), most)?;
        items.iter().try_for_each(|item| each(self, item))
    }

    fn count(&mut self, what: &'static str, len: usize, most: usize) -> Result<(), TooLarge> {
        let small = u32::try_from(len).ok().filter(|_| len <= most);
        self.u32(small.ok_or(TooLarge { what, len, most })?);
        Ok(())
    }

    pub fn finish(self, most: usize) -> Result<Vec<u8>, TooLarge> {
        let len = self.bytes.len();
        if len > most {
            let what = "bytes in a message";
            return Err(TooLarge { what, len, most });
        }
        Ok(self.bytes)
    }
}

/// Reads the values of a message, in the order in which they were written.
#[derive(Debug)]
pub struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    pub const fn wrong(&self, problem: &'static str) -> Malformed {
        Malformed {
            at: self.at,
            problem,
        }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], Malformed> {
        let rest = &self.bytes[self.at..];
        let taken = rest.get(..len).ok_or(self.wrong("the message ends"))?;
        self.at += len;
        Ok(taken)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Malformed> {
        let taken = self.take(N)?;
        taken.try_into().map_err(|_| self.wrong("the message ends"))
    }

    pub fn u8(&mut self) -> Result<u8, Malformed> {
        self.array().map(u8::from_le_bytes)
    }

    pub fn u16(&mut self) -> Result<u16, Malformed> {
        self.array().map(u16::from_le_bytes)
    }

    pub fn u32(&mut self) -> Result<u32, Malformed> {
        self.array().map(u32::from_le_bytes)
    }

    pub fn u64(&mut self) -> Result<u64, Malformed> {
        self.array().map(u64::from_le_bytes)
    }

    pub fn bool(&mut self) -> Result<bool, Malformed> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(self.wrong("a value is neither yes nor no")),
        }
    }

    pub fn digest(&mut self) -> Result<Sha256, Malformed> {
        self.array::<{ nvbase_digest::LEN }>().map(Sha256::from)
    }

    pub fn bytes(&mut self, most: usize) -> Result<&'a [u8], Malformed> {
        let len = self.count(most)?;
        self.take(len)
    }

    pub fn text(&mut self, most: usize) -> Result<&'a str, Malformed> {
        let bytes = self.bytes(most)?;
        std::str::from_utf8(bytes).map_err(|_| self.wrong("a text is not UTF-8"))
    }

    /// Reads a list. Its room grows with the items that are really there.
    pub fn list<T>(
        &mut self,
        most: usize,
        mut each: impl FnMut(&mut Self) -> Result<T, Malformed>,
    ) -> Result<Vec<T>, Malformed> {
        let count = self.count(most)?;
        let mut items = Vec::new();
        for _ in 0..count {
            items.push(each(self)?);
        }
        Ok(items)
    }

    /// The length of a list or a text, whose items have at least one byte each.
    fn count(&mut self, most: usize) -> Result<usize, Malformed> {
        let count = self.u32()? as usize;
        if count > most {
            Err(self.wrong("a list or a text is longer than allowed"))
        } else if count > self.bytes.len() - self.at {
            Err(self.wrong("a list or a text is longer than the message"))
        } else {
            Ok(count)
        }
    }

    pub fn finish(self) -> Result<(), Malformed> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(self.wrong("the message goes on after its end"))
        }
    }
}
