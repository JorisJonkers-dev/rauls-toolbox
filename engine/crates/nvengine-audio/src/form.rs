// SPDX-License-Identifier: GPL-3.0-only

//! What a plugin says about a sound.
//!
//! The claims are those of `specs/records/sound.md`. The fields come from the layout of `SOUN` in
//! `nvdata-records`, and what they mean is in [`SoundForm::from_record`] and nowhere else.

use std::collections::BTreeMap;
use std::io::{self, Read, Seek};
use std::sync::Arc;

use bevy::ecs::resource::Resource;
use nvbase_digest::Sha256;
use nvdata_records::table::LoadedTable;
use nvdata_records::{Schema, Value};
use nvdata_resolve::{FormId, LoadOrder, PluginKey};
use nvdata_vfs::VPath;
use nvengine_world::axes::to_bevy;
use nvsim_core::{Form, FormError, FormKind, FormKinds, FormProblem, FormRecord, FormTable};

use crate::falloff::{Falloff, STRAIGHT};
use crate::file::EXTENSIONS;
use crate::request::{Group, Place, SoundRequest};

const FILE: [u8; 4] = *b"FNAM";
/// Everything about the sound in one subrecord.
const DATA: [u8; 4] = *b"SNDD";
/// The older and shorter form of [`DATA`], with the rest in [`CURVE`] and [`PRIORITY`].
const OLD_DATA: [u8; 4] = *b"SNDX";
const CURVE: [u8; 4] = *b"ANAM";
const PRIORITY: [u8; 4] = *b"HNAM";

/// How many game units a step of the near distance is: `[documented]`, claim C3.
const NEAR_STEP: f32 = 5.0;
/// How many game units a step of the far distance is: `[documented]`, claim C3.
const FAR_STEP: f32 = 100.0;

/// The sound that a record of a plugin describes. It is a [`SoundRequest`] without a place, for
/// which one of the files is still to be picked.
#[derive(Debug, Clone, PartialEq)]
pub struct SoundForm {
    /// The files, at least one. More than one when the record names a folder.
    pub files: Arc<[Arc<str>]>,
    /// How loud it is at its place.
    pub loudness: f32,
    /// How it gets quieter with the distance.
    pub falloff: Falloff,
    /// Whether it is as loud everywhere, even when something makes it.
    pub everywhere: bool,
    /// What kind of sound it is.
    pub group: Group,
    /// Which sound of a group is heard when there are too many.
    pub importance: i32,
    /// Whether it begins again at its end.
    pub repeats: bool,
}

impl Form for SoundForm {
    const KIND: FormKind = FormKind::new(*b"SOUN");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let Value::Text(file) = record.need(FILE)? else {
            return Err(wrong(FILE, "holds no text"));
        };
        // Below the folder `sound` of the game: `[hypothesis]`, claim C2.
        let file = VPath::new(&format!("sound/{file}"))
            .ok()
            .filter(|file| file.as_str() != "sound")
            .ok_or_else(|| wrong(FILE, "names no file of the game"))?;
        let (name, data) = match record.value(DATA)? {
            Some(data) => (DATA, data),
            None => (OLD_DATA, record.need(OLD_DATA)?),
        };
        let whole = |field| {
            let value = whole_of(data.field(field));
            value.ok_or_else(|| wrong(name, format!("has no {field} in its layout")))
        };
        let Some(Value::Flags { set, .. }) = data.field("flags") else {
            return Err(wrong(name, "has no flags in its layout"));
        };
        let is = |flag| set.iter().any(|one| one == flag);
        let (curve, importance) = if name == DATA {
            let curve = data.field("attenuation_curve").cloned();
            (curve, whole("priority")?)
        } else {
            let priority = whole_of(record.value(PRIORITY)?.as_ref());
            (record.value(CURVE)?, priority.unwrap_or(0))
        };
        Ok(Self {
            files: [file.as_str().into()].into(),
            loudness: loudness(whole("static_attenuation_cdb")?),
            falloff: Falloff {
                near: metres(whole("min_attenuation_distance")?, NEAR_STEP),
                far: metres(whole("max_attenuation_distance")?, FAR_STEP),
                curve: points(curve.as_ref()),
            },
            everywhere: is("2D"),
            // Which volume a sound follows: `[hypothesis]`, claim C8.
            group: if is("Dialogue Sound") {
                Group::Voices
            } else if is("Menu Sound") {
                Group::Interface
            } else {
                Group::Effects
            },
            // The higher number is heard: `[hypothesis]`, claim C7.
            importance,
            repeats: is("Loop"),
        })
    }
}

fn wrong(subrecord: [u8; 4], reason: impl Into<String>) -> FormError {
    FormError::Value {
        subrecord,
        reason: reason.into(),
    }
}

/// A whole number of any of the widths that the record has.
fn whole_of(value: Option<&Value>) -> Option<i32> {
    match value? {
        Value::Unsigned(number) => i32::try_from(*number).ok(),
        Value::Signed(number) => i32::try_from(*number).ok(),
        _ => None,
    }
}

/// A whole number of 16 bits, and the end that is nearer for one that has more.
fn small(number: i32) -> f32 {
    let end = if number < 0 { i16::MIN } else { i16::MAX };
    f32::from(i16::try_from(number).unwrap_or(end))
}

/// A distance of the record. That it counts in the units of the places is a `[hypothesis]`, claim
/// C3.
fn metres(steps: i32, step: f32) -> f32 {
    to_bevy([small(steps) * step, 0.0, 0.0]).length()
}

