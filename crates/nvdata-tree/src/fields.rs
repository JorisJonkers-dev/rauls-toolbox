// SPDX-License-Identifier: GPL-3.0-only
//! How the sections of a block become the fields of a type. The types themselves are a table in [`tree`](crate::tree).

use crate::curve::Curve;
use crate::section::{Section, Value};
use crate::tree::{Each, LeftOut, Number};
use crate::{LARGEST, Result, TreeError};

/// The sections that nobody could use.
pub(crate) type Rest = Vec<LeftOut>;
/// The number of a block, and where it starts.
pub(crate) type Block = (u32, usize);

/// One section as one value.
pub(crate) trait Of: Sized {
    fn of(section: Section, rest: &mut Rest) -> Result<Self>;
}

/// A type whose fields are sections beside each other.
pub(crate) trait Fields: Sized {
    fn fields(sections: Vec<Section>, block: Block, rest: &mut Rest) -> Result<Self>;
}

/// A field: a value that must be there, one that may be there, or a list of them.
pub(crate) trait Field: Sized {
    /// Whether one more section fits into it.
    fn free(slot: Option<&Self>) -> bool {
        slot.is_none()
    }
    fn add(slot: Option<Self>, section: Section, rest: &mut Rest) -> Result<Self>;
    /// What the field is when no section was for it.
    fn none() -> Option<Self> {
        None
    }
}

impl<T: Of> Field for T {
    fn add(_: Option<Self>, section: Section, rest: &mut Rest) -> Result<Self> {
        T::of(section, rest)
    }
}

impl<T: Of> Field for Option<T> {
    fn add(_: Option<Self>, section: Section, rest: &mut Rest) -> Result<Self> {
        T::of(section, rest).map(Some)
    }
    fn none() -> Option<Self> {
        Some(None)
    }
}

impl<T: Of> Field for Vec<T> {
    fn free(_: Option<&Self>) -> bool {
        true
    }
    fn add(slot: Option<Self>, section: Section, rest: &mut Rest) -> Result<Self> {
        let mut list = slot.unwrap_or_default();
        list.push(T::of(section, rest)?);
        Ok(list)
    }
    fn none() -> Option<Self> {
        Some(Vec::new())
    }
}

fn wrong_kind<T>(section: &Section) -> Result<T> {
    let Section { number, at, .. } = *section;
    Err(TreeError::WrongKind { number, at })
}

impl Of for bool {
    fn of(section: Section, _: &mut Rest) -> Result<Self> {
        match section.value {
            Value::Byte(byte) => Ok(byte != 0),
            _ => wrong_kind(&section),
        }
    }
}

impl Of for i32 {
    fn of(section: Section, _: &mut Rest) -> Result<Self> {
        match section.value {
            Value::Int(number) => Ok(number),
            _ => wrong_kind(&section),
        }
    }
}

impl Of for Number {
    fn of(section: Section, rest: &mut Rest) -> Result<Self> {
        i32::of(section, rest).map(Self)
    }
}

impl<const N: usize> Of for [f32; N] {
    fn of(section: Section, _: &mut Rest) -> Result<Self> {
        let Section { number, at, .. } = section;
        let Value::Floats(numbers) = &section.value else {
            return wrong_kind(&section);
        };
        if !numbers.iter().all(|number| number.abs() <= LARGEST) {
            return Err(TreeError::BadNumber { number, at });
        }
        let numbers = <[f32; N]>::try_from(numbers.as_slice());
        numbers.or_else(|_| wrong_kind(&section))
    }
}

impl Of for f32 {
    fn of(section: Section, rest: &mut Rest) -> Result<Self> {
        <[Self; 1]>::of(section, rest).map(|[number]| number)
    }
}

impl Of for String {
    fn of(section: Section, _: &mut Rest) -> Result<Self> {
        match &section.value {
            Value::Text(text) => {
                let text = Self::from_utf8_lossy(text);
                Ok(text.trim_end_matches('\0').to_owned())
            }
            _ => wrong_kind(&section),
        }
    }
}

impl Of for Curve {
    fn of(section: Section, _: &mut Rest) -> Result<Self> {
        Self::read(&section)
    }
}

impl Of for Each<[f32; 8]> {
    fn of(section: Section, _: &mut Rest) -> Result<Self> {
        let Section { number, at, .. } = section;
        match section.value {
            Value::Quads(quads) => {
                let mut numbers = quads.as_flattened().iter();
                if numbers.all(|number| number.abs() <= LARGEST) {
                    Ok(Self(quads))
                } else {
                    Err(TreeError::BadNumber { number, at })
                }
            }
            _ => wrong_kind(&section),
        }
    }
}

/// Splits sections that say the same of several things, one thing after the other: the next one starts where a number
/// comes again.
pub(crate) fn split(sections: Vec<Section>) -> Vec<Vec<Section>> {
    let mut parts: Vec<Vec<Section>> = Vec::new();
    for section in sections {
        match parts.last_mut() {
            Some(part) if part.iter().all(|other| other.number != section.number) => {
                part.push(section);
            }
            _ => parts.push(vec![section]),
        }
    }
    parts
}

/// Types whose fields are the sections of a block. The number in front of a field is that of its section.
macro_rules! blocks {
    ($($(#[$doc:meta])* $name:ident { $($(#[$about:meta])* $number:literal $field:ident: $type:ty,)* })*) => {$(
        $(#[$doc])*
        #[derive(Debug, Clone, Default, PartialEq)]
        pub struct $name {
            $($(#[$about])* pub $field: $type,)*
        }

        impl $crate::fields::Fields for $name {
            fn fields(
                sections: Vec<$crate::section::Section>,
                block: $crate::fields::Block,
                rest: &mut $crate::fields::Rest,
            ) -> $crate::Result<Self> {
                use $crate::fields::Field;
                $(let mut $field: Option<$type> = None;)*
                for section in sections {
                    match section.number {
                        $($number if <$type as Field>::free($field.as_ref()) => {
                            $field = Some(<$type as Field>::add($field.take(), section, rest)?);
                        })*
                        number if $crate::section::is_count(number) => {}
                        _ => rest.push(section.into()),
                    }
                }
                let (block, at) = block;
                Ok(Self {$(
                    $field: $field.or_else(<$type as Field>::none).ok_or(
                        $crate::TreeError::Missing { number: $number, block, at },
                    )?,
                )*})
            }
        }

        impl $crate::fields::Of for $name {
            fn of(
                section: $crate::section::Section,
                rest: &mut $crate::fields::Rest,
            ) -> $crate::Result<Self> {
                let block = (section.number, section.at);
                $crate::fields::Fields::fields(section.inside, block, rest)
            }
        }
    )*};
}
pub(crate) use blocks;
