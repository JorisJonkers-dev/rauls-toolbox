// SPDX-License-Identifier: GPL-3.0-only

//! Films of coloured fields on a sound device that is made up. Nothing here depends on how fast the machine is: a frame begins
//! when the film's thread has read as far ahead as it does.

use std::collections::VecDeque;
use std::sync::mpsc::{Receiver, Sender, channel};

use nvengine_audio::Live;

use super::*;
use crate::colours::{ColourFilm, FIELDS, PICTURES, RATE};
use crate::source::{FilmInfo, Picture, Piece};

const fn ms(count: u64) -> Duration {
    Duration::from_millis(count)
}

/// What a test does to the pieces of a film on their way.
type Change = Box<dyn FnMut(u32, Piece) -> Result<Option<Piece>, String> + Send>;

/// A film of coloured fields that a test spoils. It tells when it goes.
struct Spoilt {
    film: ColourFilm,
    /// How many pictures and how many pieces of sound there were.
    pictures: u32,
    change: Change,
    kept: VecDeque<Piece>,
    _goes: Sender<()>,
}

impl FilmSource for Spoilt {
    fn info(&self) -> FilmInfo {
        self.film.info()
    }

    fn next(&mut self, now: Duration) -> Result<Option<Piece>, String> {
        loop {
            if let Some(piece) = self.kept.pop_front() {
                return Ok(Some(piece));
            }
            let Some(piece) = self.film.next(now)? else {
                return Ok(None);
            };
            let number = self.pictures;
            self.pictures += u32::from(matches!(piece, Piece::Frame(_)));
            if let Some(piece) = (self.change)(number, piece)? {
                return Ok(Some(piece));
            }
        }
    }
}

/// A film of these pieces.
struct Pieces(VecDeque<Piece>);

impl FilmSource for Pieces {
    fn info(&self) -> FilmInfo {
        FilmInfo {
            size: [16, 9],
            sounds: vec![RATE],
        }
    }

    fn next(&mut self, _: Duration) -> Result<Option<Piece>, String> {
        Ok(self.0.pop_front())
    }
}

/// A sound device that plays as fast as the time of the test goes, in pieces of 10 ms.
pub struct Device {
    sound: Arc<dyn LiveSound>,
    ahead: VecDeque<[f32; 2]>,
    heard: Vec<f32>,
    owed: Duration,
}

const BLOCK: usize = RATE as usize / 100;

impl Device {
    pub fn new(sound: Arc<dyn LiveSound>) -> Self {
        Self {
            sound,
            ahead: VecDeque::new(),
            heard: Vec::new(),
            owed: Duration::ZERO,
        }
    }

    /// Plays for this long, and gives where it is.
    pub fn play(&mut self, passed: Duration) -> Duration {
        self.owed += passed;
        while self.owed >= ms(10) {
            self.owed -= ms(10);
            while self.ahead.len() < BLOCK {
                let mut samples = Vec::new();
                match self.sound.next(&mut samples) {
                    Live::Samples => self.ahead.extend(samples),
                    Live::Later => break,
                    Live::Over => self.ahead.extend([[0.0; 2]; BLOCK]),
                }
            }
            if self.ahead.len() < BLOCK {
                break;
            }
            let block = self.ahead.drain(..BLOCK);
            self.heard.extend(block.map(|[left, _]| left));
        }
        ms(self.heard.len() as u64 / BLOCK as u64 * 10)
    }

    /// Which field was heard in the last 50 ms, when it was one field all the time.
    pub fn field(&self) -> Option<usize> {
        let last = self.heard.len().checked_sub(BLOCK * 5)?;
        let last = &self.heard[last..];
        let ups = last.windows(2).filter(|two| two[0] < 0.0 && two[1] >= 0.0);
        let hertz = ups.count() * 20;
        FIELDS
            .iter()
            .position(|field| usize::from(field.hertz).abs_diff(hertz) <= 20)
    }
}

/// A film on the made-up device.
struct Show {
    player: FilmPlayer,
    device: Option<Device>,
    /// Gets an answer when the film lets go of its file.
    goes: Receiver<()>,
}

