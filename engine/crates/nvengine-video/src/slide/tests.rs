// SPDX-License-Identifier: GPL-3.0-only

//! Slide films from a text and pictures that are made by code.

use super::*;
use crate::files::tests::Made;

/// SYNTHETIC. A picture of one grey as a JPEG file: 8 by 8 pixels, one plane, and a table for each step of the reading.
fn grey(level: Level) -> Vec<u8> {
    let mut file = vec![0xff, 0xd8, 0xff, 0xdb, 0, 67, 0];
    file.extend([8; 64]);
    // 8 bits, 8 by 8 pixels, one plane.
    file.extend([0xff, 0xc0, 0, 11, 8, 0, 8, 0, 8, 1, 1, 0x11, 0]);
    // The even part of a block: the kinds 0 and 7 are 0 and 10. The rest of it: only that nothing follows.
    let two = |file: &mut Vec<u8>, class: u8, kinds: &[u8]| {
        file.extend([
            0xff,
            0xc4,
            0,
            19 + u8::try_from(kinds.len()).unwrap(),
            class,
        ]);
        let mut lengths = [0; 16];
        lengths[usize::from(kinds.len() == 2)] = u8::try_from(kinds.len()).unwrap();
        file.extend(lengths);
        file.extend(kinds);
    };
    two(&mut file, 0x00, &[0, 7]);
    two(&mut file, 0x10, &[0]);
    file.extend([0xff, 0xda, 0, 8, 1, 1, 0x00, 0, 63, 0]);
    // The code for the kind, the seven bits of the even part, the code for the end of the block, and ones to fill up.
    let bits: u16 = match level {
        // 0: a middle grey.
        Level::Middle => 0b0001_1111_1111_1111,
        // 127, with 8 as its step and 8 as the size of a block: 127 above the middle.
        Level::White => 0b0111_1111_1011_1111,
        // -127.
        Level::Black => 0b0100_0000_0011_1111,
    };
    file.extend(bits.to_be_bytes().into_iter().flat_map(|byte| {
        // A full byte is followed by an empty one.
        if byte == 0xff {
            vec![byte, 0]
        } else {
            vec![byte]
        }
    }));
    file.extend([0xff, 0xd9]);
    file
}

#[derive(Clone, Copy)]
enum Level {
    Black,
    Middle,
    White,
}

const TEXT: &str = r#"
size = [32, 18]
[[slide]]
picture = "white.jpg"
seconds = 1.0
fade = 0.4
words = "one"
[[slide]]
picture = "deep/black.jpg"
seconds = 0.5
fade = 0.0
[[slide]]
seconds = 0.5
fade = 0.5
words = "three"
[[note]]
at = 0.0
lasts = 3.0
hertz = 440.0
loud = 0.5
"#;

fn made(text: &str) -> FilmFile {
    Made::default()
        .with("video/my.film", text)
        .with("video/white.jpg", grey(Level::White))
        .with("video/deep/black.jpg", grey(Level::Black))
        .with("video/grey.jpg", grey(Level::Middle))
        .film("video/my.film")
}

/// Everything that a film hands out: the pictures, the samples of the sound, and what is wrong.
fn all_of(film: &mut SlideFilm, now: Duration) -> (Vec<FilmFrame>, Vec<[f32; 2]>, Vec<String>) {
    let (mut frames, mut sound, mut faults) = (Vec::new(), Vec::new(), Vec::new());
    loop {
        match film.next(now) {
            Ok(None) => return (frames, sound, faults),
            Ok(Some(Piece::Frame(frame))) => {
                // The sound of a picture is there before the next one.
                frames.push(frame);
            }
            Ok(Some(Piece::Sound { at, samples, .. })) => {
                let before = sound.len() as u128 * 1000 / 44_100;
                assert!(at.as_millis().abs_diff(before) <= 1);
                sound.extend(samples);
            }
            Err(reason) => faults.push(reason),
        }
    }
}

fn level(frame: &FilmFrame) -> u8 {
    let pixels = frame.picture.pixels();
    let levels = pixels.chunks(4).map(|pixel| pixel[0]);
    assert!(levels.clone().all(|level| level.abs_diff(pixels[0]) <= 1));
    pixels[0]
}

#[test]
fn slides_come_softly_stay_and_have_their_words_when_they_are_there() {
    let mut film = SlideFilm::open(made(TEXT)).unwrap();
    assert_eq!(
        film.info(),
        FilmInfo {
            size: [32, 18],
            sounds: vec![44_100]
        }
    );
    let (frames, sound, faults) = all_of(&mut film, Duration::ZERO);
    assert_eq!(faults, [] as [String; 0]);
    let mut until = Duration::ZERO;
    for frame in &frames {
        assert_eq!(frame.at, until, "they follow each other without a gap");
        assert_eq!(frame.picture.size(), [32, 18]);
        until = frame.end();
    }
    assert_eq!(until, Duration::from_secs(2));

    // The first one comes out of black in ten steps and stays for the rest of its second.
    let first: Vec<_> = frames[..10].iter().map(level).collect();
    assert!(
        first[0] == 0 && first.windows(2).all(|two| two[0] < two[1]),
        "{first:?}"
    );
    let words = |frame: &FilmFrame| frame.words.as_deref().map(str::to_owned);
    assert!(frames[..10].iter().all(|frame| frame.words.is_none()));
    let stays = &frames[10];
    assert_eq!((level(stays), words(stays).as_deref()), (255, Some("one")));
    assert_eq!(stays.lasts, Duration::from_millis(600));
    // The second one is there at once, and the third one never stays.
    let second = &frames[11];
    assert!(level(second) < 2 && second.lasts == Duration::from_millis(500));
    assert!(frames[12..].iter().all(|frame| frame.words.is_none()));

    // The sound is as long as the pictures, and silent at the end.
    assert!(sound.len().abs_diff(2 * 44_100) < 100, "{}", sound.len());
    let loudest = |part: &[[f32; 2]]| {
        part.iter()
            .fold(0.0_f32, |most, one| most.max(one[0].abs()))
    };
    assert!(loudest(&sound[30_000..40_000]) > 0.05);
    assert!(loudest(&sound[88_000..]) < 0.01);
}

