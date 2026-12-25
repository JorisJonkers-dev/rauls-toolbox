// SPDX-License-Identifier: GPL-3.0-only

//! What a record of a sound becomes. Every record here is made up.

use nvdata_testkit::plugin_file::RecordSpec;
use nvdata_vfs::VPath;
use nvsim_testkit::{Plugins, schema};

use super::*;
use crate::{Group, Place, STRAIGHT, SoundForm, SoundForms};

pub const LOOP: u32 = 1 << 4;
pub const MENU: u32 = 1 << 5;
const EVERYWHERE: u32 = 1 << 6;
const DIALOGUE: u32 = 1 << 8;

/// The numbers of a sound that a test sets, in the places that the page on the record gives them.
#[derive(Clone, Copy, Default)]
pub struct Data {
    pub near: u8,
    pub far: u8,
    pub flags: u32,
    pub quieter: i16,
    pub curve: [i16; 5],
    pub priority: i32,
}

impl Data {
    fn in_old_record(self) -> Vec<u8> {
        let mut bytes = vec![self.near, self.far, 0, 0];
        bytes.extend(self.flags.to_le_bytes());
        bytes.extend(self.quieter.to_le_bytes());
        bytes.extend([0; 2]);
        bytes
    }

    fn curve(self) -> Vec<u8> {
        self.curve.map(i16::to_le_bytes).concat()
    }

    fn in_record(self) -> Vec<u8> {
        let mut bytes = self.in_old_record();
        bytes.extend(self.curve());
        bytes.extend([0; 2]);
        bytes.extend(self.priority.to_le_bytes());
        bytes.extend([0; 8]);
        bytes
    }
}

pub fn sound(id: u32, file: &str, data: Data) -> RecordSpec {
    let file = [file.as_bytes(), b"\0"].concat();
    let record = RecordSpec::new(b"SOUN", id);
    record.sub(b"FNAM", &file).sub(b"SNDD", &data.in_record())
}

fn read(records: &[RecordSpec], files: &[&str]) -> (SoundForms, Vec<String>) {
    let plugins = Plugins::new(&[("Base.esm", &[], records)]);
    let mut files: Vec<_> = files.iter().map(|file| VPath::new(file).unwrap()).collect();
    files.sort();
    let open = |plugin: &_| plugins.open(plugin);
    let read = SoundForms::read(plugins.order(), plugins.records(), schema(), open, &files);
    let problems = read.1.iter().map(ToString::to_string).collect();
    (read.0, problems)
}

fn one(record: RecordSpec) -> SoundForm {
    let (forms, problems) = read(&[record], &[]);
    assert_eq!(problems, [""; 0]);
    forms.get(form(1)).unwrap().clone()
}

fn close(one: f32, other: f32) {
    assert!((one - other).abs() < 0.001, "{one} and not {other}");
}

#[test]
fn a_record_says_how_loud_a_sound_is_and_how_far_it_is_heard() {
    let data = Data {
        near: 14,
        far: 7,
        quieter: 2000,
        curve: [100, 50, 20, 5, 0],
        priority: -3,
        ..Data::default()
    };
    let sound = one(sound(1, "FX\\Bell.WAV", data));
    assert_eq!(*sound.files, ["sound/fx/bell.wav".into()]);
    // 14 steps of 5 units and 7 of 100, with 70 units to a metre.
    close(sound.falloff.near, 1.0);
    close(sound.falloff.far, 10.0);
    assert_eq!(sound.falloff.curve, [1.0, 0.5, 0.2, 0.05, 0.0]);
    // Twenty decibels are a tenth.
    close(sound.loudness, 0.1);
    assert_eq!(sound.importance, -3);
    assert_eq!(sound.group, Group::Effects);
    assert!(!sound.repeats && !sound.everywhere);
}

#[test]
fn the_older_record_has_the_same_in_three_subrecords() {
    let data = Data {
        near: 3,
        far: 9,
        flags: LOOP | EVERYWHERE,
        quieter: 600,
        curve: [90, 80, 70, 60, 50],
        priority: 12,
    };
    let record = |id| RecordSpec::new(b"SOUN", id).sub(b"FNAM", b"a.wav\0");
    let old = record(1)
        .sub(b"SNDX", &data.in_old_record())
        .sub(b"ANAM", &data.curve())
        .sub(b"HNAM", &12_i32.to_le_bytes());
    assert_eq!(one(old), one(sound(1, "a.wav", data)));
    let bare = one(record(1).sub(b"SNDX", &data.in_old_record()));
    assert_eq!((bare.importance, bare.falloff.curve), (0, STRAIGHT));
}

