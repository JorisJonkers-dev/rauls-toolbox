// SPDX-License-Identifier: GPL-3.0-only

//! A backend that keeps what it is told in the place of playing it.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use crate::backend::{Ear, SoundBackend, VoiceId, VoiceState};
use crate::file::SoundFile;

/// What a backend was told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Told {
    Start(VoiceId, VoiceState, bool),
    Change(VoiceId, VoiceState),
    Stop(VoiceId),
}

/// Keeps everything. A copy of it shares what is kept, so a test can look while another one is
/// switched on.
#[derive(Debug, Clone, Default)]
pub struct RecordingBackend(Arc<Mutex<Record>>);

#[derive(Debug, Default)]
struct Record {
    told: Vec<Told>,
    ended: Vec<VoiceId>,
    positions: BTreeMap<VoiceId, Duration>,
    ear: Ear,
    refuses: bool,
}

impl RecordingBackend {
    fn lock(&self) -> MutexGuard<'_, Record> {
        self.0.lock().unwrap()
    }

    /// What it was told since the last time.
    pub fn told(&self) -> Vec<Told> {
        std::mem::take(&mut self.lock().told)
    }

    /// The sounds that began since the last time.
    pub fn begun(&self) -> Vec<(VoiceId, VoiceState)> {
        let begun = self.told().into_iter().filter_map(|told| match told {
            Told::Start(id, state, _) => Some((id, state)),
            Told::Change(..) | Told::Stop(_) => None,
        });
        begun.collect()
    }

    pub fn ear(&self) -> Ear {
        self.lock().ear
    }

    /// Lets these sounds come to their end.
    pub fn end(&self, ids: &[VoiceId]) {
        self.lock().ended.extend(ids);
    }

    /// Says that this sound got so far.
    pub fn reach(&self, id: VoiceId, position: Duration) {
        self.lock().positions.insert(id, position);
    }

    /// Lets it play nothing from now on.
    pub fn refuse(&self, refuses: bool) {
        self.lock().refuses = refuses;
    }
}

impl SoundBackend for RecordingBackend {
    fn start(
        &mut self,
        voice: VoiceId,
        _: &SoundFile,
        state: VoiceState,
        repeats: bool,
    ) -> Result<(), String> {
        let mut record = self.lock();
        if record.refuses {
            return Err("made up".to_owned());
        }
        record.told.push(Told::Start(voice, state, repeats));
        Ok(())
    }

    fn change(&mut self, voice: VoiceId, state: VoiceState) {
        self.lock().told.push(Told::Change(voice, state));
    }

    fn stop(&mut self, voice: VoiceId) {
        self.lock().told.push(Told::Stop(voice));
    }

    fn ended(&mut self) -> Vec<VoiceId> {
        std::mem::take(&mut self.lock().ended)
    }

    fn position(&self, voice: VoiceId) -> Option<Duration> {
        self.lock().positions.get(&voice).copied()
    }

    fn listen(&mut self, ear: Ear) {
        self.lock().ear = ear;
    }
}