fn show(fields: usize, change: Change) -> Show {
    let (sender, goes) = channel();
    let film = Spoilt {
        film: ColourFilm::new([16, 9], &FIELDS[..fields]),
        pictures: 0,
        change,
        kept: VecDeque::new(),
        _goes: sender,
    };
    Show {
        player: FilmPlayer::new(move || Ok(Box::new(film) as Box<dyn FilmSource>), 0),
        device: None,
        goes,
    }
}

fn whole(fields: usize) -> Show {
    show(fields, Box::new(|_, piece| Ok(Some(piece))))
}

impl Show {
    /// Shows a frame after this much time, with the sound when `is_loud`.
    fn frame(&mut self, passed: Duration, is_loud: bool) {
        self.player.settle();
        let heard = match &mut self.device {
            Some(device) => Heard::At(device.play(passed)),
            None if is_loud => Heard::Soon,
            None => Heard::Nothing,
        };
        self.player.go_on(passed, heard);
        if is_loud && self.device.is_none() {
            self.device = self.player.sound().map(Device::new);
        }
    }

    /// Which field is seen.
    fn field(&self) -> Option<usize> {
        let seen = self.player.seen()?.picture.pixels();
        FIELDS.iter().position(|field| field.colour == seen[..3])
    }

    /// Shows frames of 16 ms until the film is over, and gives how it ended.
    fn play_on(&mut self, is_loud: bool) -> FilmEnd {
        for _ in 0..1000 {
            if let Some(end) = self.player.end() {
                return end.clone();
            }
            self.frame(ms(16), is_loud);
        }
        panic!("the film does not end: {:?}", self.player);
    }
}

#[test]
fn colour_and_tone_change_together_over_the_whole_film_also_when_a_frame_takes_long() {
    let mut show = whole(4);
    let mut compared = 0;
    let mut seen_at = Vec::new();
    for number in 0.. {
        // Short frames, long ones, and one of almost half a second.
        let passed = match number {
            60 => ms(430),
            number if number % 7 == 0 => ms(45),
            _ => ms(9),
        };
        show.frame(passed, true);
        if show.player.end().is_some() {
            break;
        }
        let device = show.device.as_ref().unwrap();
        let heard = ms(device.heard.len() as u64 * 1000 / u64::from(RATE));
        let now = show.player.now();
        assert!(
            (heard..=heard + crate::clock::LEAD).contains(&now),
            "{now:?} and {heard:?}"
        );
        let frame = show.player.seen().unwrap();
        assert!(
            frame.at <= now && now < frame.end() + ms(1),
            "{frame:?} at {now:?}"
        );
        // Within a twentieth of a second of a change nobody can tell the tone.
        let (seen, heard) = (show.field(), device.field());
        if let (Some(seen), Some(heard)) = (seen, heard)
            && now.subsec_millis() > 50 + 60
        {
            assert_eq!(seen, heard, "at {now:?}");
            compared += 1;
        }
        if seen_at.last() != seen.as_ref() {
            seen_at.push(seen.unwrap());
        }
    }
    assert_eq!(show.player.end(), Some(&FilmEnd::Whole));
    assert_eq!(seen_at, [0, 1, 2, 3]);
    assert!(compared > 150, "{compared}");
    // Those of the long frames were not seen, and the sound had every sample.
    assert!(
        (10..40).contains(&show.player.left_out()),
        "{:?}",
        show.player
    );
    let samples = show.device.unwrap().heard.len();
    assert!(samples >= FIELDS.len() * RATE as usize, "{samples}");
}

