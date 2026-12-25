// SPDX-License-Identifier: GPL-3.0-only

//! What the mods keep, in a save.
//!
//! The section has one part for each mod, and every part is a small save of its own: it has its own digests, its own
//! version and its own names of plugins. So a part means the same in every save, one that nobody touched is written back
//! byte for byte, and one that is damaged says nothing about the others.

use std::collections::BTreeSet;
use std::sync::Arc;

use nvbase_digest::Sha256;
use nvdata_resolve::{FormKey, LocalId};
use nvsim_core::{ModId, Start, Stores, Tick};
use nvsim_save::{
    Damage, LeftOut, Part, SaveError, SaveFile, SaveHeader, SaveSection, Section, SectionId,
    SectionReader, SectionWriter, SessionKeys,
};

use crate::bytes::{
    read_limits, read_schema, read_source, read_values, write_limits, write_schema, write_source,
    write_values,
};
use crate::data::{Data, Place};
use crate::limits::{DataLimits, MOST_NAME};
use crate::mods::ModData;
use crate::stores::kept::{HOME, KEPT, kept};

/// The name of the section.
pub const ID: SectionId = SectionId::new("mod-data");

/// The version of the section that [`save`] writes. A part has a version of its own.
pub const VERSION: u32 = 1;

/// Puts what the mods keep into a save. A game in which no mod keeps anything has no such section, except when a damaged
/// one was left out: the section says that the game was played without it since.
///
/// # Errors
///
/// Returns [`SaveError::TooLarge`] when it cannot be in a save.
pub fn save(file: &mut SaveFile, stores: &Stores, keys: &SessionKeys<'_>) -> Result<(), SaveError> {
    let mods = kept(stores);
    if mods.all().len() == 0 && last_left_out(file)?.is_none() {
        file.take(&ID);
        return Ok(());
    }
    file.put::<Parts>(&Read::of(mods.clone()), keys)
}

/// Puts what the mods keep in a save into stores that were just filled, and takes the section out of the save: a form
/// that is gone sleeps with its data in the stores.
///
/// The numbers of the forms made in play that the data names go into `named`, and the forms whose plugin is missing into
/// `gone`.
///
/// A save that was read without this section, because its bytes changed, has them still. What is whole in them is used.
///
/// # Errors
///
/// Returns [`SaveError::Damaged`] when the part of a mod is damaged. Those of the other mods are in the stores then, so
/// the player can decide to go on without that one, and the section stays in the save. Returns [`SaveError::Version`]
/// when a newer program wrote one.
pub fn load(
    file: &mut SaveFile,
    stores: &mut Stores,
    keys: &SessionKeys<'_>,
    named: &mut BTreeSet<LocalId>,
    gone: &mut BTreeSet<FormKey>,
) -> Result<(), SaveError> {
    let whole = file.get::<Parts>(keys)?;
    let problem = whole.as_ref().and_then(Read::problem);
    if let Some(newer @ SaveError::Version { .. }) = problem {
        return Err(newer);
    }
    let read = match whole {
        Some(read) => read,
        None => left_out(file, *keys)?,
    };
    named.extend(read.named);
    for (_, data) in read.mods.all() {
        gone.extend(data.values().keys().filter_map(|place| match place {
            Place::Gone(key) => Some(key.clone()),
            Place::Game | Place::Form(_) => None,
        }));
    }
    let mut store = stores.get_mut(KEPT).at(Tick(0), &Start::ORIGIN);
    store.insert(HOME, read.mods);
    if let Some(damage) = problem {
        return Err(damage);
    }
    file.take(&ID);
    Ok(())
}

/// What is whole in the last section that was left out when the file was read. Its bytes changed, so a version in it that
/// is too new says nothing.
fn left_out(file: &SaveFile, keys: SessionKeys<'_>) -> Result<Read, SaveError> {
    let Some(last) = last_left_out(file)? else {
        return Ok(Read::default());
    };
    let mut alone = SaveFile::new(file.header.clone());
    alone.insert(Section::new(ID, last.version(), last.body().to_vec()));
    Ok(alone.get::<Parts>(&keys)?.unwrap_or_default())
}

fn last_left_out(file: &SaveFile) -> Result<Option<LeftOut>, SaveError> {
    let left_out = file.left_out()?.into_iter();
    Ok(left_out.rev().find(|section| *section.owner() == ID))
}

/// What was read, with what was wrong.
#[derive(Default)]
struct Read {
    mods: ModData,
    named: BTreeSet<LocalId>,
    /// The first damage. It cost the mod that it was in its data.
    damage: Option<SaveError>,
    /// The first part that is newer than this program.
    newer: Option<SaveError>,
}

impl Read {
    fn of(mods: ModData) -> Self {
        Self {
            mods,
            ..Self::default()
        }
    }

    /// Why this is not everything that was written.
    fn problem(&self) -> Option<SaveError> {
        self.newer.clone().or_else(|| self.damage.clone())
    }
}

