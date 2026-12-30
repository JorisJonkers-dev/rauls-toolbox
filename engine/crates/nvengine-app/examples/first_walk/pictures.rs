// SPDX-License-Identifier: GPL-3.0-only

//! Pictures of a walk through the village in files, and how long a frame of it takes, for whoever has no screen.

use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use bevy::app::{App, PreUpdate};
use bevy::camera::Camera;
use bevy::ecs::system::Query;
use bevy::math::Vec3;
use bevy::render::RenderApp;
use bevy::render::render_resource::PollType;
use bevy::render::renderer::RenderDevice;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_testkit::places::Village;
use nvengine_testkit::places::village::{CLAPPER, ILSE, MARA, ODO, PIET, TESSA, talk};

use crate::hands::{Hands, shows_the_menus};
use crate::saltwell::Saltwell;
use crate::walk;

const SIZE: [u32; 2] = [1600, 900];
/// How many frames are measured.
const MEASURED: usize = 600;

/// The player in the village after the first screen, with everything that is seen from the gate.
pub fn enters(village: &Saltwell, [width, height]: [u32; 2]) -> Hands {
    let mut hands = Hands::on(village.play.clone(), Some(Target::Memory { width, height }));
    shows_the_menus(&mut hands.app);
    walk::begins(&mut hands, "new-game");
    hands.waits_for_files();
    hands
}

/// Writes the pictures into this folder. `village` makes it at an hour of the day.
pub fn write(folder: &Path, village: impl Fn(f32) -> Saltwell) -> ExitCode {
    match all(folder, village) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("A picture was not written: {error}");
            ExitCode::FAILURE
        }
    }
}

fn all(folder: &Path, village: impl Fn(f32) -> Saltwell) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let save = |hands: &mut Hands, name: &str| save(&mut hands.app, &folder.join(name));

    let day = village(Village::MORNING);
    let mut hands = enters(&day, SIZE);
    save(&mut hands, "gate.ppm")?;
    hands.walks_to(TESSA.feet + Vec3::new(0.35, 0.0, 1.7));
    walk::speaks_to(&mut hands, TESSA);
    walk::listens(&mut hands);
    walk::says(&mut hands, talk::WHAT_IS_MISSING);
    save(&mut hands, "conversation.ppm")?;
    walk::leaves(&mut hands);
    hands.walks_to(ODO.feet + Vec3::new(1.8, 0.0, 0.4));
    walk::speaks_to(&mut hands, ODO);
    walk::listens(&mut hands);
    walk::says(&mut hands, talk::ABOUT_THE_CLAPPER);
    save(&mut hands, "odo.ppm")?;
    walk::leaves(&mut hands);
    walk::goes_into_the_house(&mut hands);
    walk::looks_at_item(&mut hands, CLAPPER);
    hands.waits(400);
    save(&mut hands, "thing.ppm")?;
    walk::takes(&mut hands, CLAPPER);
    hands.walks_to(Vec3::new(12.6, 0.0, -7.6));
    hands.looks_at(ILSE.feet + Vec3::new(-0.4, 1.2, 0.8));
    hands.waits(30);
    hands.waits_for_files();
    save(&mut hands, "house.ppm")?;
    walk::leaves_the_house(&mut hands);
    walk::pauses_and(&mut hands, "save");
    hands.waits(60);
    save(&mut hands, "pause.ppm")?;

    // The sun is low then.
    let evening = village(15.9);
    let mut hands = enters(&evening, SIZE);
    let fire = (PIET.feet + MARA.feet) / 2.0;
    hands.walks_to(fire + Vec3::new(0.6, 0.0, 3.4));
    hands.looks_at(fire + Vec3::new(0.6, 1.35, 0.0));
    hands.waits(60);
    hands.waits_for_files();
    save(&mut hands, "evening.ppm")
}

/// Draws what the app shows and writes it as a file that every viewer of pictures reads, or can turn into another kind.
fn save(app: &mut App, path: &Path) -> std::io::Result<()> {
    let picture = Picture::of(app);
    let [width, height] = SIZE;
    let mut file = format!("P6 {width} {height} 255\n").into_bytes();
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.extend([red, green, blue]);
    }
    std::fs::File::create(path)?.write_all(&file)?;
    println!("{}", path.display());
    Ok(())
}

/// Says how long the frames take in which somebody stands in the middle of the village and looks around: what the program does,
/// and then what the graphics card still has to do. In a window both work at the same time, and a frame takes as long as the
/// slower one of them.
pub fn measure(village: &Saltwell) {
    let mut hands = enters(village, [1920, 1080]);
    hands.walks_to(Vec3::new(3.0, 0.0, 1.0));
    let _ = Picture::of(&mut hands.app);
    // Memory is drawn on only for a picture, and reading that back takes longer than the frame.
    let draws = |mut eyes: Query<'_, '_, &mut Camera>| {
        for mut eye in &mut eyes {
            eye.is_active = true;
        }
    };
    hands.app.add_systems(PreUpdate, draws);
    let (mut frames, mut waits) = (Vec::new(), Vec::new());
    for _ in 0..MEASURED {
        hands.turns_on(360.0 / 600.0);
        let begins = Instant::now();
        hands.app.update();
        let given = Instant::now();
        let drawing = hands.app.sub_app(RenderApp).world();
        let card = drawing.resource::<RenderDevice>();
        card.poll(PollType::wait_indefinitely())
            .expect("the graphics card finishes its work");
        frames.push(begins.elapsed());
        waits.push(given.elapsed());
    }
    frames.sort();
    waits.sort();
    let at = |times: &[Duration], part: usize| {
        times[(times.len() * part / 100).min(times.len() - 1)].as_secs_f64() * 1e3
    };
    println!(
        "A frame at 1920x1080: {:.1} ms in the middle, of which {:.1} ms wait for the graphics card, and {:.1} ms for the slowest of a hundred.",
        at(&frames, 50),
        at(&waits, 50),
        at(&frames, 99)
    );
}