#[test]
fn a_picture_that_is_late_is_left_out_and_the_one_before_stays() {
    // The file has the pictures from 800 to 1280 ms only behind all sound of that time, and the reader takes until the test
    // lets it go on.
    let (sender, receiver) = channel::<()>();
    let (arrives, is_there) = channel();
    let mut late = VecDeque::new();
    let mut show = show(
        2,
        Box::new(move |number, piece| {
            if !matches!(piece, Piece::Frame(_)) || number < 20 {
                return Ok(Some(piece));
            }
            if number == 32 {
                arrives.send(()).unwrap();
                receiver.recv().unwrap();
            }
            late.push_back(piece);
            Ok(if number < 32 { None } else { late.pop_front() })
        }),
    );
    while show.player.now() < ms(250) {
        show.frame(ms(16), true);
    }
    let last = Duration::from_secs(1) / PICTURES * 19;
    let mut on = |until| {
        while show.player.now() < until {
            let at = show.device.as_mut().unwrap().play(ms(16));
            show.player.go_on(ms(16), Heard::At(at));
            let seen = show.player.seen().unwrap();
            assert!(seen.at == last || show.player.now() < last + ms(40));
        }
    };
    // Now it wants more pictures and reads on to those that are late. The sound of that time is there then.
    on(ms(320));
    is_there.recv().unwrap();
    on(ms(1200));
    assert_eq!(show.player.left_out(), 0);
    sender.send(()).unwrap();
    assert_eq!(show.play_on(true), FilmEnd::Whole);
    assert!(show.player.left_out() >= 9, "{:?}", show.player);
    assert_eq!(show.field(), Some(1));
}

#[test]
fn a_sound_that_ends_first_is_silent_and_a_longer_one_keeps_the_last_picture() {
    let shorter = Box::new(|number, piece| {
        let is_sound = matches!(piece, Piece::Sound { .. });
        Ok((!is_sound || number < 30).then_some(piece))
    });
    let mut show = show(2, shorter);
    assert_eq!(show.play_on(true), FilmEnd::Whole);
    assert_eq!(show.field(), Some(1));
    let heard = &show.device.as_ref().unwrap().heard;
    let sound = 30 * RATE as usize / PICTURES as usize;
    assert!(heard.len() >= 2 * RATE as usize);
    assert!(
        heard[sound..]
            .iter()
            .all(|sample| sample.abs() < f32::EPSILON)
    );

    let longer = Box::new(|number, piece| {
        let is_frame = matches!(piece, Piece::Frame(_));
        Ok((!is_frame || number < 30).then_some(piece))
    });
    let mut show = self::show(2, longer);
    // Without pictures the number stands still, so all sound comes.
    assert_eq!(show.play_on(true), FilmEnd::Whole);
    assert!(show.player.now() >= ms(2000), "{:?}", show.player);
}

#[test]
fn a_file_that_is_damaged_in_the_middle_is_shown_around_the_damage() {
    let damaged = Box::new(|number, piece| {
        if (30..35).contains(&number) {
            return Err(format!("picture {number} is damaged"));
        }
        Ok(Some(piece))
    });
    let mut show = show(2, damaged);
    let mut together = 0;
    while show.player.end().is_none() {
        show.frame(ms(16), true);
        let now = show.player.now();
        // The number of the pictures stands still while they are damaged, so more of them are lost than there are numbers.
        if now > ms(110) && now.subsec_millis() > 110 {
            let heard = show.device.as_ref().and_then(Device::field);
            if let Some(heard) = heard {
                assert_eq!(show.field(), Some(heard), "at {now:?}");
                together += 1;
            }
        }
    }
    let end = show.player.end().unwrap();
    assert_eq!(*end, FilmEnd::Damaged("picture 30 is damaged".to_owned()));
    assert!(together > 20, "{together}");
}

#[test]
fn a_file_with_nothing_but_damage_and_a_reader_that_breaks_off_come_to_an_end() {
    let always = Box::new(|_, _| Err("damaged".to_owned()));
    let refused = FilmEnd::Refused("damaged".to_owned());
    assert_eq!(show(4, always).play_on(true), refused);

    let breaks = Box::new(|number, piece| {
        assert!(number < 30, "made up");
        Ok(Some(piece))
    });
    let end = show(4, breaks).play_on(true);
    assert!(matches!(end, FilmEnd::Damaged(_)), "{end:?}");

    let mut missing = FilmPlayer::new(|| Err("there is no such file".to_owned()), 0);
    missing.settle();
    missing.go_on(ms(16), Heard::Nothing);
    let refused = FilmEnd::Refused("there is no such file".to_owned());
    assert_eq!(missing.end(), Some(&refused));
    let mut breaks = FilmPlayer::new(|| panic!("made up"), 0);
    breaks.settle();
    breaks.go_on(ms(16), Heard::Nothing);
    assert!(matches!(breaks.end(), Some(FilmEnd::Refused(_))));
}

