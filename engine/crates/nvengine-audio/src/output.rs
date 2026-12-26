// SPDX-License-Identifier: GPL-3.0-only

//! The backend that plays with kira.

use std::collections::BTreeMap;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use bevy::math::Vec3;
use kira::backend::Backend;
use kira::listener::ListenerHandle;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle, StaticSoundSettings};
use kira::sound::streaming::{StreamingSoundData, StreamingSoundHandle};
use kira::sound::{PlaybackState, Region};
use kira::track::{SpatialTrackBuilder, SpatialTrackHandle};
use kira::{AudioManager, AudioManagerSettings, Capacities, Decibels, Tween};

use crate::backend::{Ear, SoundBackend, VoiceId, VoiceState};
use crate::decode::RATES;
use crate::file::{Content, SoundFile};
use crate::live::{LiveStream, Stopped, Stops};
use crate::request::MOST_VOICES;
use crate::stream::Stream;

/// How long a change of a sound takes, so that nothing clicks. It is about as long as a frame.
const CHANGE: Tween = Tween {
    start_time: kira::StartTime::Immediate,
    duration: Duration::from_millis(20),
    easing: kira::Easing::Linear,
};

/// How far left and right are apart, from 0 for not at all to 1. Even a sound that is all on one side
/// is heard a little with the other ear.
const SIDES: f32 = 0.75;

/// Plays on a backend of kira: the sound device, or a made-up one in a test.
///
/// kira mixes, changes the rate of a file to that of the device, and puts a sound to the left or the
/// right. How loud a sound is was worked out before, so the distances of kira are off.
pub struct KiraOutput<B: Backend> {
    manager: AudioManager<B>,
    ear: ListenerHandle,
    /// Where the ear is, because kira is told only what changed.
    heard_from: Ear,
    voices: BTreeMap<VoiceId, Playing>,
}

struct Playing {
    sound: Handle,
    /// What puts the sound to the left or the right, when it has a place. It is gone with its voice.
    track: Option<SpatialTrackHandle>,
    state: VoiceState,
}

enum Handle {
    Short(StaticSoundHandle),
    Long(StreamingSoundHandle<Infallible>),
    Live(
        StreamingSoundHandle<Stopped>,
        #[expect(dead_code, reason = "it ends the sound when it goes")] Stops,
    ),
}

/// Does the same to every kind of handle. They share no trait.
macro_rules! on_handle {
    ($handle:expr, $sound:ident => $do:expr) => {
        match $handle {
            Handle::Short($sound) => $do,
            Handle::Long($sound) => $do,
            Handle::Live($sound, _) => $do,
        }
    };
}

impl<B: Backend> KiraOutput<B> {
    /// Opens the backend.
    pub fn open(settings: B::Settings) -> Result<Self, B::Error> {
        let manager = AudioManager::new(AudioManagerSettings {
            capacities: Capacities {
                // A track is free again only when the device has played on. Twice as many are enough
                // for a frame in which every voice is another one.
                sub_track_capacity: MOST_VOICES * 2,
                ..Capacities::default()
            },
            main_track_builder: kira::track::MainTrackBuilder::new()
                .sound_capacity(MOST_VOICES * 2),
            internal_buffer_size: 128,
            backend_settings: settings,
        });
        let mut manager = manager?;
        let heard_from = Ear::default();
        let ear = manager.add_listener(place(heard_from.place), heard_from.rotation.to_array());
        let ear = ear.expect("a new manager has room for a listener");
        Ok(Self {
            manager,
            ear,
            heard_from,
            voices: BTreeMap::new(),
        })
    }

    /// The backend of kira, to play on by hand.
    #[cfg(test)]
    pub fn device(&mut self) -> &mut B {
        self.manager.backend_mut()
    }
}

fn place(place: Vec3) -> [f32; 3] {
    place.to_array()
}

/// The loudness as kira has it. Its own silence begins at 60 decibels down.
fn decibels(loudness: f32) -> Decibels {
    if loudness > 0.0 {
        Decibels(20.0 * loudness.log10())
    } else {
        Decibels::SILENCE
    }
}

