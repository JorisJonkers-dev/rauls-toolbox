// SPDX-License-Identifier: GPL-3.0-only

//! One thread goes through the steps of a frame of the game. Bevy would hand each to whatever thread is free. There are some 450
//! in a frame, and nearly all of them take a few microseconds, so waking another thread and waiting for it takes longer than
//! they do.
//!
//! A step with much to do still shares its own work among the threads, as the one of the particles does. The picture is drawn
//! by a thread of its own, beside the game.

use bevy::app::{App, Plugin};
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};

/// Does so for every step that is there when all plugins are built.
#[derive(Debug, Clone, Copy, Default)]
pub struct OneThreadPlugin;

impl Plugin for OneThreadPlugin {
    fn build(&self, _: &mut App) {}

    fn finish(&self, app: &mut App) {
        let mut schedules = app.world_mut().resource_mut::<Schedules>();
        for (_, schedule) in schedules.iter_mut() {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    use bevy::app::{PostUpdate, PreUpdate, TaskPoolPlugin, Update};
    use bevy::ecs::schedule::IntoScheduleConfigs;

    use super::*;

    #[test]
    fn one_thread_goes_through_all_steps_of_a_frame() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), OneThreadPlugin));
        let threads = Arc::new(Mutex::new(HashSet::new()));
        let step = || {
            let threads = Arc::clone(&threads);
            move || {
                threads.lock().unwrap().insert(thread::current().id());
                thread::sleep(Duration::from_millis(1));
            }
        };
        for _ in 0..8 {
            app.add_systems(PreUpdate, step())
                .add_systems(Update, (step(), step()).chain())
                .add_systems(PostUpdate, step());
        }
        app.finish();
        app.update();
        let threads = threads.lock().unwrap();
        assert_eq!(*threads, HashSet::from([thread::current().id()]));
    }
}
