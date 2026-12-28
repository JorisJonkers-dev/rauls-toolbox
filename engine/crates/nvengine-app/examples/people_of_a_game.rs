// SPDX-License-Identifier: GPL-3.0-only

//! People of a game beside each other, as the engine puts them together from the records and the files of a player.
//!
//! The folder of the game is only read. The example makes a small plugin of its own, in a folder that is gone afterwards: flat
//! ground, and one reference to each of the people on it. So they come the same way as everybody in the game does.
//!
//! Run it in `engine/`: `mise exec -- cargo run --release -p nvengine-app --example people_of_a_game -- <words>`. [`HELP`] has the
//! words. A picture of a game stays with whoever made it: rule 1 of `LEGAL.md`.

use std::collections::BTreeMap;
use std::f32::consts::{FRAC_PI_4, PI};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use bevy::app::{App, Update};
use bevy::ecs::resource::Resource;
use bevy::ecs::schedule::IntoScheduleConfigs;
use bevy::ecs::system::{Res, ResMut};
use bevy::image::Image;
use bevy::math::{Mat3, Quat, Vec3};
use bevy::time::TimeUpdateStrategy;
use nvdata_nif::model::ModelPart;
use nvdata_resolve::FormId;
use nvdata_testkit::TempDir;
use nvdata_testkit::dds::{Layout, masked_file};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvdata_testkit::tempdir::write_file;
use nvengine_actors::Bystanders;
use nvengine_app::{Enters, LetFallPlugin, Play, play};
use nvengine_assets::{
    Animation, EngineAsset, FaceColours, FaceShapes, Loads, Model, Skeleton, SkinnedModel,
};
use nvengine_input::send;
use nvengine_loop::{PluginFiles, RunningGame, Stage};
use nvengine_render::CameraState;
use nvengine_render_wgpu::{Picture, Target};
use nvengine_testkit::solid_model;
use nvengine_ui::screens::start;
use nvengine_ui::{Did, Owner, UiAction, UiAnswer};
use nvengine_ui_bevy::{Answered, Menus};
use nvengine_world::CameraSystems;
use nvengine_world::axes::to_plugin;
use nvplay_contract::plan::LaunchPlan;
use nvsim_actors::forms::looks::{Look, PersonLook};
use nvsim_core::{Forms, Grants};
use nvsim_physics::PhysicsCommand;
use nvsim_physics::commands::fall;
use nvsim_physics::limp::Hit;
use nvsim_physics::stores::fallen::FALLEN;
use nvsim_testkit::{CellSpec, worldspace};
use nvsim_world::Space;

const HELP: &str = "\
<folder with the plugins of a game> <folder for the pictures> [--fall] [<FormID> ...]
Without a FormID the example takes people of different races, men and women.
With --fall each of them is pushed over, and there is one row of pictures of it.";

#[path = "first_walk/falls/row.rs"]
mod row;

const PLUGIN: &str = "People beside each other.esm";
const SIZE: [u32; 2] = [2560, 1440];
/// The size of one picture of a fall, and how many ticks after the push it is taken. The last one is taken when everybody lies.
const FALLS: [u32; 2] = [640, 560];
const MOMENTS: [usize; 5] = [0, 12, 24, 42, 72];
/// After so many ticks everybody has to lie.
const LONGEST: usize = 1200;
/// How hard and how high above the feet they are pushed: in kilograms times metres a second, and in metres.
const PUSH: f32 = 120.0;
const HIGH: f32 = 1.2;
/// How many people it takes by itself.
const MANY: usize = 8;
/// How far they are from each other, in metres.
const APART: f32 = 0.95;
const FRAME: Duration = Duration::from_nanos(16_666_667);
/// So many frames in a row nothing may be on its way, because a file can ask for another one.
const QUIET: usize = 20;
/// The record of the player and the variable with the hour, in the first plugin of both games.
const PLAYER: u32 = 0x07;
const HOUR: u32 = 0x38;
/// The number of the reference to the first of the people, in the plugin of the example.
const PEOPLE: u32 = 0x20;

