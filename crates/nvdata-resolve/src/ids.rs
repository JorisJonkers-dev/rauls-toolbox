// SPDX-License-Identifier: GPL-3.0-only

//! The numeric id types: [`RawFormId`], [`LocalId`], [`PluginSlot`] and [`FormId`].
//!
//! The layout of a [`FormId`] is the original's, continued upward: the plugin's place times
//! 2^24 plus the local id. No type here has an arithmetic operator; ids are built from parts
//! and taken apart by accessors.

use std::fmt;
use std::str::FromStr;

use crate::Error;

/// Bits of a local id.
const LOCAL_BITS: u32 = 24;
/// Bits of a plugin slot.
const SLOT_BITS: u32 = 29;
/// The original's run-time prefix, which is also the place kept for run-time forms.
const RUN_TIME_SLOT: u32 = 0xFF;
/// The longest text of an id that is looked at: sixteen hex digits cover 64 bits, and a longer
/// text can only be zeros that no writer produces.
const MAX_TEXT_DIGITS: usize = 16;

/// The 32 bits of a form id as a plugin file stores them.
///
/// The top byte counts in the master list of the file the id was read from, so the value means
/// nothing without that file. This type exists for the readers (`nvdata-esm`, `nvdata-fos`) and
/// for [`MasterMap::resolve`](crate::MasterMap::resolve), which turns it into a [`FormId`]. It
/// has no arithmetic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RawFormId(u32);

impl RawFormId {
    /// The id with these 32 bits.
    #[must_use]
    pub const fn new(bits: u32) -> Self {
        Self(bits)
    }

    /// The 32 bits as stored.
    #[must_use]
    pub const fn as_u32(self) -> u32 {
        self.0
    }

    /// The file-local master index: the top byte.
    #[must_use]
    pub const fn master_index(self) -> u8 {
        (self.0 >> LOCAL_BITS) as u8
    }

    /// The local id: the low 24 bits.
    #[must_use]
    pub const fn local(self) -> LocalId {
        LocalId(self.0 & LocalId::MAX.0)
    }
}

impl fmt::Display for RawFormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08X}", self.0)
    }
}

impl fmt::LowerHex for RawFormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::LowerHex::fmt(&self.0, f)
    }
}

impl fmt::UpperHex for RawFormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::UpperHex::fmt(&self.0, f)
    }
}

/// A local id: 24 bits, the part of a form id that a plugin chooses for its own forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LocalId(u32);

impl LocalId {
    /// The largest local id, `0xFF_FFFF`.
    pub const MAX: Self = Self((1 << LOCAL_BITS) - 1);

    /// A local id, or an error when `value` needs more than 24 bits.
    ///
    /// # Errors
    /// [`Error::LocalOutOfRange`] when `value` is above [`LocalId::MAX`].
    pub const fn new(value: u32) -> Result<Self, Error> {
        if value > Self::MAX.0 {
            Err(Error::LocalOutOfRange {
                value: value as u64,
            })
        } else {
            Ok(Self(value))
        }
    }

    /// The value, at most 24 bits.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl fmt::Display for LocalId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:06X}", self.0)
    }
}

/// A plugin's place in the load order: at most 29 bits.
///
/// Places 0 to 254 are the original's, place 255 is kept for forms made at run time as in the
/// original, and there is no limit below [`PluginSlot::MAX`]. A plugin's place in the load
/// order and its slot differ from position 255 on: see [`PluginSlot::from_position`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginSlot(u32);

impl PluginSlot {
    /// The largest slot, `2^29 - 1`.
    pub const MAX: Self = Self((1 << SLOT_BITS) - 1);

    /// The place kept for forms made at run time: slot 255, the original's prefix `0xFF`.
    ///
    /// A run-time form's [`FormId`] therefore equals the original's 32-bit value, which every
    /// player, tool and old script knows as "made at run time". No plugin ever holds this
    /// slot: [`PluginSlot::from_position`] skips it.
    pub const RUN_TIME: Self = Self(RUN_TIME_SLOT);

    /// A slot, or an error when `value` needs more than 29 bits.
    ///
    /// # Errors
    /// [`Error::SlotOutOfRange`] when `value` is above [`PluginSlot::MAX`].
    pub const fn new(value: u32) -> Result<Self, Error> {
        if value > Self::MAX.0 {
            Err(Error::SlotOutOfRange {
                value: value as u64,
            })
        } else {
            Ok(Self(value))
        }
    }

