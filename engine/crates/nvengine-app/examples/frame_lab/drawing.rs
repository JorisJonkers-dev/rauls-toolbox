// SPDX-License-Identifier: GPL-3.0-only

//! What the thread that draws had to do, and whether it goes on after a place.

use bevy::app::App;
use nvengine_render_wgpu::{Work, draw_after_the_game};

/// What had to be drawn in the last frame of a place, when the lab goes to each place once.
///
/// Nobody can look at it before the thread that draws has ended, and the next place begins a new one. A run that `goes_round`
/// keeps the thread, as a window does until the program ends, and has nothing of this. Each new thread keeps its own free memory,
/// so the lab would take more and more of it where a player does not.
pub fn work(app: &mut App, goes_round: bool) -> Option<Work> {
    (!goes_round).then(|| {
        draw_after_the_game(app);
        Work::of(app)
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::{Arc, Mutex};
    use std::thread::ThreadId;

    use bevy::app::{SubApp, TaskPoolPlugin};
    use bevy::ecs::schedule::{ScheduleLabel, SingleThreadedExecutor};
    use bevy::render::{Render, RenderApp};
    use nvengine_render_wgpu::draw_beside_the_game;

    use super::*;

    /// How many threads drew at five places, one after the other.
    fn threads(goes_round: bool) -> usize {
        let threads = Arc::<Mutex<HashSet<ThreadId>>>::default();
        let seen = Arc::clone(&threads);
        let mut drawing = SubApp::new();
        drawing.update_schedule = Some(Render.intern());
        drawing.add_systems(Render, move || {
            seen.lock().unwrap().insert(std::thread::current().id());
        });
        drawing.edit_schedule(Render, |schedule| {
            schedule.set_executor(SingleThreadedExecutor::new());
        });
        let mut app = App::new();
        app.add_plugins(TaskPoolPlugin::default());
        app.insert_sub_app(RenderApp, drawing);
        for _place in 0..5 {
            draw_beside_the_game(&mut app);
            app.update();
            app.update();
            assert_eq!(work(&mut app, goes_round).is_some(), !goes_round);
        }
        // The last frame is drawn when the thread gives back what it draws with.
        draw_after_the_game(&mut app);
        let threads = threads.lock().unwrap();
        assert!(!threads.contains(&std::thread::current().id()));
        threads.len()
    }

    #[test]
    fn a_run_that_goes_round_keeps_the_thread_that_draws() {
        assert_eq!(threads(true), 1);
        assert_eq!(threads(false), 5);
    }
}
