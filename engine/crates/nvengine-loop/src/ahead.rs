// SPDX-License-Identifier: GPL-3.0-only

//! [`Ahead`]: makes on a thread of its own what the ticks to come need.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::thread::Builder;

use nvsim_game::{NeededPiece, NeededSoon, Simulation};
use nvsim_world::CellPlace;

/// Reads models and works out what is solid before a tick needs it, one piece after another, the nearest first.
///
/// No tick waits for it and none comes out differently without it. A tick that is earlier makes for itself what is missing,
/// and is slow.
#[derive(Debug, Default)]
pub struct Ahead {
    needed: NeededSoon,
    /// Nothing was missing when it was last asked.
    all_is_there: bool,
    helper: Helper,
}

#[derive(Debug, Default)]
enum Helper {
    /// Nothing was needed yet.
    #[default]
    None,
    Works(Works),
    /// The system gives no thread.
    Refused,
}

#[derive(Debug)]
struct Works {
    /// The thread ends when this is gone.
    pieces: Sender<NeededPiece>,
    is_busy: Arc<AtomicBool>,
}

impl Ahead {
    /// Somebody goes to this cell soon.
    pub fn expect(&mut self, cell: Option<CellPlace>) {
        self.needed.expect(cell);
        self.all_is_there = false;
    }

    /// Whether all is there for the expected cell, or nobody can make it.
    pub const fn is_ready(&self) -> bool {
        self.needed.is_ready() || matches!(self.helper, Helper::Refused)
    }

    /// Asks what is needed next, when the last piece is made. Call it in every frame between two ticks, and say whether
    /// there was a tick: when all is there, only a tick can need more.
    pub fn go_on(&mut self, simulation: &Simulation, ticked: bool) {
        match &self.helper {
            Helper::Refused => return,
            Helper::Works(works) if works.is_busy.load(Ordering::Acquire) => return,
            Helper::Works(_) | Helper::None => {}
        }
        if self.all_is_there && !ticked {
            return;
        }
        let piece = self.needed.next(simulation);
        self.all_is_there = piece.is_none();
        let Some(piece) = piece else {
            return;
        };
        if matches!(self.helper, Helper::None) {
            self.helper = Helper::start();
        }
        if let Helper::Works(works) = &self.helper {
            works.is_busy.store(true, Ordering::Release);
            // When the thread is gone, it panicked with a piece. It stays busy then, and the ticks do it all.
            let _ = works.pieces.send(piece);
        }
    }
}

impl Helper {
    fn start() -> Self {
        let (pieces, work) = channel::<NeededPiece>();
        let is_busy = Arc::new(AtomicBool::new(false));
        let busy = Arc::clone(&is_busy);
        let makes = move || {
            for piece in work {
                piece.make();
                busy.store(false, Ordering::Release);
            }
        };
        match Builder::new().name("ahead".to_owned()).spawn(makes) {
            Ok(_) => Self::Works(Works { pieces, is_busy }),
            Err(error) => {
                tracing::warn!(%error, "no thread reads models beforehand, so ticks can be slow");
                Self::Refused
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::Mutex;
    use std::thread;

    use nvdata_testkit::plugin_file::RecordSpec;
    use nvsim_core::{CommandEnvelope, CommandSource, Tick};
    use nvsim_testkit::records::{healthy, joins, world};
    use nvsim_testkit::{Plugins, placed};

    use super::*;
    use crate::testing::start_with;

    /// Somebody who can play.
    const PERSON: u32 = 0x20;
    /// The objects, each with a model of its own: one in every field from the west to the east.
    const OBJECTS: u32 = 0x30;
    const FIELDS: u32 = 6;

    #[test]
    fn the_models_of_the_way_ahead_are_read_beside_the_ticks() {
        let model = |number: u32| format!("meshes\\made\\{number}.nif");
        let object = |number: u32| {
            let path = format!("Made\\{number}.nif\0");
            RecordSpec::new(b"STAT", OBJECTS + number).sub(b"MODL", path.as_bytes())
        };
        let field = |number: u32| {
            let east = 4096.0 * f32::from(u8::try_from(number).unwrap()) + 100.0;
            vec![placed(0x40 + number, OBJECTS + number, [east, 100.0, 0.0])]
        };
        let person = healthy(RecordSpec::new(b"NPC_", PERSON), 100);
        let records = [person].into_iter().chain((0..FIELDS).map(object));
        let group = world((0..FIELDS).map(field));
        let plugins = Plugins::from_files(&[("Base.esm", crate::testing::file(records, group))]);

        // No model is there, which is as good as any here: what counts is who asks for it.
        let read = Arc::new(Mutex::new(Vec::new()));
        let notes = Arc::clone(&read);
        let simulation = start_with(&plugins, Vec::new());
        let mut simulation = simulation.with_models(move |path| {
            let by = thread::current().name() == Some("ahead");
            notes.lock().unwrap().push((path.to_owned(), by));
            Err(io::ErrorKind::NotFound.into())
        });
        let mut ahead = Ahead::default();
        simulation.sim_mut().run(1, |_| ());
        ahead.go_on(&simulation, true);
        assert!(matches!(ahead.helper, Helper::None), "nobody plays");

        let joins = CommandEnvelope {
            source: CommandSource::Lab,
            seq: 1,
            tick: Tick(2),
            command: joins(0, PERSON, [100.0, 2000.0, 1000.0]).into(),
        };
        simulation.sim_mut().queue(joins).unwrap();
        simulation.sim_mut().run(1, |_| ());
        ahead.go_on(&simulation, true);
        while !ahead.all_is_there {
            thread::yield_now();
            ahead.go_on(&simulation, false);
        }
        let read = read.lock().unwrap().clone();
        let count = |number| {
            read.iter()
                .filter(|(path, _)| *path == model(number))
                .count()
        };
        // Bodies move up to two cells away from a player, and two more are made ready. A tick itself only asks for the cells
        // beside a body.
        assert_eq!(
            [0, 1, 2, 3, 4, 5].map(count),
            [1, 1, 1, 1, 1, 0],
            "{read:?}"
        );
        let beside = |number| read.contains(&(model(number), true));
        assert_eq!([2, 3, 4].map(beside), [true; 3], "{read:?}");
        let in_ticks = simulation.made_in_ticks();
        simulation.sim_mut().run(3, |_| ());
        assert_eq!(simulation.made_in_ticks(), in_ticks);
    }
}
