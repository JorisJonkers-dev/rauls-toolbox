// SPDX-License-Identifier: GPL-3.0-only

//! From the bytes of a WAV, Ogg Vorbis or MP3 file to samples.
//!
//! The bytes may come from any mod, so every number in them is checked against a limit, and a part
//! that is damaged costs that part: what can be read around it is heard.

use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use kira::Frame;
use symphonia::core::audio::Channels;
use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, TrackType};
use symphonia::core::io::{MediaSourceStream, MediaSourceStreamOptions};
use symphonia::core::meta::MetadataOptions;
use symphonia::core::packet::Packet;

/// The longest sound. No real file has tested the number.
pub const LONGEST: Duration = Duration::from_hours(4);

/// The rates that make sense, in samples per second.
pub const RATES: std::ops::RangeInclusive<u32> = 1_000..=192_000;

/// The most samples of one packet. A packet of Vorbis, which has the largest, has at most 8192.
const MOST_IN_PACKET: u64 = 16_384;

/// Reads the samples of a file from its beginning to its end.
pub struct Reader {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    rate: u32,
    channels: usize,
    /// The samples of one packet, the channels in turn. It is kept to use its memory again.
    mixed: Vec<f32>,
}

/// What came of one packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    /// It was decoded.
    Whole,
    /// It is damaged, and there is silence in its place.
    Damaged,
    /// There is none any more.
    End,
}

impl Reader {
    /// Looks what is in the file, and gets ready to read it.
    pub fn open(bytes: Arc<[u8]>) -> Result<Self, String> {
        let stream = MediaSourceStream::new(
            Box::new(Cursor::new(bytes)),
            MediaSourceStreamOptions::default(),
        );
        let probe = symphonia::default::get_probe();
        let format = probe.probe(
            &Hint::default(),
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        );
        let format = format.map_err(|error| format!("the file is no sound: {error}"))?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or("there is no sound in the file")?;
        let Some(CodecParameters::Audio(params)) = &track.codec_params else {
            return Err("there is no sound in the file".to_owned());
        };
        let rate = params
            .sample_rate
            .ok_or("the file does not say how fast it plays")?;
        if !RATES.contains(&rate) {
            return Err(format!("the file has {rate} samples per second"));
        }
        // Some formats say it only in the first packet.
        let channels = params.channels.as_ref().map_or(0, Channels::count);
        if channels > 2 {
            return Err(format!(
                "the file has {channels} channels, and the engine reads one or two"
            ));
        }
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|error| format!("the file cannot be decoded: {error}"))?;
        let track = track.id;
        Ok(Self {
            format,
            decoder,
            track,
            rate,
            channels,
            mixed: Vec::new(),
        })
    }

    /// How many samples a second has.
    pub const fn rate(&self) -> u32 {
        self.rate
    }

    /// The next packet of the sound. A file that breaks off or goes on as something else ends there.
    fn packet(&mut self) -> Option<Packet> {
        loop {
            match self.format.next_packet() {
                Ok(Some(packet)) if packet.track_id == self.track => return Some(packet),
                Ok(Some(_)) => {}
                Ok(None) | Err(_) => return None,
            }
        }
    }

    /// Reads one packet and puts its samples behind those in `out`. A packet may have none.
    pub fn read(&mut self, out: &mut Vec<Frame>) -> Piece {
        let Some(packet) = self.packet() else {
            return Piece::End;
        };
        let length = length(&packet);
        let decoded = self.decoder.decode(&packet).ok().filter(|decoded| {
            let channels = decoded.spec().channels().count();
            // A file cannot change it on the way.
            (channels == 1 || channels == 2) && (self.channels == 0 || self.channels == channels)
        });
        let Some(decoded) = decoded else {
            let silence = usize::try_from(length).unwrap_or(0);
            out.resize(out.len() + silence, Frame::ZERO);
            return Piece::Damaged;
        };
        self.channels = decoded.spec().channels().count();
        decoded.copy_to_vec_interleaved(&mut self.mixed);
        let samples = self.mixed.iter().map(|sample| sound(*sample));
        if self.channels == 1 {
            out.extend(samples.map(Frame::from_mono));
        } else {
            let right = self.mixed.iter().skip(1).step_by(2);
            let sides = samples.step_by(2).zip(right);
            out.extend(sides.map(|(left, right)| Frame::new(left, sound(*right))));
        }
        Piece::Whole
    }

    /// Goes to the end without decoding, and says how many samples were on the way.
    pub fn skip_to_end(&mut self) -> u64 {
        let mut samples = 0_u64;
        while let Some(packet) = self.packet() {
            samples = samples.saturating_add(length(&packet));
        }
        samples
    }
}

/// How many samples a packet has. Every format that is read here counts time in samples.
fn length(packet: &Packet) -> u64 {
    packet.dur.get().min(MOST_IN_PACKET)
}

/// A file can hold numbers that are no sound. They would hurt the ear, or silence everything that is
/// mixed with them.
fn sound(sample: f32) -> f32 {
    if sample.is_nan() {
        0.0
    } else {
        sample.clamp(-1.0, 1.0)
    }
}