#[test]
fn less_motion_has_no_fades_and_what_is_over_is_not_worked_out() {
    let film = made(TEXT).with_less_motion(true);
    let (frames, ..) = all_of(&mut SlideFilm::open(film).unwrap(), Duration::ZERO);
    let times: Vec<_> = frames.iter().map(|frame| frame.at.as_millis()).collect();
    assert_eq!(times, [0, 1000, 1500]);
    let late = Duration::from_millis(1400);
    let (frames, sound, _) = all_of(&mut SlideFilm::open(made(TEXT)).unwrap(), late);
    assert_eq!(frames[0].at, Duration::from_secs(1));
    assert!(sound.len() > 88_000, "all of the sound is wanted");
}

#[test]
fn a_picture_or_a_sound_that_is_missing_is_told_and_leaves_the_rest() {
    let text = TEXT
        .replace("white.jpg", "none.jpg")
        .replace("size", "sound = \"none.ogg\"\nsize");
    let mut film = SlideFilm::open(made(&text)).unwrap();
    assert_eq!(film.info().sounds, [] as [u32; 0]);
    let (frames, sound, faults) = all_of(&mut film, Duration::ZERO);
    let reasons = [
        "none.ogg: there is no such file",
        "none.jpg: there is no such file",
    ];
    assert_eq!((faults.len(), sound.len()), (2, 0));
    assert!(
        reasons
            .iter()
            .all(|reason| faults.iter().any(|fault| fault == reason)),
        "{faults:?}"
    );
    let last = frames.iter().map(FilmFrame::end).max();
    assert_eq!(last, Some(Duration::from_secs(2)));
}

#[test]
fn a_text_that_makes_no_sense_is_refused_with_its_place() {
    let refused = |text: &str| SlideFilm::open(made(text)).unwrap_err();
    assert!(refused("size = [16, 9").starts_with("line 1: "));
    let unknown = refused("[[slide]]\nseconds = 1.0\nsecond = 2.0");
    assert!(unknown.starts_with("line 3: "), "{unknown}");
    for (from, to, says) in [
        (
            "seconds = 0.5\nfade = 0.0",
            "seconds = 0.5\nfade = 0.6",
            "slide 2: `fade`",
        ),
        ("seconds = 1.0", "seconds = nan", "slide 1: `seconds`"),
        ("[32, 18]", "[32, 9000]", "the size is 32 by 9000"),
        ("440.0", "1.0", "note 1"),
        ("words = \"three\"", "keep = [2.0, 0.0]", "slide 3: `keep`"),
    ] {
        assert!(TEXT.contains(from));
        let why = refused(&TEXT.replacen(from, to, 1));
        assert!(why.starts_with(says), "{why}");
    }
    assert!(refused("").contains("0 slides"));
    let note = "[[note]]\nat = 1.0\nlasts = 1.0\nhertz = 99.0\nloud = 0.1\n";
    assert!(SlideFilm::open(made(&(TEXT.to_owned() + &note.repeat(31)))).is_ok());
    let why = refused(&(TEXT.to_owned() + &note.repeat(32)));
    assert_eq!(why, "note 2: more than 32 notes sound at once");
    let long = "[[slide]]\nseconds = 600.0\n".repeat(7);
    assert_eq!(refused(&long), "the film is longer than an hour");
}

#[test]
fn the_opening_of_the_engine_is_whole() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = folder.parent().unwrap();
    let pictures = crates
        .join("nvengine-ui-bevy")
        .join("assets")
        .join("pictures");
    let files = crate::files::Folders::default()
        .with("films", folder.join("films"))
        .with("pictures", pictures);
    let film = FilmFile::new("films/opening.film", Arc::new(files));
    let mut film = SlideFilm::open(film.with_less_motion(true)).unwrap();
    let (frames, sound, faults) = all_of(&mut film, Duration::ZERO);
    assert_eq!((faults, frames.len()), (Vec::new(), 6));
    // The last one is black, and none of the others is.
    let black = picture::black([1600, 900]);
    let is_black: Vec<_> = frames.iter().map(|frame| *frame.picture == black).collect();
    assert_eq!(is_black, [false, false, false, false, false, true]);
    let loudest = sound
        .iter()
        .flatten()
        .fold(0.0_f32, |most, one| most.max(one.abs()));
    assert!((0.2..0.8).contains(&loudest), "{loudest}");
}