/// From where a picture is taken. The camera of the player does not count.
#[derive(Resource)]
struct View(CameraState);

fn main() -> ExitCode {
    let mut words = std::env::args().skip(1);
    let (Some(game), Some(folder)) = (words.next(), words.next()) else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    let (falls, ids): (Vec<_>, Vec<_>) = words.partition(|word| word == "--fall");
    let ids = ids.iter().map(|word| form_id(word));
    let ids = ids.collect::<Option<Vec<_>>>();
    let Some(ids) = ids else {
        eprintln!("One of the FormIDs is none.\n{HELP}");
        return ExitCode::FAILURE;
    };
    let is_falling = !falls.is_empty();
    match pictures(Path::new(&game), Path::new(&folder), ids, is_falling) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

/// A `FormID` as the program prints it: the number of the plugin and six digits.
fn form_id(word: &str) -> Option<FormId> {
    let number = u32::from_str_radix(word, 16).ok()?;
    FormId::from_parts(number >> 24, number & 0x00FF_FFFF).ok()
}

/// The plugins and the archives right in the folder. The plugin of the game itself comes first, then masters, then by name.
fn plan(game: &Path, own: &Path) -> Result<LaunchPlan, String> {
    let read = std::fs::read_dir(game).map_err(|why| format!("{}: {why}", game.display()))?;
    let names = read.filter_map(|file| file.ok()?.file_name().into_string().ok());
    let mut names: Vec<_> = names.collect();
    names.sort_by_key(|name| {
        let name = name.to_lowercase();
        let is_game = ["falloutnv.esm", "fallout3.esm"].contains(&name.as_str());
        let is_master = Path::new(&name).extension().is_some_and(|end| end == "esm");
        (!is_game, !is_master, name)
    });
    let ends = |endings: &[&str]| -> Vec<String> {
        let is = |name: &&String| endings.iter().any(|end| name.to_lowercase().ends_with(end));
        names.iter().filter(is).cloned().collect()
    };
    let text = |path: PathBuf| path.to_string_lossy().into_owned();
    let archives = ends(&[".bsa"])
        .into_iter()
        .map(|name| text(game.join(name)));
    Ok(LaunchPlan {
        data_folders: vec![text(game.to_path_buf()), text(own.join("made"))],
        archives: archives.collect(),
        plugins: ends(&[".esm", ".esp"]),
        saves_folder: text(own.join("saves")),
        overwrite_folder: text(own.join("overwrite")),
        ..LaunchPlan::default()
    })
}

/// One person of each race and sex, who has hair and clothes, and then of these as many as fit into a picture.
fn choose(forms: Forms<'_>) -> Vec<FormId> {
    let mut all = BTreeMap::new();
    for id in forms.ids_of::<PersonLook>() {
        let Some(look) = Look::of(forms, id, id.as_u64()) else {
            continue;
        };
        let person = look.person;
        if person.hair.is_some() && !look.things(forms).is_empty() {
            all.entry((person.is_female, person.race)).or_insert(id);
        }
    }
    let step = all.len().div_ceil(MANY).max(1);
    all.into_values().step_by(step).collect()
}

/// From a row that looks south to one that looks to the south-east, where the sun is low in the morning.
fn to_the_sun() -> Quat {
    Quat::from_rotation_y(FRAC_PI_4)
}

/// So many people.
#[allow(clippy::cast_precision_loss, reason = "a row has few people")]
fn many(people: usize) -> f32 {
    people as f32
}

/// Where somebody stands, and to where they look, from the north to the east. They are in one row, and those at its ends look a
/// little to the middle.
fn stands(number: usize, of: usize) -> (Vec3, f32) {
    let aside = many(number) - (many(of) - 1.0) / 2.0;
    let turn = PI - FRAC_PI_4 + aside * 0.05;
    (to_the_sun() * Vec3::X * aside * APART, turn)
}

/// The plugin with the place and the people, and the files of the ground.
fn make(own: &Path, slot: u32, plugins: &[String], people: &[FormId]) -> Result<Space, String> {
    let mine = |local: u32| (slot << 24) | local;
    let raw = |id: FormId| u32::try_from(id.as_u64()).map_err(|_| format!("{id} is too large"));
    let [world, cell, ground] = [1, 2, 3].map(mine);
    let put = |kind: &[u8; 4], local: u32, base: u32, at: Vec3, turn: f32| {
        let data = [to_plugin(at), [0.0, 0.0, turn]].concat();
        let data: Vec<u8> = data.into_iter().flat_map(f32::to_le_bytes).collect();
        let base = base.to_le_bytes();
        let record = RecordSpec::new(kind, mine(local));
        record.sub(b"NAME", &base).sub(b"DATA", &data)
    };
    let mut placed = vec![put(b"REFR", 0x10, ground, Vec3::ZERO, -FRAC_PI_4)];
    for ((number, local), person) in (0..).zip(PEOPLE..).zip(people) {
        let (feet, turn) = stands(number, people.len());
        placed.push(put(b"ACHR", local, raw(*person)?, feet, turn));
    }
    let mut stand_in = CellSpec::new(RecordSpec::new(b"CELL", cell), Vec::new());
    stand_in.persistent = placed;
    let hour = RecordSpec::new(b"GLOB", HOUR)
        .sub(b"EDID", b"GameHour\0")
        .sub(b"FNAM", b"f")
        .sub(b"FLTV", &8.5_f32.to_le_bytes());
    let floor = RecordSpec::new(b"STAT", ground).sub(b"MODL", b"made\\ground.nif\0");
    let plugin = plugins
        .iter()
        .fold(PluginFile::new(), |file, master| file.master(master));
    let plugin = plugin
        .master_flag(true)
        .group(GroupSpec::top(b"GLOB").record(hour))
        .group(GroupSpec::top(b"STAT").record(floor))
        .group(worldspace(
            RecordSpec::new(b"WRLD", world),
            stand_in,
            Vec::new(),
        ));
    let folder = own.join("made");
    write_file(&folder, PLUGIN, &plugin.build());

    let corner = |x: f32, z: f32| to_plugin(Vec3::new(x, 0.0, z) * 40.0);
    let floor = ModelPart {
        positions: vec![
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
            corner(-1.0, -1.0),
        ],
        normals: Some(vec![[0.0, 0.0, 1.0]; 4]),
        uv: Some(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]]),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
        textures: vec!["textures\\made\\ground.dds".to_owned()],
        ..ModelPart::default()
    };
    // Whoever falls lies on it, so it is as solid as it is seen.
    let holds = [Vec3::new(-40.0, -1.0, -40.0), Vec3::new(40.0, 0.0, 40.0)];
    let (name, model) = solid_model("ground", vec![floor], &[holds]);
    write_file(&folder, &name, &model);
    // Plates of a metre with a dark joint, so that it is seen how large somebody is.
    let plates = masked_file(64, 64, 7, &Layout::XRGB8888, |level, x, y| {
        if level < 4 && (x == 0 || y == 0) {
            0x5a_5852
        } else {
            0x8c_887e
        }
    });
    write_file(&folder, "textures/made/ground.dds", &plates);
    FormId::from_parts(slot, 1)
        .map(Space::World)
        .map_err(|why| why.to_string())
}

