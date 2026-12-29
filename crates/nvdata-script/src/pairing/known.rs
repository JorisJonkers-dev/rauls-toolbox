// SPDX-License-Identifier: GPL-3.0-only

//! The functions that are known by name before anything is read: those of the list and those of the rows.

use std::collections::{BTreeMap, HashMap};

use serde::Deserialize;

use crate::catalogue::Catalogue;
use crate::names::{Names, State};
use crate::row::Source;
use crate::table::{FunctionTable, TableError};

/// Which game the files are of. The extenders of the two games need not give one function the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Game {
    /// Fallout: New Vegas, also with the first game in it.
    NewVegas,
    /// Fallout 3.
    Fallout3,
}

/// The numbers of the functions of each origin in New Vegas, the last one included: `[documented]`,
/// `https://geckwiki.com/index.php?title=NVSE_Opcode_Base` (saved 2026-11-21), as the files of `specs/rebuilds/` have them.
const RANGES: &[(&str, u16, u16)] = &[
    ("vanilla", 0, 0x13FF),
    ("xnvse", 0x1400, 0x1FFF),
    ("tweaks", 0x2132, 0x213F),
    ("mcm", 0x21C0, 0x21C8),
    ("jip-ln", 0x2200, 0x2FFF),
    ("johnnyguitar", 0x3100, 0x35FF),
    ("ttw", 0x3800, 0x38FF),
    ("knvse", 0x3911, 0x3960),
    ("showoff", 0x3C93, 0x3D74),
];
/// It has a number of the game that the game does not use: `[documented]`,
/// `https://geckwiki.com/index.php?title=GetNVSEVersionFull`.
const OUT_OF_RANGE: &str = "getnvseversionfull";

const CONDITIONS: &str = include_str!("conditions.toml");

#[derive(Deserialize)]
struct Conditions {
    numbers: BTreeMap<String, u16>,
}

/// What is known of a function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownFunction {
    /// Its first name, as its row or its page writes it.
    pub name: String,
    /// The id of its family, when it is on the list.
    pub family: Option<String>,
    /// The ids of its origins.
    pub origins: Vec<String>,
    /// How far it is.
    pub state: State,
    /// The number that its row has.
    pub number: Option<u16>,
}

/// Every known function.
#[derive(Debug, Clone)]
pub struct Known {
    game: Game,
    functions: Vec<KnownFunction>,
    /// The place in `functions` of every name, in lower case.
    places: HashMap<String, usize>,
    /// The functions that a condition can name, by their numbers.
    conditions: BTreeMap<u16, String>,
    /// The ids and titles of the families, in the order in which they are built.
    pub(super) families: Vec<(String, String)>,
    pub(super) table: FunctionTable,
}

impl Known {
    /// Joins the list and the rows. Made-up rows say nothing about functions that exist.
    ///
    /// # Errors
    ///
    /// Returns a [`TableError`] when the rows break a rule for numbers.
    pub fn new(names: &Names, catalogue: &Catalogue, game: Game) -> Result<Self, TableError> {
        let mut known = Self {
            game,
            functions: Vec::new(),
            places: HashMap::new(),
            conditions: BTreeMap::new(),
            families: names
                .families
                .iter()
                .map(|one| (one.id.clone(), one.title.clone()))
                .collect(),
            table: FunctionTable::from_catalogue(catalogue)?,
        };
        for row in catalogue
            .functions()
            .filter(|row| row.source != Source::Synthetic)
        {
            let function = KnownFunction {
                name: row.name.clone(),
                family: None,
                origins: row.origins.iter().map(|origin| origin.id.clone()).collect(),
                state: if row.built { State::Body } else { State::Row },
                number: row.opcode.and_then(|number| u16::try_from(number).ok()),
            };
            known.add(row.names(), function);
        }
        for listed in &names.functions {
            if let Some(place) = known.places.get(&listed.name.to_ascii_lowercase()) {
                let function = &mut known.functions[*place];
                function.family = Some(listed.family.clone());
                function.origins.clone_from(&listed.origins);
                continue;
            }
            let function = KnownFunction {
                name: listed.name.clone(),
                family: Some(listed.family.clone()),
                origins: listed.origins.clone(),
                state: State::NoRow,
                number: None,
            };
            known.add(std::iter::once(&*listed.name), function);
        }
        // A test reads the file, so it does read.
        if let Ok(conditions) = toml::from_str::<Conditions>(CONDITIONS) {
            let numbers = conditions.numbers.into_iter();
            known.conditions = numbers.map(|(name, number)| (number, name)).collect();
        }
        Ok(known)
    }

    fn add<'n>(&mut self, names: impl Iterator<Item = &'n str>, function: KnownFunction) {
        for name in names {
            self.places
                .insert(name.to_ascii_lowercase(), self.functions.len());
        }
        self.functions.push(function);
    }

    /// The function with this name, in any case of its letters.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&KnownFunction> {
        let place = self.places.get(&name.to_ascii_lowercase())?;
        self.functions.get(*place)
    }

    /// Every function whose row has a number.
    pub(super) fn numbered(&self) -> impl Iterator<Item = (u16, &str)> {
        let functions = self.functions.iter();
        functions.filter_map(|function| Some((function.number?, &*function.name)))
    }

    /// The name of the function that a condition names by this number.
    #[must_use]
    pub fn condition(&self, number: u16) -> Option<&str> {
        self.conditions.get(&number).map(String::as_str)
    }

    /// The number by which a condition names a function.
    pub(super) fn number_in_conditions(&self, name: &str) -> Option<u16> {
        let mut all = self.conditions.iter();
        all.find(|(_, own)| own.eq_ignore_ascii_case(name))
            .map(|(number, _)| *number)
    }

    /// Whose number it is, by the ranges that a page states. No page that was read states those of Fallout 3.
    #[must_use]
    pub fn owner(&self, number: u16) -> Option<&'static str> {
        let has = |(_, first, last): &&(&str, u16, u16)| (*first..=*last).contains(&number);
        let range = RANGES
            .iter()
            .find(has)
            .filter(|_| self.game == Game::NewVegas)?;
        Some(range.0)
    }

    /// Whether a function of the list can have this number, by those ranges. Nothing is known against one that is not on
    /// the list or whose origin has no range.
    pub(super) fn can_have(&self, name: &str, number: u16) -> bool {
        if self.game == Game::Fallout3 || name.eq_ignore_ascii_case(OUT_OF_RANGE) {
            return true;
        }
        let Some(function) = self.get(name) else {
            return true;
        };
        let mut origins = function.origins.iter();
        origins.any(|origin| {
            let range = RANGES.iter().find(|(own, ..)| own == origin);
            range.is_none_or(|(_, first, last)| (*first..=*last).contains(&number))
        })
    }
}
