// SPDX-License-Identifier: GPL-3.0-only

//! How somebody falls down, in one row of pictures: the last moment on their feet, four on the way, and where they lie.

mod row;

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use bevy::app::Update;
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::input::keyboard::KeyCode;
use bevy::math::{Mat3, Quat, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvdata_resolve::FormId;
use nvengine_loop::Stage;
use nvengine_render::CameraState;
use nvengine_render_wgpu::Picture;
use nvengine_testkit::places::village::{MARA, RUSK};
use nvengine_world::CameraSystems;
use nvsim_physics::stores::fallen::FALLEN;

use crate::hands::{FRAME, Hands};
use crate::pictures::enters;
use crate::saltwell::Saltwell;

/// The size of one picture of the row.
const SIZE: [u32; 2] = [640, 720];
/// After how many frames each picture is taken. The last one waits for whoever falls to lie still.
const MOMENTS: [usize; 5] = [0, 12, 24, 42, 72];
/// After so many frames everybody has to lie.
const LONGEST: usize = 420;

/// From where the pictures are taken, instead of from the eyes of the player.
#[derive(Resource)]
struct Beside(CameraState);

/// Writes a row of a person and one of a hound into this folder.
pub fn write(folder: &Path, village: &Saltwell) -> ExitCode {
    match both(folder, village) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn both(folder: &Path, village: &Saltwell) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|why| why.to_string())?;
    let mut hands = enters(village, SIZE);
    let beside = |beside: Option<Res<'_, Beside>>, mut camera: ResMut<'_, CameraState>| {
        if let Some(beside) = beside {
            *camera = beside.0;
        }
    };
    let systems = beside.after(CameraSystems).before(Stage::Present);
    hands.app.add_systems(Update, systems);
    // They fall away from the player, to the left of the picture.
    for (name, body, feet, [high, aside]) in [
        ("person", MARA.id(), MARA.feet, [1.2, -0.95]),
        ("hound", RUSK.id(), RUSK.feet, [0.5, -0.4]),
    ] {
        hands.walks_to(feet + Vec3::new(3.0, 0.0, 0.0));
        hands.looks_at(feet + Vec3::Y * high);
        let row = falls(&mut hands, body, feet + Vec3::X * aside)?;
        let path = folder.join(format!("{name}.ppm"));
        row::save(&path, SIZE, &row)?;
        println!("{}", path.display());
    }
    Ok(())
}

/// Lets this one fall, and takes the pictures. The middle of them is at this place.
fn falls(hands: &mut Hands, body: FormId, middle: Vec3) -> Result<Vec<Picture>, String> {
    let from = middle + Vec3::new(0.0, 1.4, 4.4);
    let to = middle + Vec3::Y * 0.75;
    let back = (from - to).normalize();
    let right = Vec3::Y.cross(back).normalize();
    let view = CameraState {
        place: from,
        rotation: Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back)),
        field_of_view: 0.75,
    };
    let lies = |hands: &Hands| {
        let stores = hands.game().map(|game| game.world().stores());
        let fallen = stores.and_then(|stores| stores.get(FALLEN).get(body));
        fallen.is_some_and(|fallen| fallen.rests)
    };
    let mut row = Vec::new();
    let mut take = |hands: &mut Hands| {
        // A picture can take more than one frame, and nothing moves in them.
        hands.app.insert_resource(Beside(view));
        let stops = TimeUpdateStrategy::ManualDuration(Duration::ZERO);
        hands.app.insert_resource(stops);
        row.push(Picture::of(&mut hands.app));
        hands.app.world_mut().remove_resource::<Beside>();
        let goes_on = TimeUpdateStrategy::ManualDuration(FRAME);
        hands.app.insert_resource(goes_on);
    };
    hands.waits(30);
    hands.waits_for_files();
    take(hands);
    // Whom the key means is looked for from the eyes of the player again.
    hands.waits(1);
    hands.presses(KeyCode::KeyK);
    let mut passed = 2;
    for moment in &MOMENTS[1..] {
        hands.waits(moment - passed);
        passed = *moment;
        take(hands);
    }
    while !lies(hands) {
        if passed > LONGEST {
            let stores = hands.game().map(|game| game.world().stores());
            let fallen = stores.and_then(|stores| stores.get(FALLEN).get(body));
            return Err(format!("somebody does not come to rest: {fallen:?}"));
        }
        hands.waits(1);
        passed += 1;
    }
    hands.waits(30);
    take(hands);
    println!("They lie after {passed} frames.");
    Ok(row)
}
