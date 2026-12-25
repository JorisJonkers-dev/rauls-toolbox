// SPDX-License-Identifier: GPL-3.0-only

//! What the tests of this crate share, and those that need more than one of its files.

mod voices;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use bevy::math::Vec3;
use nvdata_resolve::FormId;

use crate::recording::{RecordingBackend, Told};
use crate::{
    Answer, Ear, Falloff, Group, Place, STRAIGHT, SoundFile, SoundFiles, SoundRequest, Sounds,
    Speaker, Surroundings, VoiceId, Volumes,
};

pub fn form(local: u32) -> FormId {
    FormId::from_parts(0, local).unwrap()
}

/// Files that are all there, but for those that a test names.
#[derive(Default)]
struct Files {
    loading: BTreeSet<&'static str>,
    missing: BTreeSet<&'static str>,
}

impl SoundFiles for Files {
    fn get(&mut self, path: &str) -> Answer {
        if self.loading.contains(path) {
            Answer::Loading
        } else if self.missing.contains(path) {
            Answer::Nothing
        } else {
            Answer::Ready(SoundFile {
                rate: 8000,
                samples: Arc::from([[0.5; 2]]),
            })
        }
    }
}

/// Frames without an app: sounds, a fake backend, and what is around them.
struct Room {
    sounds: Sounds,
    speaker: Speaker,
    backend: RecordingBackend,
    files: Files,
    places: BTreeMap<FormId, Vec3>,
    ear: Ear,
    volumes: Volumes,
}

impl Default for Room {
    fn default() -> Self {
        let backend = RecordingBackend::default();
        let mut speaker = Speaker::default();
        speaker.switch_to(backend.clone());
        Self {
            sounds: Sounds::default(),
            speaker,
            backend,
            files: Files::default(),
            places: BTreeMap::new(),
            ear: Ear::default(),
            volumes: Volumes::default(),
        }
    }
}

impl Room {
    /// Shows a frame, a tenth of a second after the last one, and gives what the backend was told.
    fn frame(&mut self) -> Vec<Told> {
        let around = Surroundings {
            ear: self.ear,
            volumes: self.volumes,
            place_of: &|id| self.places.get(&id).copied(),
            passed: Duration::from_millis(100),
        };
        self.sounds
            .hear(&around, &mut self.files, &mut self.speaker);
        self.backend.told()
    }

    /// The sounds that begin in the next frame, each with its loudness.
    fn begun(&mut self) -> Vec<(VoiceId, f32)> {
        let told = self.frame().into_iter().filter_map(|told| match told {
            Told::Start(id, state, _) => Some((id, state.loudness)),
            Told::Change(..) | Told::Stop(_) => None,
        });
        told.collect()
    }
}

/// An effect at this distance, which is heard for 100 metres along a straight line.
fn effect(distance: f32) -> SoundRequest {
    SoundRequest {
        place: Place::At(Vec3::X * distance),
        falloff: Falloff {
            near: 0.0,
            far: 100.0,
            curve: STRAIGHT,
        },
        ..SoundRequest::new("sound/made/up.wav", Group::Effects)
    }
}

fn repeating(request: SoundRequest) -> SoundRequest {
    SoundRequest {
        repeats: true,
        ..request
    }
}