#[test]
fn a_file_that_never_answers_holds_nobody() {
    let (sender, receiver) = channel::<()>();
    let mut player = FilmPlayer::new(
        move || {
            let _ = receiver.recv();
            Err("too late".to_owned())
        },
        0,
    );
    let mut frames = 0;
    while player.end().is_none() {
        player.go_on(ms(100), Heard::Nothing);
        frames += 1;
    }
    assert_eq!(frames, 101);
    assert!(matches!(player.end(), Some(FilmEnd::Refused(_))));
    drop(sender);
}

#[test]
fn a_file_that_stops_in_the_middle_holds_nobody_although_a_picture_is_ahead() {
    /// Two pictures, and then nothing, not even an end. It says when it has come to that.
    struct Stops(VecDeque<Piece>, Sender<()>, Receiver<()>);

    impl FilmSource for Stops {
        fn info(&self) -> FilmInfo {
            Pieces(VecDeque::new()).info()
        }

        fn next(&mut self, _: Duration) -> Result<Option<Piece>, String> {
            let next = self.0.pop_front();
            if next.is_none() {
                let _ = self.1.send(());
                let _ = self.2.recv();
            }
            Ok(next)
        }
    }

    let picture = Arc::new(Picture::new([16, 9], vec![0; 16 * 9 * 4]).unwrap());
    let frame = |at: u64| {
        Piece::Frame(FilmFrame {
            at: ms(at),
            lasts: ms(200),
            picture: Arc::clone(&picture),
            words: None,
        })
    };
    let (sender, receiver) = channel();
    let (stops, stopped) = channel();
    let film = Stops([frame(0), frame(200)].into(), stops, receiver);
    let mut player = FilmPlayer::new(move || Ok(Box::new(film) as _), 0);
    // The sound stands at its beginning, because it has no samples.
    let sound = Heard::At(Duration::ZERO);
    // Both pictures are read before the time is counted, because each that comes begins it anew.
    stopped.recv().unwrap();
    player.go_on(Duration::ZERO, sound);
    assert!(player.seen().is_some());
    // One frame that takes a minute does not end a film.
    player.go_on(Duration::from_secs(60), sound);
    assert_eq!(player.end(), None);
    let mut frames = 0;
    while player.end().is_none() && frames < 200 {
        player.go_on(ms(100), sound);
        frames += 1;
    }
    assert_eq!(frames, 96);
    assert!(matches!(player.end(), Some(FilmEnd::Damaged(_))));
    drop(sender);
}

#[test]
fn a_file_with_sound_and_no_picture_holds_nobody() {
    // More than there is room for, so its thread waits for somebody who hears it.
    let sound = |at: u64| Piece::Sound {
        of: 0,
        at: ms(at * 500),
        samples: vec![[0.1; 2]; RATE as usize / 2],
    };
    let film = Pieces((0..60).map(sound).collect());
    let mut player = FilmPlayer::new(move || Ok(Box::new(film) as _), 0);
    player.settle();
    let mut frames = 0;
    while player.end().is_none() && frames < 200 {
        player.go_on(ms(100), Heard::Nothing);
        frames += 1;
    }
    assert_eq!(frames, 101);
    assert!(matches!(player.end(), Some(FilmEnd::Refused(_))));
}