fn view(from: Vec3, to: Vec3, field_of_view: f32) -> View {
    let back = (from - to).normalize();
    let right = Vec3::Y.cross(back).normalize();
    View(CameraState {
        place: from,
        rotation: Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back)),
        field_of_view,
    })
}

/// Everybody together, and then the upper half of each of them.
fn views(people: &[FormId]) -> Vec<(String, View)> {
    let wide = many(people.len()) * APART;
    let far = (wide / 2.0 / 0.62).max(3.2);
    let middle = Vec3::Y * 0.93;
    let mut all = vec![(
        "everybody".to_owned(),
        view(
            middle + to_the_sun() * Vec3::new(0.0, 0.25, far),
            middle,
            0.72,
        ),
    )];
    for (number, id) in people.iter().enumerate() {
        let (feet, _) = stands(number, people.len());
        let face = feet + Vec3::Y * 1.55;
        all.push((
            id.to_string(),
            view(face + to_the_sun() * Vec3::new(0.35, 0.05, 1.5), face, 0.62),
        ));
    }
    all
}

/// How many files of one kind are on their way.
fn pending<A: EngineAsset>(app: &App) -> usize {
    app.world()
        .get_resource::<Loads<A>>()
        .map_or(0, Loads::pending)
}

/// Lets the world stand still until every file is loaded, however long the disk takes.
fn waits(app: &mut App) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    let mut quiet = 0;
    while quiet < QUIET {
        app.update();
        let pending = pending::<Image>(app)
            + pending::<Model>(app)
            + pending::<Skeleton>(app)
            + pending::<Animation>(app)
            + pending::<SkinnedModel>(app)
            + pending::<FaceShapes>(app)
            + pending::<FaceColours>(app);
        quiet = if pending == 0 { quiet + 1 } else { 0 };
        std::thread::sleep(Duration::from_millis(u64::from(pending > 0)));
    }
}