#[test]
fn a_flag_says_what_kind_of_sound_it_is() {
    for (flags, group, repeats, everywhere) in [
        (0, Group::Effects, false, false),
        (LOOP, Group::Effects, true, false),
        (MENU, Group::Interface, false, false),
        (DIALOGUE | EVERYWHERE, Group::Voices, false, true),
        // The ones without an effect yet.
        (
            !(LOOP | MENU | EVERYWHERE | DIALOGUE),
            Group::Effects,
            false,
            false,
        ),
    ] {
        let data = Data {
            flags,
            ..Data::default()
        };
        let sound = one(sound(1, "a.wav", data));
        let read = (sound.group, sound.repeats, sound.everywhere);
        assert_eq!(read, (group, repeats, everywhere), "{flags:#x}");
        assert_eq!(sound.falloff.curve, STRAIGHT, "all points are zero");
    }
}

#[test]
fn a_negative_number_makes_no_sound_louder_than_its_file() {
    for (quieter, loudness) in [(-600, 1.0), (0, 1.0), (i16::MAX, 0.0), (i16::MIN, 1.0)] {
        let data = Data {
            quieter,
            ..Data::default()
        };
        close(one(sound(1, "a.wav", data)).loudness, loudness);
    }
}

#[test]
fn a_record_that_makes_no_sense_is_named_and_the_others_are_there() {
    let good = Data::default();
    let bare = |id| RecordSpec::new(b"SOUN", id);
    let (forms, problems) = read(
        &[
            bare(1).sub(b"SNDD", &good.in_record()),
            sound(2, "", good),
            sound(3, "..\\secret.wav", good),
            bare(4).sub(b"FNAM", b"a.wav\0"),
            bare(5)
                .sub(b"FNAM", b"a.wav\0")
                .sub(b"SNDD", &good.in_old_record()),
            sound(6, "a.wav", good),
        ],
        &[],
    );
    let said = [
        "it has no FNAM",
        "FNAM names no file",
        "FNAM names no file",
        "it has no SNDX",
        "SNDD does not fit",
    ];
    assert_eq!(problems.len(), said.len(), "{problems:#?}");
    for (problem, said) in problems.iter().zip(said) {
        assert!(problem.contains(said), "{problem} and not {said}");
    }
    assert_eq!(forms.get(form(5)), None);
    assert!(forms.get(form(6)).is_some());
}

#[test]
fn a_folder_means_the_sounds_in_it_and_each_is_picked_as_often() {
    let data = Data::default();
    let (mut forms, _) = read(
        &[
            sound(1, "Steps\\", data),
            sound(2, "steps/one.wav", data),
            sound(3, "empty", data),
            sound(4, "steps", data),
        ],
        &[
            "sound/steps/one.wav",
            "Sound/Steps/Two.OGG",
            "sound/steps/three.mp3",
            "sound/steps/read me.txt",
            "sound/steps/deeper/four.wav",
            "sound/steps2/five.wav",
        ],
    );
    let files = [
        "sound/steps/one.wav",
        "sound/steps/three.mp3",
        "sound/steps/two.ogg",
    ];
    assert_eq!(*forms.get(form(1)).unwrap().files, files.map(Into::into));
    assert_eq!(*forms.get(form(2)).unwrap().files, [files[0].into()]);
    assert_eq!(*forms.get(form(3)).unwrap().files, ["sound/empty".into()]);
    let mut again = forms.clone();
    let pick = |forms: &mut SoundForms| forms.request(form(4), None).unwrap().file;
    let picked: Vec<_> = (0..3000).map(|_| pick(&mut forms)).collect();
    for file in files {
        let often = picked.iter().filter(|one| ***one == *file).count();
        assert!((900..1100).contains(&often), "{file}: {often}");
    }
    let same: Vec<_> = (0..3000).map(|_| pick(&mut again)).collect();
    assert_eq!(picked, same, "every run picks the same");
}

#[test]
fn a_sound_is_where_it_was_made_unless_its_record_says_everywhere() {
    let everywhere = Data {
        flags: EVERYWHERE,
        ..Data::default()
    };
    let (mut forms, _) = read(
        &[
            sound(1, "a.wav", Data::default()),
            sound(2, "a.wav", everywhere),
        ],
        &[],
    );
    let mut place = |id, at| forms.request(form(id), at).map(|sound| sound.place);
    assert_eq!(place(1, Some(form(9))), Some(Place::On(form(9))));
    assert_eq!(place(1, None), Some(Place::Everywhere));
    assert_eq!(place(2, Some(form(9))), Some(Place::Everywhere));
    assert_eq!(place(3, None), None, "no plugin has it");
}
