// SPDX-License-Identifier: GPL-3.0-only

//! Which sounds are heard, and how loud.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Duration;

use bevy::ecs::resource::Resource;
use bevy::math::Vec3;
use nvdata_resolve::FormId;

use crate::backend::{Ear, SoundBackend, Speaker, VoiceId, VoiceState};
use crate::file::{Answer, SoundFiles};
use crate::request::{Group, MOST_VOICES, Place, SoundRequest};
use crate::settings::Volumes;

/// How many sounds that repeat are kept at most, heard or not. A script that starts one in every
/// frame would fill the memory otherwise. More than this are not taken.
pub const MOST_REPEATING: usize = 1024;

/// A sound that has less than this left of its loudness is not begun: a thousandth, which is 60
/// decibels down.
const INAUDIBLE: f32 = 0.001;

/// How much louder a sound counts while it is heard, when it is compared with others. Otherwise two
/// that are about as loud would take the voice from each other in every other frame.
const HOLD: f32 = 1.5;

/// How long a sound that has a place may wait for its file. After that it would come too late.
const LATEST: Duration = Duration::from_secs(1);

/// Every sound that was asked for and is not over. It decides which of them have a voice.
///
/// Nobody else decides that, and nothing of it goes back to the simulation. The same requests,
/// places and ends of sounds give the same voices on every run, when the files are there at the same
/// time.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Sounds {
    asked: Vec<(VoiceId, SoundRequest)>,
    kept: BTreeMap<VoiceId, Kept>,
    stopped: Vec<VoiceId>,
    next: u64,
    paused: bool,
    /// The files that the backend could not play, which the run log knows of.
    told: BTreeSet<Arc<str>>,
    /// Whether the run log knows that there were too many that repeat.
    told_too_many: bool,
}

/// A sound that is not over.
#[derive(Debug)]
struct Kept {
    request: SoundRequest,
    place: Option<Vec3>,
    /// How loud it is where the ear is, without the volumes of the player.
    here: f32,
    /// How long its file is being waited for.
    waited: Duration,
    /// How the backend plays it. Nothing while it has no voice, or its file is being read.
    heard: Option<VoiceState>,
}

/// What a frame knows besides the sounds.
pub struct Surroundings<'a> {
    /// Where the sounds are heard from.
    pub ear: Ear,
    /// The volumes that the player chose.
    pub volumes: Volumes,
    /// Where a placed reference stands, when it is there.
    pub place_of: &'a dyn Fn(FormId) -> Option<Vec3>,
    /// How much time went by since the last frame.
    pub passed: Duration,
}

impl Sounds {
    /// Asks for a sound. It begins in this frame when its file was read before, and otherwise as
    /// soon as it is. It may never be heard: when it is too far away, when others are more important,
    /// or when there is no such file.
    pub fn play(&mut self, request: SoundRequest) -> VoiceId {
        let id = VoiceId(self.next);
        self.next += 1;
        self.asked.push((id, request));
        id
    }

    /// Stops a sound. One that is over already stays so.
    pub fn stop(&mut self, id: VoiceId) {
        self.asked.retain(|(asked, _)| *asked != id);
        self.stopped.push(id);
    }

    /// Stops what belongs to a game, because the game ended or another one was loaded.
    pub fn end_game(&mut self) {
        let ends = |request: &SoundRequest| !request.group.rules().outlives_the_game;
        self.asked.retain(|(_, request)| !ends(request));
        let kept = self.kept.iter().filter(|(_, kept)| ends(&kept.request));
        self.stopped.extend(kept.map(|(id, _)| *id));
    }