    /// The slot of the plugin at this position (0-based) of a load order: the position itself
    /// below 255, and the position plus one from 255 on, because slot 255 is kept for forms
    /// made at run time. The inverse is [`PluginSlot::position`].
    ///
    /// # Errors
    /// [`Error::SlotOutOfRange`] when the slot would be above [`PluginSlot::MAX`].
    pub fn from_position(position: usize) -> Result<Self, Error> {
        let slot = if position < RUN_TIME_SLOT as usize {
            Some(position)
        } else {
            position.checked_add(1)
        };
        slot.and_then(|slot| u32::try_from(slot).ok())
            .and_then(|slot| Self::new(slot).ok())
            .ok_or(Error::SlotOutOfRange {
                value: (position as u64).saturating_add(1),
            })
    }

    /// The position in a load order of the plugin that holds this slot: the inverse of
    /// [`PluginSlot::from_position`]. The run-time place holds no plugin, so it has none.
    #[must_use]
    pub const fn position(self) -> Option<usize> {
        if self.0 < RUN_TIME_SLOT {
            Some(self.0 as usize)
        } else if self.0 == RUN_TIME_SLOT {
            None
        } else {
            Some((self.0 - 1) as usize)
        }
    }

    /// The value, at most 29 bits.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }

    /// Whether this is the place kept for forms made at run time.
    #[must_use]
    pub const fn is_run_time(self) -> bool {
        self.0 == Self::RUN_TIME.0
    }
}

impl fmt::Display for PluginSlot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02X}", self.0)
    }
}

/// The 64-bit form id of a session: `slot << 24 | local`.
///
/// The value has at most 53 bits, so it is exact as a script number (a double). For a plugin in
/// one of the first 255 places it equals the original's 32-bit id. A `FormId` is valid for one
/// load order only; to keep one, turn it into a [`FormKey`](crate::FormKey).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FormId(u64);

impl FormId {
    /// The largest form id.
    pub const MAX: Self = Self((PluginSlot::MAX.0 as u64) << LOCAL_BITS | LocalId::MAX.0 as u64);

    /// The id of a form with this local id in the plugin at this place.
    #[must_use]
    pub const fn new(slot: PluginSlot, local: LocalId) -> Self {
        Self((slot.0 as u64) << LOCAL_BITS | local.0 as u64)
    }

    /// The id of a form made at run time.
    #[must_use]
    pub const fn run_time(local: LocalId) -> Self {
        Self::new(PluginSlot::RUN_TIME, local)
    }

    /// The id from its two parts as plain numbers, checked.
    ///
    /// # Errors
    /// [`Error::SlotOutOfRange`] or [`Error::LocalOutOfRange`].
    pub fn from_parts(slot: u32, local: u32) -> Result<Self, Error> {
        match (PluginSlot::new(slot), LocalId::new(local)) {
            (Ok(slot), Ok(local)) => Ok(Self::new(slot, local)),
            (Err(error), _) | (_, Err(error)) => Err(error),
        }
    }

    /// The id from its 64-bit value, checked.
    ///
    /// # Errors
    /// [`Error::IdOutOfRange`] when `value` needs more than 53 bits.
    pub const fn from_u64(value: u64) -> Result<Self, Error> {
        if value > Self::MAX.0 {
            Err(Error::IdOutOfRange { value })
        } else {
            Ok(Self(value))
        }
    }

    /// The 64-bit value.
    #[must_use]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// The plugin's place: the bits above the low 24.
    #[allow(clippy::cast_possible_truncation)] // at most 29 bits by construction
    #[must_use]
    pub const fn slot(self) -> PluginSlot {
        PluginSlot((self.0 >> LOCAL_BITS) as u32)
    }

    /// The local id: the low 24 bits.
    #[allow(clippy::cast_possible_truncation)] // masked to 24 bits
    #[must_use]
    pub const fn local(self) -> LocalId {
        LocalId((self.0 & LocalId::MAX.0 as u64) as u32)
    }

    /// Whether the form was made at run time.
    #[must_use]
    pub const fn is_run_time(self) -> bool {
        self.slot().is_run_time()
    }

    /// Whether the value is exact as a script number (a double). It always is: the value has
    /// at most 53 bits by construction. The method says so where a script boundary asks.
    #[must_use]
    pub const fn fits_script_number(self) -> bool {
        self.0 < (1 << 53)
    }

    /// The original's 32-bit value of this id, for text and tools that only know 32 bits.
    ///
    /// A slot from 0 to 255 gives `value` itself; slot 255 is the run-time place, so a
    /// run-time form gives the original's `0xFF` over the local id. Every slot above has no
    /// 32-bit form.
    #[allow(clippy::cast_possible_truncation)] // the slot is at most 255, so 32 bits
    #[must_use]
    pub const fn legacy_u32(self) -> Option<u32> {
        if self.slot().0 <= RUN_TIME_SLOT {
            Some(self.0 as u32)
        } else {
            None
        }
    }
}

