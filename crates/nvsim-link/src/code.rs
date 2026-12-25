// SPDX-License-Identifier: GPL-3.0-only

//! The code that a host gives to friends.
//!
//! These bytes, written as text:
//!
//! | Bytes | Say |
//! | --- | --- |
//! | 1 | The version (4 bits), how many IPv4 addresses there are (2 bits) and how many IPv6 addresses (2 bits) |
//! | 2 | The port, high byte first |
//! | 4 each | The IPv4 addresses |
//! | 16 each | The IPv6 addresses |
//! | 8 | The fingerprint of the host |
//! | 8 | The word of the session |
//! | 2 | A check of everything before, high byte first |

use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::keys::{Fingerprint, Word};

/// The version of the code and of everything that travels between the machines. Whoever changes either raises it.
const VERSION: u8 = 1;

/// The most addresses of each kind: at home, outside, and one more.
const ADDRESSES: usize = 3;

/// The digits and letters of a code, in the order of their value: the base32 of Douglas Crockford, which leaves out I, L,
/// O and U.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// How many letters stand together.
const GROUP: usize = 5;

/// The most letters of a code: one with every address that fits.
const MOST_LETTERS: usize = (3 + ADDRESSES * (4 + 16) + 8 + 8 + 2) * 8 / 5 + 1;

/// Everything that a guest needs to join a session: where the host is, how to recognise it, and the word that lets the
/// guest in.
///
/// It is a secret. Whoever has it can join, so it has no [`Display`](fmt::Display), its [`Debug`] says nothing, and no
/// error of this crate repeats a part of it. It is worth nothing once the session is over.
#[derive(Clone, PartialEq, Eq)]
pub struct Code {
    pub(crate) port: u16,
    /// Those of IPv4 come first.
    pub(crate) addresses: Vec<IpAddr>,
    pub(crate) fingerprint: Fingerprint,
    pub(crate) word: Word,
}

/// Why there is no code for these addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoCode {
    /// There is no address.
    NoAddress,
    /// There are more than three addresses of one kind.
    TooManyAddresses,
    /// No other machine can reach this one there.
    NotReachable(IpAddr),
}

/// Why a text is no code. It never says which text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadCode {
    /// A letter is wrong or missing, or it is no code at all.
    Mistyped,
    /// A game of another version made it.
    OtherVersion,
}

impl Code {
    pub(crate) fn new(
        port: u16,
        addresses: &[IpAddr],
        word: Word,
        fingerprint: Fingerprint,
    ) -> Result<Self, NoCode> {
        let mut unique: Vec<IpAddr> = Vec::new();
        for address in addresses.iter().map(IpAddr::to_canonical) {
            if !is_reachable(address) {
                return Err(NoCode::NotReachable(address));
            }
            if !unique.contains(&address) {
                unique.push(address);
            }
        }
        unique.sort_by_key(IpAddr::is_ipv6);
        let of_v4 = unique.iter().filter(|address| address.is_ipv4()).count();
        if unique.is_empty() {
            return Err(NoCode::NoAddress);
        }
        if of_v4 > ADDRESSES || unique.len() - of_v4 > ADDRESSES {
            return Err(NoCode::TooManyAddresses);
        }
        Ok(Self {
            port,
            addresses: unique,
            fingerprint,
            word,
        })
    }

    /// The code as text: digits and capital letters in groups of five. One with a single IPv4 address has 40 of them.
    #[must_use]
    pub fn to_text(&self) -> String {
        let [mut of_v4, mut of_v6] = [0_u8; 2];
        let mut addresses = Vec::new();
        for address in &self.addresses {
            match address {
                IpAddr::V4(address) => {
                    of_v4 += 1;
                    addresses.extend(address.octets());
                }
                IpAddr::V6(address) => {
                    of_v6 += 1;
                    addresses.extend(address.octets());
                }
            }
        }
        let mut bytes = vec![VERSION << 4 | of_v4 << 2 | of_v6];
        bytes.extend(self.port.to_be_bytes());
        bytes.extend(addresses);
        bytes.extend(self.fingerprint.0);
        bytes.extend(self.word.0);
        bytes.extend(check(&bytes).to_be_bytes());
        in_groups(&to_letters(&bytes))
    }

