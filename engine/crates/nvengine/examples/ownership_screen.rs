// SPDX-License-Identifier: GPL-3.0-only

//! Shows the screen of a player whose game does not start for want of an ownership check. No game and no record is needed.
//!
//! Run it in `engine/`: `mise exec -- cargo run -p nvengine --example ownership_screen`. With a folder after `--` it writes
//! a picture in the look of each game there instead of opening a window.

use std::io::{BufWriter, Write as _};
use std::path::Path;
use std::process::ExitCode;

use bevy::camera::Camera;
use bevy::ecs::entity::Entity;
use bevy::ecs::query::With;
use bevy::ui::IsDefaultUiCamera;
use nvengine::screen;
use nvengine_render_wgpu::{Picture, Target, adapter};
use nvplay_contract::game::Game;
use nvplay_contract::plan::LaunchPlan;
use nvplay_ownership::{Invalid, Refused};

const SIZE: [u32; 2] = [1600, 900];

fn plan(game: Game) -> LaunchPlan {
    LaunchPlan {
        games: vec![game],
        ..LaunchPlan::default()
    }
}

fn main() -> ExitCode {
    if adapter().is_none() {
        eprintln!("There is nothing to draw with: no graphics driver was found.");
        return ExitCode::FAILURE;
    }
    let never = Refused::Invalid(Invalid::NoRecord);
    let Some(folder) = std::env::args_os().nth(1) else {
        screen::show(&plan(Game::NewVegas), &never);
        return ExitCode::SUCCESS;
    };
    let old = Refused::Invalid(Invalid::Expired);
    for (name, game, refused) in [
        ("owned-new-vegas.ppm", Game::NewVegas, never),
        ("owned-fallout-3.ppm", Game::Fallout3, old),
    ] {
        let path = Path::new(&folder).join(name);
        if let Err(error) = write(&path, &plan(game), &refused) {
            eprintln!("{} was not written: {error}", path.display());
            return ExitCode::FAILURE;
        }
        println!("{}", path.display());
    }
    ExitCode::SUCCESS
}

/// Draws the screen and writes it as a file that every viewer of pictures reads, or can turn into another kind.
fn write(path: &Path, plan: &LaunchPlan, refused: &Refused) -> std::io::Result<()> {
    let [width, height] = SIZE;
    let mut app = screen::app(plan, refused, Some(Target::Memory { width, height }));
    app.finish();
    app.cleanup();
    app.update();
    let mut cameras = app.world_mut().query_filtered::<Entity, With<Camera>>();
    let camera = cameras
        .single(app.world())
        .expect("the engine has one camera");
    app.world_mut().entity_mut(camera).insert(IsDefaultUiCamera);
    for _ in 0..4 {
        app.update();
    }
    let picture = Picture::of(&mut app);
    let mut file = BufWriter::new(std::fs::File::create(path)?);
    writeln!(file, "P6 {width} {height} 255")?;
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.write_all(&[red, green, blue])?;
    }
    file.flush()
}