fn passes(app: &mut App, ticks: usize) {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(FRAME));
    for _ in 0..ticks {
        app.update();
    }
}

fn pictures(
    game: &Path,
    folder: &Path,
    mut people: Vec<FormId>,
    is_falling: bool,
) -> Result<(), String> {
    let own = TempDir::new("people-of-a-game");
    let mut plan = plan(game, own.path())?;
    if people.is_empty() {
        let files = PluginFiles::find(&plan.clone().sealed()).map_err(|why| why.to_string())?;
        let started = files.start(Vec::new(), Grants::new());
        let (simulation, _) = started.map_err(|why| why.to_string())?;
        people = choose(simulation.sim().world().stores().forms());
    }
    if people.is_empty() {
        return Err("There is nobody in these plugins.".to_owned());
    }
    let slot = u32::try_from(plan.plugins.len()).map_err(|why| why.to_string())?;
    let space = make(own.path(), slot, &plan.plugins, &people)?;
    plan.plugins.push(PLUGIN.to_owned());
    let enters = Enters {
        base: FormId::from_parts(0, PLAYER).map_err(|why| why.to_string())?,
        space,
        // Nobody looks at the player from there.
        at: to_plugin(Vec3::new(0.0, 0.0, 30.0)),
        around: 0,
    };
    let play_of = Play::of_plan(&plan.sealed(), enters).map_err(|why| why.to_string())?;
    let [width, height] = if is_falling { FALLS } else { SIZE };
    let mut app = play(play_of, Some(Target::Memory { width, height }));
    // Without it nobody may let them fall.
    app.add_plugins(LetFallPlugin);
    let mut views = views(&people).into_iter().peekable();
    if let Some((_, first)) = views.peek() {
        app.insert_resource(View(first.0));
    }
    app.add_systems(
        Update,
        (|view: Res<'_, View>, mut camera: ResMut<'_, CameraState>| *camera = view.0)
            .after(CameraSystems)
            .before(Stage::Present),
    );
    // What `App::run` does before the first frame.
    app.finish();
    app.cleanup();
    app.update();
    // The player asks for a new game on the first screen.
    let menus = app.world().resource::<Menus>();
    let asks = UiAnswer {
        owner: Owner::Engine,
        player: menus.0.player(),
        menu: start::id(),
        did: Did::Used {
            node: "new".into(),
            action: UiAction::new("start.new-game"),
            value: None,
        },
    };
    app.world_mut().write_message(Answered(asks));
    passes(&mut app, 4);
    waits(&mut app);
    passes(&mut app, 90);
    // A picture without them would look as if nothing was missing.
    let there = app.world().resource::<Bystanders>();
    let is_there = |local| FormId::from_parts(slot, local).is_ok_and(|id| there.row(id).is_some());
    let absent = (PEOPLE..)
        .take(people.len())
        .filter(|local| !is_there(*local))
        .count();
    if absent > 0 {
        return Err(format!(
            "{absent} of {} people do not stand in the world.",
            people.len()
        ));
    }

    std::fs::create_dir_all(folder).map_err(|why| why.to_string())?;
    if is_falling {
        return falls(&mut app, folder, slot, &people);
    }
    for (name, view) in views {
        app.insert_resource(view);
        waits(&mut app);
        // The light of the picture settles.
        passes(&mut app, 24);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        let file = folder.join(format!("{name}.ppm"));
        let share = write(&file, &Picture::of(&mut app)).map_err(|why| why.to_string())?;
        println!(
            "{}: {:.3} % of it is what stands for a missing file",
            file.display(),
            share * 100.0
        );
    }
    Ok(())
}