/// Version 1 is a list in the order of the ids: the id of a mod, and its part as bytes. The id is only here to be named
/// when the part is damaged. The one that counts is in the part.
struct Parts;

impl SaveSection for Parts {
    type State = Read;
    const ID: SectionId = ID;
    const VERSION: u32 = VERSION;
    // The game is as good as before without what mods remember. The player is asked, and the bytes are kept.
    const CAN_START_EMPTY: bool = true;

    fn write(
        state: &Read,
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.list(state.mods.all(), |out, (id, data)| {
            out.text(id.as_str())?;
            match data.as_read() {
                Some(bytes) => out.bytes(bytes),
                None => out.bytes(&part(id, data, *keys)?),
            }
        })
    }

    /// Never fails: what is wrong is in [`Read::problem`], and everything that is whole is read.
    fn read(input: &mut SectionReader<'_>, keys: &SessionKeys<'_>) -> Result<Read, SaveError> {
        let mut read = Read::default();
        let list = input.list(|input| {
            let id = input.bytes()?;
            let part = open(input.bytes()?, *keys, &mut read.named);
            let wrong = match part.map(|(id, data)| read.mods.add(id, data)) {
                Ok(true) => return Ok(()),
                Ok(false) => "it is there twice".to_owned(),
                Err(error @ SaveError::Version { .. }) => {
                    read.newer.get_or_insert(error);
                    return Ok(());
                }
                Err(error) => error.to_string(),
            };
            let id: String = String::from_utf8_lossy(id)
                .chars()
                .take(MOST_NAME)
                .collect();
            let id = id.escape_default();
            let damage = input.wrong(format!("the data of the mod `{id}` is damaged: {wrong}"));
            read.damage.get_or_insert(damage);
            Ok(())
        });
        // Nobody can tell where a part begins in what is left then.
        let mut more = 0_u64;
        while input.u8().is_ok() {
            more += 1;
        }
        if let Err(error) = list {
            read.damage.get_or_insert(error);
        } else if more > 0 {
            let damage = input.wrong(format!("{more} bytes follow the last mod"));
            read.damage.get_or_insert(damage);
        }
        Ok(read)
    }
}

/// The part of a mod.
fn part(id: &ModId, data: &Arc<Data>, keys: SessionKeys<'_>) -> Result<Vec<u8>, SaveError> {
    // Nothing reads the header of a part, so it says nothing.
    let mut file = SaveFile::new(SaveHeader {
        plan_digest: Sha256::from([0; nvbase_digest::LEN]),
        plugins: Vec::new(),
        tick: 0,
    });
    file.put::<OneMod>(&(id.clone(), data.clone()), &keys)?;
    file.to_bytes()
}

/// Reads the part of a mod.
fn open(
    bytes: &[u8],
    keys: SessionKeys<'_>,
    named: &mut BTreeSet<LocalId>,
) -> Result<(ModId, Data), SaveError> {
    let mut of_this = BTreeSet::new();
    let read = SaveFile::read(bytes)?.get_noting::<OneMod>(&keys, &mut of_this)?;
    let (id, data) = read.ok_or(SaveError::Damaged {
        part: Part::Section(ID),
        damage: Damage::Missing,
    })?;
    named.append(&mut of_this);
    Ok((id, Arc::unwrap_or_clone(data).read_from(bytes)))
}

/// The section in the part of a mod. Version 1 is the id of the mod, its schema, where it came from, its limits and its
/// values.
struct OneMod;

impl SaveSection for OneMod {
    type State = (ModId, Arc<Data>);
    const ID: SectionId = ID;
    const VERSION: u32 = 1;
    const CAN_START_EMPTY: bool = true;

    fn write(
        (id, data): &(ModId, Arc<Data>),
        keys: &SessionKeys<'_>,
        out: &mut SectionWriter,
    ) -> Result<(), SaveError> {
        out.text(id.as_str())?;
        write_schema(data.schema(), out)?;
        write_source(data.came_from(), out)?;
        write_limits(data.limits(), out);
        write_values(data.values(), *keys, out)
    }

    fn read(
        input: &mut SectionReader<'_>,
        keys: &SessionKeys<'_>,
    ) -> Result<(ModId, Arc<Data>), SaveError> {
        let id = input.text()?;
        let id = id.parse().ok().filter(|_| id.len() <= MOST_NAME);
        let id = id.ok_or_else(|| input.wrong("this is no id of a mod"))?;
        let schema = read_schema(input)?;
        let came_from = read_source(input)?;
        let limits = read_limits(input)?;
        let values = read_values(input, *keys)?;
        let data = Data::new(schema, came_from, limits, values)
            .and_then(|data| DataLimits::MOST.hold(data.used()).map(|()| data))
            .map_err(|problem| input.wrong(problem.to_string()))?;
        Ok((id, Arc::new(data)))
    }
}

#[cfg(test)]
mod tests;
