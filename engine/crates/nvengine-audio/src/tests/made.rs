// SPDX-License-Identifier: GPL-3.0-only

//! Files of sounds that are made by code.

use std::f32::consts::TAU;
use std::num::{NonZeroU8, NonZeroU32};

use mp3lame_encoder::{DualPcm, FlushNoGap, max_required_buffer_size};
use vorbis_rs::VorbisEncoderBuilder;

/// SYNTHETIC. A tone with this many waves per second on the left, and twice as many on the right.
pub fn tone(rate: u32, waves: f32, samples: usize) -> [Vec<f32>; 2] {
    [waves, waves * 2.0].map(|waves| {
        let step = waves / f32::from(u16::try_from(rate / 100).unwrap()) / 100.0;
        let mut at = 0.0_f32;
        let next = |_| {
            at = (at + step).fract();
            0.5 * (at * TAU).sin()
        };
        (0..samples).map(next).collect()
    })
}

/// The numbers of 16 bits that a sound of a file has.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a tone stays between -1 and 1"
)]
fn whole(samples: &[f32]) -> Vec<i16> {
    let whole = samples.iter().map(|one| (one * 32767.0) as i16);
    whole.collect()
}

/// A WAV file with these numbers in its header and these bytes of sound.
pub fn wav_of(rate: u32, channels: u16, data: &[u8], stated: u32) -> Vec<u8> {
    let frame = channels * 2;
    let mut file = b"RIFF".to_vec();
    file.extend(stated.saturating_add(36).to_le_bytes());
    file.extend(b"WAVEfmt \x10\0\0\0\x01\0");
    file.extend(channels.to_le_bytes());
    file.extend(rate.to_le_bytes());
    file.extend(rate.wrapping_mul(frame.into()).to_le_bytes());
    file.extend(frame.to_le_bytes());
    file.extend(b"\x10\0data");
    file.extend(stated.to_le_bytes());
    file.extend(data);
    file
}

/// These channels as a WAV file.
pub fn wav(rate: u32, channels: &[Vec<f32>]) -> Vec<u8> {
    let whole: Vec<_> = channels.iter().map(|one| whole(one)).collect();
    let mut data = Vec::new();
    for at in 0..whole[0].len() {
        for channel in &whole {
            data.extend(channel[at].to_le_bytes());
        }
    }
    let stated = u32::try_from(data.len()).unwrap();
    wav_of(rate, u16::try_from(channels.len()).unwrap(), &data, stated)
}

/// These channels as an Ogg Vorbis file.
pub fn ogg(rate: u32, channels: &[Vec<f32>]) -> Vec<u8> {
    let count = u8::try_from(channels.len()).unwrap();
    let mut encoder = VorbisEncoderBuilder::new_with_serial(
        NonZeroU32::new(rate).unwrap(),
        NonZeroU8::new(count).unwrap(),
        Vec::new(),
        7,
    )
    .build()
    .unwrap();
    encoder.encode_audio_block(channels).unwrap();
    encoder.finish().unwrap()
}

/// These two channels as an MP3 file.
pub fn mp3(rate: u32, [left, right]: &[Vec<f32>; 2]) -> Vec<u8> {
    let builder = mp3lame_encoder::Builder::new().unwrap();
    let builder = builder.with_num_channels(2).unwrap();
    let mut encoder = builder.with_sample_rate(rate).unwrap().build().unwrap();
    // The encoder writes into the room that is there and does not ask for more.
    let mut file = Vec::with_capacity(max_required_buffer_size(left.len()) + 7200);
    let [left, right] = &[whole(left), whole(right)];
    encoder
        .encode_to_vec(DualPcm { left, right }, &mut file)
        .unwrap();
    encoder.flush_to_vec::<FlushNoGap>(&mut file).unwrap();
    file
}