impl<B: Backend + Send + Sync + 'static> KiraOutput<B> {
    /// Begins a sound, on a track of its own when it has a place.
    fn play<D: kira::sound::SoundData>(
        &mut self,
        sound: D,
        at: Option<Vec3>,
    ) -> Result<(D::Handle, Option<SpatialTrackHandle>), String> {
        let too_many = "the sound device does not keep up";
        let Some(at) = at else {
            let handle = self.manager.play(sound);
            return Ok((handle.map_err(|_| too_many)?, None));
        };
        let track = SpatialTrackBuilder::new()
            .attenuation_function(None)
            .spatialization_strength(SIDES)
            .sub_track_capacity(0)
            .sound_capacity(1)
            .persist_until_sounds_finish(true);
        let track = self
            .manager
            .add_spatial_sub_track(&self.ear, place(at), track);
        let mut track = track.map_err(|_| too_many)?;
        let handle = track.play(sound).map_err(|_| too_many)?;
        Ok((handle, Some(track)))
    }
}

impl<B: Backend + Send + Sync + 'static> SoundBackend for KiraOutput<B> {
    fn start(
        &mut self,
        voice: VoiceId,
        file: &SoundFile,
        state: VoiceState,
        repeats: bool,
    ) -> Result<(), String> {
        let volume = decibels(state.loudness);
        let again = repeats.then(|| Region::from(..));
        let (sound, track) = match &file.0 {
            Content::Nothing => return Err("there is nothing to hear in the file".to_owned()),
            Content::Short { rate, samples } => {
                let settings = StaticSoundSettings::new().volume(volume);
                let sound = StaticSoundData {
                    sample_rate: *rate,
                    frames: Arc::clone(samples),
                    settings: settings.loop_region(again),
                    slice: None,
                };
                let (sound, track) = self.play(sound, state.place)?;
                (Handle::Short(sound), track)
            }
            Content::Long {
                rate,
                length,
                bytes,
            } => {
                let stream = Stream::new(Arc::clone(bytes), *rate, *length);
                let sound = StreamingSoundData::from_decoder(stream).volume(volume);
                let sound = sound.loop_region(again);
                let (sound, track) = self.play(sound, state.place)?;
                (Handle::Long(sound), track)
            }
            Content::Live(sound) => {
                let rate = sound.rate();
                if !RATES.contains(&rate) {
                    return Err(format!("the sound has {rate} samples per second"));
                }
                let (stream, stops) = LiveStream::new(Arc::clone(sound));
                let sound = StreamingSoundData::from_decoder(stream).volume(volume);
                let (sound, track) = self.play(sound, state.place)?;
                (Handle::Live(sound, stops), track)
            }
        };
        let begun = VoiceState {
            paused: false,
            ..state
        };
        let playing = Playing {
            sound,
            track,
            state: begun,
        };
        self.voices.insert(voice, playing);
        self.change(voice, state);
        Ok(())
    }

    fn change(&mut self, voice: VoiceId, state: VoiceState) {
        let Some(playing) = self.voices.get_mut(&voice) else {
            return;
        };
        let before = std::mem::replace(&mut playing.state, state);
        let volume = decibels(state.loudness);
        if decibels(before.loudness) != volume {
            on_handle!(&mut playing.sound, sound => sound.set_volume(volume, CHANGE));
        }
        if let (Some(track), Some(at)) = (&mut playing.track, state.place)
            && before.place != state.place
        {
            track.set_position(place(at), CHANGE);
        }
        match (before.paused, state.paused) {
            (false, true) => on_handle!(&mut playing.sound, sound => sound.pause(CHANGE)),
            (true, false) => on_handle!(&mut playing.sound, sound => sound.resume(CHANGE)),
            _ => {}
        }
    }

    fn stop(&mut self, voice: VoiceId) {
        // Without its handle a sound goes on until it is silent.
        if let Some(mut playing) = self.voices.remove(&voice) {
            on_handle!(&mut playing.sound, sound => sound.stop(CHANGE));
        }
    }

    fn ended(&mut self) -> Vec<VoiceId> {
        let over = self.voices.extract_if(.., |_, playing| {
            on_handle!(&playing.sound, sound => sound.state()) == PlaybackState::Stopped
        });
        over.map(|(voice, _)| voice).collect()
    }

    fn position(&self, voice: VoiceId) -> Option<Duration> {
        let playing = self.voices.get(&voice)?;
        let seconds = on_handle!(&playing.sound, sound => sound.position());
        Duration::try_from_secs_f64(seconds).ok()
    }

    fn listen(&mut self, ear: Ear) {
        if self.heard_from == ear {
            return;
        }
        self.heard_from = ear;
        self.ear.set_position(place(ear.place), CHANGE);
        self.ear.set_orientation(ear.rotation.to_array(), CHANGE);
    }
}
