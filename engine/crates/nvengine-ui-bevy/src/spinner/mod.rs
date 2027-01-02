// SPDX-License-Identifier: GPL-3.0-only

//! What turns on the loading screen. [`motion`] knows how each thing moves, and a shader for each draws it from shapes, so it is
//! sharp at every size.

#![expect(
    clippy::needless_pass_by_value,
    reason = "Bevy hands a system its parameters by value"
)]

mod motion;

use std::collections::BTreeMap;

use bevy::app::{App, Plugin};
use bevy::asset::{Asset, Assets, embedded_asset};
use bevy::color::{ColorToComponents, LinearRgba, Srgba};
use bevy::ecs::component::Component;
use bevy::ecs::entity::Entity;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::schedule::common_conditions::resource_exists;
use bevy::ecs::system::{Commands, Query, Res, ResMut, ScheduleSystem};
use bevy::math::Vec4;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType};
use bevy::shader::{ShaderRef, load_shader_library};
use bevy::time::{Real, Time};
use bevy::ui_render::prelude::{MaterialNode, UiMaterial, UiMaterialKey, UiMaterialPlugin};
use nvengine_ui::screens::loading::spinner::Spinner;
use nvengine_ui::{Colour, Theme};

use crate::menus::ThemeOfMenus;
use motion::{Motion, Pose};

/// A box in which something turns.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
// state: presentation
pub struct Spins {
    pub spinner: Spinner,
    /// How much is loaded, from 0 to 1.
    pub share: f32,
}

/// Everything that turns. It is not in the boxes, because those come and go as a menu changes its shape and as parts of
/// it are made anew, and nothing may jump then.
#[derive(Resource, Debug, Default)]
// state: presentation
pub struct Spinning {
    all: BTreeMap<Spinner, Motion>,
    /// Nobody sees it.
    is_hidden: bool,
}

impl Spinning {
    /// The menus are on the screen, or nobody sees them any more. Then everything begins anew the next time.
    pub fn hide(&mut self, hides: bool) {
        self.is_hidden = hides;
        if hides {
            self.all.clear();
        }
    }
}

/// The numbers of `Spin` in `shapes.wesl`.
#[derive(ShaderType, Debug, Clone, Copy, PartialEq)]
struct Spin {
    state: Vec4,
    more: [Vec4; 2],
    tones: [Vec4; 5],
    accent: Vec4,
}

/// What the shader draws.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(Which)]
pub struct SpinnerMaterial {
    spinner: Spinner,
    #[uniform(0)]
    spin: Spin,
}

/// By what the shaders differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Which(Spinner);

impl From<&SpinnerMaterial> for Which {
    fn from(material: &SpinnerMaterial) -> Self {
        Self(material.spinner)
    }
}

impl UiMaterial for SpinnerMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://nvengine_ui_bevy/spinner/spinner.wesl".into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, key: UiMaterialKey<Self>) {
        if let Some(fragment) = &mut descriptor.fragment {
            fragment
                .shader_defs
                .push(name(key.bind_group_data.0).into());
        }
    }
}

/// The name of a drawing in `spinner.wesl`.
const fn name(spinner: Spinner) -> &'static str {
    match spinner {
        Spinner::Wheel => "WHEEL",
        Spinner::Radiation => "RADIATION",
        Spinner::Reels => "REELS",
        Spinner::Tape => "TAPE",
        Spinner::Dial => "DIAL",
        Spinner::Film => "FILM",
        Spinner::Geiger => "GEIGER",
        Spinner::Valve => "VALVE",
        Spinner::Record => "RECORD",
    }
}

/// Draws what turns on the loading screen. It comes after the plugins of Bevy that draw boxes.
#[derive(Debug, Clone, Copy, Default)]
pub struct DrawSpinnersPlugin;

impl Plugin for DrawSpinnersPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "shapes.wesl");
        load_shader_library!(app, "wheel.wesl");
        load_shader_library!(app, "radiation.wesl");
        load_shader_library!(app, "reels.wesl");
        load_shader_library!(app, "tape.wesl");
        load_shader_library!(app, "dial.wesl");
        load_shader_library!(app, "film.wesl");
        load_shader_library!(app, "geiger.wesl");
        load_shader_library!(app, "valve.wesl");
        load_shader_library!(app, "record.wesl");
        embedded_asset!(app, "spinner.wesl");
        app.add_plugins(UiMaterialPlugin::<SpinnerMaterial>::default());
    }
}

/// Moves everything that turns, and gives it to its box.
pub fn systems() -> impl IntoScheduleConfigs<ScheduleSystem, ()> {
    turn.run_if(resource_exists::<Assets<SpinnerMaterial>>)
}

fn turn(
    mut commands: Commands<'_, '_>,
    time: Option<Res<'_, Time<Real>>>,
    theme: Res<'_, ThemeOfMenus>,
    mut all: ResMut<'_, Spinning>,
    mut materials: ResMut<'_, Assets<SpinnerMaterial>>,
    boxes: Query<'_, '_, (Entity, &Spins, Option<&MaterialNode<SpinnerMaterial>>)>,
) {
    if all.is_hidden {
        return;
    }
    let [seen, now] = time.map_or_default(|time| [time.delta(), time.elapsed()]);
    // Nobody begins at the same moment twice, so the ball falls elsewhere each time.
    let chance = u64::from(now.subsec_nanos()) + now.as_secs();
    // One that is not on the screen any more begins anew the next time.
    all.all
        .retain(|spinner, _| boxes.iter().any(|(_, spins, _)| spins.spinner == *spinner));
    for (_, spins, _) in &boxes {
        let motion = all.all.entry(spins.spinner);
        let motion = motion.or_insert_with(|| Motion::new(spins.spinner, chance));
        motion.step(seen, spins.share, theme.0.still);
    }
    for (entity, spins, drawn) in &boxes {
        let Some(motion) = all.all.get(&spins.spinner) else {
            continue;
        };
        let new = SpinnerMaterial {
            spinner: spins.spinner,
            spin: spin(&motion.pose(), &theme.0),
        };
        let own = drawn.filter(|drawn| {
            let material = materials.get(&drawn.0);
            material.is_some_and(|material| material.spinner == new.spinner)
        });
        if let Some(mut material) = own.and_then(|own| materials.get_mut(&own.0)) {
            *material = new;
        } else {
            let material = materials.add(new);
            commands.entity(entity).insert(MaterialNode(material));
        }
    }
}

/// How far the colours of a thing go over into the tones of the look. All of it, and it looks like a part of the photograph;
/// none, and it looks as if somebody had put it there.
const GOES_OVER: f32 = 0.30;

fn spin(pose: &Pose, theme: &Theme) -> Spin {
    let linear = |Colour([red, green, blue, _]): Colour| {
        LinearRgba::from(Srgba::rgb_u8(red, green, blue)).to_vec4()
    };
    let tones = theme.tones.unwrap_or_else(|| {
        // The look like the original has one colour for everything.
        let main = theme.palette.main;
        [6, 22, 52, 82, 100].map(|percent| main.dimmed(percent))
    });
    Spin {
        state: pose.state.into(),
        more: pose.more.map(Vec4::from),
        tones: tones.map(linear),
        accent: linear(theme.accent).truncate().extend(GOES_OVER),
    }
}