    /// Reads a code. Capitals and small letters are the same, I and L are a 1, O is a 0, and everything between the
    /// letters is left out.
    ///
    /// # Errors
    ///
    /// Returns [`BadCode`]. One wrong letter is always found, and so are two that changed places.
    pub fn read(text: &str) -> Result<Self, BadCode> {
        let bytes = to_bytes(text).ok_or(BadCode::Mistyped)?;
        let (bytes, sum) = bytes.split_last_chunk().ok_or(BadCode::Mistyped)?;
        if check(bytes) != u16::from_be_bytes(*sum) {
            return Err(BadCode::Mistyped);
        }
        let (&[head], bytes) = bytes.split_first_chunk().ok_or(BadCode::Mistyped)?;
        if head >> 4 != VERSION {
            return Err(BadCode::OtherVersion);
        }
        Self::fields(head, bytes).ok_or(BadCode::Mistyped)
    }

    /// Reads what stands behind the first byte. There is nothing when that has another length.
    fn fields(head: u8, bytes: &[u8]) -> Option<Self> {
        let (port, mut bytes) = bytes.split_first_chunk()?;
        let mut addresses = Vec::new();
        for _ in 0..head >> 2 & 3 {
            let (address, rest) = bytes.split_first_chunk::<4>()?;
            addresses.push(Ipv4Addr::from(*address).into());
            bytes = rest;
        }
        for _ in 0..head & 3 {
            let (address, rest) = bytes.split_first_chunk::<16>()?;
            addresses.push(Ipv6Addr::from(*address).into());
            bytes = rest;
        }
        let (fingerprint, bytes) = bytes.split_first_chunk()?;
        let word = bytes.try_into().ok()?;
        let port = u16::from_be_bytes(*port);
        let code = Self::new(port, &addresses, Word(word), Fingerprint(*fingerprint)).ok()?;
        // A code has only one way to write it.
        (code.addresses == addresses).then_some(code)
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Code(..)")
    }
}

/// Whether another machine can send something there.
fn is_reachable(address: IpAddr) -> bool {
    let is_local = match address {
        // Such an address needs the name of a network card with it, which differs on every machine.
        IpAddr::V6(address) => address.is_unicast_link_local(),
        IpAddr::V4(address) => address.is_broadcast(),
    };
    !(is_local || address.is_unspecified() || address.is_multicast())
}

/// The CRC-16 with the polynomial 0x1021 that starts with ones. It finds every mistake within 16 bits in a row, so within
/// three letters.
fn check(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xFFFF, |sum, &byte| {
        (0..8).fold(sum ^ u16::from(byte) << 8, |sum, _| {
            sum << 1 ^ if sum & 0x8000 == 0 { 0 } else { 0x1021 }
        })
    })
}

/// Five bits become a letter, and the last letter is filled up with zeros.
fn to_letters(bytes: &[u8]) -> Vec<u8> {
    let mut letters = Vec::new();
    let (mut bits, mut count) = (0_u32, 0);
    for &byte in bytes {
        bits = bits << 8 | u32::from(byte);
        count += 8;
        while count >= 5 {
            count -= 5;
            letters.push(LETTERS[(bits >> count & 31) as usize]);
        }
    }
    if count > 0 {
        letters.push(LETTERS[(bits << (5 - count) & 31) as usize]);
    }
    letters
}

fn in_groups(letters: &[u8]) -> String {
    let mut text = String::new();
    for (number, &letter) in letters.iter().enumerate() {
        if number > 0 && number % GROUP == 0 {
            text.push('-');
        }
        text.push(char::from(letter));
    }
    text
}

/// The bytes of a text. There are none when a letter does not belong there, or when there are too many or too few.
fn to_bytes(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    let (mut bits, mut count) = (0_u32, 0);
    let letters = text.chars().filter(|letter| letter.is_alphanumeric());
    for (number, letter) in letters.enumerate() {
        let letter = match letter.to_ascii_uppercase() {
            'I' | 'L' => '1',
            'O' => '0',
            letter => letter,
        };
        let value = LETTERS.iter().position(|&l| char::from(l) == letter)?;
        if number >= MOST_LETTERS {
            return None;
        }
        bits = bits << 5 | u32::try_from(value).ok()?;
        count += 5;
        if count >= 8 {
            count -= 8;
            bytes.push((bits >> count & 0xFF) as u8);
        }
    }
    let is_filled_with_zeros = count < 5 && bits & ((1 << count) - 1) == 0;
    is_filled_with_zeros.then_some(bytes)
}