impl fmt::Display for FormId {
    /// Upper-case hex, eight digits or more, no prefix: `0100ABCD`, `1F0000AB`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:08X}", self.0)
    }
}

/// Writes at least eight digits; `#` adds the prefix and a width pads like any integer.
fn pad_hex(f: &mut fmt::Formatter<'_>, digits: &str) -> fmt::Result {
    let digits = if digits.len() < 8 {
        format!("{digits:0>8}")
    } else {
        digits.to_owned()
    };
    f.pad_integral(true, "0x", &digits)
}

impl fmt::LowerHex for FormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pad_hex(f, &format!("{:x}", self.0))
    }
}

impl fmt::UpperHex for FormId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        pad_hex(f, &format!("{:X}", self.0))
    }
}

impl FromStr for FormId {
    type Err = Error;

    /// Reads hex digits, with or without a `0x` or `0X` prefix, in either case, of any length
    /// from one digit up; the value must be a form id.
    fn from_str(text: &str) -> Result<Self, Error> {
        let bad = |reason| Error::BadText {
            text: text.to_owned(),
            reason,
        };
        let digits = text
            .strip_prefix("0x")
            .or_else(|| text.strip_prefix("0X"))
            .unwrap_or(text);
        if digits.is_empty() {
            return Err(bad("no digits"));
        }
        if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(bad("only hex digits are allowed"));
        }
        if digits.len() > MAX_TEXT_DIGITS {
            return Err(bad("too many digits"));
        }
        let value = u64::from_str_radix(digits, 16).map_err(|_| bad("not a number"))?;
        Self::from_u64(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(slot: u32, local: u32) -> FormId {
        FormId::from_parts(slot, local).unwrap()
    }

    #[test]
    fn a_raw_id_splits_into_master_byte_and_local_id() {
        let raw = RawFormId::new(0x0212_3456);
        assert_eq!(raw.master_index(), 0x02);
        assert_eq!(raw.local().get(), 0x12_3456);
        assert_eq!(raw.as_u32(), 0x0212_3456);
        assert_eq!(RawFormId::new(0xFF00_0001).master_index(), 0xFF);
        assert_eq!(raw.to_string(), "02123456");
        assert_eq!(format!("{raw:x}"), "2123456");
        assert_eq!(format!("{raw:X}"), "2123456");
    }

    #[test]
    fn a_local_id_is_checked_to_24_bits() {
        assert_eq!(LocalId::new(0xFF_FFFF).unwrap(), LocalId::MAX);
        assert_eq!(
            LocalId::new(0x100_0000),
            Err(Error::LocalOutOfRange { value: 0x100_0000 })
        );
        assert_eq!(LocalId::new(0).unwrap().get(), 0);
        assert_eq!(LocalId::new(0xAB).unwrap().to_string(), "0000AB");
    }

    #[test]
    fn a_slot_is_checked_to_29_bits() {
        assert_eq!(PluginSlot::MAX.get(), 0x1FFF_FFFF);
        assert!(PluginSlot::new(0x1FFF_FFFF).is_ok());
        assert_eq!(
            PluginSlot::new(0x2000_0000),
            Err(Error::SlotOutOfRange { value: 0x2000_0000 })
        );
    }

    #[test]
    fn positions_map_to_slots_and_skip_the_run_time_place() {
        let slot = |position| PluginSlot::from_position(position).unwrap().get();
        assert_eq!(slot(0), 0);
        assert_eq!(slot(253), 253);
        assert_eq!(slot(254), 254);
        assert_eq!(slot(255), 256);
        assert_eq!(slot(256), 257);
        let at = |value| PluginSlot::new(value).unwrap().position();
        assert_eq!(at(253), Some(253));
        assert_eq!(at(254), Some(254));
        assert_eq!(at(255), None);
        assert_eq!(at(256), Some(255));
        assert_eq!(at(257), Some(256));
        // The largest position that fits, and the first that does not.
        let last = PluginSlot::MAX.get() as usize - 1;
        assert_eq!(slot(last), PluginSlot::MAX.get());
        assert_eq!(PluginSlot::MAX.position(), Some(last));
        assert!(PluginSlot::from_position(last + 1).is_err());
        assert!(PluginSlot::from_position(usize::MAX).is_err());
    }

    #[test]
    fn the_run_time_place_is_slot_255_as_in_the_original() {
        assert_eq!(PluginSlot::RUN_TIME.get(), 255);
        assert!(PluginSlot::RUN_TIME.is_run_time());
        assert!(!PluginSlot::new(254).unwrap().is_run_time());
        let made = FormId::run_time(LocalId::new(5).unwrap());
        assert!(made.is_run_time());
        assert_eq!(made.slot(), PluginSlot::RUN_TIME);
    }

    #[test]
    fn an_id_is_slot_shifted_by_24_plus_local() {
        let id = id(3, 0xAB_CDEF);
        assert_eq!(id.as_u64(), 0x03AB_CDEF);
        assert_eq!(id.slot().get(), 3);
        assert_eq!(id.local().get(), 0xAB_CDEF);
        assert_eq!(
            FormId::from_parts(1 << 29, 0),
            Err(Error::SlotOutOfRange { value: 1 << 29 })
        );
        assert!(FormId::from_parts(0, 1 << 24).is_err());
        assert_eq!(FormId::MAX.as_u64(), (1 << 53) - 1);
    }

    #[test]
    fn from_u64_refuses_more_than_53_bits() {
        assert_eq!(FormId::from_u64((1 << 53) - 1), Ok(FormId::MAX));
        assert_eq!(
            FormId::from_u64(1 << 53),
            Err(Error::IdOutOfRange { value: 1 << 53 })
        );
        assert!(FormId::from_u64(u64::MAX).is_err());
    }

    #[test]
    #[allow(clippy::cast_precision_loss)] // the point of the test
    fn the_largest_id_is_exact_as_a_double() {
        assert!(FormId::MAX.fits_script_number());
        let back = FormId::MAX.as_u64() as f64;
        assert!((back - 9_007_199_254_740_991.0).abs() < f64::EPSILON);
    }

    #[test]
    fn legacy_u32_is_the_value_for_slots_0_to_255_and_none_above() {
        assert_eq!(id(0, 0x12_3456).legacy_u32(), Some(0x0012_3456));
        assert_eq!(id(254, 0xFF_FFFF).legacy_u32(), Some(0xFEFF_FFFF));
        assert_eq!(id(255, 0).legacy_u32(), Some(0xFF00_0000));
        assert_eq!(id(256, 0).legacy_u32(), None);
        assert_eq!(id(PluginSlot::MAX.get(), 0).legacy_u32(), None);
    }

    #[test]
    fn a_run_time_form_equals_the_originals_value() {
        let made = FormId::run_time(LocalId::new(0x12_3456).unwrap());
        assert_eq!(made.as_u64(), 0xFF12_3456);
        assert_eq!(made.legacy_u32(), Some(0xFF12_3456));
    }

    #[test]
    fn text_has_eight_digits_within_the_originals_range_and_more_beyond() {
        assert_eq!(id(1, 0xAB).to_string(), "010000AB");
        assert_eq!(id(0, 0).to_string(), "00000000");
        assert_eq!(id(255, 0xFF_FFFF).to_string(), "FFFFFFFF");
        assert_eq!(id(256, 1).to_string(), "100000001");
        assert_eq!(FormId::MAX.to_string(), "1FFFFFFFFFFFFF");
        assert_eq!(format!("{:x}", id(10, 0xAB)), "0a0000ab");
        assert_eq!(format!("{:X}", id(10, 0xAB)), "0A0000AB");
        assert_eq!(format!("{:#X}", id(10, 0xAB)), "0x0A0000AB");
        assert_eq!(format!("{:x}", id(300, 0)), "12c000000");
        assert_eq!(format!("{:012X}", id(1, 0)), "000001000000");
    }

    #[test]
    fn text_is_read_with_or_without_a_prefix_in_either_case() {
        let expected = id(1, 0xAB);
        for text in [
            "010000AB",
            "0x010000AB",
            "0X010000ab",
            "10000ab",
            "010000ab",
        ] {
            assert_eq!(text.parse::<FormId>(), Ok(expected), "{text}");
        }
        assert_eq!("100000001".parse::<FormId>(), Ok(id(256, 1)));
        assert_eq!("0".parse::<FormId>(), Ok(id(0, 0)));
    }

    #[test]
    fn bad_text_is_refused_with_the_text_in_the_message() {
        for text in [
            "",
            "0x",
            "xyz",
            "+1",
            "-1",
            " 1",
            "1 ",
            "0x0x1",
            "1_0",
            "20000000000000",
        ] {
            let error = text.parse::<FormId>().unwrap_err();
            assert!(
                error.to_string().contains(text) || text.is_empty(),
                "{text}"
            );
        }
        assert!("00000000000000001".parse::<FormId>().is_err());
        assert!("FFFFFFFFFFFFFFFF".parse::<FormId>().is_err());
    }
}
