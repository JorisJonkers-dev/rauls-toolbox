// SPDX-License-Identifier: GPL-3.0-only

//! What is read of the files of sounds.

use std::path::PathBuf;
use std::sync::Arc;

use bevy::app::App;
use kira::sound::streaming::Decoder;
use nvdata_testkit::TempDir;
use nvdata_testkit::modfolder::ModFolder;
use nvengine_assets::{AssetPlugins, AssetReport, AssetSource, GameFiles, Layers};
use nvengine_loop::LoopPlugins;

use super::made::{mp3, ogg, tone, wav, wav_of};
use super::*;
use crate::stream::Stream;
use crate::{AudioPlugins, SHORT};

const RATE: u32 = 44_100;

/// SYNTHETIC. Bytes that look like nothing, and are the same on every run.
fn noise(seed: u32, length: usize) -> Vec<u8> {
    let mut state = seed;
    let next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state.to_le_bytes()[3]
    };
    std::iter::repeat_with(next).take(length).collect()
}

/// The same tone as a file of each format.
fn formats(samples: usize) -> [(&'static str, Vec<u8>); 3] {
    let tone = tone(RATE, 441.0, samples);
    [
        ("wav", wav(RATE, &tone)),
        ("ogg", ogg(RATE, &tone)),
        ("mp3", mp3(RATE, &tone)),
    ]
}

/// How often a side goes from below zero to above it: once for each wave.
fn waves(samples: &[Frame], side: fn(&Frame) -> f32) -> usize {
    let above = samples.iter().map(|one| side(one) > 0.0);
    let after = above.clone().skip(1);
    above
        .zip(after)
        .filter(|pair| *pair == (false, true))
        .count()
}

/// Both sides have the waves of a [`tone`] of this length. A format that throws something away may
/// be off by a little at the beginning and the end.
fn is_tone(name: &str, samples: &[Frame], length: usize) {
    let off = samples.len().abs_diff(length);
    assert!(off <= 3000, "{name}: {} and {length}", samples.len());
    let expected = length / 100;
    for (side, expected) in [
        (waves(samples, |one| one.left), expected),
        (waves(samples, |one| one.right), expected * 2),
    ] {
        let off = side.abs_diff(expected);
        assert!(off <= 40, "{name}: {side} waves and not {expected}");
    }
    let loudest = samples.iter().map(|one| one.left).fold(0.0, f32::max);
    assert!((0.45..0.6).contains(&loudest), "{name}: {loudest}");
}

#[test]
fn a_short_sound_of_every_format_is_decoded_once() {
    for (name, file) in formats(44_100) {
        let SoundFile(Content::Short { rate, samples }) = SoundFile::read(&file).unwrap() else {
            panic!("{name} is short");
        };
        assert_eq!(rate, RATE);
        is_tone(name, &samples, 44_100);
    }
}

/// Everything that a stream gives up to the length of the sound.
fn stream(bytes: &[u8], length: usize) -> Vec<Frame> {
    let mut stream = Stream::new(bytes.into(), RATE, length);
    let mut samples = Vec::new();
    while samples.len() < length {
        let more = stream.decode().unwrap();
        assert!(!more.is_empty(), "kira would ask for ever");
        samples.extend(more);
    }
    samples.truncate(length);
    samples
}

#[test]
fn a_long_sound_of_every_format_is_decoded_while_it_plays() {
    let samples = SHORT + 100_000;
    for (name, file) in formats(samples) {
        let sound = SoundFile::read(&file).unwrap();
        assert!(sound.size() == file.len(), "{name}: the file is kept");
        let SoundFile(Content::Long { rate, length, .. }) = sound else {
            panic!("{name} is long");
        };
        assert_eq!(rate, RATE);
        is_tone(name, &stream(&file, length), samples);
    }
}

#[test]
fn a_stream_begins_anew_and_has_silence_behind_the_end_of_its_file() {
    let file = wav(RATE, &tone(RATE, 441.0, 5000));
    let mut stream = Stream::new(file.into(), RATE, 100_000);
    let first = stream.decode().unwrap();
    stream.decode().unwrap();
    assert_eq!(stream.seek(3000).unwrap(), 0);
    assert_eq!(stream.decode().unwrap(), first);
    for _ in 0..10 {
        stream.decode().unwrap();
    }
    let silence = stream.decode().unwrap();
    assert!(!silence.is_empty() && silence.iter().all(|one| *one == Frame::ZERO));
}

#[test]
fn one_channel_is_heard_on_both_sides() {
    let file = wav(8000, &[vec![0.0, 0.5, -0.5]]);
    let SoundFile(Content::Short { samples, .. }) = SoundFile::read(&file).unwrap() else {
        panic!("it is short");
    };
    assert_eq!(samples.len(), 3);
    assert!(samples.iter().all(|one| *one == one.as_mono()));
    assert!(samples[1].left > 0.49 && samples[2].left < -0.49);
}

#[test]
fn a_file_that_is_no_sound_or_has_numbers_that_make_no_sense_is_refused() {
    let one = [0; 200];
    let hours = usize::try_from(crate::decode::LONGEST.as_secs()).unwrap() * 1000 * 2 + 2;
    let hours_stated = u32::try_from(hours).unwrap();
    for (what, file) in [
        ("nothing", Vec::new()),
        ("a text", b"this is no sound at all".to_vec()),
        ("noise", noise(1, 50_000)),
        ("a header", wav_of(RATE, 1, &[], 0)),
        ("half a header", wav_of(RATE, 1, &one, 200)[..30].to_vec()),
        ("three channels", wav_of(RATE, 3, &one, 200)),
        ("no channel", wav_of(RATE, 0, &one, 200)),
        ("no rate", wav_of(0, 1, &one, 200)),
        ("a wild rate", wav_of(u32::MAX, 1, &one, 200)),
        (
            "more than four hours",
            wav_of(1000, 1, &vec![0; hours], hours_stated),
        ),
    ] {
        let refused = SoundFile::read(&file);
        assert!(refused.is_err(), "{what}: {refused:?}");
    }
}

#[test]
fn a_file_that_states_no_end_has_the_length_that_it_has() {
    let file = wav_of(RATE, 1, &[1; 2000], u32::MAX);
    let SoundFile(Content::Short { samples, .. }) = SoundFile::read(&file).unwrap() else {
        panic!("it is short");
    };
    assert_eq!(samples.len(), 1000);
}

#[test]
fn a_damaged_file_is_read_as_far_as_it_goes_or_refused_and_never_more() {
    let samples = 22_050;
    for (name, file) in formats(samples) {
        let cuts = (0..60).map(|cut| file[..file.len() * cut / 60].to_vec());
        let spoiled = (0_u32..60).map(|seed| {
            let mut file = file.clone();
            // More damage in every next one, all over the file.
            for spot in noise(seed, 4 * (seed as usize + 1)).chunks(4) {
                let at = usize::from(spot[0]) * 256 + usize::from(spot[1]);
                let at = at * file.len() / 65_536;
                file[at] = spot[2];
            }
            file
        });
        for (number, file) in cuts.chain(spoiled).enumerate() {
            let Ok(sound) = SoundFile::read(&file) else {
                continue;
            };
            let SoundFile(Content::Short { samples: read, .. }) = sound else {
                panic!("{name} {number} is long");
            };
            assert!(read.len() < samples * 8, "{name} {number}: {}", read.len());
            let fits = |one: &Frame| one.left.abs() <= 1.0 && one.right.abs() <= 1.0;
            assert!(read.iter().all(fits), "{name} {number}");
            // The same file while it plays, with a length that is wrong.
            assert_eq!(stream(&file, 60_000).len(), 60_000);
        }
    }
}

/// An app that plays the files of one mod on the backend that is given.
fn app(dir: &TempDir, files: &[(&str, &[u8])]) -> (App, RecordingBackend) {
    let folder = ModFolder::new(dir.path().join("Bells"));
    let folder = files
        .iter()
        .fold(folder, |folder, (path, bytes)| folder.file(path, bytes));
    let root: PathBuf = folder.write();
    let source = AssetSource::mount(&Layers {
        folders: vec![("Bells".to_owned(), root)],
        ..Layers::default()
    });
    let backend = RecordingBackend::default();
    let mut app = App::new();
    app.add_plugins((LoopPlugins, AssetPlugins, AudioPlugins))
        .insert_resource(GameFiles(Arc::new(source)));
    app.world_mut()
        .resource_mut::<Speaker>()
        .switch_to(backend.clone());
    (app, backend)
}

fn sounds(app: &mut App) -> bevy::ecs::world::Mut<'_, Sounds> {
    app.world_mut().resource_mut::<Sounds>()
}

#[test]
fn only_the_files_that_can_be_used_are_heard_and_each_other_one_is_named_once() {
    let dir = TempDir::new("audio-files");
    let good = wav(8000, &[vec![0.5; 100]]);
    let noise = noise(3, 5000);
    let files: [(&str, &[u8]); 2] = [("sound/good.wav", &good), ("sound/noise.ogg", &noise)];
    let (mut app, backend) = app(&dir, &files);
    // Two thousand frames of a script that does not look what it plays.
    let mut begun = 0;
    while begun < 50 {
        for file in [
            "sound/good.wav",
            "sound/noise.ogg",
            "sound/gone.mp3",
            "../sound",
        ] {
            sounds(&mut app).play(SoundRequest::new(file, Group::Interface));
        }
        app.update();
        std::thread::yield_now();
        let ids: Vec<_> = backend.begun().into_iter().map(|(id, _)| id).collect();
        begun += ids.len();
        backend.end(&ids);
    }
    let report = app.world().resource::<AssetReport>();
    let named: Vec<_> = report.problems().map(|one| one.path.as_str()).collect();
    assert_eq!(named, ["../sound", "sound/gone.mp3", "sound/noise.ogg"]);
}
