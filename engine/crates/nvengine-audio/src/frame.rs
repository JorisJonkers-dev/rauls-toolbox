// SPDX-License-Identifier: GPL-3.0-only

//! What happens in every frame, from the simulation to the ear. Nothing goes the other way.

use std::collections::BTreeMap;

use bevy::asset::Assets;
use bevy::ecs::system::{Local, Query, Res, ResMut};
use bevy::time::{Real, Time};
use bevy::transform::components::Transform;
use nvdata_resolve::FormId;
use nvengine_loop::{Deltas, Frame};
use nvengine_mirror::{MirrorIndices, RowHistory};
use nvengine_render::CameraState;
use nvengine_settings::Settings;
use nvengine_world::ReferenceMirror;
use nvengine_world::axes::to_bevy;
use nvsim_game::Event;
use nvsim_script::ScriptEvent;
use nvsim_script::capabilities::SoundPlayed;
use nvsim_world::rows::reference::ReferenceRow;

use crate::backend::{Ear, Speaker, VoiceId};
use crate::file::SoundFile;
use crate::form::SoundForms;
use crate::settings::Volumes;
use crate::shelf::{Reading, Shelf};
use crate::voices::{Sounds, Surroundings};

/// The sound that an event of the game played, when it played one. Another kind of event that makes
/// a sound gets its line here.
const fn played_by(event: &Event) -> Option<SoundPlayed> {
    match event {
        Event::Script(ScriptEvent::SoundPlayed(played)) => Some(*played),
        _ => None,
    }
}

/// Asks for every sound that was played in a tick of this frame. An event is in one frame, so a
/// sound is asked for once, however many ticks a frame has.
///
/// A sound that repeats is not begun again from the same reference while it is on. Otherwise a script
/// that plays one in every tick would take a voice in every tick, and nobody could stop them.
///
/// When another game begins, ends or is loaded, the sounds of the one before stop first.
#[allow(
    clippy::needless_pass_by_value,
    reason = "a system takes its parameters by value"
)]
pub fn ask(
    frame: Res<'_, Frame>,
    references: Res<'_, Deltas<ReferenceRow>>,
    mut forms: ResMut<'_, SoundForms>,
    mut sounds: ResMut<'_, Sounds>,
    mut repeating: Local<'_, BTreeMap<(FormId, Option<FormId>), VoiceId>>,
) {
    if references.start.is_some() {
        sounds.end_game();
    }
    repeating.retain(|_, id| sounds.is_on(*id));
    for happened in &frame.events {
        if let Some(played) = played_by(&happened.event)
            && let Some(request) = forms.request(played.sound, played.at)
        {
            let source = (played.sound, played.at);
            let repeats = request.repeats;
            if repeats && repeating.contains_key(&source) {
                continue;
            }
            let id = sounds.play(request);
            if repeats {
                repeating.insert(source, id);
            }
        }
    }
}

/// Puts the ear where the camera is. In an app without a camera it stays where somebody put it.
pub fn listen(camera: Option<Res<'_, CameraState>>, mut ear: ResMut<'_, Ear>) {
    if let Some(camera) = camera {
        *ear = Ear {
            place: camera.place,
            rotation: camera.rotation,
        };
    }
}

/// Lets the sounds of this frame be heard, each where its reference is shown. One whose reference
/// went away in this frame is heard where it was last.
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "a system takes its parameters by value, and one for each thing it reads"
)]
pub fn hear(
    time: Res<'_, Time<Real>>,
    ear: Res<'_, Ear>,
    settings: Res<'_, Settings>,
    assets: Res<'_, Assets<SoundFile>>,
    shown: Res<'_, MirrorIndices>,
    places: Query<'_, '_, &Transform>,
    references: Res<'_, RowHistory<ReferenceMirror>>,
    mut shelf: ResMut<'_, Shelf>,
    mut sounds: ResMut<'_, Sounds>,
    mut speaker: ResMut<'_, Speaker>,
) {
    let place_of = |id| {
        let place = shown.entity(id).and_then(|entity| places.get(entity).ok());
        let place = place.map(|place| place.translation);
        place.or_else(|| Some(to_bevy(references.gone(id)?.position.xyz())))
    };
    let around = Surroundings {
        ear: *ear,
        volumes: Volumes::read(&settings),
        place_of: &place_of,
        passed: time.delta(),
    };
    let mut files = Reading {
        shelf: &mut shelf,
        assets: &assets,
    };
    sounds.hear(&around, &mut files, &mut speaker);
}
