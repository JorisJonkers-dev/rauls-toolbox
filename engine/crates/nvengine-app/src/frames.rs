// SPDX-License-Identifier: GPL-3.0-only

//! How long frames take while somebody plays, and what each part of them takes.
//!
//! [`FramesPlugin`] adds a [`Clock`] to a program that draws. Nothing waits for it: the main world and the render world write
//! down when they go from one [`Part`] to the next, and the graphics card writes down when it begins and ends a frame. The card
//! is some frames behind, so a [`Frame`] is whole a little later.
//!
//! It costs a look at the clock of the machine at each border, which is some forty billionths of a second, twenty times in a
//! frame. A [`Watch`] does the rest in a thread of its own: it says which frames were a [`Stutter`] and why, and it sees a frame
//! that does not end.

mod card;
mod clock;
mod kernel;
mod looks;
mod machine;
mod notes;
mod pace;
mod pauses;
mod seen;
mod stop;
mod stutter;
mod watch;

use std::sync::Arc;

use bevy::app::{App, First, Last, MainScheduleOrder, Plugin, PreUpdate, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::{IntoScheduleConfigs, Schedule, ScheduleLabel, SingleThreadedExecutor};
use bevy::ecs::system::Res;
use bevy::render::renderer::{RenderGraph, RenderGraphSystems};
use bevy::render::{RenderApp, RenderScheduleOrder};
use nvengine_loop::Stage;

pub use clock::{Clock, Frame, Happens, Of, Part};
pub use kernel::{card_memory, memory, own_time, worked};
pub use looks::Waited;
pub use machine::Machine;
pub use pace::CardPace;
pub use seen::SeenMemory;
pub(crate) use seen::tell as tell_of_seen_memory;
pub use stop::{Stop, StopLook};
pub use stutter::{Cause, Stutter};
pub use watch::{Hang, Watch};

/// The clock of the program, in both worlds.
#[derive(Resource, Debug, Clone)]
// state: presentation
pub struct Frames(pub Arc<Clock>);

/// Takes the time of each frame. It has to be added after the plugins that draw, and before a plugin that puts the render world
/// into a thread of its own.
#[derive(Debug, Clone, Copy, Default)]
pub struct FramesPlugin;

/// What runs before everything else in a world, and after it.
#[derive(ScheduleLabel, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Edge {
    FrameBegins,
    BeforeUpdate,
    AfterUpdate,
    FrameEnds,
    PictureBegins,
    PictureEnds,
}

impl Edge {
    /// The schedule that goes on to this part. It has one system, and runs it in the thread of its world.
    fn with(self, does: impl Fn(&Clock) + Send + Sync + 'static) -> Schedule {
        let mut schedule = Schedule::new(self);
        schedule.set_executor(SingleThreadedExecutor::new());
        schedule.add_systems(move |frames: Res<'_, Frames>| does(&frames.0));
        schedule
    }
}

/// A system that goes on to this part.
fn to(part: Part) -> impl Fn(Res<'_, Frames>) {
    move |frames| frames.0.goes_on(part)
}

impl Plugin for FramesPlugin {
    fn build(&self, app: &mut App) {
        let frames = Frames(Arc::new(Clock::new()));
        app.insert_resource(frames.clone());
        let mut order = app.world_mut().resource_mut::<MainScheduleOrder>();
        order.insert_before(First, Edge::FrameBegins);
        order.insert_after(PreUpdate, Edge::BeforeUpdate);
        order.insert_after(Update, Edge::AfterUpdate);
        order.insert_after(Last, Edge::FrameEnds);
        app.add_schedule(Edge::FrameBegins.with(Clock::begins))
            .add_schedule(Edge::BeforeUpdate.with(|clock| clock.goes_on(Part::Input)))
            .add_schedule(Edge::AfterUpdate.with(|clock| clock.goes_on(Part::Late)))
            .add_schedule(Edge::FrameEnds.with(|clock| clock.goes_on(Part::Waits)))
            .add_systems(
                Update,
                (
                    to(Part::Ticks).after(Stage::Input).before(Stage::Step),
                    to(Part::Mirror).after(Stage::Step).before(Stage::Mirror),
                    to(Part::Present)
                        .after(Stage::Mirror)
                        .before(Stage::Present),
                ),
            );

        notes::add(app);

        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render.insert_resource(frames);
        render
            .add_schedule(Edge::PictureBegins.with(Clock::picture_begins))
            .add_schedule(Edge::PictureEnds.with(Clock::picture_ends))
            .add_systems(
                RenderGraph,
                (
                    to(Part::Record).in_set(RenderGraphSystems::Begin),
                    to(Part::Submit)
                        .after(RenderGraphSystems::Render)
                        .before(RenderGraphSystems::Submit),
                    to(Part::Finish)
                        .after(RenderGraphSystems::Submit)
                        .before(RenderGraphSystems::Finish),
                ),
            );
        let mut order = render.world_mut().resource_mut::<RenderScheduleOrder>();
        order.labels.insert(0, Edge::PictureBegins.intern());
        order.labels.push(Edge::PictureEnds.intern());
        card::add(render);
        notes::add_to_render(render);
    }

    /// What copies from the main world to the render world is there now, and is timed too.
    fn finish(&self, app: &mut App) {
        let clock = Arc::clone(&app.world().resource::<Frames>().0);
        let Some(render) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        let Some(mut extract) = render.take_extract() else {
            return;
        };
        render.set_extract(move |main, render| {
            clock.goes_on(Part::Extract);
            extract(main, render);
            clock.hands_over();
        });
    }
}