    /// Lets the sounds of the world stand still, or go on from where they were. Those that are asked
    /// for in between begin after it.
    pub const fn pause(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Whether a sound is not over yet. It may be without a voice.
    #[must_use]
    pub fn is_on(&self, id: VoiceId) -> bool {
        let known = self.kept.contains_key(&id) || self.asked.iter().any(|(asked, _)| *asked == id);
        known && !self.stopped.contains(&id)
    }

    /// How many sounds are not over.
    #[must_use]
    pub fn len(&self) -> usize {
        self.kept.len() + self.asked.len()
    }

    /// Whether every sound is over.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Works out what is heard in this frame, and tells the backend what is other than before.
    pub fn hear(
        &mut self,
        now: &Surroundings<'_>,
        files: &mut dyn SoundFiles,
        speaker: &mut Speaker,
    ) {
        let (mut backend, new) = speaker.backend();
        if new {
            // What was heard once and has begun is over, and what repeats begins again.
            self.kept
                .retain(|_, kept| kept.heard.take().is_none() || kept.request.repeats);
        }
        if let Some(backend) = &mut backend {
            for id in backend.ended() {
                self.kept.remove(&id);
            }
            backend.listen(now.ear);
        }
        let mut stop = |id: VoiceId, kept: &mut Kept| {
            if kept.heard.take().is_some()
                && let Some(backend) = &mut backend
            {
                backend.stop(id);
            }
        };
        for id in std::mem::take(&mut self.stopped) {
            if let Some(mut kept) = self.kept.remove(&id) {
                stop(id, &mut kept);
            }
        }
        self.take_in();
        self.kept.retain(|id, kept| {
            let stays = kept.follow(now);
            if !stays {
                stop(*id, kept);
            }
            stays
        });
        let chosen = self.choose();
        self.kept.retain(|id, kept| {
            let has_voice = chosen.contains(id);
            if !has_voice {
                stop(*id, kept);
            }
            has_voice || kept.request.repeats
        });
        match backend {
            Some(backend) => self.sound(&chosen, now, files, backend),
            // Nobody hears them, now or later.
            None => self.kept.retain(|_, kept| kept.request.repeats),
        }
    }

    /// Takes in what was asked for since the last frame.
    fn take_in(&mut self) {
        let repeating = self.kept.values().filter(|kept| kept.request.repeats);
        let mut repeating = repeating.count();
        for (id, request) in std::mem::take(&mut self.asked) {
            if request.repeats {
                if repeating == MOST_REPEATING {
                    if !std::mem::replace(&mut self.told_too_many, true) {
                        tracing::warn!(
                            most = MOST_REPEATING,
                            "there are too many sounds that repeat, so some are left out"
                        );
                    }
                    continue;
                }
                repeating += 1;
            }
            let kept = Kept {
                request,
                place: None,
                here: 0.0,
                waited: Duration::ZERO,
                heard: None,
            };
            self.kept.insert(id, kept);
        }
    }

    /// The sounds that have a voice in this frame.
    fn choose(&self) -> BTreeSet<VoiceId> {
        let mut order: Vec<_> = self
            .kept
            .iter()
            .filter(|(_, kept)| kept.here > INAUDIBLE || kept.goes_on())
            .map(|(id, kept)| {
                let hold = if kept.heard.is_some() { HOLD } else { 1.0 };
                // None of these is below zero, and then the bits are in the order of the numbers.
                let loudness = (kept.here * hold).to_bits();
                let SoundRequest {
                    group, importance, ..
                } = kept.request;
                let rank = (group.index(), Reverse(importance), Reverse(loudness), *id);
                (rank, group)
            })
            .collect();
        order.sort_unstable_by_key(|(rank, _)| *rank);
        let mut used = [0; Group::ALL.len()];
        let mut chosen = BTreeSet::new();
        for ((index, _, _, id), group) in order {
            if chosen.len() < MOST_VOICES && used[index] < group.rules().voices {
                used[index] += 1;
                chosen.insert(id);
            }
        }
        chosen
    }

    /// Begins what has a voice and its file, and changes what is heard already.
    fn sound(
        &mut self,
        chosen: &BTreeSet<VoiceId>,
        now: &Surroundings<'_>,
        files: &mut dyn SoundFiles,
        backend: &mut dyn SoundBackend,
    ) {
        for id in chosen {
            let Some(kept) = self.kept.get_mut(id) else {
                continue;
            };
            let state = VoiceState {
                loudness: kept.here * now.volumes.of(kept.request.group),
                place: kept.place,
                paused: self.paused && kept.request.group.rules().pauses,
            };
            if let Some(before) = &mut kept.heard {
                if *before != state {
                    *before = state;
                    backend.change(*id, state);
                }
                continue;
            }
            if state.paused {
                continue;
            }
            let file = &kept.request.file;
            match files.get(file) {
                Answer::Loading => {
                    kept.waited += now.passed;
                    if kept.place.is_none() || kept.request.repeats || kept.waited <= LATEST {
                        continue;
                    }
                }
                Answer::Ready(sound) => {
                    let Err(reason) = backend.start(*id, &sound, state, kept.request.repeats)
                    else {
                        kept.heard = Some(state);
                        continue;
                    };
                    if self.told.insert(Arc::clone(file)) {
                        tracing::warn!(path = &**file, reason, "a sound cannot be played");
                    }
                    // The device can be behind for a moment, and nobody asks for this one again.
                    if kept.request.repeats {
                        continue;
                    }
                }
                Answer::Nothing => {}
            }
            self.kept.remove(id);
        }
    }
}

impl Kept {
    /// Finds out where the sound is and how loud it is there. It is false when the sound is over,
    /// because its place is gone.
    fn follow(&mut self, now: &Surroundings<'_>) -> bool {
        let SoundRequest {
            place,
            loudness,
            falloff,
            repeats,
            ..
        } = self.request;
        self.here = if loudness.is_nan() {
            0.0
        } else {
            loudness.clamp(0.0, 1.0)
        };
        self.place = match place {
            Place::Everywhere => return true,
            Place::At(place) => Some(place),
            Place::On(id) => match (now.place_of)(id) {
                Some(place) => Some(place),
                // It has no place yet when it is new.
                None if repeats => None,
                None => self.place,
            },
        };
        let Some(place) = self.place else {
            return false;
        };
        self.here *= falloff.at(place.distance(now.ear.place));
        true
    }

    /// Whether it is heard once and has begun. Then it keeps its voice while it cannot be heard, as
    /// long as nobody else needs the voice: it may come nearer before its end.
    const fn goes_on(&self) -> bool {
        self.heard.is_some() && !self.request.repeats
    }
}