/// Pushes one after the other over, and writes a row of pictures of each.
fn falls(app: &mut App, folder: &Path, slot: u32, people: &[FormId]) -> Result<(), String> {
    for ((number, local), person) in (0..).zip(PEOPLE..).zip(people) {
        let body = FormId::from_parts(slot, local).map_err(|why| why.to_string())?;
        let (feet, _) = stands(number, people.len());
        let aside = to_the_sun() * Vec3::X;
        // They fall away from whoever looks, and a little aside.
        let push = to_the_sun() * Vec3::new(0.4, 0.0, -1.0).normalize() * PUSH;
        let middle = feet + Vec3::Y * 0.55 + aside * 0.2;
        let from = middle + to_the_sun() * Vec3::new(-1.6, 0.9, 2.9);
        app.insert_resource(view(from, middle, 0.75));
        waits(app);
        passes(app, 24);
        let mut row = vec![taken(app)];
        let command = fall::Command {
            body,
            hit: Hit {
                push: to_plugin(push),
                place: Some(to_plugin(feet + Vec3::Y * HIGH)),
            },
        };
        let mut game = app.world_mut().resource_mut::<RunningGame>();
        let next = game.next_tick();
        send(&mut game, next, PhysicsCommand::from(command).into());
        let mut passed = 0;
        for moment in &MOMENTS[1..] {
            passes(app, moment - passed);
            passed = *moment;
            row.push(taken(app));
        }
        let lies = |app: &App| {
            let stores = app.world().resource::<RunningGame>().world().stores();
            stores
                .get(FALLEN)
                .get(body)
                .is_some_and(|fallen| fallen.rests)
        };
        while !lies(app) {
            if passed > LONGEST {
                return Err(format!("{person} does not come to rest"));
            }
            passes(app, 1);
            passed += 1;
        }
        passes(app, 24);
        row.push(taken(app));
        let file = folder.join(format!("falls-{person}.ppm"));
        row::save(&file, FALLS, &row)?;
        println!("{}: lies after {passed} ticks", file.display());
    }
    Ok(())
}

/// What is seen now. No time passes for it.
fn taken(app: &mut App) -> Picture {
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
    Picture::of(app)
}

/// Writes a picture as a file that every viewer reads, and says how much of it has the colour of what is missing.
fn write(path: &Path, picture: &Picture) -> std::io::Result<f64> {
    let [width, height] = SIZE;
    let mut file = format!("P6 {width} {height} 255\n").into_bytes();
    let mut missing = 0_u32;
    for (_, [red, green, blue, _]) in picture.pixels() {
        file.extend([red, green, blue]);
        missing += u32::from(green < 40 && red > 120 && blue > 120);
    }
    std::fs::File::create(path)?.write_all(&file)?;
    Ok(f64::from(missing) / f64::from(width * height))
}