impl fmt::Display for NoCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAddress => {
                f.write_str("a code needs an address at which others reach this machine")
            }
            Self::TooManyAddresses => {
                write!(
                    f,
                    "a code holds at most {ADDRESSES} addresses of IPv4 and as many of IPv6"
                )
            }
            Self::NotReachable(address) => {
                write!(f, "no other machine can reach this one at {address}")
            }
        }
    }
}

impl std::error::Error for NoCode {}

impl fmt::Display for BadCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Mistyped => "this is not a whole code: a letter is wrong or missing",
            Self::OtherVersion => "this code was made by another version of the game",
        })
    }
}

impl std::error::Error for BadCode {}

#[cfg(test)]
mod tests {
    use proptest::collection::vec;
    use proptest::prelude::*;

    use super::*;

    /// An address from the block for examples.
    const AN_ADDRESS: IpAddr = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 7));

    fn code(addresses: &[IpAddr]) -> Result<Code, NoCode> {
        let fingerprint = Fingerprint([0xF1, 2, 3, 4, 5, 6, 7, 8]);
        Code::new(4000, addresses, Word([0xA9; 8]), fingerprint)
    }

    fn letters(code: &str) -> usize {
        code.chars().filter(|letter| *letter != '-').count()
    }

    #[test]
    fn a_code_is_always_written_the_same_way() {
        // The base32 and the CRC of another library gave the same text.
        let code = code(&[AN_ADDRESS]).unwrap();
        let text = code.to_text();
        assert_eq!(text, "2G7T1-JR0E4-3Z20G-30G2G-C1R8N-6MTKA-D9N6M-TKA8P");
        assert_eq!(Code::read(&text), Ok(code));
    }

    #[test]
    fn a_code_has_40_letters_and_each_address_more_makes_it_longer() {
        let v6 = |last| IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, last));
        let home = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20));
        let len = |addresses: &[IpAddr]| letters(&code(addresses).unwrap().to_text());
        assert_eq!(len(&[AN_ADDRESS]), 40);
        assert_eq!(len(&[AN_ADDRESS, home]), 47);
        assert_eq!(len(&[AN_ADDRESS, home, v6(1)]), 72);
        let all = [AN_ADDRESS, home, HERE, v6(1), v6(2), v6(3)];
        assert_eq!(len(&all), MOST_LETTERS);
    }

    const HERE: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

    #[test]
    fn a_code_survives_a_chat_window() {
        let code = code(&[AN_ADDRESS]).unwrap();
        let text = code.to_text();
        let small = text.to_lowercase();
        let look_alike = small
            .replace('0', "o")
            .replacen('1', "l", 2)
            .replace('1', "I");
        let torn = format!(
            "  \u{201c}{}\u{201d}.\r\n",
            text.replace('-', " \u{2013}\n")
        );
        for other in [text.replace('-', ""), small, look_alike, torn] {
            assert_eq!(Code::read(&other).as_ref(), Ok(&code), "{other}");
        }
    }

    #[test]
    fn one_wrong_letter_is_always_found() {
        let text = code(&[AN_ADDRESS, HERE]).unwrap().to_text();
        for place in (0..text.len()).filter(|place| text.as_bytes()[*place] != b'-') {
            for wrong in LETTERS.iter().chain(b"U").copied().map(char::from) {
                let mut other = text.clone();
                other.replace_range(place..=place, &wrong.to_string());
                let read = Code::read(&other);
                assert_eq!(read == Err(BadCode::Mistyped), other != text, "{other}");
            }
        }
    }

    #[test]
    fn two_letters_that_changed_places_are_found_and_so_is_a_missing_one() {
        let text = code(&[AN_ADDRESS, HERE])
            .unwrap()
            .to_text()
            .replace('-', "");
        for place in 0..text.len() {
            let mut missing = text.clone();
            let letter = missing.remove(place);
            assert_eq!(Code::read(&missing), Err(BadCode::Mistyped));
            let mut twice = text.clone();
            twice.insert(place, letter);
            assert_eq!(Code::read(&twice), Err(BadCode::Mistyped));
            let mut swapped = missing;
            swapped.insert((place + 1).min(swapped.len()), letter);
            assert_eq!(Code::read(&swapped).is_err(), swapped != text);
        }
    }

    /// The letters of a code that has these bytes, whatever they say.
    fn made_of(bytes: &[u8]) -> String {
        let sum = check(bytes).to_be_bytes();
        in_groups(&to_letters(&[bytes, &sum].concat()))
    }

    #[test]
    fn a_code_of_another_version_says_so_and_a_wrong_one_does_not() {
        let next = made_of(&[(VERSION + 1) << 4, 1, 2, 3]);
        assert_eq!(Code::read(&next), Err(BadCode::OtherVersion));
        let mut bytes = to_bytes(&code(&[AN_ADDRESS]).unwrap().to_text()).unwrap();
        bytes.truncate(bytes.len() - 2);
        assert!(Code::read(&made_of(&bytes)).is_ok());
        let without_an_address = [&[VERSION << 4], &bytes[1..3], &bytes[7..]].concat();
        let to_nobody = [&bytes[..3], &[0; 4], &bytes[7..]].concat();
        let twice = [&[VERSION << 4 | 2 << 2], &bytes[1..7], &bytes[3..]].concat();
        for wrong in [&bytes[..20], &without_an_address, &to_nobody, &twice] {
            assert_eq!(Code::read(&made_of(wrong)), Err(BadCode::Mistyped));
        }
        for text in ["", "-", "0", "no code at all"] {
            assert_eq!(Code::read(text), Err(BadCode::Mistyped));
        }
    }

    #[test]
    fn only_addresses_that_somebody_can_reach_get_a_code() {
        let v4 = |last| IpAddr::V4(Ipv4Addr::new(192, 168, 1, last));
        assert_eq!(code(&[]), Err(NoCode::NoAddress));
        let four = [v4(1), v4(2), v4(3), v4(4)];
        assert_eq!(code(&four), Err(NoCode::TooManyAddresses));
        let four =
            [1, 2, 3, 4].map(|last| Ipv6Addr::new(0x2001, 0xDB8, 0, 0, 0, 0, 0, last).into());
        assert_eq!(code(&four), Err(NoCode::TooManyAddresses));
        for wrong in [
            "0.0.0.0",
            "255.255.255.255",
            "224.0.0.1",
            "::",
            "ff02::1",
            "fe80::1",
        ] {
            let wrong = wrong.parse().unwrap();
            assert_eq!(code(&[v4(1), wrong]), Err(NoCode::NotReachable(wrong)));
        }
        // The same address in the other form, and twice.
        let mapped = "::ffff:192.168.1.1".parse().unwrap();
        assert_eq!(code(&[mapped, v4(1)]), code(&[v4(1)]));
    }

    #[test]
    fn a_code_is_in_no_text_that_a_program_writes_by_itself() {
        let code = code(&[AN_ADDRESS]).unwrap();
        let Code {
            word, fingerprint, ..
        } = &code;
        let written = format!("{code:?} {word:?} {fingerprint:?}");
        assert_eq!(written, "Code(..) Word(..) Fingerprint(..)");
        let long = format!("{}-{}", code.to_text(), code.to_text());
        let error = Code::read(&long).unwrap_err();
        assert_eq!(format!("{error:?}"), "Mistyped");
        assert_eq!(
            error.to_string(),
            "this is not a whole code: a letter is wrong or missing"
        );
    }

    proptest! {
        #[test]
        fn what_is_written_is_read_again(
            port: u16, v4 in vec(any::<[u8; 4]>(), 0..=3), v6 in vec(any::<[u8; 16]>(), 0..=3),
            word: [u8; 8], fingerprint: [u8; 8]
        ) {
            let v4 = v4.into_iter().map(IpAddr::from);
            let addresses: Vec<_> = v4.chain(v6.into_iter().map(IpAddr::from)).collect();
            if let Ok(code) = Code::new(port, &addresses, Word(word), Fingerprint(fingerprint)) {
                prop_assert_eq!(Code::read(&code.to_text()), Ok(code));
            }
        }

        #[test]
        fn a_text_that_is_read_is_the_only_one_for_its_code(bytes in vec(any::<u8>(), 0..90)) {
            let text = made_of(&bytes);
            if let Ok(code) = Code::read(&text) {
                prop_assert_eq!(code.to_text(), text);
            }
        }

        #[test]
        fn any_text_can_be_read(text in ".{0,200}") {
            prop_assert!(Code::read(&text).is_err());
        }
    }
}