#[test]
fn without_a_sound_device_the_frame_leads_and_the_film_ends_all_the_same() {
    let mut silent = whole(2);
    assert_eq!(silent.play_on(false), FilmEnd::Whole);
    assert!(silent.player.is_deaf());
    assert_eq!(silent.player.left_out(), 0);

    // The device is there and never begins.
    let mut waits = whole(2);
    let mut passed = Duration::ZERO;
    while waits.player.end().is_none() {
        waits.player.settle();
        waits.player.go_on(ms(16), Heard::Soon);
        passed += ms(16);
    }
    assert!((ms(2900)..ms(3200)).contains(&passed), "{passed:?}");

    // It goes in the middle, and the film goes on from there.
    let mut breaks = whole(2);
    while breaks.player.now() < ms(500) {
        breaks.frame(ms(16), true);
    }
    let at = Heard::At(ms(500));
    let mut frames = 0;
    while breaks.player.end().is_none() {
        breaks.player.settle();
        breaks.player.go_on(ms(16), at);
        frames += 1;
    }
    assert!((210..240).contains(&frames), "{frames}");
}

#[test]
fn ending_a_film_frees_its_file_and_its_sound() {
    let mut show = whole(4);
    for _ in 0..30 {
        show.frame(ms(16), true);
    }
    assert!(show.goes.try_recv().is_err());
    let Show {
        player,
        device,
        goes,
    } = show;
    let sound = device.unwrap().sound;
    drop(player);
    // It answers when the other end is gone, and the film has that one.
    assert!(goes.recv().is_err());
    let mut samples = Vec::new();
    assert_eq!(sound.next(&mut samples), Live::Over);
    assert_eq!(samples, [] as [[f32; 2]; 0]);
}

#[test]
fn one_of_several_sounds_is_heard_and_a_lost_piece_is_silent() {
    struct TwoSounds(ColourFilm);
    impl FilmSource for TwoSounds {
        fn info(&self) -> FilmInfo {
            FilmInfo {
                size: self.0.info().size,
                sounds: vec![44_100, RATE],
            }
        }

        fn next(&mut self, now: Duration) -> Result<Option<Piece>, String> {
            Ok(match self.0.next(now)? {
                Some(Piece::Sound { at, samples, .. }) => {
                    let is_lost = (ms(400)..ms(800)).contains(&at);
                    let of = usize::from(!is_lost);
                    Some(Piece::Sound { of, at, samples })
                }
                piece => piece,
            })
        }
    }
    let mut show = whole(1);
    let film = || Ok(Box::new(TwoSounds(ColourFilm::new([16, 9], &FIELDS[..1]))) as _);
    show.player = FilmPlayer::new(film, 1);
    assert_eq!(show.play_on(true), FilmEnd::Whole);
    let heard = &show.device.as_ref().unwrap().heard;
    let loud = |from: u32, to: u32| {
        let range = (from * RATE / 1000) as usize..(to * RATE / 1000) as usize;
        heard[range].iter().any(|sample| sample.abs() > 0.1)
    };
    assert_eq!(
        [loud(0, 400), loud(400, 800), loud(800, 1000)],
        [true, false, true]
    );
    // A film without the sound that was asked for is silent.
    let film = || Ok(Box::new(ColourFilm::new([16, 9], &FIELDS[..1])) as _);
    let silent = FilmPlayer::new(film, 7);
    silent.settle();
    assert!(silent.sound().is_none());
}

#[test]
fn a_film_whose_size_or_sound_cannot_be_is_refused() {
    struct Odd(FilmInfo);
    impl FilmSource for Odd {
        fn info(&self) -> FilmInfo {
            self.0.clone()
        }

        fn next(&mut self, _: Duration) -> Result<Option<Piece>, String> {
            unreachable!("nothing of it is read")
        }
    }
    for (size, rate, why) in [
        ([0, 9], RATE, "the film is 0 by 9 pixels large"),
        ([16, 5000], RATE, "the film is 16 by 5000 pixels large"),
        ([16, 9], 0, "a sound of the film has 0 samples a second"),
    ] {
        let sounds = vec![rate];
        let film = move || Ok(Box::new(Odd(FilmInfo { size, sounds })) as _);
        let mut player = FilmPlayer::new(film, 0);
        player.settle();
        player.go_on(ms(16), Heard::Nothing);
        assert_eq!(player.end(), Some(&FilmEnd::Refused(why.to_owned())));
    }
}