/// The loudness that so many hundredths of a decibel leave. That a positive number makes the sound
/// quieter is a `[hypothesis]`, claim C4. A negative one takes nothing off.
fn loudness(hundredths: i32) -> f32 {
    10.0_f32.powf(-small(hundredths) / 2000.0).min(1.0)
}

/// The points of the curve in hundredths of the loudness, and a straight line when there are none or
/// all are zero: `[hypothesis]`, claim C5.
fn points(value: Option<&Value>) -> [f32; 5] {
    let mut points = [0.0; 5];
    if let Some(Value::Array(numbers)) = value {
        for (point, number) in points.iter_mut().zip(numbers) {
            *point = small(whole_of(Some(number)).unwrap_or(0)) / 100.0;
        }
    }
    if points.iter().all(|point| *point <= 0.0) {
        STRAIGHT
    } else {
        points
    }
}

/// The sounds of the plugins that are played, and which file of a folder was picked last.
///
/// It is made with [`SoundForms::read`] when a game begins. Without it no sound of a script is
/// heard.
#[derive(Resource, Debug, Clone, Default)]
// state: presentation
pub struct SoundForms {
    forms: BTreeMap<FormId, SoundForm>,
    /// How often one of several files was picked. It has nothing to do with the simulation.
    picks: u64,
}

impl SoundForms {
    /// Reads the sounds of the plugins in `order`, like [`FormTable::build`] reads the forms of the
    /// simulation. `paths` are the files of the game, in the order of their paths: a sound that names
    /// no file of them but a folder has the sound files that are straight in it.
    ///
    /// A record that makes no sense is left out and is one of the problems.
    ///
    /// # Panics
    ///
    /// Panics as [`FormTable::build`] does.
    pub fn read<'a, R: Read + Seek>(
        order: &LoadOrder,
        loaded: &LoadedTable,
        schema: &Schema,
        open: impl FnMut(&PluginKey) -> io::Result<R>,
        paths: impl IntoIterator<Item = &'a VPath>,
    ) -> (Self, Vec<FormProblem>) {
        let mut kinds = FormKinds::new();
        kinds.add::<SoundForm>();
        let table = FormTable::build(&kinds, order, loaded, schema, open);
        let (table, problems) = table.expect("there is one kind");
        let forms = table.ids_of::<SoundForm>();
        let forms = forms.filter_map(|id| Some((id, table.get::<SoundForm>(id)?.clone())));
        let mut forms: BTreeMap<_, _> = forms.collect();
        fill_folders(&mut forms, paths);
        (Self { forms, picks: 0 }, problems)
    }

    /// The sound with this id, when a plugin has it.
    #[must_use]
    pub fn get(&self, id: FormId) -> Option<&SoundForm> {
        self.forms.get(&id)
    }

    /// What to play for the sound with this id, made by the reference `at` or by nothing. Each file
    /// of a folder is as likely as the others.
    pub fn request(&mut self, id: FormId, at: Option<FormId>) -> Option<SoundRequest> {
        let form = self.forms.get(&id)?;
        let file = match &*form.files {
            [file] => file,
            files => {
                let picked = next(&mut self.picks) % files.len() as u64;
                files.get(usize::try_from(picked).ok()?)?
            }
        };
        Some(SoundRequest {
            file: Arc::clone(file),
            place: at
                .filter(|_| !form.everywhere)
                .map_or(Place::Everywhere, Place::On),
            loudness: form.loudness,
            falloff: form.falloff,
            group: form.group,
            importance: form.importance,
            repeats: form.repeats,
        })
    }
}

/// The next number of a row that looks like chance and is the same on every run: the beginning of the
/// digest of how many there were.
fn next(picks: &mut u64) -> u64 {
    *picks = picks.wrapping_add(1);
    let digest = Sha256::of(&picks.to_le_bytes());
    let first = digest.as_bytes().first_chunk();
    u64::from_le_bytes(*first.expect("a digest has 32 bytes"))
}

/// Gives every sound that names a folder the sound files in it. One that names neither a file nor a
/// folder with sounds keeps the path that it has, so that the report of the files can name it.
fn fill_folders<'a>(
    forms: &mut BTreeMap<FormId, SoundForm>,
    paths: impl IntoIterator<Item = &'a VPath>,
) {
    let named = |form: &SoundForm| Arc::clone(&form.files[0]);
    let start = forms.values().map(|form| (named(form), Some(Vec::new())));
    // Nothing for a path that is a file.
    let mut folders: BTreeMap<Arc<str>, Option<Vec<Arc<str>>>> = start.collect();
    for path in paths {
        let path = path.as_str();
        if let Some(files) = folders.get_mut(path) {
            *files = None;
        }
        let Some((folder, name)) = path.rsplit_once('/') else {
            continue;
        };
        let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
        if let Some(Some(files)) = folders.get_mut(folder)
            && EXTENSIONS.contains(&extension)
        {
            files.push(path.into());
        }
    }
    let folders = folders.into_iter();
    let folders: BTreeMap<_, Arc<[_]>> = folders
        .filter_map(|(path, files)| Some((path, files.filter(|files| !files.is_empty())?.into())))
        .collect();
    for form in forms.values_mut() {
        if let Some(files) = folders.get(&form.files[0]) {
            form.files = Arc::clone(files);
        }
    }
}
